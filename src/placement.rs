//! One-shot, explicitly armed desktop picker; never installs input hooks.
use crate::sim::{Bounds, V};
use std::{mem::zeroed, ptr::null_mut, time::Instant};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{
        Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture},
        WindowsAndMessaging::*,
    },
};
pub const PLACEMENT_CANCEL: u32 = WM_APP + 72;
const PICK_CLASS: &str = "SilkDesk.FeedPicker.1";
const BANNER_CLASS: &str = "SilkDesk.FeedBanner.1";
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn err(s: &str) -> String {
    format!("{s}: {}", std::io::Error::last_os_error())
}
struct Data {
    owner: HWND,
    armed: bool,
}
pub struct Picker {
    hwnd: HWND,
    banner: HWND,
    data: Box<Data>,
    started: Option<Instant>,
    bounds: Option<Bounds>,
    point: Option<V>,
}
impl Picker {
    pub unsafe fn new(inst: HINSTANCE, owner: HWND) -> Result<Self, String> {
        let pclass = wide(PICK_CLASS);
        let bclass = wide(BANNER_CLASS);
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(picker_proc);
        wc.hInstance = inst;
        wc.lpszClassName = pclass.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_CROSS);
        if RegisterClassW(&wc) == 0 {
            return Err(err("Böcek yerleştirme penceresi"));
        }
        wc.lpfnWndProc = Some(banner_proc);
        wc.lpszClassName = bclass.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        if RegisterClassW(&wc) == 0 {
            return Err(err("Yerleştirme bildirimi"));
        }
        let mut data = Box::new(Data {
            owner,
            armed: false,
        });
        // Alpha=1 is just enough for normal local hit-testing; no screenshot,
        // hooks, keyboard grab or ordinary desktop interception while hidden.
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            pclass.as_ptr(),
            wide("SilkDesk · Böcek bırak").as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            inst,
            (&mut *data as *mut Data).cast(),
        );
        if hwnd.is_null() {
            return Err(err("CreateWindowExW picker"));
        }
        if SetLayeredWindowAttributes(hwnd, 0, 1, LWA_ALPHA) == 0 {
            DestroyWindow(hwnd);
            return Err(err("Picker alpha"));
        }
        let banner = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
            bclass.as_ptr(),
            wide("SilkDesk • Yerleştirme").as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            inst,
            std::ptr::null(),
        );
        if banner.is_null() {
            DestroyWindow(hwnd);
            return Err(err("Böcek bildirim penceresi"));
        }
        SetLayeredWindowAttributes(banner, 0, 245, LWA_ALPHA);
        Ok(Self {
            hwnd,
            banner,
            data,
            started: None,
            bounds: None,
            point: None,
        })
    }
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
    pub fn armed(&self) -> bool {
        self.data.armed
    }
    pub fn expired(&self) -> bool {
        self.started
            .is_some_and(|s| s.elapsed().as_secs_f32() >= 20.)
    }
    pub unsafe fn arm(&mut self, b: Bounds, show: bool) -> Result<(), String> {
        self.cancel();
        let w = (b.right - b.left).round() as i32;
        let h = (b.bottom - b.top).round() as i32;
        if w < 64 || h < 64 {
            return Err("Ekran çalışma alanı bulunamadı".into());
        }
        if SetWindowPos(
            self.hwnd,
            HWND_TOPMOST,
            b.left as i32,
            b.top as i32,
            w,
            h,
            SWP_NOACTIVATE,
        ) == 0
        {
            return Err(err("Yerleştirme alanı"));
        }
        let bw = 510.min(w - 16);
        let bh = 58.min(h - 12);
        if SetWindowPos(
            self.banner,
            HWND_TOPMOST,
            b.left as i32 + (w - bw) / 2,
            b.top as i32 + 6,
            bw,
            bh,
            SWP_NOACTIVATE,
        ) == 0
        {
            return Err(err("Yerleştirme bildirimi"));
        }
        self.bounds = Some(b);
        self.started = Some(Instant::now());
        self.data.armed = true;
        if show {
            ShowWindow(self.hwnd, SW_SHOW);
            SetForegroundWindow(self.hwnd);
            ShowWindow(self.banner, SW_SHOWNOACTIVATE);
            SetWindowPos(
                self.banner,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            // A failure to acquire normal foreground is harmless: Escape is
            // checked by the host while armed; focus loss/timeout cancels.
        }
        Ok(())
    }
    pub unsafe fn click_down(&mut self, lp: LPARAM) {
        if !self.armed() || self.point.is_some() {
            return;
        }
        // Capture the actual WM_LBUTTONDOWN position (rather than polling later),
        // with signed client coordinates correctly transformed to desktop space.
        let mut pt = POINT {
            x: (lp as u32 as u16 as i16) as i32,
            y: ((lp as u32 >> 16) as u16 as i16) as i32,
        };
        if ClientToScreen(self.hwnd, &mut pt) == 0 {
            return;
        }
        let v = V::new(pt.x as f32, pt.y as f32);
        if self
            .bounds
            .is_some_and(|b| v.x >= b.left && v.x < b.right && v.y >= b.top && v.y < b.bottom)
        {
            self.point = Some(v);
            SetCapture(self.hwnd);
        }
    }
    pub unsafe fn click_up(&mut self) -> Option<V> {
        if !self.armed() {
            return None;
        }
        let p = self.point.take();
        // Consume the complete intended click (down and up) before dismissal.
        if p.is_some() {
            self.cancel();
        }
        p
    }
    pub unsafe fn cancel(&mut self) {
        self.data.armed = false;
        self.started = None;
        self.point = None;
        self.bounds = None;
        if GetCapture() == self.hwnd {
            ReleaseCapture();
        }
        ShowWindow(self.hwnd, SW_HIDE);
        ShowWindow(self.banner, SW_HIDE);
    }
    pub unsafe fn smoke(&mut self, b: Bounds) -> Result<(), String> {
        self.arm(b, false)?;
        if !self.armed() || IsWindowVisible(self.hwnd) != 0 || IsWindowVisible(self.banner) != 0 {
            return Err("Hidden picker armed incorrectly".into());
        }
        self.cancel();
        if self.armed() || IsWindowVisible(self.hwnd) != 0 || GetCapture() == self.hwnd {
            return Err("Picker did not release".into());
        }
        Ok(())
    }
}
impl Drop for Picker {
    fn drop(&mut self) {
        unsafe {
            self.cancel();
            DestroyWindow(self.banner);
            DestroyWindow(self.hwnd);
        }
    }
}
unsafe extern "system" fn picker_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_NCCREATE => {
            let cs = &*(l as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            1
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, msg, w, l)
        }
        WM_CLOSE | WM_CANCELMODE | WM_CAPTURECHANGED | WM_ACTIVATE => {
            let p = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Data;
            let lost = msg != WM_ACTIVATE || (w as u16) == WA_INACTIVE as u16;
            if !p.is_null() && (*p).armed && lost {
                PostMessageW((*p).owner, PLACEMENT_CANCEL, hwnd as usize, 0);
            }
            if msg == WM_CLOSE {
                0
            } else {
                DefWindowProcW(hwnd, msg, w, l)
            }
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let brush = CreateSolidBrush(0);
            if !dc.is_null() && !brush.is_null() {
                FillRect(dc, &ps.rcPaint, brush);
            }
            if !brush.is_null() {
                DeleteObject(brush);
            }
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
unsafe extern "system" fn banner_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as _,
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut r: RECT = zeroed();
            GetClientRect(hwnd, &mut r);
            let brush = CreateSolidBrush(0x00231d17);
            if !dc.is_null() && !brush.is_null() {
                FillRect(dc, &r, brush);
            }
            if !brush.is_null() {
                DeleteObject(brush);
            }
            let title = wide("BÖCEĞİ BIRAK • Bu ekranda sol tıkla");
            let sub = wide("Esc veya sağ tık: iptal  |  20 saniye");
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0x00e1f2f5);
            let f = CreateFontW(
                -17,
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                DEFAULT_CHARSET as _,
                OUT_DEFAULT_PRECIS as _,
                CLIP_DEFAULT_PRECIS as _,
                CLEARTYPE_QUALITY as _,
                DEFAULT_PITCH as _,
                wide("Segoe UI").as_ptr(),
            );
            let old = if f.is_null() {
                null_mut()
            } else {
                SelectObject(dc, f)
            };
            let mut top = RECT {
                left: 5,
                top: 7,
                right: r.right - 5,
                bottom: 30,
            };
            DrawTextW(
                dc,
                title.as_ptr(),
                (title.len() - 1) as i32,
                &mut top,
                DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            if !old.is_null() {
                SelectObject(dc, old);
                DeleteObject(f);
            }
            let f = CreateFontW(
                -13,
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                DEFAULT_CHARSET as _,
                OUT_DEFAULT_PRECIS as _,
                CLIP_DEFAULT_PRECIS as _,
                CLEARTYPE_QUALITY as _,
                DEFAULT_PITCH as _,
                wide("Segoe UI").as_ptr(),
            );
            let old = if f.is_null() {
                null_mut()
            } else {
                SelectObject(dc, f)
            };
            SetTextColor(dc, 0x009eb9bc);
            let mut bot = RECT {
                left: 5,
                top: 31,
                right: r.right - 5,
                bottom: r.bottom,
            };
            DrawTextW(
                dc,
                sub.as_ptr(),
                (sub.len() - 1) as i32,
                &mut bot,
                DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            if !old.is_null() {
                SelectObject(dc, old);
                DeleteObject(f);
            }
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
