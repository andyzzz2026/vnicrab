use crate::config::InputMode;
use crate::icons::{APP_ICON_SIZE, ICON_SIZE, app_icon_rgba, render_badge_rgba};
use crate::state::AppEvent;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{
    BI_BITFIELDS, BITMAPV5HEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject,
    GetDC, ReleaseDC,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CheckMenuRadioItem, CreateIconIndirect, CreatePopupMenu, DestroyIcon, DestroyMenu,
    GetCursorPos, HICON, ICONINFO, MF_BYCOMMAND, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    PostMessageW, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenuEx, WM_APP, WM_NULL,
};

pub const WM_TRAY_ICON: u32 = WM_APP + 1;
const TRAY_UID: u32 = 1;

const IDM_VN: u32 = 1001;
const IDM_TELEX: u32 = 1002;
const IDM_VNI: u32 = 1003;
const IDM_OPEN: u32 = 1004;
const IDM_QUIT: u32 = 1005;

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

/// Tạo Win32 `HICON` 32-bit có kênh alpha từ buffer RGBA (để dùng cho System Tray và Titlebar).
pub fn create_hicon_from_rgba(rgba: &[u8], width: u32, height: u32) -> Option<HICON> {
    if rgba.len() < (width * height * 4) as usize {
        return None;
    }

    unsafe {
        let mut bi: BITMAPV5HEADER = std::mem::zeroed();
        bi.bV5Size = std::mem::size_of::<BITMAPV5HEADER>() as u32;
        bi.bV5Width = width as i32;
        bi.bV5Height = -(height as i32); // top-down DIB
        bi.bV5Planes = 1;
        bi.bV5BitCount = 32;
        bi.bV5Compression = BI_BITFIELDS;
        bi.bV5RedMask = 0x00FF_0000;
        bi.bV5GreenMask = 0x0000_FF00;
        bi.bV5BlueMask = 0x0000_00FF;
        bi.bV5AlphaMask = 0xFF00_0000;

        let hdc = GetDC(ptr::null_mut());
        let mut bits: *mut std::ffi::c_void = ptr::null_mut();
        let hbm_color = CreateDIBSection(
            hdc,
            &bi as *const BITMAPV5HEADER as *const _,
            DIB_RGB_COLORS,
            &mut bits,
            ptr::null_mut(),
            0,
        );
        ReleaseDC(ptr::null_mut(), hdc);

        if hbm_color.is_null() || bits.is_null() {
            if !hbm_color.is_null() {
                DeleteObject(hbm_color);
            }
            return None;
        }

        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (width * height * 4) as usize);
        for (src_px, dst_px) in rgba.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
            dst_px[0] = src_px[2]; // B
            dst_px[1] = src_px[1]; // G
            dst_px[2] = src_px[0]; // R
            dst_px[3] = src_px[3]; // A
        }

        let hbm_mask = CreateBitmap(width as i32, height as i32, 1, 1, ptr::null());
        if hbm_mask.is_null() {
            DeleteObject(hbm_color);
            return None;
        }

        let icon_info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let hicon = CreateIconIndirect(&icon_info);
        DeleteObject(hbm_color);
        DeleteObject(hbm_mask);

        if hicon.is_null() { None } else { Some(hicon) }
    }
}

pub struct TrayController {
    hwnd: HWND,
    icon_vn: HICON,
    icon_en: HICON,
    icon_app: HICON,
}

impl TrayController {
    pub fn new(hwnd: HWND, enabled: bool, mode: InputMode) -> Result<Self, String> {
        let icon_vn = create_hicon_from_rgba(&render_badge_rgba(true), ICON_SIZE, ICON_SIZE)
            .ok_or_else(|| "Không tạo được icon V".to_string())?;
        let icon_en = create_hicon_from_rgba(&render_badge_rgba(false), ICON_SIZE, ICON_SIZE)
            .ok_or_else(|| {
                unsafe { DestroyIcon(icon_vn) };
                "Không tạo được icon E".to_string()
            })?;
        let icon_app = create_hicon_from_rgba(app_icon_rgba(), APP_ICON_SIZE, APP_ICON_SIZE)
            .ok_or_else(|| {
                unsafe {
                    DestroyIcon(icon_vn);
                    DestroyIcon(icon_en);
                }
                "Không tạo được icon ứng dụng".to_string()
            })?;

        let ctrl = Self {
            hwnd,
            icon_vn,
            icon_en,
            icon_app,
        };
        ctrl.add_or_modify(NIM_ADD, enabled, mode, false);
        Ok(ctrl)
    }

    pub fn icon_app(&self) -> HICON {
        self.icon_app
    }

    pub fn sync(&self, enabled: bool, mode: InputMode, dev_paused: bool) {
        self.add_or_modify(NIM_MODIFY, enabled, mode, dev_paused);
    }

    /// Đăng ký lại icon sau khi Windows Explorer khởi động lại (`TaskbarCreated`).
    pub fn restore(&self, enabled: bool, mode: InputMode, dev_paused: bool) {
        self.add_or_modify(NIM_ADD, enabled, mode, dev_paused);
    }

    fn add_or_modify(&self, message: u32, enabled: bool, mode: InputMode, dev_paused: bool) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = TRAY_UID;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY_ICON;
            nid.hIcon = if enabled && !dev_paused {
                self.icon_vn
            } else {
                self.icon_en
            };

            let tip = format_tooltip(enabled, mode, dev_paused);
            let wide: Vec<u16> = OsStr::new(&tip).encode_wide().collect();
            let max_len = nid.szTip.len().saturating_sub(1);
            let copy_len = wide.len().min(max_len);
            nid.szTip[..copy_len].copy_from_slice(&wide[..copy_len]);
            nid.szTip[copy_len] = 0;

            Shell_NotifyIconW(message, &nid);
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
}

/// Hiển thị menu chuột phải của system tray (tách độc lập để tránh giữ borrow của UI controller
/// trong suốt vòng lặp modal `TrackPopupMenuEx`).
pub fn show_context_menu(hwnd: HWND, enabled: bool, mode: InputMode) -> Option<AppEvent> {
    unsafe {
        let hmenu = CreatePopupMenu();
        if hmenu.is_null() {
            return None;
        }

        let label_vn = to_wide_null("Tiếng Việt (V)");
        let label_telex = to_wide_null("Telex");
        let label_vni = to_wide_null("VNI");
        let label_open = to_wide_null("Mở cài đặt");
        let label_quit = to_wide_null("Thoát");

        let vn_flags = MF_STRING | if enabled { MF_CHECKED } else { MF_UNCHECKED };
        AppendMenuW(hmenu, vn_flags, IDM_VN as usize, label_vn.as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, IDM_TELEX as usize, label_telex.as_ptr());
        AppendMenuW(hmenu, MF_STRING, IDM_VNI as usize, label_vni.as_ptr());
        CheckMenuRadioItem(
            hmenu,
            IDM_TELEX,
            IDM_VNI,
            if mode == InputMode::Telex {
                IDM_TELEX
            } else {
                IDM_VNI
            },
            MF_BYCOMMAND,
        );
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, IDM_OPEN as usize, label_open.as_ptr());
        AppendMenuW(hmenu, MF_STRING, IDM_QUIT as usize, label_quit.as_ptr());

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);

        let cmd = TrackPopupMenuEx(
            hmenu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            pt.x,
            pt.y,
            hwnd,
            ptr::null(),
        ) as u32;

        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(hmenu);

        match cmd {
            IDM_VN => Some(AppEvent::ToggleEnabled),
            IDM_TELEX => Some(AppEvent::SetMode(InputMode::Telex)),
            IDM_VNI => Some(AppEvent::SetMode(InputMode::Vni)),
            IDM_OPEN => Some(AppEvent::ShowWindow),
            IDM_QUIT => Some(AppEvent::Quit),
            _ => None,
        }
    }
}

impl Drop for TrayController {
    fn drop(&mut self) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = TRAY_UID;
            Shell_NotifyIconW(NIM_DELETE, &nid);

            if !self.icon_vn.is_null() {
                DestroyIcon(self.icon_vn);
            }
            if !self.icon_en.is_null() {
                DestroyIcon(self.icon_en);
            }
            if !self.icon_app.is_null() {
                DestroyIcon(self.icon_app);
            }
        }
    }
}

fn format_tooltip(enabled: bool, _mode: InputMode, dev_paused: bool) -> String {
    if enabled && !dev_paused {
        "Bộ gõ vnicrab - bật".to_string()
    } else {
        "Bộ gõ vnicrab - tắt".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_reflects_enabled_and_dev_paused_state() {
        assert_eq!(
            format_tooltip(true, InputMode::Telex, false),
            "Bộ gõ vnicrab - bật"
        );
        assert_eq!(
            format_tooltip(true, InputMode::Vni, false),
            "Bộ gõ vnicrab - bật"
        );
        assert_eq!(
            format_tooltip(false, InputMode::Telex, false),
            "Bộ gõ vnicrab - tắt"
        );
        assert_eq!(
            format_tooltip(true, InputMode::Telex, true),
            "Bộ gõ vnicrab - tắt"
        );
    }
}
