//! Native relationship dashboard, intentionally never captures any screen or cursor history.
use crate::sim::{Species, Spider};
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
const CLASS: &str = "SilkDesk.Relationship.1";
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}
struct Snapshot {
    species: &'static str,
    trust: f32,
    hunger: f32,
    stress: f32,
    meals: u32,
    history: Vec<[f32; 4]>,
}
impl Snapshot {
    fn read(p: &Spider) -> Self {
        Self {
            species: match p.species {
                Species::Wolf => "Kurt örümceği",
                Species::DarwinBark => "Darwin kabuk örümceği",
                Species::Jumping => "Zıplayan örümcek",
            },
            trust: p.care.trust,
            hunger: p.care.hunger,
            stress: p.care.stress,
            meals: p.care.meals,
            history: p
                .care
                .history()
                .iter()
                .map(|s| [s.elapsed, s.trust, s.hunger, s.stress])
                .collect(),
        }
    }
}
pub struct Chart {
    hwnd: HWND,
    data: Box<Snapshot>,
}
impl Chart {
    pub unsafe fn new(inst: HINSTANCE, p: &Spider) -> Result<Self, String> {
        let class = w(CLASS);
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(proc);
        wc.hInstance = inst;
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        if RegisterClassW(&wc) == 0 {
            return Err(format!(
                "Grafik penceresi: {}",
                std::io::Error::last_os_error()
            ));
        }
        let mut data = Box::new(Snapshot::read(p));
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class.as_ptr(),
            w("SilkDesk · Etkileşim günlüğü").as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            720,
            560,
            null_mut(),
            null_mut(),
            inst,
            (&mut *data as *mut Snapshot).cast(),
        );
        if hwnd.is_null() {
            return Err(format!(
                "Grafik penceresi: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(Self { hwnd, data })
    }
    pub unsafe fn show(&mut self, p: &Spider) {
        *self.data = Snapshot::read(p);
        ShowWindow(self.hwnd, SW_RESTORE);
        SetForegroundWindow(self.hwnd);
        InvalidateRect(self.hwnd, null(), 0);
    }
    // Smoke test draws to a private memory bitmap, without showing or activating the chart.
    pub unsafe fn smoke(&mut self, p: &Spider) -> Result<(), String> {
        *self.data = Snapshot::read(p);
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return Err("Chart memory DC".into());
        }
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = 720;
        bi.bmiHeader.biHeight = -500;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut pixels: *mut std::ffi::c_void = null_mut();
        let bm = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
        if bm.is_null() {
            DeleteDC(dc);
            return Err("Chart memory bitmap".into());
        }
        let old = SelectObject(dc, bm);
        draw(
            dc,
            RECT {
                left: 0,
                top: 0,
                right: 720,
                bottom: 500,
            },
            &self.data,
        );
        GdiFlush();
        let good = GetPixel(dc, 0, 0) == rgb(18, 23, 29) && GetPixel(dc, 24, 88) == rgb(30, 38, 47);
        SelectObject(dc, old);
        DeleteObject(bm);
        DeleteDC(dc);
        if !good || self.visible() {
            return Err("Hidden chart smoke failed".into());
        }
        Ok(())
    }
    pub unsafe fn visible(&self) -> bool {
        IsWindowVisible(self.hwnd) != 0
    }
    pub unsafe fn update(&mut self, p: &Spider) {
        if self.visible() {
            *self.data = Snapshot::read(p);
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
}
impl Drop for Chart {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}
unsafe fn fill(dc: HDC, r: RECT, c: u32) {
    let b = CreateSolidBrush(c);
    if !b.is_null() {
        FillRect(dc, &r, b);
        DeleteObject(b);
    }
}
unsafe fn label(dc: HDC, x: i32, y: i32, s: &str, c: u32, size: i32, bold: bool) {
    let font = CreateFontW(
        -size,
        0,
        0,
        0,
        if bold { 600 } else { 400 },
        0,
        0,
        0,
        DEFAULT_CHARSET as _,
        OUT_DEFAULT_PRECIS as _,
        CLIP_DEFAULT_PRECIS as _,
        CLEARTYPE_QUALITY as _,
        DEFAULT_PITCH as _,
        w("Segoe UI").as_ptr(),
    );
    let old = if font.is_null() {
        null_mut()
    } else {
        SelectObject(dc, font)
    };
    SetTextColor(dc, c);
    SetBkMode(dc, TRANSPARENT as i32);
    let t: Vec<u16> = s.encode_utf16().collect();
    TextOutW(dc, x, y, t.as_ptr(), t.len() as i32);
    if !old.is_null() {
        SelectObject(dc, old);
        DeleteObject(font);
    }
}
unsafe fn line(dc: HDC, c: u32, width: i32, a: (i32, i32), b: (i32, i32)) {
    let pen = CreatePen(PS_SOLID, width, c);
    if pen.is_null() {
        return;
    }
    let old = SelectObject(dc, pen);
    MoveToEx(dc, a.0, a.1, null_mut());
    LineTo(dc, b.0, b.1);
    SelectObject(dc, old);
    DeleteObject(pen);
}
unsafe fn draw(dc: HDC, r: RECT, d: &Snapshot) {
    let bg = rgb(18, 23, 29);
    let card = rgb(30, 38, 47);
    let text = rgb(235, 241, 245);
    let muted = rgb(142, 160, 176);
    let cols = [rgb(92, 216, 171), rgb(245, 186, 97), rgb(227, 121, 137)];
    fill(dc, r, bg);
    let wid = r.right.max(470);
    let hei = r.bottom.max(390);
    label(dc, 24, 18, "Etkileşim günlüğü", text, 28, true);
    label(
        dc,
        25,
        55,
        &format!(
            "{}  •  Beslenme: {} öğün  •  Simülasyon ölçümleri",
            d.species, d.meals
        ),
        muted,
        14,
        false,
    );
    let cw = (wid - 64) / 3;
    for (i, (name, value)) in [("GÜVEN", d.trust), ("AÇLIK", d.hunger), ("STRES", d.stress)]
        .into_iter()
        .enumerate()
    {
        let x = 24 + i as i32 * (cw + 8);
        let y = 88;
        fill(
            dc,
            RECT {
                left: x,
                top: y,
                right: x + cw,
                bottom: y + 103,
            },
            card,
        );
        label(dc, x + 14, y + 11, name, muted, 12, true);
        label(
            dc,
            x + 14,
            y + 29,
            &format!("{:.0}%", value.clamp(0., 100.)),
            cols[i],
            29,
            true,
        );
        fill(
            dc,
            RECT {
                left: x + 14,
                top: y + 80,
                right: x + cw - 14,
                bottom: y + 85,
            },
            rgb(54, 65, 75),
        );
        fill(
            dc,
            RECT {
                left: x + 14,
                top: y + 80,
                right: x + 14 + ((cw - 28) as f32 * value.clamp(0., 100.) / 100.) as i32,
                bottom: y + 85,
            },
            cols[i],
        );
    }
    label(dc, 25, 212, "Son etkileşimler", text, 18, true);
    let left = 67;
    let right = wid - 37;
    let top = 263;
    let bottom = (hei - 71).max(top + 60);
    let graph = RECT {
        left: 24,
        top: 246,
        right: wid - 24,
        bottom: bottom + 20,
    };
    fill(dc, graph, card);
    for i in 0..=4 {
        let y = top + (bottom - top) * i / 4;
        line(dc, rgb(49, 59, 68), 1, (left, y), (right, y));
        label(
            dc,
            30,
            y - 7,
            &format!("{}", 100 - 25 * i),
            muted,
            11,
            false,
        );
    }
    if d.history.len() >= 2 {
        let first = d.history[0][0];
        let last = d.history.last().unwrap()[0];
        let span = (last - first).max(0.01);
        for i in 0..3 {
            for a in d.history.windows(2) {
                let conv = |s: [f32; 4]| {
                    (
                        left + (((s[0] - first) / span).clamp(0., 1.) * (right - left) as f32)
                            as i32,
                        bottom - (s[i + 1].clamp(0., 100.) / 100. * (bottom - top) as f32) as i32,
                    )
                };
                line(dc, cols[i], 2, conv(a[0]), conv(a[1]));
            }
        }
        label(
            dc,
            left,
            bottom + 3,
            &format!("Son {:.0} sn", span),
            muted,
            11,
            false,
        );
    } else {
        label(
            dc,
            left + 14,
            top + 20,
            "Grafik oluşuyor; örümcekle etkileşime devam et.",
            muted,
            14,
            false,
        );
    }
    let legend = hei - 42;
    for (i, name) in ["Güven", "Açlık", "Stres"].into_iter().enumerate() {
        let x = 27 + i as i32 * 100;
        fill(
            dc,
            RECT {
                left: x,
                top: legend + 5,
                right: x + 10,
                bottom: legend + 15,
            },
            cols[i],
        );
        label(dc, x + 16, legend, name, text, 13, false);
    }
    label(
        dc,
        343,
        legend,
        "Canlı davranış • yerel kayıt",
        muted,
        12,
        false,
    );
}
unsafe extern "system" fn proc(hwnd: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_NCCREATE => {
            let cs = &*(lp as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            1
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_ERASEBKGND => 1,
        WM_GETMINMAXINFO => {
            let info = &mut *(lp as *mut MINMAXINFO);
            info.ptMinTrackSize = POINT { x: 575, y: 475 };
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let data = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Snapshot;
            if !dc.is_null() && !data.is_null() {
                let mut r: RECT = zeroed();
                GetClientRect(hwnd, &mut r);
                if r.right > 0 && r.bottom > 0 {
                    let mem = CreateCompatibleDC(dc);
                    let bm = if mem.is_null() {
                        null_mut()
                    } else {
                        CreateCompatibleBitmap(dc, r.right, r.bottom)
                    };
                    if !bm.is_null() {
                        let old = SelectObject(mem, bm);
                        draw(mem, r, &*data);
                        BitBlt(dc, 0, 0, r.right, r.bottom, mem, 0, 0, SRCCOPY);
                        SelectObject(mem, old);
                        DeleteObject(bm);
                    } else {
                        draw(dc, r, &*data);
                    }
                    if !mem.is_null() {
                        DeleteDC(mem);
                    }
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, m, wp, lp)
        }
        _ => DefWindowProcW(hwnd, m, wp, lp),
    }
}
