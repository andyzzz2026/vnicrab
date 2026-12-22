use crate::config::{HotkeyConfig, InputMode};
use crate::startup;
use crate::state::SharedState;
use crate::tray::TrayController;
use std::cell::RefCell;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, BitBlt, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS,
    DT_CENTER, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DEFAULT_CHARSET, DEFAULT_PITCH, DeleteDC,
    DeleteObject, DrawTextW, EndPaint, FF_DONTCARE, HFONT, InvalidateRect, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, SRCCOPY, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow,
    GetClientRect, GetSystemMetrics, ICON_BIG, ICON_SMALL, IDC_ARROW, IDC_HAND, KillTimer,
    LoadCursorW, RegisterClassW, SM_CXSCREEN, SM_CYSCREEN, SW_RESTORE, SW_SHOW, SWP_NOACTIVATE,
    SWP_NOZORDER, SendMessageW, SetCursor, SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow,
    WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT,
    WM_SETCURSOR, WM_SETICON, WM_TIMER, WNDCLASSW, WS_CAPTION, WS_MINIMIZEBOX, WS_OVERLAPPED,
    WS_SYSMENU,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
const ANIM_TIMER_ID: usize = 1;
const ANIM_INTERVAL_MS: u32 = 10;
const TOGGLE_ANIM_DURATION: Duration = Duration::from_millis(180);

pub const WINDOW_TITLE: &str = "Bộ gõ vnicrab";
const APP_DISPLAY_NAME: &str = "vnicrab";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const BUILD_DATE: &str = env!("VNICRAB_BUILD_DATE");
const WEBSITE_URL: &str = "https://github.com/andyzzz2026/vnicrab/";
const SETTINGS_CLASS_NAME: &str = "VniCrabSettingsWindowClass";
const LOGICAL_WIDTH: i32 = 400;
const LOGICAL_HEIGHT: i32 = 516;

// Bảng màu theo docs/ui-design-reference.png (Dark Cyan)
const BG_WINDOW: [u8; 3] = [0x17, 0x1A, 0x21];
const BG_CARD: [u8; 3] = [0x1E, 0x22, 0x2B];
const BORDER_CARD: [u8; 3] = [0x2A, 0x30, 0x3C];
const BORDER_BTN: [u8; 3] = [0x3A, 0x42, 0x52];
const ACCENT_CYAN: [u8; 3] = [0x22, 0xB8, 0xE6];
const ACCENT_CYAN_SOFT: [u8; 4] = [0x22, 0xB8, 0xE6, 115]; // ~0.45 alpha
const BG_BADGE_CYAN: [u8; 3] = [0x16, 0x30, 0x3D];
const TEXT_BADGE_CYAN: u32 = rgb(0x38, 0xBD, 0xF8);
const TEXT_MUTED: u32 = rgb(0x94, 0xA3, 0xB8);
const BG_TOGGLER_OFF: [u8; 3] = [0x33, 0x3C, 0x4D];
const COLOR_WHITE: [u8; 3] = [0xFF, 0xFF, 0xFF];
const COLOR_TEXT_SECONDARY: [u8; 3] = [0xCB, 0xD5, 0xE1];
const TEXT_PRIMARY: u32 = rgb(0xF1, 0xF5, 0xF9);

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

const fn rgb_from(c: [u8; 3]) -> u32 {
    rgb(c[0], c[1], c[2])
}

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2])]
}

#[derive(Clone, Copy)]
struct ToggleAnim {
    current: f32,
    from: f32,
    target: f32,
    start: Option<Instant>,
}

impl ToggleAnim {
    fn new(on: bool) -> Self {
        let v = if on { 1.0 } else { 0.0 };
        Self {
            current: v,
            from: v,
            target: v,
            start: None,
        }
    }

    fn set_target(&mut self, on: bool, animate: bool) -> bool {
        let next = if on { 1.0 } else { 0.0 };
        if !animate {
            self.current = next;
            self.from = next;
            self.target = next;
            self.start = None;
            return false;
        }
        if (self.target - next).abs() < f32::EPSILON && self.start.is_some() {
            return true;
        }
        if (self.current - next).abs() < f32::EPSILON {
            self.from = next;
            self.target = next;
            self.start = None;
            return false;
        }
        self.from = self.current;
        self.target = next;
        self.start = Some(Instant::now());
        true
    }

    /// Cập nhật tiến độ tại thời điểm `now`. Trả về `true` nếu animation vẫn đang chạy.
    fn step(&mut self, now: Instant) -> bool {
        let Some(start) = self.start else {
            return false;
        };
        let raw = (now.saturating_duration_since(start).as_secs_f32()
            / TOGGLE_ANIM_DURATION.as_secs_f32())
        .clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - raw).powi(3);
        self.current = self.from + (self.target - self.from) * eased;
        if raw >= 1.0 {
            self.current = self.target;
            self.start = None;
            false
        } else {
            true
        }
    }

    fn snap_to_target(&mut self) {
        self.current = self.target;
        self.from = self.target;
        self.start = None;
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

/// Gợi ý Windows thu hồi các trang nhớ không còn sử dụng để giảm Working Set khi ẩn xuống tray.
pub fn trim_working_set() {
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ControlId {
    ToggleEnabled,
    ModeTelex,
    ModeVni,
    ToggleOldToneStyle,
    RecordHotkey,
    ToggleDevApps,
    ToggleStartup,
    HideButton,
    WebsiteLink,
}

#[derive(Clone, Copy)]
struct RectF {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl RectF {
    fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }

    fn to_gdi_rect(self) -> RECT {
        RECT {
            left: self.x.round() as i32,
            top: self.y.round() as i32,
            right: (self.x + self.w).round() as i32,
            bottom: (self.y + self.h).round() as i32,
        }
    }
}

struct Layout {
    logo: RectF,
    title: RectF,
    badge: RectF,
    cards: [RectF; 6],
    toggle_enabled: RectF,
    btn_telex: RectF,
    btn_vni: RectF,
    toggle_old_tone: RectF,
    btn_hotkey: RectF,
    toggle_dev: RectF,
    toggle_startup: RectF,
    btn_hide: RectF,
    footer_divider: RectF,
    footer_info: RectF,
    footer_link: RectF,
}

impl Layout {
    fn compute(scale: f32, hotkey_label: &str) -> Self {
        let s = |v: f32| v * scale;
        let pad = 20.0;
        let card_w = LOGICAL_WIDTH as f32 - pad * 2.0; // 360
        let card_h = 46.0;
        let card_gap = 10.0;
        let start_y = 80.0;

        let mut cards = [RectF {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        }; 6];
        for (i, c) in cards.iter_mut().enumerate() {
            *c = RectF {
                x: s(pad),
                y: s(start_y + i as f32 * (card_h + card_gap)),
                w: s(card_w),
                h: s(card_h),
            };
        }

        let tog_w = 42.0;
        let tog_h = 22.0;
        let card_right_pad = 16.0;
        let make_toggle = |card_idx: usize| {
            let cy = start_y + card_idx as f32 * (card_h + card_gap) + (card_h - tog_h) * 0.5;
            RectF {
                x: s(pad + card_w - card_right_pad - tog_w),
                y: s(cy),
                w: s(tog_w),
                h: s(tog_h),
            }
        };

        let mode_y = start_y + 1.0 * (card_h + card_gap) + (card_h - 28.0) * 0.5;
        let vni_w = 52.0;
        let telex_w = 62.0;
        let btn_vni = RectF {
            x: s(pad + card_w - card_right_pad - vni_w),
            y: s(mode_y),
            w: s(vni_w),
            h: s(28.0),
        };
        let btn_telex = RectF {
            x: s(pad + card_w - card_right_pad - vni_w - 6.0 - telex_w),
            y: s(mode_y),
            w: s(telex_w),
            h: s(28.0),
        };

        let hk_w = (hotkey_label.chars().count() as f32 * 7.2 + 26.0).clamp(68.0, 150.0);
        let hk_y = start_y + 3.0 * (card_h + card_gap) + (card_h - 28.0) * 0.5;
        let btn_hotkey = RectF {
            x: s(pad + card_w - card_right_pad - hk_w),
            y: s(hk_y),
            w: s(hk_w),
            h: s(28.0),
        };

        let btn_hide = RectF {
            x: s(LOGICAL_WIDTH as f32 - pad - 64.0),
            y: s(418.0),
            w: s(64.0),
            h: s(30.0),
        };

        let footer_divider = RectF {
            x: s(pad),
            y: s(460.0),
            w: s(card_w),
            h: s(1.0),
        };

        let footer_info = RectF {
            x: s(pad),
            y: s(468.0),
            w: s(card_w),
            h: s(18.0),
        };

        let footer_link = RectF {
            x: s(pad),
            y: s(488.0),
            w: s(card_w),
            h: s(18.0),
        };

        Self {
            logo: RectF {
                x: s(pad),
                y: s(18.0),
                w: s(44.0),
                h: s(44.0),
            },
            title: RectF {
                x: s(pad + 44.0 + 12.0),
                y: s(18.0),
                w: s(140.0),
                h: s(24.0),
            },
            badge: RectF {
                x: s(pad + 44.0 + 12.0),
                y: s(43.0),
                w: s(60.0),
                h: s(19.0),
            },
            cards,
            toggle_enabled: make_toggle(0),
            btn_telex,
            btn_vni,
            toggle_old_tone: make_toggle(2),
            btn_hotkey,
            toggle_dev: make_toggle(4),
            toggle_startup: make_toggle(5),
            btn_hide,
            footer_divider,
            footer_info,
            footer_link,
        }
    }

    fn hit_test(&self, px: f32, py: f32) -> Option<ControlId> {
        if self.toggle_enabled.contains(px, py) {
            Some(ControlId::ToggleEnabled)
        } else if self.btn_telex.contains(px, py) {
            Some(ControlId::ModeTelex)
        } else if self.btn_vni.contains(px, py) {
            Some(ControlId::ModeVni)
        } else if self.toggle_old_tone.contains(px, py) {
            Some(ControlId::ToggleOldToneStyle)
        } else if self.btn_hotkey.contains(px, py) {
            Some(ControlId::RecordHotkey)
        } else if self.toggle_dev.contains(px, py) {
            Some(ControlId::ToggleDevApps)
        } else if self.toggle_startup.contains(px, py) {
            Some(ControlId::ToggleStartup)
        } else if self.btn_hide.contains(px, py) {
            Some(ControlId::HideButton)
        } else if self.footer_link.contains(px, py) {
            Some(ControlId::WebsiteLink)
        } else {
            None
        }
    }
}

struct FontSet {
    dpi: u32,
    logo: HFONT,
    title: HFONT,
    badge: HFONT,
    card: HFONT,
    button: HFONT,
    footer: HFONT,
    footer_link_hover: HFONT,
}

impl FontSet {
    fn new(dpi: u32) -> Self {
        let scale = dpi as f32 / 96.0;
        Self {
            dpi,
            logo: create_segoe_font((24.0 * scale).round() as i32, 700),
            title: create_segoe_font((19.0 * scale).round() as i32, 600),
            badge: create_segoe_font((11.5 * scale).round() as i32, 600),
            card: create_segoe_font((14.0 * scale).round() as i32, 400),
            button: create_segoe_font((13.0 * scale).round() as i32, 500),
            footer: create_segoe_font((11.5 * scale).round() as i32, 400),
            footer_link_hover: create_segoe_font_ex((11.5 * scale).round() as i32, 400, true),
        }
    }
}

impl Drop for FontSet {
    fn drop(&mut self) {
        unsafe {
            for f in [
                self.logo,
                self.title,
                self.badge,
                self.card,
                self.button,
                self.footer,
                self.footer_link_hover,
            ] {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
        }
    }
}

fn create_segoe_font(height_px: i32, weight: i32) -> HFONT {
    create_segoe_font_ex(height_px, weight, false)
}

fn create_segoe_font_ex(height_px: i32, weight: i32, underline: bool) -> HFONT {
    let face = to_wide_null("Segoe UI");
    unsafe {
        CreateFontW(
            -height_px,
            0,
            0,
            0,
            weight,
            0,
            if underline { 1 } else { 0 },
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            (DEFAULT_PITCH | FF_DONTCARE) as u32,
            face.as_ptr(),
        )
    }
}

fn open_website(url: &str) {
    let op = to_wide_null("open");
    let target = to_wide_null(url);
    unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            op.as_ptr(),
            target.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOW,
        );
    }
}

pub struct UiController {
    state: SharedState,
    tray: TrayController,
    settings_hwnd: HWND,
    enabled: bool,
    mode: InputMode,
    hotkey: HotkeyConfig,
    recording_hotkey: bool,
    auto_disable_dev_apps: bool,
    start_with_windows: bool,
    old_tone_style: bool,
    dev_paused: bool,
    hovered: Option<ControlId>,
    tracking_mouse: bool,
    fonts: Option<FontSet>,
    class_registered: bool,
    anim_enabled: ToggleAnim,
    anim_old_tone: ToggleAnim,
    anim_dev_apps: ToggleAnim,
    anim_startup: ToggleAnim,
    anim_mode: ToggleAnim,
    anim_timer_active: bool,
}

thread_local! {
    static UI_CTRL: RefCell<Option<Box<UiController>>> = const { RefCell::new(None) };
}

pub fn init_controller(state: SharedState, tray: TrayController) {
    let cfg = state.snapshot();
    let start_with_windows = startup::is_enabled();
    let ctrl = Box::new(UiController {
        state,
        tray,
        settings_hwnd: ptr::null_mut(),
        enabled: cfg.enabled,
        mode: cfg.mode,
        hotkey: cfg.hotkey,
        recording_hotkey: false,
        auto_disable_dev_apps: cfg.auto_disable_dev_apps,
        start_with_windows,
        old_tone_style: cfg.old_tone_style,
        dev_paused: false,
        hovered: None,
        tracking_mouse: false,
        fonts: None,
        class_registered: false,
        anim_enabled: ToggleAnim::new(cfg.enabled),
        anim_old_tone: ToggleAnim::new(cfg.old_tone_style),
        anim_dev_apps: ToggleAnim::new(cfg.auto_disable_dev_apps),
        anim_startup: ToggleAnim::new(start_with_windows),
        anim_mode: ToggleAnim::new(cfg.mode == InputMode::Vni),
        anim_timer_active: false,
    });
    UI_CTRL.with(|slot| {
        *slot.borrow_mut() = Some(ctrl);
    });
}

pub fn shutdown_controller() {
    UI_CTRL.with(|slot| {
        if let Some(mut ctrl) = slot.borrow_mut().take() {
            if !ctrl.settings_hwnd.is_null() {
                unsafe { DestroyWindow(ctrl.settings_hwnd) };
                ctrl.settings_hwnd = ptr::null_mut();
            }
            ctrl.fonts = None;
        }
    });
}

pub fn with_controller<R>(f: impl FnOnce(&mut UiController) -> R) -> Option<R> {
    UI_CTRL.with(|slot| {
        let mut borrow = slot.try_borrow_mut().ok()?;
        borrow.as_deref_mut().map(f)
    })
}

/// Mở hoặc focus cửa sổ cài đặt (thực thi mọi Win32 API đồng bộ *ngoài* `RefCell` borrow
/// để tránh re-entrancy khi Windows gửi `WM_ACTIVATE`/`WM_SETCURSOR`/`WM_PAINT`).
pub fn show_settings_window() {
    let existing = with_controller(|ctrl| {
        if !ctrl.settings_hwnd.is_null() {
            Some(ctrl.settings_hwnd)
        } else {
            ctrl.start_with_windows = startup::is_enabled();
            ctrl.anim_startup.set_target(ctrl.start_with_windows, false);
            None
        }
    })
    .flatten();

    if let Some(hwnd) = existing {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
            InvalidateRect(hwnd, ptr::null(), 0);
        }
        return;
    }

    let Some((icon, need_register)) = with_controller(|ctrl| {
        let need = !ctrl.class_registered;
        ctrl.class_registered = true;
        (ctrl.tray.icon_app(), need)
    }) else {
        return;
    };

    unsafe {
        let hinst = GetModuleHandleW(ptr::null());
        let class_name = to_wide_null(SETTINGS_CLASS_NAME);
        if need_register {
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(settings_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: icon,
                hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                hbrBackground: ptr::null_mut(),
                lpszMenuName: ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);
        }

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let title = to_wide_null(WINDOW_TITLE);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            LOGICAL_WIDTH,
            LOGICAL_HEIGHT,
            ptr::null_mut(),
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }

        with_controller(|ctrl| {
            ctrl.settings_hwnd = hwnd;
        });

        // Áp dụng Dark Titlebar Windows 10/11.
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const i32 as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );

        // Gắn icon V đỏ lên titlebar.
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as WPARAM, icon as LPARAM);
        SendMessageW(hwnd, WM_SETICON, ICON_BIG as WPARAM, icon as LPARAM);

        // Tính kích thước chuẩn theo DPI của cửa sổ và căn giữa màn hình.
        let dpi = GetDpiForWindow(hwnd).max(96);
        let scale = dpi as f32 / 96.0;
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: (LOGICAL_WIDTH as f32 * scale).round() as i32,
            bottom: (LOGICAL_HEIGHT as f32 * scale).round() as i32,
        };
        AdjustWindowRectExForDpi(&mut rc, style, 0, 0, dpi);
        let win_w = rc.right - rc.left;
        let win_h = rc.bottom - rc.top;
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let x = ((screen_w - win_w) / 2).max(0);
        let y = ((screen_h - win_h) / 2).max(0);

        SetWindowPos(hwnd, ptr::null_mut(), x, y, win_w, win_h, SWP_NOZORDER);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

/// Ẩn (hủy) cửa sổ cài đặt an toàn *ngoài* `RefCell` borrow.
pub fn hide_settings_window() {
    let hwnd = with_controller(|ctrl| {
        ctrl.cancel_recording_if_needed();
        let h = ctrl.settings_hwnd;
        ctrl.settings_hwnd = ptr::null_mut();
        h
    })
    .unwrap_or(ptr::null_mut());

    if !hwnd.is_null() {
        unsafe { DestroyWindow(hwnd) };
    }
}

impl UiController {
    pub fn tray(&self) -> &TrayController {
        &self.tray
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn mode(&self) -> InputMode {
        self.mode
    }

    pub fn dev_paused(&self) -> bool {
        self.dev_paused
    }

    pub fn handle_toggle_enabled(&mut self) {
        self.enabled = self.state.toggle_enabled();
        if !self.enabled {
            self.dev_paused = false;
        }
        let animate = !self.settings_hwnd.is_null();
        if self.anim_enabled.set_target(self.enabled, animate) {
            self.ensure_anim_timer();
        }
        self.tray.sync(self.enabled, self.mode, self.dev_paused);
        self.repaint();
    }

    pub fn handle_enabled_changed(&mut self, val: bool) {
        self.enabled = val;
        if !val {
            self.dev_paused = false;
        }
        let animate = !self.settings_hwnd.is_null();
        if self.anim_enabled.set_target(self.enabled, animate) {
            self.ensure_anim_timer();
        }
        self.state.persist_enabled(val);
        self.tray.sync(self.enabled, self.mode, self.dev_paused);
        self.repaint();
    }

    pub fn handle_dev_app_paused(&mut self, paused: bool) {
        if self.dev_paused != paused {
            self.dev_paused = paused;
            self.tray.sync(self.enabled, self.mode, self.dev_paused);
        }
    }

    pub fn handle_set_mode(&mut self, mode: InputMode) {
        self.mode = mode;
        let animate = !self.settings_hwnd.is_null();
        if self.anim_mode.set_target(mode == InputMode::Vni, animate) {
            self.ensure_anim_timer();
        }
        self.state.set_mode(mode);
        self.tray.sync(self.enabled, self.mode, self.dev_paused);
        self.repaint();
    }

    pub fn handle_hotkey_recorded(&mut self, hk: HotkeyConfig) {
        self.hotkey = hk;
        self.recording_hotkey = false;
        self.state.persist_hotkey(hk);
        self.repaint();
    }

    pub fn handle_hotkey_cancel(&mut self) {
        self.recording_hotkey = false;
        self.repaint();
    }

    fn cancel_recording_if_needed(&mut self) {
        if self.recording_hotkey {
            self.recording_hotkey = false;
            self.state.set_recording_hotkey(false);
        }
    }

    fn ensure_anim_timer(&mut self) {
        if !self.anim_timer_active && !self.settings_hwnd.is_null() {
            unsafe {
                SetTimer(self.settings_hwnd, ANIM_TIMER_ID, ANIM_INTERVAL_MS, None);
            }
            self.anim_timer_active = true;
        }
    }

    fn stop_anim_timer(&mut self) {
        if self.anim_timer_active {
            if !self.settings_hwnd.is_null() {
                unsafe {
                    KillTimer(self.settings_hwnd, ANIM_TIMER_ID);
                }
            }
            self.anim_timer_active = false;
        }
    }

    fn step_animations(&mut self) {
        let now = Instant::now();
        let mut active = false;
        active |= self.anim_enabled.step(now);
        active |= self.anim_old_tone.step(now);
        active |= self.anim_dev_apps.step(now);
        active |= self.anim_startup.step(now);
        active |= self.anim_mode.step(now);
        self.repaint();
        if !active {
            self.stop_anim_timer();
        }
    }

    fn snap_all_animations(&mut self) {
        self.anim_enabled.snap_to_target();
        self.anim_old_tone.snap_to_target();
        self.anim_dev_apps.snap_to_target();
        self.anim_startup.snap_to_target();
        self.anim_mode.snap_to_target();
    }

    fn repaint(&self) {
        if !self.settings_hwnd.is_null() {
            unsafe {
                InvalidateRect(self.settings_hwnd, ptr::null(), 0);
            }
        }
    }

    fn hotkey_display(&self) -> String {
        if self.recording_hotkey {
            "Nhấn phím...".to_string()
        } else {
            self.hotkey.format_label()
        }
    }

    /// Trả về `true` nếu cần ẩn (hủy) cửa sổ cài đặt sau khi nhả `RefCell` borrow.
    fn on_click(&mut self, ctrl: ControlId) -> bool {
        let animate = !self.settings_hwnd.is_null();
        match ctrl {
            ControlId::ToggleEnabled => {
                self.enabled = !self.enabled;
                if !self.enabled {
                    self.dev_paused = false;
                }
                if self.anim_enabled.set_target(self.enabled, animate) {
                    self.ensure_anim_timer();
                }
                self.state.set_enabled(self.enabled);
                self.tray.sync(self.enabled, self.mode, self.dev_paused);
                self.repaint();
                false
            }
            ControlId::ModeTelex => {
                if self.mode != InputMode::Telex {
                    self.mode = InputMode::Telex;
                    if self.anim_mode.set_target(false, animate) {
                        self.ensure_anim_timer();
                    }
                    self.state.set_mode(self.mode);
                    self.tray.sync(self.enabled, self.mode, self.dev_paused);
                    self.repaint();
                }
                false
            }
            ControlId::ModeVni => {
                if self.mode != InputMode::Vni {
                    self.mode = InputMode::Vni;
                    if self.anim_mode.set_target(true, animate) {
                        self.ensure_anim_timer();
                    }
                    self.state.set_mode(self.mode);
                    self.tray.sync(self.enabled, self.mode, self.dev_paused);
                    self.repaint();
                }
                false
            }
            ControlId::ToggleOldToneStyle => {
                self.old_tone_style = !self.old_tone_style;
                if self.anim_old_tone.set_target(self.old_tone_style, animate) {
                    self.ensure_anim_timer();
                }
                self.state.set_old_tone_style(self.old_tone_style);
                self.repaint();
                false
            }
            ControlId::RecordHotkey => {
                let next = !self.recording_hotkey;
                self.recording_hotkey = next;
                self.state.set_recording_hotkey(next);
                self.repaint();
                false
            }
            ControlId::ToggleDevApps => {
                self.auto_disable_dev_apps = !self.auto_disable_dev_apps;
                if self
                    .anim_dev_apps
                    .set_target(self.auto_disable_dev_apps, animate)
                {
                    self.ensure_anim_timer();
                }
                self.state
                    .set_auto_disable_dev_apps(self.auto_disable_dev_apps);
                self.repaint();
                false
            }
            ControlId::ToggleStartup => {
                let target = !self.start_with_windows;
                if startup::set_enabled(target).is_ok() {
                    self.start_with_windows = target;
                    self.state.set_start_with_windows(target);
                    if self.anim_startup.set_target(target, animate) {
                        self.ensure_anim_timer();
                    }
                } else {
                    self.start_with_windows = startup::is_enabled();
                    self.anim_startup.set_target(self.start_with_windows, false);
                }
                self.repaint();
                false
            }
            ControlId::HideButton => true,
            ControlId::WebsiteLink => {
                open_website(WEBSITE_URL);
                false
            }
        }
    }

    fn paint(&mut self, hwnd: HWND) {
        unsafe {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if hdc.is_null() {
                return;
            }

            let mut client = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            GetClientRect(hwnd, &mut client);
            let w = (client.right - client.left).max(1);
            let h = (client.bottom - client.top).max(1);

            let dpi = GetDpiForWindow(hwnd).max(96);
            if self.fonts.as_ref().is_none_or(|f| f.dpi != dpi) {
                self.fonts = Some(FontSet::new(dpi));
            }
            let scale = dpi as f32 / 96.0;
            let hk_label = self.hotkey_display();
            let layout = Layout::compute(scale, &hk_label);

            let mem_dc = CreateCompatibleDC(hdc);
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h; // top-down BGRA
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;

            let mut bits: *mut std::ffi::c_void = ptr::null_mut();
            let hbm = CreateDIBSection(mem_dc, &bi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);

            if !hbm.is_null() && !bits.is_null() {
                let old_bm = SelectObject(mem_dc, hbm);
                let pixels = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
                let mut canvas = Canvas {
                    pixels,
                    w: w as usize,
                    h: h as usize,
                };

                // 1. Nền cửa sổ chính
                canvas.clear(BG_WINDOW);

                // 2. Header: App icon pixel-art (có nền) + Badge Unicode
                canvas.blit_rgba_nearest(
                    layout.logo,
                    crate::icons::app_icon_rgba(),
                    crate::icons::APP_ICON_SIZE as usize,
                    crate::icons::APP_ICON_SIZE as usize,
                );
                canvas.draw_rounded_box(
                    layout.badge,
                    9.5 * scale,
                    Some(BG_BADGE_CYAN),
                    Some((ACCENT_CYAN_SOFT, 1.0 * scale)),
                );

                // 3. 5 thẻ cài đặt
                for card in layout.cards {
                    canvas.draw_rounded_box(
                        card,
                        10.0 * scale,
                        Some(BG_CARD),
                        Some((opaque(BORDER_CARD), 1.0 * scale)),
                    );
                }

                // 4. Các toggle switches
                draw_toggle(
                    &mut canvas,
                    layout.toggle_enabled,
                    self.anim_enabled.current,
                    scale,
                );
                draw_toggle(
                    &mut canvas,
                    layout.toggle_old_tone,
                    self.anim_old_tone.current,
                    scale,
                );
                draw_toggle(
                    &mut canvas,
                    layout.toggle_dev,
                    self.anim_dev_apps.current,
                    scale,
                );
                draw_toggle(
                    &mut canvas,
                    layout.toggle_startup,
                    self.anim_startup.current,
                    scale,
                );

                // 5. Nút Telex / VNI
                let telex_p = 1.0 - self.anim_mode.current;
                let vni_p = self.anim_mode.current;
                draw_mode_btn(
                    &mut canvas,
                    layout.btn_telex,
                    telex_p,
                    self.hovered == Some(ControlId::ModeTelex),
                    scale,
                );
                draw_mode_btn(
                    &mut canvas,
                    layout.btn_vni,
                    vni_p,
                    self.hovered == Some(ControlId::ModeVni),
                    scale,
                );

                // 6. Nút ghi phím chuyển nhanh
                let hk_bg = if self.recording_hotkey {
                    BG_BADGE_CYAN
                } else {
                    BG_WINDOW
                };
                let hk_border = if self.recording_hotkey {
                    opaque(ACCENT_CYAN)
                } else if self.hovered == Some(ControlId::RecordHotkey) {
                    ACCENT_CYAN_SOFT
                } else {
                    opaque(BORDER_BTN)
                };
                canvas.draw_rounded_box(
                    layout.btn_hotkey,
                    6.0 * scale,
                    Some(hk_bg),
                    Some((hk_border, 1.0 * scale)),
                );

                // 7. Nút Ẩn
                let hide_bg = if self.hovered == Some(ControlId::HideButton) {
                    Some(BG_CARD)
                } else {
                    None
                };
                canvas.draw_rounded_box(
                    layout.btn_hide,
                    8.0 * scale,
                    hide_bg,
                    Some((opaque(BORDER_BTN), 1.0 * scale)),
                );

                // 7b. Thanh ngăn vùng footer
                canvas.draw_rounded_box(layout.footer_divider, 0.0, Some(BORDER_CARD), None);

                // 8. Vẽ toàn bộ chữ bằng GDI ClearType Segoe UI
                SetBkMode(mem_dc, TRANSPARENT as i32);
                if let Some(ref fonts) = self.fonts {
                    draw_text(
                        mem_dc,
                        fonts.title,
                        TEXT_PRIMARY,
                        APP_DISPLAY_NAME,
                        layout.title,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                    );
                    draw_text(
                        mem_dc,
                        fonts.badge,
                        TEXT_BADGE_CYAN,
                        "Unicode",
                        layout.badge,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );

                    let labels = [
                        "Bật gõ Tiếng Việt",
                        "Kiểu gõ",
                        "Đặt dấu kiểu cũ (hòa, khỏe, thủy)",
                        "Phím chuyển nhanh",
                        "Tự động tắt trong Terminal / IDE",
                        "Khởi động cùng Windows",
                    ];
                    for (card, label) in layout.cards.iter().zip(labels.iter()) {
                        let text_rect = RectF {
                            x: card.x + 16.0 * scale,
                            y: card.y,
                            w: card.w - 32.0 * scale,
                            h: card.h,
                        };
                        draw_text(
                            mem_dc,
                            fonts.card,
                            TEXT_PRIMARY,
                            label,
                            text_rect,
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                        );
                    }

                    draw_text(
                        mem_dc,
                        fonts.button,
                        rgb_from(lerp_rgb(COLOR_TEXT_SECONDARY, COLOR_WHITE, telex_p)),
                        "Telex",
                        layout.btn_telex,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    draw_text(
                        mem_dc,
                        fonts.button,
                        rgb_from(lerp_rgb(COLOR_TEXT_SECONDARY, COLOR_WHITE, vni_p)),
                        "VNI",
                        layout.btn_vni,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    draw_text(
                        mem_dc,
                        fonts.button,
                        if self.recording_hotkey {
                            TEXT_BADGE_CYAN
                        } else {
                            rgb_from(COLOR_TEXT_SECONDARY)
                        },
                        &hk_label,
                        layout.btn_hotkey,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    draw_text(
                        mem_dc,
                        fonts.button,
                        rgb_from(COLOR_TEXT_SECONDARY),
                        "Ẩn",
                        layout.btn_hide,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );

                    let footer_info = format!("Phiên bản v{APP_VERSION}  •  Build {BUILD_DATE}");
                    draw_text(
                        mem_dc,
                        fonts.footer,
                        TEXT_MUTED,
                        &footer_info,
                        layout.footer_info,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );

                    let link_font = if self.hovered == Some(ControlId::WebsiteLink) {
                        fonts.footer_link_hover
                    } else {
                        fonts.footer
                    };
                    draw_text(
                        mem_dc,
                        link_font,
                        TEXT_BADGE_CYAN,
                        WEBSITE_URL,
                        layout.footer_link,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                }

                BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
                SelectObject(mem_dc, old_bm);
                DeleteObject(hbm);
            }

            DeleteDC(mem_dc);
            EndPaint(hwnd, &ps);
        }
    }
}

unsafe fn draw_text(
    hdc: windows_sys::Win32::Graphics::Gdi::HDC,
    font: HFONT,
    color: u32,
    text: &str,
    rect: RectF,
    flags: u32,
) {
    let wide: Vec<u16> = OsStr::new(text).encode_wide().collect();
    let mut rc = rect.to_gdi_rect();
    unsafe {
        let old = SelectObject(hdc, font);
        SetTextColor(hdc, color);
        DrawTextW(hdc, wide.as_ptr(), wide.len() as i32, &mut rc, flags);
        SelectObject(hdc, old);
    }
}

const fn opaque(c: [u8; 3]) -> [u8; 4] {
    [c[0], c[1], c[2], 255]
}

fn draw_toggle(canvas: &mut Canvas<'_>, r: RectF, progress: f32, scale: f32) {
    let p = progress.clamp(0.0, 1.0);
    let bg = lerp_rgb(BG_TOGGLER_OFF, ACCENT_CYAN, p);
    canvas.draw_rounded_box(r, r.h * 0.5, Some(bg), None);

    let pad = 3.0 * scale;
    let knob_r = (r.h - pad * 2.0) * 0.5;
    let cy = r.y + r.h * 0.5;
    let left_cx = r.x + pad + knob_r;
    let right_cx = r.x + r.w - pad - knob_r;
    let cx = left_cx + (right_cx - left_cx) * p;
    canvas.fill_circle(cx, cy, knob_r, COLOR_WHITE);
}

fn draw_mode_btn(canvas: &mut Canvas<'_>, r: RectF, active_p: f32, hovered: bool, scale: f32) {
    let p = active_p.clamp(0.0, 1.0);
    let fill = (p > 0.004).then(|| lerp_rgb(BG_CARD, ACCENT_CYAN, p));
    let border = (p < 0.996).then(|| {
        let mut base = if hovered {
            ACCENT_CYAN_SOFT
        } else {
            opaque(BORDER_BTN)
        };
        base[3] = (base[3] as f32 * (1.0 - p)).round() as u8;
        (base, 1.0 * scale)
    });
    canvas.draw_rounded_box(r, 7.0 * scale, fill, border);
}

/// Software SDF renderer siêu nhẹ vẽ trực tiếp lên 32-bit BGRA DIB (anti-aliased 1px mượt mà,
/// không cần nạp `gdiplus.dll` hay bất kỳ thư viện đồ họa ngoài nào).
struct Canvas<'a> {
    pixels: &'a mut [u8],
    w: usize,
    h: usize,
}

impl<'a> Canvas<'a> {
    fn clear(&mut self, rgb: [u8; 3]) {
        for px in self.pixels.chunks_exact_mut(4) {
            px[0] = rgb[2];
            px[1] = rgb[1];
            px[2] = rgb[0];
            px[3] = 255;
        }
    }

    #[inline]
    fn blend_px(&mut self, x: usize, y: usize, r: u8, g: u8, b: u8, alpha: f32) {
        if alpha <= 0.002 {
            return;
        }
        let idx = (y * self.w + x) * 4;
        if alpha >= 0.998 {
            self.pixels[idx] = b;
            self.pixels[idx + 1] = g;
            self.pixels[idx + 2] = r;
            self.pixels[idx + 3] = 255;
        } else {
            let inv = 1.0 - alpha;
            self.pixels[idx] = (b as f32 * alpha + self.pixels[idx] as f32 * inv) as u8;
            self.pixels[idx + 1] = (g as f32 * alpha + self.pixels[idx + 1] as f32 * inv) as u8;
            self.pixels[idx + 2] = (r as f32 * alpha + self.pixels[idx + 2] as f32 * inv) as u8;
            self.pixels[idx + 3] = 255;
        }
    }

    fn blit_rgba_nearest(&mut self, rect: RectF, src: &[u8], src_w: usize, src_h: usize) {
        if src.len() < src_w * src_h * 4 || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        let x0 = (rect.x.floor() as i32).max(0) as usize;
        let y0 = (rect.y.floor() as i32).max(0) as usize;
        let x1 = ((rect.x + rect.w).ceil() as i32).min(self.w as i32) as usize;
        let y1 = ((rect.y + rect.h).ceil() as i32).min(self.h as i32) as usize;

        for y in y0..y1 {
            let sy = ((((y as f32 + 0.5) - rect.y) / rect.h) * src_h as f32) as usize;
            let sy = sy.min(src_h - 1);
            for x in x0..x1 {
                let sx = ((((x as f32 + 0.5) - rect.x) / rect.w) * src_w as f32) as usize;
                let sx = sx.min(src_w - 1);
                let s_idx = (sy * src_w + sx) * 4;
                self.blend_px(
                    x,
                    y,
                    src[s_idx],
                    src[s_idx + 1],
                    src[s_idx + 2],
                    src[s_idx + 3] as f32 / 255.0,
                );
            }
        }
    }

    fn draw_rounded_box(
        &mut self,
        rect: RectF,
        radius: f32,
        fill: Option<[u8; 3]>,
        border: Option<([u8; 4], f32)>,
    ) {
        let x0 = (rect.x.floor() as i32 - 1).max(0) as usize;
        let y0 = (rect.y.floor() as i32 - 1).max(0) as usize;
        let x1 = ((rect.x + rect.w).ceil() as i32 + 1).min(self.w as i32) as usize;
        let y1 = ((rect.y + rect.h).ceil() as i32 + 1).min(self.h as i32) as usize;

        let cx = rect.x + rect.w * 0.5;
        let cy = rect.y + rect.h * 0.5;
        let hx = rect.w * 0.5;
        let hy = rect.h * 0.5;
        let r = radius.min(hx).min(hy);

        for y in y0..y1 {
            let py = y as f32 + 0.5;
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                let dist = sd_rounded_box(px - cx, py - cy, hx, hy, r);

                if let Some(fc) = fill {
                    let cov = (0.5 - dist).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        self.blend_px(x, y, fc[0], fc[1], fc[2], cov);
                    }
                }
                if let Some((bc, bw)) = border {
                    let outer = (0.5 - dist).clamp(0.0, 1.0);
                    let inner = (0.5 - (dist + bw)).clamp(0.0, 1.0);
                    let ring = (outer - inner).clamp(0.0, 1.0) * (bc[3] as f32 / 255.0);
                    if ring > 0.0 {
                        self.blend_px(x, y, bc[0], bc[1], bc[2], ring);
                    }
                }
            }
        }
    }

    fn fill_circle(&mut self, cx: f32, cy: f32, radius: f32, rgb: [u8; 3]) {
        let x0 = ((cx - radius).floor() as i32 - 1).max(0) as usize;
        let y0 = ((cy - radius).floor() as i32 - 1).max(0) as usize;
        let x1 = ((cx + radius).ceil() as i32 + 1).min(self.w as i32) as usize;
        let y1 = ((cy + radius).ceil() as i32 + 1).min(self.h as i32) as usize;

        for y in y0..y1 {
            let dy = (y as f32 + 0.5) - cy;
            for x in x0..x1 {
                let dx = (x as f32 + 0.5) - cx;
                let dist = (dx * dx + dy * dy).sqrt() - radius;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, rgb[0], rgb[1], rgb[2], cov);
                }
            }
        }
    }
}

#[inline]
fn sd_rounded_box(px: f32, py: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = px.abs() - hx + r;
    let qy = py.abs() - hy + r;
    let out = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let inside = qx.max(qy).min(0.0);
    out + inside - r
}

fn lparam_xy(lparam: LPARAM) -> (f32, f32) {
    let x = (lparam & 0xFFFF) as i16 as f32;
    let y = ((lparam >> 16) & 0xFFFF) as i16 as f32;
    (x, y)
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            with_controller(|ctrl| ctrl.paint(hwnd));
            0
        }
        WM_MOUSEMOVE => {
            let (mx, my) = lparam_xy(lparam);
            let dpi = unsafe { GetDpiForWindow(hwnd).max(96) };
            let scale = dpi as f32 / 96.0;
            with_controller(|ctrl| {
                if !ctrl.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    unsafe { TrackMouseEvent(&mut tme) };
                    ctrl.tracking_mouse = true;
                }
                let hk = ctrl.hotkey_display();
                let hit = Layout::compute(scale, &hk).hit_test(mx, my);
                if ctrl.hovered != hit {
                    ctrl.hovered = hit;
                    ctrl.repaint();
                }
            });
            0
        }
        WM_MOUSELEAVE => {
            with_controller(|ctrl| {
                ctrl.tracking_mouse = false;
                if ctrl.hovered.take().is_some() {
                    ctrl.repaint();
                }
            });
            0
        }
        WM_SETCURSOR => {
            let hit_client = (lparam & 0xFFFF) as u16 == 1; // HTCLIENT
            if hit_client {
                let over_ctrl = with_controller(|ctrl| ctrl.hovered.is_some()).unwrap_or(false);
                let cursor = if over_ctrl { IDC_HAND } else { IDC_ARROW };
                unsafe { SetCursor(LoadCursorW(ptr::null_mut(), cursor)) };
                return 1;
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_LBUTTONUP => {
            let (mx, my) = lparam_xy(lparam);
            let dpi = unsafe { GetDpiForWindow(hwnd).max(96) };
            let scale = dpi as f32 / 96.0;
            let should_hide = with_controller(|ctrl| {
                let hk = ctrl.hotkey_display();
                if let Some(hit) = Layout::compute(scale, &hk).hit_test(mx, my) {
                    ctrl.on_click(hit)
                } else {
                    false
                }
            })
            .unwrap_or(false);
            if should_hide {
                hide_settings_window();
            }
            0
        }
        WM_DPICHANGED => {
            let suggested = unsafe { &*(lparam as *const RECT) };
            unsafe {
                SetWindowPos(
                    hwnd,
                    ptr::null_mut(),
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            with_controller(|ctrl| ctrl.repaint());
            0
        }
        WM_TIMER => {
            if wparam == ANIM_TIMER_ID {
                with_controller(|ctrl| ctrl.step_animations());
            }
            0
        }
        WM_CLOSE => {
            hide_settings_window();
            0
        }
        WM_DESTROY => {
            with_controller(|ctrl| {
                ctrl.stop_anim_timer();
                ctrl.snap_all_animations();
                ctrl.cancel_recording_if_needed();
                ctrl.settings_hwnd = ptr::null_mut();
                ctrl.hovered = None;
                ctrl.tracking_mouse = false;
                ctrl.fonts = None;
            });
            trim_working_set();
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_rgb_endpoints_and_midpoint() {
        assert_eq!(lerp_rgb([0, 0, 0], [100, 200, 50], 0.0), [0, 0, 0]);
        assert_eq!(lerp_rgb([0, 0, 0], [100, 200, 50], 1.0), [100, 200, 50]);
        assert_eq!(lerp_rgb([0, 0, 0], [100, 200, 50], 0.5), [50, 100, 25]);
        assert_eq!(lerp_rgb([10, 20, 30], [100, 200, 50], -0.5), [10, 20, 30]);
        assert_eq!(lerp_rgb([10, 20, 30], [100, 200, 50], 1.5), [100, 200, 50]);
    }

    #[test]
    fn toggle_anim_snap_without_animation() {
        let mut anim = ToggleAnim::new(false);
        assert!(!anim.set_target(true, false));
        assert_eq!(anim.current, 1.0);
        assert!(anim.start.is_none());
    }

    #[test]
    fn toggle_anim_progress_and_reverse_midflight() {
        let mut anim = ToggleAnim::new(false);
        assert!(anim.set_target(true, true));
        let start = anim.start.expect("start timestamp should be set");

        // Halfway through 180ms should be between 0 and 1 (ease-out > 0.5).
        assert!(anim.step(start + TOGGLE_ANIM_DURATION / 2));
        let mid = anim.current;
        assert!(mid > 0.5 && mid < 1.0);

        // Reversing mid-flight starts from current value without jumping.
        assert!(anim.set_target(false, true));
        assert!((anim.from - mid).abs() < f32::EPSILON);

        let rev_start = anim.start.expect("reverse start timestamp should be set");
        assert!(!anim.step(rev_start + TOGGLE_ANIM_DURATION));
        assert_eq!(anim.current, 0.0);
        assert!(anim.start.is_none());
    }

    #[test]
    fn branding_and_build_date_format() {
        assert_eq!(WINDOW_TITLE, "Bộ gõ vnicrab");
        assert_eq!(APP_DISPLAY_NAME, "vnicrab");
        assert_eq!(WEBSITE_URL, "https://github.com/andyzzz2026/vnicrab/");
        assert_eq!(BUILD_DATE.len(), 10);
        let bytes = BUILD_DATE.as_bytes();
        assert_eq!(bytes[4], b'-');
        assert_eq!(bytes[7], b'-');
        for (i, &b) in bytes.iter().enumerate() {
            if i != 4 && i != 7 {
                assert!(b.is_ascii_digit(), "invalid date char at index {i}: {BUILD_DATE}");
            }
        }
    }
}
