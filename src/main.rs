#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod chart;
#[cfg(windows)]
mod placement;
mod render;
#[cfg(windows)]
mod settings_ui;
mod sim;

use std::io::Write;

fn preview(path: &std::path::Path, species: sim::Species) -> std::io::Result<()> {
    let bounds = sim::Bounds {
        left: 0.,
        top: 0.,
        right: 1000.,
        bottom: 700.,
    };
    let mut pet = sim::Spider::new(bounds, sim::V::default());
    pet.set_species(species, bounds);
    pet.resize(1.5);
    let px = render::spider(&pet);
    let n = render::SIZE;
    let data_bytes = (n * n * 4) as u32;
    // Create, never overwrite. The neutral background displays premultiplied art faithfully.
    let mut f = std::io::BufWriter::new(
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?,
    );
    f.write_all(b"BM")?;
    f.write_all(&(54 + data_bytes).to_le_bytes())?;
    f.write_all(&[0; 4])?;
    f.write_all(&54u32.to_le_bytes())?;
    f.write_all(&40u32.to_le_bytes())?;
    f.write_all(&n.to_le_bytes())?;
    f.write_all(&(-n).to_le_bytes())?;
    f.write_all(&[1, 0, 32, 0])?;
    f.write_all(&0u32.to_le_bytes())?;
    f.write_all(&data_bytes.to_le_bytes())?;
    f.write_all(&[0; 16])?;
    for pixel in px {
        let [b, g, r, a] = pixel.to_le_bytes();
        let bg = |c: u8| ((c as u32 * (255 - a as u32) + 127) / 255) as u8;
        f.write_all(&[
            b.saturating_add(bg(211)),
            g.saturating_add(bg(221)),
            r.saturating_add(bg(228)),
            255,
        ])?;
    }
    f.flush()
}

#[cfg(windows)]
mod win {
    use crate::{
        chart::Chart,
        placement::{Picker, PLACEMENT_CANCEL},
        render,
        settings_ui::{SettingsSnapshot, SettingsUi, SETTINGS_COMMAND},
        sim::{web_physics::Corner, Bounds, Mode, Species, Spider, V},
    };
    use std::{
        ffi::c_void,
        mem::{size_of, zeroed},
        ptr::{null, null_mut},
        sync::atomic::{AtomicU32, Ordering},
        time::Instant,
    };
    use windows_sys::Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::*,
            Input::KeyboardAndMouse::{
                GetAsyncKeyState, GetCapture, RegisterHotKey, ReleaseCapture, SetCapture,
                UnregisterHotKey, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, VK_ESCAPE, VK_LBUTTON,
                VK_P,
            },
            Shell::*,
            WindowsAndMessaging::*,
        },
    };
    type Result<T> = std::result::Result<T, String>;
    const SHELL: u32 = WM_APP + 1;
    const TRAY: u32 = WM_APP + 2;
    const REFRESH: u32 = WM_APP + 3;
    const REINSTALL: u32 = WM_APP + 4;
    const CANCEL_DRAG: u32 = WM_APP + 5;
    const MENU_HOTKEY_ID: i32 = 1;
    const FRAME_MS: u32 = 15; // ~60Hz at normal Windows timer granularity, never busy-wait.
    struct Hotkey {
        hwnd: HWND,
        registered: bool,
    }
    impl Hotkey {
        unsafe fn new(hwnd: HWND, enable: bool) -> Self {
            Self {
                hwnd,
                registered: enable
                    && RegisterHotKey(
                        hwnd,
                        MENU_HOTKEY_ID,
                        MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                        VK_P as u32,
                    ) != 0,
            }
        }
    }
    impl Drop for Hotkey {
        fn drop(&mut self) {
            if self.registered {
                unsafe {
                    UnregisterHotKey(self.hwnd, MENU_HOTKEY_ID);
                }
            }
        }
    }
    static TASKBAR: AtomicU32 = AtomicU32::new(0);
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }
    fn err(s: &str) -> String {
        format!("{s}: {}", std::io::Error::last_os_error())
    }
    pub fn error(s: &str) {
        unsafe {
            MessageBoxW(
                null_mut(),
                wide(s).as_ptr(),
                wide("SilkDesk").as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    unsafe extern "system" fn wnd(hwnd: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match m {
            WM_MOUSEACTIVATE => {
                if GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_NOACTIVATE as isize == 0 {
                    MA_ACTIVATE as _
                } else {
                    MA_NOACTIVATE as _
                }
            }
            WM_SETCURSOR
                if GetWindowLongPtrW(hwnd, GWL_EXSTYLE)
                    & (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT) as isize
                    == 0 =>
            {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                1
            }
            WM_CLOSE => {
                PostQuitMessage(0);
                0
            }
            SHELL => {
                PostMessageW(hwnd, TRAY, w, l);
                0
            }
            WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
                PostMessageW(hwnd, REFRESH, 0, 0);
                0
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                PostMessageW(hwnd, CANCEL_DRAG, 0, 0);
                0
            }
            _ if m >= 0xc000 && m == TASKBAR.load(Ordering::Relaxed) => {
                PostMessageW(hwnd, REINSTALL, 0, 0);
                0
            }
            _ => DefWindowProcW(hwnd, m, w, l),
        }
    }
    unsafe fn cursor() -> V {
        let mut p: POINT = zeroed();
        GetCursorPos(&mut p);
        V::new(p.x as f32, p.y as f32)
    }
    unsafe fn bounds_at(v: V) -> Bounds {
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as _;
        let m = MonitorFromPoint(
            POINT {
                x: v.x as _,
                y: v.y as _,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        let r = if !m.is_null() && GetMonitorInfoW(m, &mut info) != 0 {
            info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: GetSystemMetrics(SM_CXSCREEN).max(1),
                bottom: GetSystemMetrics(SM_CYSCREEN).max(1),
            }
        };
        Bounds {
            left: r.left as _,
            top: r.top as _,
            right: r.right as _,
            bottom: r.bottom as _,
        }
    }
    // Windows per-pixel layered windows pass alpha=0 pixels through even
    // when WS_EX_TRANSPARENT was removed. In opt-in edit mode, pad only
    // the actual strand geometry with minimum nonzero alpha for hit testing.
    // The natural silk's colors and alpha stay untouched. No rectangular shield.
    fn web_interaction_pixels(
        mut px: Vec<u32>,
        center: V,
        bounds: Bounds,
        lines: impl Iterator<Item = (V, V, f32, bool)>,
    ) -> Vec<u32> {
        let n = render::WEB_SIZE;
        let mut mask = vec![0u8; (n * n) as usize];
        let origin = V::new(
            center.x.round() - n as f32 * 0.5,
            center.y.round() - n as f32 * 0.5,
        );
        const R: f32 = 8.5;
        for (a, b, _, _) in lines {
            let a = a - origin;
            let b = b - origin;
            let d = b - a;
            let d2 = (d.x * d.x + d.y * d.y).max(0.0001);
            let x0 = ((a.x.min(b.x) - R).floor() as i32).max(0);
            let x1 = ((a.x.max(b.x) + R).ceil() as i32).min(n - 1);
            let y0 = ((a.y.min(b.y) - R).floor() as i32).max(0);
            let y1 = ((a.y.max(b.y) + R).ceil() as i32).min(n - 1);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let q = V::new(x as f32 + 0.5, y as f32 + 0.5) - a;
                    let t = ((q.x * d.x + q.y * d.y) / d2).clamp(0., 1.);
                    let e = q - d * t;
                    let dist2 = e.x * e.x + e.y * e.y;
                    if dist2 <= R * R {
                        let i = (y * n + x) as usize;
                        mask[i] = 1;
                    }
                }
            }
        }
        for (i, pixel) in px.iter_mut().enumerate() {
            let x = (i as i32 % n) as f32 + origin.x;
            let y = (i as i32 / n) as f32 + origin.y;
            // Never take clicks outside the actual monitor work area, including taskbar.
            if mask[i] == 0
                || x < bounds.left
                || x >= bounds.right
                || y < bounds.top
                || y >= bounds.bottom
            {
                *pixel = 0;
                continue;
            }
            // Only fully transparent pixels receive alpha=1 with zero RGB.
            // Already-rendered silk retains its exact premultiplied color.
            if *pixel >> 24 == 0 {
                *pixel = 0x01000000;
            }
        }
        px
    }
    unsafe fn event_cursor(hwnd: HWND, lp: LPARAM) -> V {
        let mut p = POINT {
            x: (lp as u32 as u16 as i16) as i32,
            y: ((lp as u32 >> 16) as u16 as i16) as i32,
        };
        if ClientToScreen(hwnd, &mut p) != 0 {
            V::new(p.x as f32, p.y as f32)
        } else {
            cursor()
        }
    }
    struct Surface {
        hwnd: HWND,
        dc: HDC,
        bitmap: HBITMAP,
        prev: HGDIOBJ,
        bits: *mut u32,
        dim: i32,
    }
    impl Surface {
        unsafe fn new(inst: HINSTANCE, class: *const u16, n: i32) -> Result<Self> {
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TRANSPARENT,
                class,
                wide("SilkDesk").as_ptr(),
                WS_POPUP,
                0,
                0,
                n,
                n,
                null_mut(),
                null_mut(),
                inst,
                null(),
            );
            if hwnd.is_null() {
                return Err(err("CreateWindowExW"));
            }
            let mut surf = Self {
                hwnd,
                dc: null_mut(),
                bitmap: null_mut(),
                prev: null_mut(),
                bits: null_mut(),
                dim: n,
            };
            surf.dc = CreateCompatibleDC(null_mut());
            if surf.dc.is_null() {
                return Err(err("CreateCompatibleDC"));
            }
            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
            bi.bmiHeader.biWidth = n;
            bi.bmiHeader.biHeight = -n;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;
            let mut ptr: *mut c_void = null_mut();
            surf.bitmap = CreateDIBSection(surf.dc, &bi, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
            if surf.bitmap.is_null() || ptr.is_null() {
                return Err(err("CreateDIBSection"));
            }
            surf.bits = ptr.cast();
            surf.prev = SelectObject(surf.dc, surf.bitmap);
            if surf.prev.is_null() {
                return Err(err("SelectObject"));
            }
            Ok(surf)
        }
        unsafe fn blit(&self, px: &[u32], center: V) -> Result<()> {
            let n = self.dim;
            if px.len() != (n * n) as usize {
                return Err("Renderer returned wrong surface size".into());
            }
            std::ptr::copy_nonoverlapping(px.as_ptr(), self.bits, px.len());
            let dst = POINT {
                x: center.x.round() as i32 - n / 2,
                y: center.y.round() as i32 - n / 2,
            };
            let dim = SIZE { cx: n, cy: n };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            if UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                &dst,
                &dim,
                self.dc,
                &POINT { x: 0, y: 0 },
                0,
                &blend,
                ULW_ALPHA,
            ) == 0
            {
                return Err(err("UpdateLayeredWindow"));
            }
            Ok(())
        }
        unsafe fn show(&self, b: bool) {
            ShowWindow(self.hwnd, if b { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
        unsafe fn top(&self) {
            SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        unsafe fn allow_web_interaction(&self, on: bool) {
            let old = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let flags = (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize;
            SetWindowLongPtrW(
                self.hwnd,
                GWL_EXSTYLE,
                if on { old & !flags } else { old | flags },
            );
            SetWindowPos(
                self.hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
    impl Drop for Surface {
        fn drop(&mut self) {
            unsafe {
                if !self.prev.is_null() {
                    SelectObject(self.dc, self.prev);
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                }
                if !self.dc.is_null() {
                    DeleteDC(self.dc);
                }
                DestroyWindow(self.hwnd);
            }
        }
    }
    struct Tray {
        data: NOTIFYICONDATAW,
        owned_icon: HICON,
    }
    impl Tray {
        unsafe fn new(inst: HINSTANCE, hwnd: HWND, hotkey: bool) -> Self {
            let mut data: NOTIFYICONDATAW = zeroed();
            data.cbSize = size_of::<NOTIFYICONDATAW>() as _;
            data.hWnd = hwnd;
            data.uID = 1;
            data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            data.uCallbackMessage = SHELL;
            // A unique high-contrast monogram with eight legs; no third-party icon assets.
            let mut rgba = [0u32; 32 * 32];
            let mut mask = [255u8; 128];
            for y in 0..32i32 {
                for x in 0..32i32 {
                    let dx = (x - 16).abs();
                    let dy = y - 16;
                    let body = dx * dx * 2 + (dy - 2) * (dy - 2) < 42
                        || dx * dx + (dy + 4) * (dy + 4) < 13;
                    let leg = dx > 3
                        && dx < 14
                        && [-8, -3, 3, 8]
                            .iter()
                            .any(|&k| (dy - (k * (dx - 3) / 9 + k / 2)).abs() <= 1);
                    if body || leg {
                        let i = (y * 32 + x) as usize;
                        rgba[i] = if body { 0xffef9f50 } else { 0xffe0c49e };
                        mask[i / 8] &= !(0x80 >> (i % 8));
                    }
                }
            }
            let icon = CreateIcon(inst, 32, 32, 1, 32, mask.as_ptr(), rgba.as_ptr().cast());
            data.hIcon = if icon.is_null() {
                LoadIconW(null_mut(), IDI_APPLICATION)
            } else {
                icon
            };
            let tip = wide(if hotkey {
                "SilkDesk • Ctrl+Shift+P veya sağ tık"
            } else {
                "SilkDesk • Sağ tık (Ctrl+Shift+P kullanımda)"
            });
            data.szTip[..tip.len()].copy_from_slice(&tip);
            Self {
                data,
                owned_icon: icon,
            }
        }
        unsafe fn add(&self) -> bool {
            Shell_NotifyIconW(NIM_ADD, &self.data) != 0
        }
        unsafe fn announce_web_edit(&self) {
            let mut data = self.data;
            data.uFlags = NIF_INFO;
            let t = wide("Ağa dokunma açık");
            let msg=wide("İpek çizgilerine sol tıkla veya tutup sürükle. Esc, ağda sağ tık veya Ctrl+Shift+P ile bitir. 90 sn boşta kalırsa kapanır.");
            data.szInfoTitle[..t.len()].copy_from_slice(&t);
            data.szInfo[..msg.len()].copy_from_slice(&msg);
            data.dwInfoFlags = NIIF_INFO;
            Shell_NotifyIconW(NIM_MODIFY, &data);
        }
        unsafe fn warn_hotkey(&self) {
            let mut data = self.data;
            data.uFlags = NIF_INFO;
            let title = wide("SilkDesk — kısayol kullanımda");
            let body=wide("Ctrl+Shift+P başka bir uygulamada kullanımda. Menü için bildirim alanındaki SilkDesk simgesine sağ tıklayabilirsin.");
            data.szInfoTitle[..title.len()].copy_from_slice(&title);
            data.szInfo[..body.len()].copy_from_slice(&body);
            data.dwInfoFlags = NIIF_WARNING;
            Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }
    impl Drop for Tray {
        fn drop(&mut self) {
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &self.data);
                if !self.owned_icon.is_null() {
                    DestroyIcon(self.owned_icon);
                }
            }
        }
    }

    fn settings_path() -> Option<std::path::PathBuf> {
        std::env::var_os("LOCALAPPDATA").map(|p| {
            std::path::PathBuf::from(p)
                .join("SilkDesk")
                .join("settings.ini")
        })
    }
    fn species_key(species: Species) -> &'static str {
        match species {
            Species::Wolf => "wolf",
            Species::DarwinBark => "darwin",
            Species::Jumping => "jumping",
        }
    }
    fn corner_key(pet: &Spider) -> &'static str {
        if pet.web_auto {
            "auto"
        } else {
            match pet.web_corner {
                Corner::TopLeft => "top-left",
                Corner::TopRight => "top-right",
                Corner::BottomLeft => "bottom-left",
                Corner::BottomRight => "bottom-right",
            }
        }
    }
    fn corner_choice(pet: &Spider) -> Option<Corner> {
        if pet.web_auto {
            None
        } else {
            Some(pet.web_corner)
        }
    }
    fn load_settings(pet: &mut Spider, bounds: Bounds, cursor: V) {
        let Some(path) = settings_path() else {
            return;
        };
        // Small schema, no arbitrary file paths or executable values.
        let Ok(meta) = std::fs::metadata(&path) else {
            return;
        };
        if meta.len() > 4096 {
            return;
        }
        let Ok(data) = std::fs::read_to_string(&path) else {
            return;
        };

        let mut species = pet.species;
        let mut size = pet.size;
        let mut tease = pet.tease;
        let mut web = None;
        let mut corner: Option<Corner> = None;
        for line in data.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match (k.trim(), v.trim()) {
                ("species", "wolf") => species = Species::Wolf,
                ("species", "darwin") => species = Species::DarwinBark,
                ("species", "jumping") => species = Species::Jumping,
                ("size", s) => {
                    if let Ok(n) = s.parse::<f32>() {
                        if n.is_finite() && (0.6..=1.7).contains(&n) {
                            size = n
                        }
                    }
                }
                ("tease", "true") => tease = true,
                ("tease", "false") => tease = false,
                ("web", "true") => web = Some(true),
                ("web", "false") => web = Some(false),
                // Legacy manual drag values are intentionally ignored in the beta.
                ("corner", "auto") => corner = None,
                ("corner", "top-left") => corner = Some(Corner::TopLeft),
                ("corner", "top-right") => corner = Some(Corner::TopRight),
                ("corner", "bottom-left") => corner = Some(Corner::BottomLeft),
                ("corner", "bottom-right") => corner = Some(Corner::BottomRight),
                _ => {}
            }
        }
        pet.set_species(species, bounds);
        pet.resize(size);
        pet.set_tease(tease);
        let enabled = web.unwrap_or(pet.web_enabled) && species == Species::DarwinBark;
        pet.set_web_corner(bounds, corner, cursor);
        pet.set_web_enabled(enabled);
    }
    struct State {
        pet: Spider,
        bounds: Bounds,
        // Drop the tray and hotkey before their window handles.
        tray: Tray,
        hotkey: Hotkey,
        settings: Option<SettingsUi>,
        picker: Option<Picker>,
        sprite: Surface,
        web: Surface,
        food_surface: Surface,
        chart: Option<Chart>,

        cursor_suspended: bool,
        visual_until: f32,
        visual_next: f32,
        paused: bool,
        visible: bool,

        web_step: i32,
        food_shown: bool,
        edit_web: bool,
        dragging_web: bool,
        web_edit_activity: Instant,
        web_return_to: HWND,
        last_chart: Instant,
        last_care: Instant,
        last_meals: u32,
        clock: Instant,
        last_draw: Instant,
        inst: HINSTANCE,
    }
    impl State {
        fn snapshot(&self) -> SettingsSnapshot {
            let behavior = self.pet.behavior();
            let pct = |v: f32| (v.clamp(0., 1.) * 100.).round() as u8;
            SettingsSnapshot {
                species: self.pet.species,
                paused: self.paused,
                pet_visible: self.visible,

                web_enabled: self.pet.web_enabled,
                web_damaged: self.pet.threads.has_damage(),
                web_edit: self.edit_web,
                tease: self.pet.tease,

                food_active: self.pet.food.is_some(),
                can_feed: self.visible
                    && !self.paused
                    && self.pet.food.is_none()
                    && self.pet.care.hunger >= 12.,
                food_placing: self.placing(),
                web_corner: self.pet.web_corner,
                web_auto: self.pet.web_auto,
                web_progress: self.pet.silk,
                pattern_id: self.pet.threads.pattern_id(),
                size: self.pet.size,
                trust: self.pet.care.trust,
                hunger: self.pet.care.hunger,
                stress: self.pet.care.stress,
                meals: self.pet.care.meals,
                mode: self.pet.mode,
                motive: behavior.motive,
                energy: pct(behavior.energy),
                vigilance: pct(behavior.vigilance),
                habituation: pct(behavior.habituation),
                curiosity: pct(behavior.curiosity),
                bout_age: behavior.bout_age.clamp(0., u16::MAX as f32) as u16,
                action_count: behavior.action_count,
                gesture: behavior.gesture,
                gesture_strength: pct(behavior.gesture_strength),
                prey: self.pet.food.as_ref().map(|f| f.kind),
                hunt: behavior.hunt,
            }
        }
        fn placing(&self) -> bool {
            self.picker.as_ref().map(|p| p.armed()).unwrap_or(false)
        }
        unsafe fn cancel_placement(&mut self) {
            if let Some(p) = &mut self.picker {
                p.cancel();
            }
            self.stop_virtual_play();
            self.update_settings();
        }
        unsafe fn begin_placement(&mut self) -> Result<()> {
            if !self.visible || self.paused || self.pet.food.is_some() || self.pet.care.hunger < 12.
            {
                return Ok(());
            }
            self.cancel_drag();
            self.stop_virtual_play();
            if self.visible {
                self.draw()?;
            }
            if self.picker.is_none() {
                match Picker::new(self.inst, self.sprite.hwnd) {
                    Ok(p) => self.picker = Some(p),
                    Err(e) => {
                        error(&e);
                        return Ok(());
                    }
                }
            }
            let b = bounds_at(cursor());
            if let Some(ui) = &mut self.settings {
                ui.hide();
            }
            if let Some(p) = &mut self.picker {
                if let Err(e) = p.arm(b, true) {
                    error(&e);
                    self.cancel_placement();
                    self.menu()?;
                }
            }
            Ok(())
        }
        unsafe fn deliver_placement(&mut self, point: V) -> Result<()> {
            self.stop_virtual_play();
            let b = bounds_at(point);
            if (b.left - self.bounds.left).abs() > 1.
                || (b.top - self.bounds.top).abs() > 1.
                || (b.right - self.bounds.right).abs() > 1.
                || (b.bottom - self.bounds.bottom).abs() > 1.
            {
                self.bounds = b;
                self.pet.nudge(self.pet.pos, b);
                self.refresh_web(point);
            }
            if self.pet.offer_food_at(b, point) {
                self.save_care();
                self.food_shown = false;
            }
            if self.visible {
                self.draw()?;
            }
            self.update_settings();
            self.clock = Instant::now();
            Ok(())
        }
        fn refresh_web(&mut self, p: V) {
            if self.pet.species == Species::DarwinBark && self.pet.web_enabled {
                let sel = corner_choice(&self.pet);
                self.pet.set_web_corner(self.bounds, sel, p);
                self.web_step = -1;
            }
        }
        unsafe fn update_settings(&mut self) {
            let snap = self.snapshot();
            if let Some(ui) = &mut self.settings {
                if ui.visible() {
                    ui.update(snap);
                }
            }
        }
        unsafe fn settings_open(&self) -> bool {
            self.settings
                .as_ref()
                .map(|ui| ui.visible())
                .unwrap_or(false)
        }
        fn stop_virtual_play(&mut self) {
            self.visual_until = 0.;
            self.visual_next = self.pet.elapsed + 8.;
            self.pet.set_play_line(None);
        }
        unsafe fn tick_virtual_play(&mut self, p: V) {
            // Draw a short virtual tether only. No system cursor control exists.
            let allowed = self.pet.tease
                && self.visible
                && !self.paused
                && !self.settings_open()
                && !self.placing()
                && !self.chart.as_ref().map(|c| c.visible()).unwrap_or(false)
                && !self.dragging_web
                && !self.edit_web
                && (45.0..=105.0).contains(&(p - self.pet.pos).len());
            let now = self.pet.elapsed;
            if allowed
                && matches!(self.pet.mode, Mode::Stalk | Mode::Crouch)
                && now >= self.visual_next
            {
                self.visual_until = now + 0.23;
                self.visual_next = now + 9.;
            }
            self.pet
                .set_play_line(if allowed && now < self.visual_until {
                    Some(p)
                } else {
                    None
                });
        }
        fn save_settings(&self) {
            if let Some(path) = settings_path() {
                if let Some(dir) = path.parent() {
                    if std::fs::create_dir_all(dir).is_ok() {
                        let _ = std::fs::write(
                            path,
                            format!(
                                "species={}\nsize={}\ntease={}\nweb={}\ndrag={}\ncorner={}\n",
                                species_key(self.pet.species),
                                self.pet.size,
                                self.pet.tease,
                                self.pet.web_enabled,
                                false,
                                corner_key(&self.pet)
                            ),
                        );
                    }
                }
            }
        }
        fn care_path() -> Option<std::path::PathBuf> {
            settings_path().and_then(|p| p.parent().map(|x| x.join("care.txt")))
        }
        fn load_care(pet: &mut Spider) {
            let Some(path) = Self::care_path() else {
                return;
            };
            if std::fs::metadata(&path)
                .map(|m| m.len() <= 16384)
                .unwrap_or(false)
            {
                if let Ok(data) = std::fs::read_to_string(path) {
                    pet.care = crate::sim::care::Care::restore(&data);
                }
            }
        }
        fn save_care(&mut self) {
            self.last_care = Instant::now();
            self.last_meals = self.pet.care.meals;
            if let Some(path) = Self::care_path() {
                if let Some(dir) = path.parent() {
                    if std::fs::create_dir_all(dir).is_ok() {
                        let tmp = path.with_extension("tmp");
                        // Write alongside the current save, then replace it. A
                        // crash during writing leaves the previous care history.
                        if std::fs::write(&tmp, self.pet.care.serialize()).is_ok() {
                            let _ = std::fs::rename(&tmp, &path);
                        }
                    }
                }
            }
        }
        unsafe fn chart_update(&mut self) {
            if self.last_chart.elapsed().as_millis() >= 500 {
                if let Some(chart) = &mut self.chart {
                    chart.update(&self.pet);
                }
                self.update_settings();
                self.last_chart = Instant::now();
            }
        }
        unsafe fn start_web_edit(&mut self) -> Result<()> {
            if !self.visible
                || self.paused
                || self.pet.species != Species::DarwinBark
                || !self.pet.web_enabled
                || self.pet.silk <= 0.
            {
                return Ok(());
            }
            self.cancel_drag();
            self.stop_virtual_play();
            if let Some(ui) = &mut self.settings {
                ui.hide();
            }
            self.web_return_to = GetForegroundWindow();
            self.web_edit_activity = Instant::now();
            self.edit_web = true;
            // The beta spider is always click-through, including where it overlaps strands.
            self.web.allow_web_interaction(true);
            self.draw()?;
            self.tray.announce_web_edit();
            Ok(())
        }
        unsafe fn end_web_edit(&mut self) {
            if !self.edit_web {
                return;
            }
            self.cancel_drag();
            self.edit_web = false;
            self.web.allow_web_interaction(false);

            if GetForegroundWindow() == self.web.hwnd
                && !self.web_return_to.is_null()
                && IsWindow(self.web_return_to) != 0
                && IsWindowVisible(self.web_return_to) != 0
            {
                SetForegroundWindow(self.web_return_to);
            }
            self.web_return_to = null_mut();
            self.stop_virtual_play();
            self.update_settings();
        }
        unsafe fn draw(&mut self) -> Result<()> {
            self.last_draw = Instant::now();
            self.sprite.blit(&render::spider(&self.pet), self.pet.pos)?;
            // The strand geometry changes with cursor tension, damage and repair even
            // when the construction progress is unchanged. Never cache only progress.
            let step = if self.pet.web_enabled
                && self.pet.species != Species::Jumping
                && self.pet.silk > 0.0
            {
                1
            } else {
                0
            };
            if step > 0 {
                let center = self.pet.threads.surface_center();
                let mut pixels = render::physical_web(&self.pet);
                if self.edit_web {
                    pixels = web_interaction_pixels(
                        pixels,
                        center,
                        self.bounds,
                        self.pet.threads.web_lines(),
                    );
                }
                self.web.blit(&pixels, center)?;
                if self.web_step <= 0 && self.visible {
                    self.web.show(true);
                    self.food_surface.top();
                    self.sprite.top();
                }
            } else if self.web_step != 0 {
                self.web.show(false);
            }
            self.web_step = step;
            if let Some(food) = self.pet.food.as_ref().filter(|f| f.visible) {
                self.food_surface.blit(&render::food(&self.pet), food.pos)?;
                if !self.food_shown && self.visible {
                    self.food_surface.show(true);
                    self.food_surface.top();
                    self.sprite.top();
                }
                self.food_shown = true;
            } else if self.food_shown {
                self.food_surface.show(false);
                self.food_shown = false;
            }
            Ok(())
        }
        unsafe fn timing(&mut self) -> Result<()> {
            self.clock = Instant::now();
            KillTimer(self.sprite.hwnd, 1);
            if self.visible && !self.paused && SetTimer(self.sprite.hwnd, 1, FRAME_MS, None) == 0 {
                return Err(err("SetTimer"));
            }
            Ok(())
        }
        unsafe fn cancel_drag(&mut self) {
            if self.dragging_web {
                self.pet.threads.release();
                self.dragging_web = false;
                if GetCapture() == self.web.hwnd {
                    ReleaseCapture();
                }
            }
        }
        unsafe fn command(&mut self, n: u32) -> Result<()> {
            if self.placing() {
                self.cancel_placement();
            }
            if self.edit_web && n != 20 {
                self.end_web_edit();
            }
            match n {
                1 => {
                    self.stop_virtual_play();
                    self.paused = !self.paused;
                    self.timing()?;
                }
                2 => {
                    self.stop_virtual_play();
                    self.visible = !self.visible;
                    self.food_shown = false;
                    self.cancel_drag();
                    self.web_step = -1;
                    if self.visible {
                        self.draw()?;
                        self.sprite.show(true);
                        self.sprite.top();
                    } else {
                        self.sprite.show(false);
                        self.web.show(false);
                        self.food_surface.show(false);
                    }
                    self.timing()?;
                }
                4 if self.pet.species == Species::DarwinBark => {
                    self.cancel_drag();
                    self.pet.set_web_enabled(!self.pet.web_enabled);
                    self.web_step = -1;
                }
                5 if self.pet.species == Species::DarwinBark => {
                    self.cancel_drag();
                    self.pet.set_web_enabled(true);
                    self.refresh_web(cursor());
                    self.web_step = -1;
                }
                6..=8 => self.pet.resize([0.75, 1., 1.5][(n - 6) as usize]),
                9 => {
                    self.cancel_drag();
                    let p = cursor();
                    self.bounds = bounds_at(p);
                    self.pet.nudge(p + V::new(90., 70.), self.bounds);
                    self.refresh_web(p);
                    self.web_step = -1;
                }
                11..=13 => {
                    self.cancel_drag();
                    let selected =
                        [Species::DarwinBark, Species::Jumping, Species::Wolf][(n - 11) as usize];
                    if self.pet.species != selected {
                        self.pet.set_species(selected, self.bounds);
                        // Orb-weavers use the web; ground hunters do not by default.
                        if selected == Species::DarwinBark {
                            self.pet.set_web_enabled(true);
                            self.refresh_web(cursor());
                        } else {
                            self.pet.set_web_enabled(false);
                        }
                        self.web_step = -1;
                    }
                }
                14 => self.pet.set_tease(!self.pet.tease),
                17 if self.visible && !self.paused => {
                    self.begin_placement()?;
                    return Ok(());
                }
                18 if self.visible && !self.paused => {
                    self.pet.start_swing(self.bounds);
                }
                19 => {
                    self.stop_virtual_play();
                    if self.chart.is_none() {
                        match Chart::new(self.inst, &self.pet) {
                            Ok(chart) => self.chart = Some(chart),
                            Err(e) => {
                                error(&e);
                                return Ok(());
                            }
                        }
                    }
                    if let Some(c) = &mut self.chart {
                        c.show(&self.pet);
                    }
                }
                20 => {
                    if self.edit_web {
                        self.end_web_edit();
                    } else {
                        self.start_web_edit()?;
                    }
                }
                21 => {
                    self.cancel_drag();
                    self.pet.threads.begin_repair();
                }
                23..=27 if self.pet.species == Species::DarwinBark => {
                    self.cancel_drag();
                    self.stop_virtual_play();
                    let selected = match n {
                        24 => Some(Corner::TopLeft),
                        25 => Some(Corner::TopRight),
                        26 => Some(Corner::BottomLeft),
                        27 => Some(Corner::BottomRight),
                        _ => None,
                    };
                    self.pet.set_web_corner(self.bounds, selected, cursor());
                    self.web_step = -1;
                }
                16 => {
                    let (title,message)=match self.pet.species {
                        Species::DarwinBark=>("Darwin kabuk örümceği","Caerostris darwini • Madagaskar\n\nBüyük dairesel ağlar ve olağanüstü dayanıklı ipeğiyle bilinir."),
                        Species::Jumping=>("Zıplayan örümcek","Salticidae\n\nGörüşü güçlüdür; avına yaklaşır ve sıçrayarak yakalar. Av yakalamak için büyük dairesel ağ örmez."),
                        Species::Wolf=>("Kurt örümceği","Lycosidae\n\nYerde dolaşan aktif bir avcıdır. Genellikle avını tuzak ağı yerine takip ederek yakalar."),
                    };
                    MessageBoxW(
                        null_mut(),
                        wide(message).as_ptr(),
                        wide(title).as_ptr(),
                        MB_OK | MB_ICONINFORMATION,
                    );
                    self.clock = Instant::now();
                    return Ok(());
                }
                10 => {
                    self.stop_virtual_play();
                    self.save_care();
                    PostQuitMessage(0);
                    return Ok(());
                }
                _ => return Ok(()),
            }
            if matches!(n,4..=8|11..=14|23..=27) {
                self.save_settings();
            }
            if self.visible {
                self.draw()?;
            }
            if let Some(c) = &mut self.chart {
                c.update(&self.pet);
            }
            self.update_settings();
            Ok(())
        }
        unsafe fn menu(&mut self) -> Result<()> {
            self.end_web_edit();
            if self.placing() {
                self.cancel_placement();
            }
            self.cancel_drag();
            self.stop_virtual_play();
            if self.visible {
                self.draw()?;
            }
            if self.settings.is_none() {
                match SettingsUi::new(self.inst, self.sprite.hwnd) {
                    Ok(ui) => self.settings = Some(ui),
                    Err(e) => {
                        error(&e);
                        return Ok(());
                    }
                }
            }
            let snap = self.snapshot();
            if let Some(ui) = &mut self.settings {
                ui.show(snap);
            }
            self.clock = Instant::now();
            Ok(())
        }
        unsafe fn tick(&mut self) -> Result<()> {
            let dt = self.clock.elapsed().as_secs_f32();
            self.clock = Instant::now();
            if self.placing() {
                if GetAsyncKeyState(VK_ESCAPE as i32) < 0
                    || self.picker.as_ref().map(|p| p.expired()).unwrap_or(false)
                {
                    self.cancel_placement();
                }
                // Do not allow simulation or moving overlay z-order to interfere with the one-shot click.
                return Ok(());
            }
            if self.edit_web
                && (GetAsyncKeyState(VK_ESCAPE as i32) < 0
                    || self.web_edit_activity.elapsed().as_secs() >= 90
                    || !self.pet.web_enabled)
            {
                self.end_web_edit();
                self.draw()?;
            }
            let p = cursor();
            self.tick_virtual_play(p);
            let suspended =
                self.settings_open() || self.chart.as_ref().map(|c| c.visible()).unwrap_or(false);
            let sim_cursor = if suspended {
                V::new(self.bounds.left - 1000., self.bounds.top - 1000.)
            } else {
                p
            };
            if suspended || self.cursor_suspended {
                self.pet.reset_cursor_sample(sim_cursor);
            }
            self.cursor_suspended = suspended;
            if self.dragging_web {
                if GetCapture() != self.web.hwnd {
                    self.end_web_edit();
                } else if GetAsyncKeyState(VK_LBUTTON as i32) < 0 {
                    self.pet.threads.drag(p);
                } else {
                    self.cancel_drag();
                }
            }
            self.pet.tick(dt, sim_cursor, self.bounds);
            if self.last_care.elapsed().as_secs() >= 30 || self.last_meals != self.pet.care.meals {
                self.save_care();
            }
            self.chart_update();
            // Idle breathing and slowly moving silk need only half-rate frames; locomotion
            // and all jumps continue at the full requested frame rate.
            if self.pet.mode == Mode::Rest
                && !self.dragging_web
                && self.pet.silk == 0.0
                && self.pet.food.is_none()
                && self.pet.velocity.len() < 1.0
                && self.last_draw.elapsed().as_millis() < 29
            {
                Ok(())
            } else {
                self.draw()
            }
        }
    }

    pub unsafe fn run(smoke: bool, open_settings: bool, demo_darwin: bool) -> Result<()> {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = GetModuleHandleW(null());
        if inst.is_null() {
            return Err(err("GetModuleHandleW"));
        }
        let class = wide("SilkDesk.NativeOverlay.1");
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(wnd);
        wc.hInstance = inst;
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        if RegisterClassW(&wc) == 0 {
            return Err(err("RegisterClassW"));
        }
        TASKBAR.store(
            RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            Ordering::Relaxed,
        );
        let web = Surface::new(inst, class.as_ptr(), render::WEB_SIZE)?;
        let food_surface = Surface::new(inst, class.as_ptr(), render::SIZE)?;
        let sprite = Surface::new(inst, class.as_ptr(), render::SIZE)?;
        let p = cursor();
        let b = bounds_at(p);
        let hotkey = Hotkey::new(sprite.hwnd, !smoke);
        let tray = Tray::new(inst, sprite.hwnd, hotkey.registered);
        let mut pet = Spider::new(b, p);
        // Different sessions also get new corner-web patterns. Unit tests keep
        // their deterministic default seed; no network or external entropy.
        if !smoke {
            let clock = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64;
            pet.threads
                .seed_patterns(clock ^ u64::from(std::process::id()));
        }
        // The web specialist showcases the new release; saved species overrides this.
        if !smoke {
            pet.set_species(Species::DarwinBark, b);
        }
        if !smoke {
            load_settings(&mut pet, b, p);
        }
        if !smoke {
            State::load_care(&mut pet);
            if demo_darwin {
                pet.set_species(Species::DarwinBark, b);
                pet.set_web_enabled(true);
                pet.rebuild(b);
            }
        }

        let last_meals = pet.care.meals;
        let mut state = State {
            pet,
            bounds: b,
            sprite,
            web,
            food_surface,
            chart: None,
            settings: None,
            picker: None,

            cursor_suspended: false,
            visual_until: 0.,
            visual_next: 10.,
            tray,
            hotkey,
            paused: false,
            visible: !smoke,

            web_step: -1,
            food_shown: false,
            edit_web: false,
            dragging_web: false,
            web_edit_activity: Instant::now(),
            web_return_to: null_mut(),
            last_chart: Instant::now(),
            last_care: Instant::now(),
            last_meals,
            clock: Instant::now(),
            last_draw: Instant::now(),
            inst,
        };
        state.draw()?;
        if smoke {
            // Exercise both real layered HWNDs and the native premultiplied blit, without becoming visible or registering a tray icon.
            // Temporarily reserve the actual shortcut only if it is free; never steal another app's binding.
            let probe = Hotkey::new(state.sprite.hwnd, true);
            if probe.registered {
                drop(probe);
                let second = Hotkey::new(state.sprite.hwnd, true);
                if !second.registered {
                    return Err("Hotkey did not release correctly".into());
                }
                drop(second);
            }
            for species in [Species::Wolf, Species::DarwinBark, Species::Jumping] {
                state.pet.set_species(species, b);
                for _ in 0..4 {
                    state.pet.tick(1. / 60., p, b);
                    state.draw()?;
                }
            }
            state.pet.set_species(Species::DarwinBark, b);
            state.pet.set_web_enabled(true);
            for _ in 0..16 {
                if let Some(target) = state.pet.threads.next_target() {
                    state.pet.threads.advance_at(target);
                }
            }
            state.pet.silk = state.pet.threads.progress();
            if state.pet.silk <= 0.0 {
                return Err("Physical web smoke has no strands".into());
            }
            let mut picker = Picker::new(inst, state.sprite.hwnd)?;
            picker.smoke(b)?;
            if !state.pet.offer_food_at(b, b.center()) {
                return Err("Food smoke rejected".into());
            }
            let mut chart = Chart::new(inst, &state.pet)?;
            chart.smoke(&state.pet)?;
            let mut settings = SettingsUi::new(inst, state.sprite.hwnd)?;
            settings.update(state.snapshot());
            if settings.visible() {
                return Err("Settings must be hidden at startup".into());
            }
            if let Some(food) = state.pet.food.as_ref() {
                state
                    .food_surface
                    .blit(&render::food(&state.pet), food.pos)?;
            }
            state.web.blit(
                &render::physical_web(&state.pet),
                state.pet.threads.surface_center(),
            )?;
            // Hidden Win32 style and per-pixel hit region checks, no actual input.
            state.web.allow_web_interaction(true);
            if GetWindowLongPtrW(state.web.hwnd, GWL_EXSTYLE)
                & (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT) as isize
                != 0
            {
                return Err("Interactive web styles remained click-through".into());
            }
            let center = state.pet.threads.surface_center();
            let pixels = web_interaction_pixels(
                render::physical_web(&state.pet),
                center,
                b,
                state.pet.threads.web_lines(),
            );
            if !pixels.iter().any(|&p| p >> 24 > 0) || !pixels.contains(&0) {
                return Err("Web interaction mask should only cover strands".into());
            }
            state.web.blit(&pixels, center)?;
            state.web.allow_web_interaction(false);
            if GetWindowLongPtrW(state.web.hwnd, GWL_EXSTYLE)
                & (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT) as isize
                != (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT) as isize
            {
                return Err("Web click-through did not restore".into());
            }
            if GetWindowLongPtrW(state.sprite.hwnd, GWL_EXSTYLE)
                & (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize
                != (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize
            {
                return Err("Beta sprite must always be click-through and non-activating".into());
            }
            return Ok(());
        }
        if !state.tray.add() {
            return Err("Bildirim alanı açılamadı. SilkDesk kapatıldı.".into());
        }
        if !state.hotkey.registered {
            state.tray.warn_hotkey();
        }
        state.sprite.show(true);
        state.sprite.top();
        state.timing()?;
        if open_settings {
            state.menu()?;
        }
        let mut msg: MSG = zeroed();
        loop {
            let result = GetMessageW(&mut msg, null_mut(), 0, 0);
            if result == 0 {
                break;
            }
            if result < 0 {
                return Err(err("GetMessageW"));
            }
            if state
                .picker
                .as_ref()
                .map(|p| p.hwnd() == msg.hwnd && p.armed())
                .unwrap_or(false)
            {
                match msg.message {
                    WM_LBUTTONDOWN => {
                        if let Some(p) = &mut state.picker {
                            p.click_down(msg.lParam);
                        }
                        continue;
                    }
                    WM_LBUTTONUP => {
                        let point = state.picker.as_mut().and_then(|p| p.click_up());
                        if let Some(p) = point {
                            state.deliver_placement(p)?;
                        }
                        continue;
                    }
                    WM_RBUTTONUP | WM_KEYDOWN
                        if msg.message == WM_RBUTTONUP || msg.wParam == VK_ESCAPE as usize =>
                    {
                        state.cancel_placement();
                        continue;
                    }
                    _ => {}
                }
            }
            if msg.hwnd == state.web.hwnd {
                match msg.message {
                    WM_LBUTTONDOWN if state.edit_web && state.pet.web_enabled => {
                        let p = event_cursor(state.web.hwnd, msg.lParam);
                        if state.pet.threads.can_touch(p) && state.pet.threads.grab(p) {
                            state.web_edit_activity = Instant::now();
                            SetCapture(state.web.hwnd);
                            state.dragging_web = GetCapture() == state.web.hwnd;
                            if !state.dragging_web {
                                state.pet.threads.release();
                            }
                        }
                        if state.visible {
                            state.draw()?;
                        }
                        continue;
                    }
                    WM_MOUSEMOVE if state.dragging_web => {
                        if GetAsyncKeyState(VK_LBUTTON as i32) >= 0 {
                            state.cancel_drag();
                        } else {
                            state.web_edit_activity = Instant::now();
                            state
                                .pet
                                .threads
                                .drag(event_cursor(state.web.hwnd, msg.lParam));
                        }
                        if state.visible {
                            state.draw()?;
                        }
                        continue;
                    }
                    WM_LBUTTONUP if state.edit_web => {
                        state.cancel_drag();
                        state.web_edit_activity = Instant::now();
                        if state.visible {
                            state.draw()?;
                        }
                        continue;
                    }
                    CANCEL_DRAG if state.dragging_web => {
                        state.end_web_edit();
                        if state.visible {
                            state.draw()?;
                        }
                        continue;
                    }
                    WM_RBUTTONUP if state.edit_web => {
                        state.end_web_edit();
                        if state.visible {
                            state.draw()?;
                        }
                        continue;
                    }
                    WM_KEYDOWN if state.edit_web && msg.wParam == VK_ESCAPE as usize => {
                        state.end_web_edit();
                        if state.visible {
                            state.draw()?;
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            if msg.hwnd == state.sprite.hwnd {
                match msg.message {
                    PLACEMENT_CANCEL => {
                        if state.placing() {
                            state.cancel_placement();
                        }
                        continue;
                    }
                    WM_HOTKEY if msg.wParam == MENU_HOTKEY_ID as usize => {
                        if state.placing() {
                            state.cancel_placement();
                        }
                        state.stop_virtual_play();
                        state.menu()?;
                        continue;
                    }
                    SETTINGS_COMMAND => {
                        // Legacy physical cursor/drag commands are not implemented in beta.
                        if msg.wParam != 22 && msg.wParam != 3 {
                            state.command(msg.wParam as u32)?;
                        }
                        continue;
                    }
                    WM_TIMER if msg.wParam == 1 => {
                        if state.visible && !state.paused {
                            state.tick()?;
                        }
                        continue;
                    }
                    REINSTALL => {
                        if !state.tray.add() {
                            return Err("Bildirim simgesi yeniden eklenemedi.".into());
                        }
                        continue;
                    }
                    REFRESH => {
                        state.end_web_edit();
                        if state.placing() {
                            state.cancel_placement();
                        }
                        state.cancel_drag();
                        state.bounds = bounds_at(state.pet.pos);
                        state.pet.nudge(state.pet.pos, state.bounds);
                        state.refresh_web(cursor());
                        state.web_step = -1;
                        if state.visible {
                            state.draw()?;
                        }
                        continue;
                    }
                    TRAY => {
                        match msg.lParam as u32 {
                            WM_RBUTTONUP | WM_CONTEXTMENU | WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                                state.menu()?
                            }
                            _ => {}
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            if let Some(ui) = &state.settings {
                if ui.visible() && IsDialogMessageW(ui.hwnd(), &msg) != 0 {
                    continue;
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        state.end_web_edit();
        state.cancel_placement();
        state.cancel_drag();
        state.save_care();
        KillTimer(state.sprite.hwnd, 1);
        drop(state);
        UnregisterClassW(class.as_ptr(), inst);
        Ok(())
    }
    #[cfg(test)]
    mod web_hit_tests {
        use super::*;
        #[test]
        fn hit_padding_is_bounded_uncolored_and_preserves_silk() {
            let n = render::WEB_SIZE as usize;
            let bounds = Bounds {
                left: 0.,
                top: 0.,
                right: 384.,
                bottom: 384.,
            };
            let mut source = vec![0u32; n * n];
            // Non-strand decoration must not create invisible hit islands.
            source[50 * n + 50] = 0xff808080;
            let natural_silk = 0xc8645032;
            source[100 * n + 135] = natural_silk;
            let pixels = web_interaction_pixels(
                source,
                V::new(192., 192.),
                bounds,
                [(V::new(100., 100.), V::new(170., 100.), 0., false)].into_iter(),
            );
            assert_eq!(pixels[107 * n + 135], 0x01000000);
            assert_eq!(pixels[100 * n + 135], natural_silk);
            assert_eq!(pixels[112 * n + 135], 0);
            assert_eq!(pixels[50 * n + 50], 0);
            assert_eq!(pixels[0], 0);
            for v in pixels {
                let [b, g, r, a] = v.to_le_bytes();
                assert!(b <= a && g <= a && r <= a);
            }
        }
        #[test]
        fn touch_region_respects_work_area_and_empty_web() {
            let n = render::WEB_SIZE as usize;
            let bounds = Bounds {
                left: 0.,
                top: 0.,
                right: 110.,
                bottom: 110.,
            };
            let pixels = web_interaction_pixels(
                vec![0; n * n],
                V::new(192., 192.),
                bounds,
                [(V::new(90., 105.), V::new(130., 105.), 0., false)].into_iter(),
            );
            assert!(pixels[105 * n + 109] >> 24 > 0);
            assert_eq!(pixels[105 * n + 110], 0);
            assert_eq!(pixels[110 * n + 105], 0);
            let empty = web_interaction_pixels(
                vec![0; n * n],
                V::new(192., 192.),
                bounds,
                std::iter::empty(),
            );
            assert!(empty.iter().all(|p| *p == 0));
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let smoke = args.len() == 1 && args[0] == "--smoke-test";
    let settings_launch =
        !args.is_empty() && args.iter().all(|s| s == "--settings" || s == "--darwin");
    let open_settings = args.iter().any(|s| s == "--settings");
    let demo_darwin = args.iter().any(|s| s == "--darwin");
    let result = if args.len() == 2 && args[0] == "--preview" {
        preview(std::path::Path::new(&args[1]), sim::Species::Wolf).map_err(|e| e.to_string())
    } else if args.len() == 3 && args[0] == "--preview-species" {
        let species = match args[1].to_str() {
            Some("wolf") => Some(sim::Species::Wolf),
            Some("darwin") => Some(sim::Species::DarwinBark),
            Some("jumping") => Some(sim::Species::Jumping),
            _ => None,
        };
        match species {
            Some(s) => preview(std::path::Path::new(&args[2]), s).map_err(|e| e.to_string()),
            None => Err("Unknown species: choose wolf, darwin or jumping.".to_owned()),
        }
    } else if args.is_empty() || smoke || settings_launch {
        #[cfg(windows)]
        {
            unsafe { win::run(smoke, open_settings, demo_darwin) }
        }
        #[cfg(not(windows))]
        {
            Err("SilkDesk needs a Windows desktop.".to_owned())
        }
    } else {
        Err("Usage: silkdesk [--settings] [--darwin] | [--smoke-test | --preview NEW_FILE.bmp | --preview-species wolf/darwin/jumping NEW_FILE.bmp]".to_owned())
    };
    if let Err(s) = result {
        eprintln!("SilkDesk: {s}");
        #[cfg(windows)]
        if args.is_empty() || settings_launch {
            win::error(&s);
        }
        std::process::exit(1);
    }
}
