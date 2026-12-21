#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use vnicrab::config;
use vnicrab::engine;
mod hook;
mod icons;
mod startup;
mod state;
mod tray;
mod ui;

use config::AppConfig;
use state::{AppEvent, SharedState, WM_APP_EVENT};
use std::cell::RefCell;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver};
use tray::{TrayController, WM_TRAY_ICON};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, MSG,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, TranslateMessage, WM_CONTEXTMENU,
    WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW, WS_POPUP,
};

const TRAY_HOST_CLASS: &str = "VniCrabTrayHostClass";
const WM_POWERBROADCAST: u32 = 0x0218;
const PBT_APMRESUMESUSPEND: WPARAM = 0x0007;
const PBT_APMRESUMEAUTOMATIC: WPARAM = 0x0012;

static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static EVENT_RX: RefCell<Option<Receiver<AppEvent>>> = const { RefCell::new(None) };
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn dispatch_app_event(ev: AppEvent) {
    match ev {
        AppEvent::ToggleEnabled => {
            let now_enabled = ui::with_controller(|c| {
                c.handle_toggle_enabled();
                c.enabled()
            })
            .unwrap_or(false);
            if now_enabled {
                hook::request_rehook(HOOK_THREAD_ID.load(Ordering::Relaxed));
            }
        }
        AppEvent::EnabledChanged(val) => {
            ui::with_controller(|c| c.handle_enabled_changed(val));
        }
        AppEvent::DevAppPausedChanged(paused) => {
            ui::with_controller(|c| c.handle_dev_app_paused(paused));
        }
        AppEvent::SetMode(mode) => {
            ui::with_controller(|c| c.handle_set_mode(mode));
        }
        AppEvent::HotkeyRecorded(hk) => {
            ui::with_controller(|c| c.handle_hotkey_recorded(hk));
        }
        AppEvent::HotkeyCancel => {
            ui::with_controller(|c| c.handle_hotkey_cancel());
        }
        AppEvent::ShowWindow => {
            ui::show_settings_window();
        }
        AppEvent::Quit => unsafe {
            PostQuitMessage(0);
        },
    }
}

fn drain_events() {
    let mut pending = Vec::new();
    EVENT_RX.with(|slot| {
        if let Some(rx) = slot.borrow().as_ref() {
            while let Ok(ev) = rx.try_recv() {
                pending.push(ev);
            }
        }
    });
    for ev in pending {
        dispatch_app_event(ev);
    }
}

unsafe extern "system" fn tray_host_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let tb_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
    if tb_msg != 0 && msg == tb_msg {
        ui::with_controller(|c| c.tray().restore(c.enabled(), c.mode(), c.dev_paused()));
        hook::request_rehook(HOOK_THREAD_ID.load(Ordering::Relaxed));
        return 0;
    }

    match msg {
        WM_POWERBROADCAST => {
            if wparam == PBT_APMRESUMEAUTOMATIC || wparam == PBT_APMRESUMESUSPEND {
                hook::request_rehook(HOOK_THREAD_ID.load(Ordering::Relaxed));
            }
            0
        }
        WM_APP_EVENT => {
            drain_events();
            0
        }
        WM_TRAY_ICON => {
            let mouse_msg = (lparam & 0xFFFF) as u32;
            match mouse_msg {
                WM_LBUTTONUP => {
                    dispatch_app_event(AppEvent::ToggleEnabled);
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => {
                    let snapshot = ui::with_controller(|c| (c.tray().hwnd(), c.enabled(), c.mode()));
                    if let Some((tray_hwnd, enabled, mode)) = snapshot
                        && let Some(ev) = tray::show_context_menu(tray_hwnd, enabled, mode)
                    {
                        dispatch_app_event(ev);
                    }
                }
                _ => {}
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn create_tray_host_window() -> Option<HWND> {
    unsafe {
        let hinst = GetModuleHandleW(ptr::null());
        let class_name = to_wide_null(TRAY_HOST_CLASS);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(tray_host_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: ptr::null_mut(),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            ptr::null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        if hwnd.is_null() { None } else { Some(hwnd) }
    }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let start_minimized = std::env::args().any(|arg| arg == "--minimized");

    // Khóa Single Instance bằng Named Mutex + Event để mở lại cửa sổ cài đặt khi bấm mở lần 2.
    let Some(instance_guard) = hook::acquire_single_instance(start_minimized) else {
        return;
    };

    let tb_name = to_wide_null("TaskbarCreated");
    let tb_msg = unsafe { RegisterWindowMessageW(tb_name.as_ptr()) };
    TASKBAR_CREATED_MSG.store(tb_msg, Ordering::Relaxed);

    let mut cfg = AppConfig::load();
    cfg.start_with_windows = startup::is_enabled();

    let (event_tx, event_rx) = mpsc::channel::<AppEvent>();
    let state = SharedState::new(cfg.clone(), event_tx);

    let tray_hwnd = create_tray_host_window().expect("Không thể tạo cửa sổ quản lý system tray");
    state.set_wake_hwnd(tray_hwnd);
    EVENT_RX.with(|slot| {
        *slot.borrow_mut() = Some(event_rx);
    });

    let tray = TrayController::new(tray_hwnd, cfg.enabled, cfg.mode)
        .expect("Không thể khởi tạo biểu tượng system tray");
    ui::init_controller(state.clone(), tray);

    let hook_handle = hook::spawn_hook_thread(state.clone(), instance_guard.show_event_handle());
    HOOK_THREAD_ID.store(hook_handle.thread_id(), Ordering::Relaxed);

    if start_minimized {
        ui::trim_working_set();
    } else {
        ui::show_settings_window();
    }

    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    ui::shutdown_controller();
    EVENT_RX.with(|slot| {
        *slot.borrow_mut() = None;
    });
    unsafe {
        DestroyWindow(tray_hwnd);
    }
    hook_handle.shutdown();
    state.snapshot().save();
    drop(instance_guard);
}
