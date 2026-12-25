//! Modeless Win32 field notebook. Rendering is local, input leaves this window only as
//! an enumerated command to the companion. Closing the notebook never exits the pet.
use crate::sim::{web_physics::Corner, Gesture, HuntStage, Mode, Motive, PreyKind, Species};
use std::{
    cell::Cell,
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{
        Controls::{DRAWITEMSTRUCT, ODS_DISABLED, ODS_FOCUS, ODS_SELECTED},
        HiDpi::GetDpiForSystem,
        Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled, SetFocus},
        WindowsAndMessaging::*,
    },
};

pub const SETTINGS_COMMAND: u32 = WM_APP + 63;
const CLASS: &str = "SilkDesk.FieldNotebook.5";
const WIDTH: i32 = 790;
const HEIGHT: i32 = 540;
const QUICK_FEED: i32 = 118;
const QUICK_WEB: i32 = 119;
const RETURN_PLAY: i32 = 120;
const DARWIN_SHORTCUT: i32 = 111;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingsSnapshot {
    pub species: Species,
    pub paused: bool,
    pub pet_visible: bool,

    pub web_enabled: bool,
    pub web_progress: f32,
    pub pattern_id: u32,
    pub web_damaged: bool,
    pub web_edit: bool,
    pub web_corner: Corner,
    pub web_auto: bool,
    pub tease: bool,

    pub size: f32,
    pub trust: f32,
    pub hunger: f32,
    pub stress: f32,
    pub meals: u32,
    pub food_active: bool,
    pub food_placing: bool,
    pub can_feed: bool,
    pub mode: Mode,
    pub motive: Motive,
    pub energy: u8,
    pub vigilance: u8,
    pub habituation: u8,
    pub curiosity: u8,
    pub bout_age: u16,
    pub action_count: u32,
    pub gesture: Gesture,
    pub gesture_strength: u8,
    pub prey: Option<PreyKind>,
    pub hunt: Option<HuntStage>,
}
impl Default for SettingsSnapshot {
    fn default() -> Self {
        Self {
            species: Species::DarwinBark,
            paused: false,
            pet_visible: true,

            web_enabled: true,
            web_progress: 0.,
            pattern_id: 0,
            web_damaged: false,
            web_edit: false,
            web_corner: Corner::TopLeft,
            web_auto: true,
            tease: false,

            size: 1.,
            trust: 0.,
            hunger: 0.,
            stress: 0.,
            meals: 0,
            food_active: false,
            food_placing: false,
            can_feed: false,
            mode: Mode::Rest,
            motive: Motive::Recover,
            energy: 0,
            vigilance: 0,
            habituation: 0,
            curiosity: 0,
            bout_age: 0,
            action_count: 0,
            gesture: Gesture::None,
            gesture_strength: 0,
            prey: None,
            hunt: None,
        }
    }
}
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
const fn rgb(c: u32) -> u32 {
    ((c & 0xff) << 16) | (c & 0xff00) | ((c >> 16) & 0xff)
}
const BG: u32 = rgb(0x121918);
const SIDE: u32 = rgb(0x18211d);
const CARD: u32 = rgb(0x1d2723);
const EDGE: u32 = rgb(0x36443b);
const INK: u32 = rgb(0xf1efe5);
const MUTED: u32 = rgb(0xb1bcb2);
const PINE: u32 = rgb(0xb8dba1);
const AMBER: u32 = rgb(0xe6bd85);
struct State {
    owner: HWND,
    scale: f32,
    page: Cell<i32>,
    snap: Cell<SettingsSnapshot>,

    fonts: [HFONT; 4],
    card: HBRUSH,
}
impl State {
    fn px(&self, x: i32) -> i32 {
        (x as f32 * self.scale).round() as i32
    }
}
impl Drop for State {
    fn drop(&mut self) {
        unsafe {
            for f in self.fonts {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            if !self.card.is_null() {
                DeleteObject(self.card);
            }
        }
    }
}
pub struct SettingsUi {
    hwnd: HWND,
    _state: Box<State>,
}
struct Btn {
    i: i32,
    p: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    s: &'static str,
}
macro_rules! b {
    ($i:expr,$p:expr,$x:expr,$y:expr,$w:expr,$h:expr,$s:expr) => {
        Btn {
            i: $i,
            p: $p,
            x: $x,
            y: $y,
            w: $w,
            h: $h,
            s: $s,
        }
    };
}
const BUTTONS: &[Btn] = &[
    b!(100, -1, 14, 134, 163, 42, "Ağ atölyesi"),
    b!(101, -1, 14, 181, 163, 42, "Tür ve görünüm"),
    b!(102, -1, 14, 228, 163, 42, "Bakım"),
    b!(103, -1, 14, 275, 163, 42, "Etkileşim"),
    b!(104, -1, 14, 322, 163, 42, "Davranış"),
    b!(10, -1, 18, 484, 153, 35, "Uygulamadan çık"),
    b!(4, 0, 232, 201, 153, 32, "Ağ örme"),
    b!(5, 0, 395, 201, 162, 32, "Yeniden ör"),
    b!(111, 0, 232, 201, 202, 32, "Darwin türüne geç"),
    b!(23, 0, 232, 300, 208, 32, "Otomatik sakin köşe"),
    b!(24, 0, 464, 294, 137, 32, "Sol üst"),
    b!(25, 0, 613, 294, 137, 32, "Sağ üst"),
    b!(26, 0, 464, 340, 137, 32, "Sol alt"),
    b!(27, 0, 613, 340, 137, 32, "Sağ alt"),
    b!(20, 0, 232, 431, 157, 33, "Ağa dokun"),
    b!(21, 0, 400, 431, 150, 33, "Ağı onar"),
    b!(18, 0, 560, 431, 145, 33, "Sallan"),
    b!(11, 1, 232, 162, 164, 34, "Darwin kabuk"),
    b!(12, 1, 406, 162, 153, 34, "Zıplayan"),
    b!(13, 1, 569, 162, 144, 34, "Kurt"),
    b!(6, 1, 232, 306, 120, 34, "Küçük"),
    b!(7, 1, 363, 306, 120, 34, "Normal"),
    b!(8, 1, 494, 306, 120, 34, "Büyük"),
    b!(1, 1, 232, 427, 129, 33, "Duraklat"),
    b!(2, 1, 370, 427, 126, 33, "Gizle"),
    b!(9, 1, 505, 427, 208, 33, "Bu ekrana çağır"),
    b!(17, 2, 232, 366, 207, 38, "Yemin yerini seç"),
    b!(19, 2, 453, 366, 194, 38, "Etkileşim günlüğü"),
    b!(14, 3, 232, 164, 201, 34, "Fareyle oyun"),
    b!(120, 3, 444, 164, 118, 34, "Oyuna dön"),
    b!(118, 3, 232, 421, 238, 34, "Hareketli yem bırak"),
    b!(119, 3, 481, 421, 223, 34, "Ağ iplerine dokun"),
];
fn species_name(s: Species) -> &'static str {
    match s {
        Species::Wolf => "Kurt örümceği",
        Species::Jumping => "Zıplayan örümcek",
        Species::DarwinBark => "Darwin kabuk örümceği",
    }
}
fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Wander => "Keşfediyor",
        Mode::Rest => "Dinleniyor",
        Mode::Stalk => "Yaklaşıyor",
        Mode::Flee => "Uzaklaşıyor",
        Mode::Pounce => "Sıçrıyor",
        Mode::Returning => "Yuvaya dönüyor",
        Mode::Weave => "İpek örüyor",
        Mode::Crouch => "Hazırlanıyor",
        Mode::Land => "Konuyor",
        Mode::Watch => "Gözlüyor",
        Mode::Groom => "Temizleniyor",
        Mode::Probe => "Araştırıyor",
        Mode::Hub => "Ağında bekliyor",
        Mode::Feed => "Besleniyor",
        Mode::Swing => "İpte ilerliyor",
    }
}
fn motive_reason(motive: Motive) -> &'static str {
    match motive {
        Motive::Explore => "Çevreyi tanımak ve güvenli bir rota bulmak için dolaşıyor.",
        Motive::Ambush => "Av ihtimalini değerlendiriyor; uygun anı bekliyor.",
        Motive::Scan => "Çevredeki hareketi ve yönleri gözlüyor.",
        Motive::Avoid => "Yakındaki hareketi tehdit olarak algılayıp mesafe açıyor.",
        Motive::Recover => "Enerjisini toparlamak için kısa bir mola veriyor.",
        Motive::Feed => "Yemi bulma ve beslenme öncelikli.",
        Motive::Groom => "Bacak ve duyusal yüzeylerini temizliyor.",
        Motive::Weave => "İpek bağlantılarını kuruyor veya onarıyor.",
        Motive::Monitor => "Yuvasının iplerindeki titreşimleri izliyor.",
        Motive::Investigate => "Yeni bir hareket veya titreşimin kaynağını kontrol ediyor.",
        Motive::Swing => "İpek hattında kontrollü biçimde yer değiştiriyor.",
        Motive::Approach => "Düşük riskli uyaranı yakından inceliyor.",
    }
}
fn species_context(species: Species, motive: Motive) -> &'static str {
    match (species,motive){
        (Species::DarwinBark,Motive::Monitor|Motive::Investigate)=>"Darwin kabuk türü ağını duyusal bir alan olarak kullanır: ip gerilimi davranışı yönlendirir.",
        (Species::DarwinBark,_)=>"Darwin kabuk türü yuva yapımına, ipek bakımına ve ağda sabırlı beklemeye yatkındır.",
        (Species::Jumping,Motive::Scan|Motive::Approach|Motive::Ambush)=>"Zıplayan tür görüşüne dayanır: yaklaşmadan önce yönelir, ölçer ve bekler.",
        (Species::Jumping,_)=>"Zıplayan örümcek kısa keşif nöbetleri, duruşlar ve hedefli sıçrayışlarla ilerler.",
        (Species::Wolf,Motive::Ambush|Motive::Feed)=>"Kurt türü tuzak ağı kurmaz; yerde avını izler veya kısa pusuda bekler.",
        (Species::Wolf,_)=>"Kurt örümceği zemini aktif keşfeder, güvenli aralarda dinlenir ve avlanır.",
    }
}
fn gesture_name(gesture: Gesture) -> &'static str {
    match gesture {
        Gesture::None => "Sakin",
        Gesture::Brush => "Hafif dokunuş",
        Gesture::Play => "Oyun",
        Gesture::Scare => "Ürkme",
    }
}
fn prey_name(prey: PreyKind) -> &'static str {
    match prey {
        PreyKind::Fly => "Sinek",
        PreyKind::Beetle => "Kınkanatlı",
    }
}
fn hunt_name(hunt: HuntStage) -> &'static str {
    match hunt {
        HuntStage::Orient => "Avı yönelerek arıyor",
        HuntStage::Stalk => "Avına sessiz yaklaşıyor",
        HuntStage::Chase => "Av peşinde",
        HuntStage::Pounce => "Avına hamle yapıyor",
        HuntStage::Snared => "Av ipe takıldı",
        HuntStage::Secure => "Avı yakalıyor",
        HuntStage::Wrap => "Avı ipe sarıyor",
        HuntStage::Carry => "Avı yuvaya götürüyor",
        HuntStage::Feed => "Besleniyor",
    }
}
fn default_prey(species: Species) -> PreyKind {
    if species == Species::Wolf {
        PreyKind::Beetle
    } else {
        PreyKind::Fly
    }
}
fn on(v: bool) -> &'static str {
    if v {
        "Açık"
    } else {
        "Kapalı"
    }
}
fn label(b: &Btn, s: SettingsSnapshot) -> String {
    match b.i {
        1 => {
            if s.paused {
                "Devam et".into()
            } else {
                "Duraklat".into()
            }
        }
        2 => {
            if s.pet_visible {
                "Gizle".into()
            } else {
                "Göster".into()
            }
        }

        4 => format!("Ağ örme: {}", on(s.web_enabled)),
        14 => format!("Fareyle oyun: {}", on(s.tease)),
        17 | QUICK_FEED if s.food_placing => "Yer seçimi bekleniyor".into(),
        17 | QUICK_FEED if s.food_active => "Yem sahada".into(),
        20 => format!("Ağa dokun: {}", on(s.web_edit)),

        _ => b.s.into(),
    }
}
fn corner_name(corner: Corner) -> &'static str {
    match corner {
        Corner::TopLeft => "Sol üst",
        Corner::TopRight => "Sağ üst",
        Corner::BottomLeft => "Sol alt",
        Corner::BottomRight => "Sağ alt",
    }
}
fn corner_for(id: i32) -> Option<Corner> {
    match id {
        24 => Some(Corner::TopLeft),
        25 => Some(Corner::TopRight),
        26 => Some(Corner::BottomLeft),
        27 => Some(Corner::BottomRight),
        _ => None,
    }
}
fn selected(id: i32, s: SettingsSnapshot, p: i32) -> bool {
    match id {
        100..=104 => id == 100 + p,
        11 => s.species == Species::DarwinBark,
        12 => s.species == Species::Jumping,
        13 => s.species == Species::Wolf,
        6 => s.size < 0.9,
        7 => s.size >= 0.9 && s.size < 1.25,
        8 => s.size >= 1.25,

        4 => s.web_enabled,
        14 => s.tease,
        20 => s.web_edit,

        23 => s.web_auto,
        24..=27 => !s.web_auto && corner_for(id) == Some(s.web_corner),
        _ => false,
    }
}
fn shown(b: &Btn, s: SettingsSnapshot, p: i32) -> bool {
    (b.p < 0 || b.p == p)
        && match b.i {
            4 | 5 | 23..=27 => s.species == Species::DarwinBark,
            DARWIN_SHORTCUT => s.species != Species::DarwinBark,

            _ => true,
        }
}
fn enabled(id: i32, s: SettingsSnapshot) -> bool {
    let darwin = s.species == Species::DarwinBark;
    match id {
        17 | QUICK_FEED => {
            s.can_feed && !s.food_active && !s.food_placing && s.pet_visible && !s.paused
        }
        18 => s.pet_visible && !s.paused,
        20 | QUICK_WEB => {
            s.web_edit
                || (darwin && s.web_enabled && s.web_progress > 0.0 && s.pet_visible && !s.paused)
        }
        21 => darwin && s.web_enabled && s.web_damaged,

        _ => true,
    }
}
unsafe fn current_text(hwnd: HWND) -> String {
    let mut a = [0u16; 128];
    let n = GetWindowTextW(hwnd, a.as_mut_ptr(), a.len() as i32);
    String::from_utf16_lossy(&a[..n.max(0) as usize])
}
unsafe fn sync(hwnd: HWND, st: &State, force: bool) {
    let s = st.snap.get();
    let p = st.page.get();
    for b in BUTTONS {
        let h = GetDlgItem(hwnd, b.i);
        if h.is_null() {
            continue;
        }
        let show = shown(b, s, p);
        let vis = GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_VISIBLE != 0;
        if vis != show {
            ShowWindow(h, if show { SW_SHOWNA } else { SW_HIDE });
        }
        if !show {
            continue;
        }
        let t = label(b, s);
        if current_text(h) != t {
            SetWindowTextW(h, w(&t).as_ptr());
        }
        let en = enabled(b.i, s);
        if (IsWindowEnabled(h) != 0) != en {
            EnableWindow(h, en as i32);
        }
        if force {
            InvalidateRect(h, null(), 0);
        }
    }
    if force {
        InvalidateRect(hwnd, null(), 0);
    }
}
impl SettingsUi {
    pub fn new(inst: HINSTANCE, owner: HWND) -> Result<Self, String> {
        unsafe {
            let class = w(CLASS);
            let wc = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: inst,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                lpszClassName: class.as_ptr(),
                ..zeroed()
            };
            if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(format!(
                    "Ayar penceresi kaydı: {}",
                    std::io::Error::last_os_error()
                ));
            }
            let mut area: RECT = zeroed();
            if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0) == 0 {
                area = RECT {
                    left: 0,
                    top: 0,
                    right: 1280,
                    bottom: 720,
                };
            }
            let scale = (GetDpiForSystem() as f32 / 96.)
                .min((area.right - area.left - 20) as f32 / (WIDTH + 12) as f32)
                .min((area.bottom - area.top - 20) as f32 / (HEIGHT + 48) as f32)
                .clamp(0.55, 3.5);
            let font = |sz: i32, weight: i32, family: &str| {
                CreateFontW(
                    -(sz as f32 * scale).round() as i32,
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as _,
                    OUT_DEFAULT_PRECIS as _,
                    CLIP_DEFAULT_PRECIS as _,
                    CLEARTYPE_QUALITY as _,
                    DEFAULT_PITCH as _,
                    w(family).as_ptr(),
                )
            };
            let mut state = Box::new(State {
                owner,
                scale,
                page: Cell::new(0),
                snap: Cell::new(SettingsSnapshot::default()),

                fonts: [
                    font(15, 400, "Segoe UI"),
                    font(15, 600, "Segoe UI"),
                    font(33, 600, "Georgia"),
                    font(12, 600, "Segoe UI"),
                ],
                card: CreateSolidBrush(CARD),
            });
            let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
            let mut r = RECT {
                left: 0,
                top: 0,
                right: state.px(WIDTH),
                bottom: state.px(HEIGHT),
            };
            AdjustWindowRectEx(&mut r, style, 0, WS_EX_APPWINDOW | WS_EX_CONTROLPARENT);
            let (ww, hh) = (r.right - r.left, r.bottom - r.top);
            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW | WS_EX_CONTROLPARENT,
                class.as_ptr(),
                w("SilkDesk  ·  Yaşam alanı ayarları").as_ptr(),
                style,
                area.left + (area.right - area.left - ww) / 2,
                area.top + (area.bottom - area.top - hh) / 2,
                ww,
                hh,
                null_mut(),
                null_mut(),
                inst,
                (&mut *state as *mut State).cast(),
            );
            if hwnd.is_null() {
                return Err(format!(
                    "Ayar penceresi: {}",
                    std::io::Error::last_os_error()
                ));
            }
            let ui = Self {
                hwnd,
                _state: state,
            };
            let st = &ui._state;
            for b in BUTTONS {
                let bs = BS_OWNERDRAW;
                let h = CreateWindowExW(
                    0,
                    w("BUTTON").as_ptr(),
                    w(b.s).as_ptr(),
                    WS_CHILD | WS_TABSTOP | bs as u32,
                    st.px(b.x),
                    st.px(b.y),
                    st.px(b.w),
                    st.px(b.h),
                    hwnd,
                    b.i as usize as HMENU,
                    inst,
                    null(),
                );
                if h.is_null() {
                    return Err(format!(
                        "Ayar denetimi {}: {}",
                        b.i,
                        std::io::Error::last_os_error()
                    ));
                }
                SendMessageW(h, WM_SETFONT, st.fonts[0] as usize, 0);
            }
            sync(hwnd, st, true);
            Ok(ui)
        }
    }
    pub fn show(&mut self, snapshot: SettingsSnapshot) {
        unsafe {
            self._state.snap.set(snapshot);

            sync(self.hwnd, &self._state, true);
            ShowWindow(self.hwnd, SW_RESTORE);
            SetForegroundWindow(self.hwnd);
            SetFocus(GetDlgItem(self.hwnd, 100 + self._state.page.get()));
        }
    }
    pub fn hide(&mut self) {
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
    }
    pub fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd) != 0 }
    }
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
    pub fn update(&mut self, snapshot: SettingsSnapshot) {
        if !self.visible() {
            return;
        }
        let old = self._state.snap.replace(snapshot);
        if old == snapshot {
            return;
        }
        // Redraw only for changes that can be seen, not for every fractional metabolism tick.
        let changed = (
            old.trust.round(),
            old.hunger.round(),
            old.stress.round(),
            (old.web_progress * 100.).round(),
        ) != (
            snapshot.trust.round(),
            snapshot.hunger.round(),
            snapshot.stress.round(),
            (snapshot.web_progress * 100.).round(),
        ) || SettingsSnapshot {
            trust: snapshot.trust,
            hunger: snapshot.hunger,
            stress: snapshot.stress,
            web_progress: snapshot.web_progress,
            ..old
        } != snapshot;
        if changed {
            unsafe {
                sync(self.hwnd, &self._state, true);
            }
        }
    }
}
impl Drop for SettingsUi {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}
unsafe fn rectangle(dc: HDC, st: &State, x: i32, y: i32, wi: i32, he: i32, c: u32) {
    let r = RECT {
        left: st.px(x),
        top: st.px(y),
        right: st.px(x + wi),
        bottom: st.px(y + he),
    };
    color(dc, &r, c);
}
unsafe fn color(dc: HDC, r: &RECT, c: u32) {
    let b = CreateSolidBrush(c);
    if !b.is_null() {
        FillRect(dc, r, b);
        DeleteObject(b);
    }
}
// Mirror the coordinates, ink and font of a single GDI text draw.
#[allow(clippy::too_many_arguments)]
unsafe fn text(
    dc: HDC,
    st: &State,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    msg: &str,
    c: u32,
    font: usize,
    flags: u32,
) {
    let mut r = RECT {
        left: st.px(x),
        top: st.px(y),
        right: st.px(x + width),
        bottom: st.px(y + height),
    };
    let old = SelectObject(dc, st.fonts[font]);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, c);
    let a = w(msg);
    DrawTextW(dc, a.as_ptr(), -1, &mut r, flags | DT_NOPREFIX);
    SelectObject(dc, old);
}
unsafe fn line(dc: HDC, st: &State, a: (f32, f32), b: (f32, f32), c: u32) {
    let pen = CreatePen(PS_SOLID, 1, c);
    if pen.is_null() {
        return;
    }
    let old = SelectObject(dc, pen);
    MoveToEx(
        dc,
        (a.0 * st.scale).round() as i32,
        (a.1 * st.scale).round() as i32,
        null_mut(),
    );
    LineTo(
        dc,
        (b.0 * st.scale).round() as i32,
        (b.1 * st.scale).round() as i32,
    );
    SelectObject(dc, old);
    DeleteObject(pen);
}
unsafe fn seal(dc: HDC, st: &State) {
    let centre = (44.0f32, 46.0f32);
    let vertex = |i: usize, k: f32| {
        let n = [
            (-18., -16.),
            (-2., -23.),
            (16., -16.),
            (23., 3.),
            (13., 20.),
            (-8., 23.),
            (-23., 9.),
        ][i % 7];
        (centre.0 + k * n.0, centre.1 + k * n.1)
    };
    for i in 0..7 {
        line(dc, st, centre, vertex(i, 1.), PINE);
        for k in [0.39, 0.72] {
            line(dc, st, vertex(i, k), vertex(i + 1, k), rgb(0x6f8f74));
        }
    }
}
unsafe fn paint(dc: HDC, st: &State) {
    let s = st.snap.get();
    let p = st.page.get();
    rectangle(dc, st, 0, 0, WIDTH, HEIGHT, BG);
    rectangle(dc, st, 0, 0, 193, HEIGHT, SIDE);
    rectangle(dc, st, 192, 0, 1, HEIGHT, EDGE);
    seal(dc, st);
    let single = DT_SINGLELINE | DT_VCENTER;
    let label = |x, y, leng, h, msg: &str, c, f| text(dc, st, x, y, leng, h, msg, c, f, single);
    let wrap = |x, y, leng, h, msg: &str| text(dc, st, x, y, leng, h, msg, MUTED, 0, DT_WORDBREAK);
    let card = |y, h| {
        rectangle(dc, st, 212, y, 558, h, CARD);
        rectangle(dc, st, 212, y, 2, h, EDGE);
    };
    label(15, 79, 164, 22, "SILKDESK", INK, 1);
    label(15, 102, 172, 17, "SAHA DEFTERİ   /   10", MUTED, 3);
    rectangle(dc, st, 18, 368, 150, 1, EDGE);
    label(18, 385, 153, 25, "Kısayol", MUTED, 3);
    label(18, 411, 160, 22, "Ctrl + Shift + P", PINE, 1);
    label(
        215,
        19,
        520,
        18,
        [
            "01   /   YAŞAM ALANI",
            "02   /   ÖRÜMCEK",
            "03   /   GÖZLEM",
            "04   /   ETKİLEŞİM",
            "05   /   DAVRANIŞ",
        ][p as usize],
        PINE,
        3,
    );
    label(
        212,
        42,
        560,
        47,
        [
            "Ağ atölyesi",
            "Tür ve görünüm",
            "Bakım defteri",
            "Fareyle oyun",
            "Davranış günlüğü",
        ][p as usize],
        INK,
        2,
    );
    let footer = if s.paused {
        "Duraklatıldı"
    } else if !s.pet_visible {
        "Gizli"
    } else {
        mode_name(s.mode)
    };
    rectangle(dc, st, 212, 489, 558, 1, EDGE);
    label(
        213,
        496,
        555,
        29,
        &format!("{}    ·    {}", species_name(s.species), footer),
        MUTED,
        0,
    );
    match p {
        0 => {
            card(109, 137);
            label(232, 121, 508, 23, "01   /   YUVA", PINE, 3);
            let darwin = s.species == Species::DarwinBark;
            if darwin {
                label(
                    574,
                    121,
                    165,
                    23,
                    &format!("DESEN  #{:02}", s.pattern_id),
                    MUTED,
                    3,
                );
            }
            let percent = (s.web_progress.clamp(0., 1.) * 100.).round() as u32;
            let status = if !darwin {
                "Bu tür dairesel av ağı örmez".into()
            } else if !s.web_enabled {
                "Ağ örme kapalı".into()
            } else if s.web_damaged {
                "Ağda kopmuş ipler var".into()
            } else if percent >= 100 {
                "Ağ tamamlandı".into()
            } else if s.paused || !s.pet_visible {
                format!("Örme beklemede   ·   %{percent}")
            } else if percent == 0 {
                "İlk bağlantı hazırlanıyor".into()
            } else {
                format!("İpek döşeniyor   ·   %{percent}")
            };
            label(232, 150, 510, 25, &status, INK, 1);
            if darwin {
                rectangle(dc, st, 232, 183, 504, 5, EDGE);
                rectangle(dc, st, 232, 183, ((504 * percent) / 100) as i32, 5, PINE);
            } else {
                wrap(
                    232,
                    178,
                    506,
                    23,
                    "Dairesel ağı izlemek için Darwin kabuk örümceğine geç.",
                );
            }
            card(254, 132);
            label(232, 265, 510, 20, "02   /   YUVANIN KONUMU", PINE, 3);
            if darwin {
                let current = format!("Şu an: {}", corner_name(s.web_corner));
                label(232, 341, 211, 23, &current, PINE, 1);
                // A desktop outline around the 2×2 corner buttons. The actual
                // current anchor is named independently of auto/manual selection.
                rectangle(dc, st, 452, 286, 307, 2, EDGE);
                rectangle(dc, st, 452, 286, 2, 93, EDGE);
                rectangle(dc, st, 757, 286, 2, 93, EDGE);
                rectangle(dc, st, 452, 377, 307, 2, EDGE);
            } else {
                wrap(232, 301, 507, 55, "Kurt ve zıplayan örümcekler avlarını yerde ya da sıçrayarak yakalar. Yuva köşesi seçimi Darwin'e özeldir.");
            }
            card(396, 81);
            label(
                232,
                405,
                510,
                20,
                "03   /   İPEKLE ETKİLEŞİM   ·   TIKLA VEYA SÜRÜKLE",
                PINE,
                3,
            );
            label(
                232,
                465,
                510,
                12,
                "Ağa dokun açılınca ipleri tut. Esc veya ağda sağ tık: bitir.",
                MUTED,
                3,
            );
        }
        1 => {
            card(109, 124);
            label(232, 122, 506, 22, "01   /   TÜR SEÇ", PINE, 3);
            label(
                232,
                202,
                519,
                23,
                match s.species {
                    Species::DarwinBark => "Dal uçları arasında dairesel ağ kurar.",
                    Species::Jumping => "Gözleriyle izler; avına sıçrayarak yaklaşır.",
                    Species::Wolf => "Dolaşarak avlanır; dairesel bir av ağı kurmaz.",
                },
                MUTED,
                0,
            );
            card(250, 113);
            label(232, 264, 510, 22, "02   /   GÖVDE BOYUTU", PINE, 3);
            card(380, 94);
            label(232, 393, 510, 21, "03   /   MASAÜSTÜ", PINE, 3);
        }
        2 => {
            card(109, 179);
            label(232, 122, 505, 22, "01   /   ANLIK DURUM", PINE, 3);
            for (idx, (name, val, c)) in [
                ("Güven", s.trust, PINE),
                ("Açlık", s.hunger, AMBER),
                ("Gerginlik", s.stress, rgb(0xdaa9a4)),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 157 + idx as i32 * 37;
                let bounded = val.clamp(0., 100.);
                label(232, y, 103, 23, name, INK, 0);
                rectangle(dc, st, 340, y + 10, 311, 5, EDGE);
                rectangle(
                    dc,
                    st,
                    340,
                    y + 10,
                    (311. * bounded / 100.).round() as i32,
                    5,
                    c,
                );
                label(666, y, 75, 23, &format!("{:.0} / 100", bounded), MUTED, 0);
            }
            card(308, 148);
            label(
                232,
                321,
                507,
                25,
                &format!("02   /   BESLENME     ·     {} ÖĞÜN", s.meals),
                PINE,
                3,
            );
            let hunt_status = match (s.prey, s.hunt) {
                (Some(prey), Some(hunt)) => format!("{} · {}", prey_name(prey), hunt_name(hunt)),
                _ => format!(
                    "Av: {} · kendi kendine hareket eder.",
                    prey_name(default_prey(s.species))
                ),
            };
            label(232, 347, 507, 19, &hunt_status, PINE, 3);
            wrap(
                232,
                412,
                508,
                35,
                if s.food_placing {
                    "Yer seçimi bekleniyor. Sol tıkla bırak; Esc veya sağ tıkla iptal et."
                } else if s.food_active {
                    "Av hareket ediyor. Örümceğin yaklaşma ve yakalama davranışlarını izle."
                } else if !s.can_feed {
                    "Henüz yeni yem bırakılamıyor."
                } else {
                    "Sonraki sol tıklama hareketli avı bırakır. Esc veya sağ tık iptal eder."
                },
            );
        }
        3 => {
            card(109, 109);
            label(232, 121, 505, 23, "01   /   SANAL FARE OYUNU", PINE, 3);
            let sign = if s.gesture == Gesture::None {
                "Sakin".to_owned()
            } else {
                format!("{} · {}%", gesture_name(s.gesture), s.gesture_strength)
            };
            label(575, 164, 169, 35, &sign, PINE, 3);
            label(
                232,
                201,
                510,
                13,
                "Sadece animasyon; gerçek imleç hareket ettirilmez.",
                MUTED,
                3,
            );
            card(230, 136);
            label(232, 240, 510, 22, "02   /   TIKLAMADAN ETKİLEŞ", PINE, 3);
            label(232, 267, 115, 22, "Yavaş yaklaş", INK, 1);
            label(
                365,
                267,
                374,
                22,
                "Örümcek yönelip seni inceleyebilir.",
                MUTED,
                0,
            );
            label(232, 297, 115, 22, "Nazikçe geç", INK, 1);
            label(
                365,
                297,
                374,
                22,
                "Yanında birkaç yavaş geçişle hafif dokun.",
                MUTED,
                0,
            );
            label(232, 327, 115, 22, "Hızlı hareket", INK, 1);
            label(
                365,
                327,
                374,
                22,
                "Ürkebilir; uzaklaşınca sakinleşir.",
                MUTED,
                0,
            );
            card(377, 100);
            label(232, 388, 510, 22, "03   /   AV VE İPEK", PINE, 3);
            let prey = format!(
                "{} · {}",
                prey_name(s.prey.unwrap_or(default_prey(s.species))),
                s.hunt.map(hunt_name).unwrap_or("yerini seç ve avı izle")
            );
            label(232, 458, 510, 14, &prey, MUTED, 3);
        }
        _ => {
            card(109, 114);
            label(232, 121, 505, 19, "01   /   ŞU ANKİ DAVRANIŞ", PINE, 3);
            let status = if s.paused {
                "Duraklatıldı"
            } else if !s.pet_visible {
                "Gizli"
            } else {
                mode_name(s.mode)
            };
            label(
                232,
                146,
                500,
                29,
                &format!("{} · {} sn · {} geçiş", status, s.bout_age, s.action_count),
                INK,
                1,
            );
            wrap(
                232,
                180,
                510,
                37,
                if s.paused || !s.pet_visible {
                    "Simülasyon beklemede. Devam ettiğinde davranış gözlemi canlı güncellenecek."
                } else {
                    motive_reason(s.motive)
                },
            );
            card(233, 132);
            label(232, 243, 505, 19, "02   /   İÇ DURUM", PINE, 3);
            for (idx, (name, val, c)) in [
                ("Enerji", s.energy, PINE),
                ("Tetikte olma", s.vigilance, AMBER),
                ("Alışma", s.habituation, rgb(0x8ecac3)),
                ("Merak", s.curiosity, rgb(0xcab5e6)),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 266 + idx as i32 * 23;
                label(232, y, 130, 20, name, INK, 0);
                rectangle(dc, st, 375, y + 9, 270, 5, EDGE);
                rectangle(dc, st, 375, y + 9, (270 * val.min(100) as i32) / 100, 5, c);
                label(659, y, 85, 20, &format!("{} / 100", val), MUTED, 3);
            }
            card(375, 102);
            label(232, 386, 507, 19, "03   /   TÜRÜN DOĞAL DÜZENİ", PINE, 3);
            wrap(232, 411, 510, 36, species_context(s.species, s.motive));
            label(
                232,
                451,
                510,
                18,
                "Canlı simülasyon verisi; gerçek hayvan ölçümü değildir.",
                MUTED,
                3,
            );
        }
    }
}
unsafe fn drawbutton(d: &DRAWITEMSTRUCT, st: &State) {
    let id = d.CtlID as i32;
    let Some(b) = BUTTONS.iter().find(|b| b.i == id) else {
        return;
    };
    let selected = selected(id, st.snap.get(), st.page.get());
    let isnav = (100..=104).contains(&id);
    let disabled = d.itemState & ODS_DISABLED != 0;
    let pressed = d.itemState & ODS_SELECTED != 0;
    let focus = d.itemState & ODS_FOCUS != 0;
    let bg = if disabled {
        rgb(0x222a26)
    } else if pressed {
        rgb(0x58715a)
    } else if selected {
        rgb(0x394c3b)
    } else if isnav || id == 10 {
        SIDE
    } else {
        rgb(0x2c3931)
    };
    let fg = if disabled {
        rgb(0x89938b)
    } else if selected {
        PINE
    } else {
        INK
    };
    color(d.hDC, &d.rcItem, bg);
    let mut r = d.rcItem;
    if selected && isnav {
        let side = RECT {
            right: r.left + st.px(3),
            ..r
        };
        color(d.hDC, &side, PINE);
    }
    if focus {
        let brush = CreateSolidBrush(PINE);
        FrameRect(d.hDC, &r, brush);
        DeleteObject(brush);
    }
    let old = SelectObject(d.hDC, st.fonts[if selected || isnav { 1 } else { 0 }]);
    SetTextColor(d.hDC, fg);
    SetBkMode(d.hDC, TRANSPARENT as i32);
    if isnav {
        r.left += st.px(13);
    }
    let t = w(&label(b, st.snap.get()));
    DrawTextW(
        d.hDC,
        t.as_ptr(),
        -1,
        &mut r,
        DT_NOPREFIX | DT_VCENTER | DT_SINGLELINE | if isnav { DT_LEFT } else { DT_CENTER },
    );
    SelectObject(d.hDC, old);
}
unsafe extern "system" fn window_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lp as *const CREATESTRUCTW);
        SetWindowLongPtrW(h, GWLP_USERDATA, cs.lpCreateParams as isize);
    }
    let ptr = GetWindowLongPtrW(h, GWLP_USERDATA) as *const State;
    if ptr.is_null() {
        return DefWindowProcW(h, msg, wp, lp);
    }
    let st = &*ptr;
    match msg {
        WM_CLOSE => {
            ShowWindow(h, SW_HIDE);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(h, &mut ps);
            if !dc.is_null() {
                paint(dc, st);
            }
            EndPaint(h, &ps);
            0
        }
        WM_PRINTCLIENT => {
            if wp != 0 {
                paint(wp as HDC, st);
            }
            0
        }
        WM_DRAWITEM if lp != 0 => {
            drawbutton(&*(lp as *const DRAWITEMSTRUCT), st);
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let dc = wp as HDC;
            SetBkColor(dc, CARD);
            SetTextColor(dc, INK);
            st.card as LRESULT
        }
        WM_COMMAND => {
            let id = (wp & 0xffff) as i32;
            if (id == 2 || id == 1) && lp == 0 {
                if id == 2 {
                    ShowWindow(h, SW_HIDE);
                }
                return 0;
            }
            if (wp >> 16) != 0 || lp == 0 || GetDlgItem(h, id) != lp as HWND {
                return 0;
            }
            let Some(b) = BUTTONS.iter().find(|b| b.i == id) else {
                return 0;
            };
            let s = st.snap.get();
            if !shown(b, s, st.page.get()) || !enabled(id, s) {
                return 0;
            }
            if (100..=104).contains(&id) {
                if st.page.get() != id - 100 {
                    st.page.set(id - 100);
                    sync(h, st, true);
                }
                return 0;
            }
            if id == RETURN_PLAY {
                ShowWindow(h, SW_HIDE);
                return 0;
            }
            if ((6..=8).contains(&id) || (11..=13).contains(&id)) && selected(id, s, st.page.get())
            {
                return 0;
            }
            PostMessageW(
                st.owner,
                SETTINGS_COMMAND,
                match id {
                    DARWIN_SHORTCUT => 11,
                    QUICK_FEED => 17,
                    QUICK_WEB => 20,
                    _ => id,
                } as usize,
                0,
            );
            0
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    #[test]
    fn hidden_native_pages_and_virtual_only_controls() {
        unsafe {
            let inst = GetModuleHandleW(null());
            let owner = CreateWindowExW(
                0,
                w("STATIC").as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                inst,
                null(),
            );
            assert!(!owner.is_null());
            let ui = SettingsUi::new(inst, owner).unwrap();
            let st = &ui._state;
            let h = ui.hwnd();
            assert!(!ui.visible());
            assert!(GetDlgItem(ui.hwnd(), 22).is_null());
            assert!(GetDlgItem(ui.hwnd(), 107).is_null());
            assert!(GetDlgItem(ui.hwnd(), 3).is_null());
            let click = |id: i32| {
                SendMessageW(h, WM_COMMAND, id as usize, GetDlgItem(h, id) as isize);
            };
            let pop = || {
                let mut m: MSG = zeroed();
                (PeekMessageW(&mut m, owner, SETTINGS_COMMAND, SETTINGS_COMMAND, PM_REMOVE) != 0)
                    .then_some((m.wParam, m.lParam))
            };
            let style_visible =
                |id| GetWindowLongPtrW(GetDlgItem(h, id), GWL_STYLE) as u32 & WS_VISIBLE != 0;
            st.snap.set(SettingsSnapshot {
                species: Species::Wolf,
                ..Default::default()
            });
            sync(h, st, true);
            assert!(style_visible(DARWIN_SHORTCUT));
            assert!(!style_visible(5));
            for id in 23..=27 {
                assert!(!style_visible(id));
                click(id);
                assert_eq!(pop(), None);
            }
            click(DARWIN_SHORTCUT);
            assert_eq!(pop(), Some((11, 0)));
            st.snap.set(SettingsSnapshot {
                web_progress: 0.42,
                trust: 62.,
                hunger: 43.,
                stress: 18.,
                meals: 3,
                can_feed: true,
                ..Default::default()
            });
            sync(h, st, true);
            assert!(selected(23, st.snap.get(), 0));
            for id in 23..=27 {
                assert!(style_visible(id));
                click(id);
                assert_eq!(pop(), Some((id as usize, 0)));
            }
            st.snap.set(SettingsSnapshot {
                web_auto: false,
                web_corner: Corner::BottomRight,
                ..st.snap.get()
            });
            sync(h, st, true);
            assert!(!selected(23, st.snap.get(), 0));
            assert!(selected(27, st.snap.get(), 0));
            click(102);
            click(17);
            assert_eq!(pop(), Some((17, 0)));
            st.snap.set(SettingsSnapshot {
                food_placing: true,
                ..st.snap.get()
            });
            sync(h, st, true);
            assert_eq!(IsWindowEnabled(GetDlgItem(h, 17)), 0);
            click(17);
            assert_eq!(pop(), None);
            st.snap.set(SettingsSnapshot {
                food_placing: false,
                mode: Mode::Hub,
                motive: Motive::Monitor,
                energy: 68,
                vigilance: 32,
                habituation: 59,
                curiosity: 46,
                bout_age: 18,
                action_count: 12,
                ..st.snap.get()
            });
            for p in 0..5 {
                click(100 + p);
                assert_eq!(st.page.get(), p);
                assert!(!ui.visible());
                capture(&ui, p);
            }
            // New observation page is read-only. Navigating it emits no command.
            assert_eq!(pop(), None);
            click(103);
            assert!(
                GetDlgItem(h, 22).is_null()
                    && GetDlgItem(h, 107).is_null()
                    && GetDlgItem(h, 3).is_null()
            );
            click(22);
            click(107);
            click(3);
            assert_eq!(pop(), None);
            click(14);
            assert_eq!(pop(), Some((14, 0)));
            click(QUICK_FEED);
            assert_eq!(pop(), Some((17, 0)));
            click(QUICK_WEB);
            assert_eq!(pop(), Some((20, 0)));
            click(RETURN_PLAY);
            assert_eq!(pop(), None);
            SendMessageW(h, WM_CLOSE, 0, 0);
            assert!(!ui.visible());
            assert_ne!(IsWindow(h), 0);
            drop(ui);
            DestroyWindow(owner);
        }
    }
    unsafe fn capture(ui: &SettingsUi, page: i32) {
        let st = &ui._state;
        let width = st.px(WIDTH);
        let height = st.px(HEIGHT);
        let size = (width * height * 4) as usize;
        let dc = CreateCompatibleDC(null_mut());
        assert!(!dc.is_null());
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = width;
        bi.bmiHeader.biHeight = -height;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut raw = null_mut();
        let dib = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut raw, null_mut(), 0);
        assert!(!dib.is_null() && !raw.is_null());
        let old = SelectObject(dc, dib);
        SendMessageW(ui.hwnd(), WM_PRINTCLIENT, dc as usize, 0);
        for b in BUTTONS {
            if !shown(b, st.snap.get(), page) {
                continue;
            }
            let child = GetDlgItem(ui.hwnd(), b.i);
            let save = SaveDC(dc);
            SetViewportOrgEx(dc, st.px(b.x), st.px(b.y), null_mut());
            IntersectClipRect(dc, 0, 0, st.px(b.w), st.px(b.h));

            let d = DRAWITEMSTRUCT {
                CtlID: b.i as u32,
                hDC: dc,
                hwndItem: child,
                rcItem: RECT {
                    left: 0,
                    top: 0,
                    right: st.px(b.w),
                    bottom: st.px(b.h),
                },
                itemState: if IsWindowEnabled(child) == 0 {
                    ODS_DISABLED
                } else {
                    0
                },
                ..zeroed()
            };
            SendMessageW(
                ui.hwnd(),
                WM_DRAWITEM,
                b.i as usize,
                (&d as *const DRAWITEMSTRUCT) as isize,
            );
            RestoreDC(dc, save);
        }
        GdiFlush();
        assert_eq!(GetPixel(dc, st.px(8), st.px(8)), SIDE);
        assert_eq!(GetPixel(dc, st.px(203), st.px(90)), BG);
        assert_eq!(GetPixel(dc, st.px(739), st.px(115)), CARD);
        if let Some(dir) = std::env::var_os("SILKDESK_SETTINGS_PREVIEW_DIR") {
            let path = std::path::Path::new(&dir).join(format!("silkdesk-settings-{page}.bmp"));
            let len = size + 54;
            let mut out = Vec::with_capacity(len);
            out.extend_from_slice(b"BM");
            out.extend_from_slice(&(len as u32).to_le_bytes());
            out.extend_from_slice(&[0u8; 4]);
            out.extend_from_slice(&54u32.to_le_bytes());
            out.extend_from_slice(&40u32.to_le_bytes());
            out.extend_from_slice(&width.to_le_bytes());
            out.extend_from_slice(&(-height).to_le_bytes());
            out.extend_from_slice(&1u16.to_le_bytes());
            out.extend_from_slice(&32u16.to_le_bytes());
            out.extend_from_slice(&[0u8; 24]);
            out.extend_from_slice(std::slice::from_raw_parts(raw.cast::<u8>(), size));
            assert_eq!(out.len(), len);
            std::fs::write(path, out).unwrap();
        }
        SelectObject(dc, old);
        DeleteObject(dib);
        DeleteDC(dc);
    }
}
