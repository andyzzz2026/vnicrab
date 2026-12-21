use crate::config::{HotkeyConfig, is_dev_app_name};
use crate::engine::{EditAction, Engine};
use crate::state::{AppEvent, SharedState};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, FALSE, GetLastError, HANDLE, HWND, LPARAM, LRESULT,
    WAIT_OBJECT_0, WPARAM,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, GetCurrentThreadId, OpenEventW, OpenProcess,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, SetEvent,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, SendInput, VK_ADD, VK_BACK, VK_CAPITAL, VK_CONTROL, VK_DECIMAL, VK_DELETE,
    VK_DIVIDE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LSHIFT,
    VK_LWIN, VK_MENU, VK_MULTIPLY, VK_NEXT, VK_NUMPAD0, VK_NUMPAD9, VK_OEM_1, VK_OEM_2, VK_OEM_3,
    VK_OEM_4, VK_OEM_5, VK_OEM_6, VK_OEM_7, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PERIOD, VK_OEM_PLUS,
    VK_PRIOR, VK_RCONTROL, VK_RIGHT, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT, VK_SPACE, VK_SUBTRACT,
    VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetWindowThreadProcessId, HHOOK,
    KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW,
    PostThreadMessageW, QS_ALLINPUT, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_QUIT,
    WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

const MUTEX_NAME: &str = r"Local\VniCrabSingleInstance";
const SHOW_EVENT_NAME: &str = r"Local\VniCrabShowWindowEvent";

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

pub struct SingleInstanceGuard {
    mutex: HANDLE,
    show_event: HANDLE,
}

unsafe impl Send for SingleInstanceGuard {}
unsafe impl Sync for SingleInstanceGuard {}

impl SingleInstanceGuard {
    pub fn show_event_handle(&self) -> isize {
        self.show_event as isize
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.show_event.is_null() {
                CloseHandle(self.show_event);
            }
            if !self.mutex.is_null() {
                CloseHandle(self.mutex);
            }
        }
    }
}

/// Khóa Single Instance bằng Named Mutex + Named Auto-Reset Event.
/// - Nếu đã có instance đang chạy và lần mở mới không truyền `--minimized`,
///   báo cho instance cũ hiện lại cửa sổ cài đặt rồi trả `None`.
pub fn acquire_single_instance(start_minimized: bool) -> Option<SingleInstanceGuard> {
    let mutex_name = to_wide_null(MUTEX_NAME);
    let event_name = to_wide_null(SHOW_EVENT_NAME);

    let mutex = unsafe { CreateMutexW(std::ptr::null(), FALSE, mutex_name.as_ptr()) };
    if mutex.is_null() {
        return None;
    }

    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if !start_minimized {
            let evt = unsafe { OpenEventW(EVENT_MODIFY_STATE, FALSE, event_name.as_ptr()) };
            if !evt.is_null() {
                unsafe {
                    SetEvent(evt);
                    CloseHandle(evt);
                }
            }
        }
        unsafe {
            CloseHandle(mutex);
        }
        return None;
    }

    let show_event = unsafe { CreateEventW(std::ptr::null(), FALSE, FALSE, event_name.as_ptr()) };
    Some(SingleInstanceGuard { mutex, show_event })
}

struct HookContext {
    state: SharedState,
    engine: Mutex<Engine>,
    last_hwnd: Mutex<(isize, bool)>,
    swallowed_vk: Mutex<Option<u32>>,
}

static HOOK_CTX: OnceLock<HookContext> = OnceLock::new();

pub struct HookHandle {
    thread_id: u32,
    join: Option<JoinHandle<()>>,
}

impl HookHandle {
    pub fn shutdown(mut self) {
        if self.thread_id != 0 {
            unsafe {
                PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0);
            }
        }
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

pub fn spawn_hook_thread(state: SharedState, show_event_raw: isize) -> HookHandle {
    let initial_mode = state.mode();
    let _ = HOOK_CTX.set(HookContext {
        state,
        engine: Mutex::new(Engine::new(initial_mode)),
        last_hwnd: Mutex::new((0, false)),
        swallowed_vk: Mutex::new(None),
    });

    let (tid_tx, tid_rx) = std::sync::mpsc::channel::<u32>();

    let join = thread::spawn(move || {
        let tid = unsafe { GetCurrentThreadId() };
        let _ = tid_tx.send(tid);

        let hmod = unsafe { GetModuleHandleW(std::ptr::null()) };
        let kb_hook: HHOOK =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hmod, 0) };
        let mouse_hook: HHOOK =
            unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0) };

        let show_event = show_event_raw as HANDLE;
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        let mut running = true;

        while running {
            let wait_res = if !show_event.is_null() {
                let handles = [show_event];
                unsafe {
                    MsgWaitForMultipleObjects(1, handles.as_ptr(), FALSE, u32::MAX, QS_ALLINPUT)
                }
            } else {
                unsafe {
                    MsgWaitForMultipleObjects(0, std::ptr::null(), FALSE, u32::MAX, QS_ALLINPUT)
                }
            };

            if !show_event.is_null()
                && wait_res == WAIT_OBJECT_0
                && let Some(ctx) = HOOK_CTX.get()
            {
                ctx.state.emit(AppEvent::ShowWindow);
            }

            while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
                if msg.message == WM_QUIT {
                    running = false;
                    break;
                }
                unsafe {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }

        unsafe {
            if !kb_hook.is_null() {
                UnhookWindowsHookEx(kb_hook);
            }
            if !mouse_hook.is_null() {
                UnhookWindowsHookEx(mouse_hook);
            }
        }
    });

    let thread_id = tid_rx.recv().unwrap_or(0);
    HookHandle {
        thread_id,
        join: Some(join),
    }
}

fn is_key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

fn is_caps_lock_on() -> bool {
    unsafe { (GetKeyState(VK_CAPITAL as i32) & 1) != 0 }
}

fn is_modifier_vk(vk: u32) -> bool {
    matches!(
        vk as u16,
        VK_CONTROL
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_MENU
            | VK_LMENU
            | VK_RMENU
            | VK_SHIFT
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_LWIN
            | VK_RWIN
    )
}

fn is_dev_app_foreground(ctx: &HookContext) -> bool {
    let hwnd: HWND = unsafe { GetForegroundWindow() };
    let hwnd_key = hwnd as isize;
    if hwnd_key == 0 {
        return false;
    }

    if let Ok(cache) = ctx.last_hwnd.lock()
        && cache.0 == hwnd_key
    {
        return cache.1;
    }

    let is_dev = query_process_exe_name(hwnd)
        .map(|name| is_dev_app_name(&name))
        .unwrap_or(false);

    if let Ok(mut cache) = ctx.last_hwnd.lock()
        && cache.0 != hwnd_key
    {
        // Đổi cửa sổ → reset bộ đệm để không lẫn từ giữa 2 ứng dụng.
        if let Ok(mut engine) = ctx.engine.try_lock() {
            engine.reset();
        }
        *cache = (hwnd_key, is_dev);
    }

    is_dev
}

fn query_process_exe_name(hwnd: HWND) -> Option<String> {
    let mut pid: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    if pid == 0 {
        return None;
    }
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid) };
    if process.is_null() {
        return None;
    }

    let mut buf = [0u16; 512];
    let mut len = buf.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len)
    };
    unsafe {
        CloseHandle(process);
    }
    if ok == 0 || len == 0 {
        return None;
    }

    let path_str = String::from_utf16_lossy(&buf[..len as usize]);
    Path::new(&path_str)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
}

fn vk_to_ascii(vk: u32, shift: bool, caps: bool) -> Option<char> {
    match vk as u16 {
        0x41..=0x5A => {
            let base = (vk as u8 - 0x41) + b'a';
            let upper = shift ^ caps;
            Some(if upper {
                (base as char).to_ascii_uppercase()
            } else {
                base as char
            })
        }
        0x30..=0x39 => {
            if shift {
                // Shift + 0..9 tạo ký hiệu !@#$%^&*() → không phải số VNI, trả ký hiệu như delimiter.
                let syms = [')', '!', '@', '#', '$', '%', '^', '&', '*', '('];
                Some(syms[(vk - 0x30) as usize])
            } else {
                Some((vk as u8) as char)
            }
        }
        VK_OEM_PERIOD => Some(if shift { '>' } else { '.' }),
        VK_OEM_COMMA => Some(if shift { '<' } else { ',' }),
        VK_OEM_MINUS => Some(if shift { '_' } else { '-' }),
        VK_OEM_PLUS => Some(if shift { '+' } else { '=' }),
        VK_OEM_1 => Some(if shift { ':' } else { ';' }),
        VK_OEM_2 => Some(if shift { '?' } else { '/' }),
        VK_OEM_3 => Some(if shift { '~' } else { '`' }),
        VK_OEM_4 => Some(if shift { '{' } else { '[' }),
        VK_OEM_5 => Some(if shift { '|' } else { '\\' }),
        VK_OEM_6 => Some(if shift { '}' } else { ']' }),
        VK_OEM_7 => Some(if shift { '"' } else { '\'' }),
        _ => None,
    }
}

fn make_vk_input(vk: u16, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn make_unicode_input(code_unit: u16, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: code_unit,
                dwFlags: if key_up {
                    KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
                } else {
                    KEYEVENTF_UNICODE
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Gửi `EditAction` trong **1 lần gọi `SendInput`** để đảm bảo thứ tự nguyên tử.
fn send_edit(edit: &EditAction, trailing_vk: Option<u16>, trailing_char: Option<char>) {
    let utf16_len = edit.insert.encode_utf16().count();
    let extra = usize::from(trailing_vk.is_some()) + usize::from(trailing_char.is_some());
    let mut inputs: Vec<INPUT> = Vec::with_capacity((edit.backspaces + utf16_len + extra) * 2);

    for _ in 0..edit.backspaces {
        inputs.push(make_vk_input(VK_BACK, false));
        inputs.push(make_vk_input(VK_BACK, true));
    }
    for unit in edit.insert.encode_utf16() {
        inputs.push(make_unicode_input(unit, false));
        inputs.push(make_unicode_input(unit, true));
    }
    if let Some(vk) = trailing_vk {
        inputs.push(make_vk_input(vk, false));
        inputs.push(make_vk_input(vk, true));
    }
    if let Some(ch) = trailing_char {
        for unit in ch.encode_utf16(&mut [0u16; 2]).iter().copied() {
            inputs.push(make_unicode_input(unit, false));
            inputs.push(make_unicode_input(unit, true));
        }
    }

    if !inputs.is_empty() {
        unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            );
        }
    }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        if matches!(msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN)
            && let Some(ctx) = HOOK_CTX.get()
            && let Ok(mut engine) = ctx.engine.try_lock()
        {
            engine.reset();
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
    // Bắt buộc bỏ qua phím do chính SendInput phát ra để tránh vòng lặp vô hạn.
    if (kb.flags & LLKHF_INJECTED) != 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let Some(ctx) = HOOK_CTX.get() else {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    };

    let msg = wparam as u32;
    let is_keydown = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    let is_keyup = msg == WM_KEYUP || msg == WM_SYSKEYUP;
    let vk = kb.vkCode;

    if is_keyup {
        if let Ok(mut sw) = ctx.swallowed_vk.try_lock()
            && *sw == Some(vk)
        {
            *sw = None;
            return 1;
        }
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    if !is_keydown {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let ctrl = is_key_down(VK_CONTROL as i32);
    let alt = is_key_down(VK_MENU as i32);
    let shift = is_key_down(VK_SHIFT as i32);
    let win = is_key_down(VK_LWIN as i32) || is_key_down(VK_RWIN as i32);

    // 1. Chế độ ghi phím chuyển nhanh mới trong UI.
    if ctx.state.is_recording_hotkey() {
        if is_modifier_vk(vk) {
            return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
        }
        if vk as u16 == VK_ESCAPE {
            ctx.state.set_recording_hotkey(false);
            ctx.state.emit(AppEvent::HotkeyCancel);
        } else if ctrl || alt || shift {
            let hk = HotkeyConfig {
                ctrl,
                alt,
                shift,
                vk_code: vk,
            };
            ctx.state.set_hotkey(hk);
            ctx.state.set_recording_hotkey(false);
            ctx.state.emit(AppEvent::HotkeyRecorded(hk));
        }
        if let Ok(mut sw) = ctx.swallowed_vk.try_lock() {
            *sw = Some(vk);
        }
        return 1;
    }

    // 2. Kiểm tra phím chuyển nhanh (trước nhánh bỏ qua Ctrl/Alt/Win!).
    if ctx.state.hotkey().matches(ctrl, alt, shift, vk) {
        let next = ctx.state.toggle_enabled();
        if let Ok(mut engine) = ctx.engine.try_lock() {
            engine.reset();
        }
        ctx.state.emit(AppEvent::EnabledChanged(next));
        if let Ok(mut sw) = ctx.swallowed_vk.try_lock() {
            *sw = Some(vk);
        }
        return 1;
    }

    // 3. Nếu đang tắt bộ gõ hoặc ở trong Terminal/IDE (khi bật tùy chọn tự tắt) → bỏ qua.
    if !ctx.state.is_enabled() {
        if let Ok(mut engine) = ctx.engine.try_lock() {
            engine.reset();
        }
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let is_dev = if ctx.state.auto_disable_dev_apps() {
        is_dev_app_foreground(ctx)
    } else {
        // Vẫn kiểm tra đổi cửa sổ để reset bộ đệm an toàn.
        let hwnd = unsafe { GetForegroundWindow() } as isize;
        if let Ok(mut cache) = ctx.last_hwnd.try_lock()
            && cache.0 != hwnd
        {
            if let Ok(mut engine) = ctx.engine.try_lock() {
                engine.reset();
            }
            cache.0 = hwnd;
        }
        false
    };
    if is_dev {
        if let Ok(mut engine) = ctx.engine.try_lock() {
            engine.reset();
        }
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    // 4. Đang giữ Ctrl / Alt / Win → reset bộ đệm và cho phím đi qua bình thường.
    if ctrl || alt || win {
        if let Ok(mut engine) = ctx.engine.try_lock() {
            engine.reset();
        }
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    // Bỏ qua các phím modifier đơn lẻ để không làm gián đoạn từ đang gõ.
    if is_modifier_vk(vk) || vk as u16 == VK_CAPITAL {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let current_mode = ctx.state.mode();
    let Ok(mut engine) = ctx.engine.try_lock() else {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    };
    engine.set_mode(current_mode);

    // 5. Xử lý phím điều hướng & Backspace.
    match vk as u16 {
        VK_BACK => {
            engine.backspace();
            return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
        }
        VK_SPACE | VK_TAB | 0x0D /* VK_RETURN */ => {
            if let Some(edit) = engine.commit() {
                drop(engine);
                send_edit(&edit, Some(vk as u16), None);
                return 1;
            }
            return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
        }
        VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT
        | VK_ESCAPE | VK_DELETE => {
            engine.reset();
            return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
        }
        v if (VK_NUMPAD0..=VK_NUMPAD9).contains(&v)
            || matches!(
                v,
                VK_MULTIPLY | VK_ADD | VK_SUBTRACT | VK_DECIMAL | VK_DIVIDE
            ) =>
        {
            if let Some(edit) = engine.commit() {
                drop(engine);
                send_edit(&edit, Some(v), None);
                return 1;
            }
            return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
        }
        _ => {}
    }

    // 6. Chuyển vkCode → ký tự ASCII và đưa qua Engine.
    let Some(ch) = vk_to_ascii(vk, shift, is_caps_lock_on()) else {
        engine.reset();
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    };

    let is_delim = match current_mode {
        crate::config::InputMode::Telex => !ch.is_ascii_alphabetic(),
        crate::config::InputMode::Vni => !ch.is_ascii_alphabetic() && !matches!(ch, '1'..='9'),
    };

    if let Some(edit) = engine.process_char(ch) {
        drop(engine);
        if is_delim {
            send_edit(&edit, None, Some(ch));
        } else {
            send_edit(&edit, None, None);
        }
        return 1;
    }

    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}
