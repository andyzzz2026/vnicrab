use crate::config::{HotkeyConfig, is_autocomplete_app_name, is_dev_app_name};
use crate::engine::{EditAction, Engine};
use crate::state::{AppEvent, SharedState};
use std::cell::RefCell;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::OnceLock;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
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
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput, ToUnicodeEx, VK_ADD, VK_BACK, VK_CAPITAL,
    VK_CONTROL, VK_DECIMAL, VK_DELETE, VK_DIVIDE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LCONTROL,
    VK_LEFT, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_MULTIPLY, VK_NEXT, VK_NUMPAD0, VK_NUMPAD9,
    VK_OEM_1, VK_OEM_2, VK_OEM_3, VK_OEM_4, VK_OEM_5, VK_OEM_6, VK_OEM_7, VK_OEM_COMMA,
    VK_OEM_MINUS, VK_OEM_PERIOD, VK_OEM_PLUS, VK_PRIOR, VK_RCONTROL, VK_RIGHT, VK_RMENU, VK_RSHIFT,
    VK_RWIN, VK_SHIFT, VK_SPACE, VK_SUBTRACT, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetWindowThreadProcessId, HHOOK,
    KBDLLHOOKSTRUCT, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW,
    PostThreadMessageW, QS_ALLINPUT, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_MBUTTONDOWN,
    WM_QUIT, WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

const MUTEX_NAME: &str = r"Local\VniCrabSingleInstance";
const SHOW_EVENT_NAME: &str = r"Local\VniCrabShowWindowEvent";
const VNICRAB_EXTRA_INFO: usize = 0x564E_4943;
const MOD_RECENT_WINDOW: Duration = Duration::from_millis(250);
pub const WM_APP_REHOOK: u32 = WM_APP + 101;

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

struct HookLocal {
    engine: Engine,
    /// `(hwnd, Option<(is_dev, is_autocomplete)>)` — cache thông tin tiến trình cửa sổ foreground.
    last_hwnd: (isize, Option<(bool, bool)>),
    /// Theo dõi trạng thái tạm tắt do Dev App để đồng bộ icon & tooltip System Tray.
    last_dev_paused: bool,
    /// Theo dõi toàn bộ phím `WM_KEYDOWN` đã nuốt để nuốt đúng `WM_KEYUP` tương ứng (hỗ trợ gõ nhanh/key rollover).
    swallowed_vks: [bool; 256],
    /// Theo dõi modifier nội bộ có thời hạn ngắn để tránh `GetAsyncKeyState` trễ nhịp khi gặp `SendInput` nguyên tử.
    mod_ctrl: bool,
    mod_ctrl_at: Option<Instant>,
    mod_alt: bool,
    mod_alt_at: Option<Instant>,
    mod_shift: bool,
    mod_shift_at: Option<Instant>,
    mod_win: bool,
    mod_win_at: Option<Instant>,
}

impl HookLocal {
    fn new(initial_mode: crate::config::InputMode) -> Self {
        Self {
            engine: Engine::new(initial_mode),
            last_hwnd: (0, None),
            last_dev_paused: false,
            swallowed_vks: [false; 256],
            mod_ctrl: false,
            mod_ctrl_at: None,
            mod_alt: false,
            mod_alt_at: None,
            mod_shift: false,
            mod_shift_at: None,
            mod_win: false,
            mod_win_at: None,
        }
    }

    fn reset_modifiers(&mut self) {
        self.mod_ctrl = false;
        self.mod_ctrl_at = None;
        self.mod_alt = false;
        self.mod_alt_at = None;
        self.mod_shift = false;
        self.mod_shift_at = None;
        self.mod_win = false;
        self.mod_win_at = None;
    }

    fn update_modifier(&mut self, vk: u32, is_down: bool) {
        let now = is_down.then(Instant::now);
        match vk as u16 {
            VK_CONTROL | VK_LCONTROL | VK_RCONTROL => {
                self.mod_ctrl = is_down;
                self.mod_ctrl_at = now;
            }
            VK_MENU | VK_LMENU | VK_RMENU => {
                self.mod_alt = is_down;
                self.mod_alt_at = now;
            }
            VK_SHIFT | VK_LSHIFT | VK_RSHIFT => {
                self.mod_shift = is_down;
                self.mod_shift_at = now;
            }
            VK_LWIN | VK_RWIN => {
                self.mod_win = is_down;
                self.mod_win_at = now;
            }
            _ => {}
        }
    }
}

fn mod_recent(pressed: bool, at: Option<Instant>) -> bool {
    pressed && at.is_some_and(|t| t.elapsed() < MOD_RECENT_WINDOW)
}

thread_local! {
    static HOOK_LOCAL: RefCell<Option<HookLocal>> = const { RefCell::new(None) };
}

static HOOK_STATE: OnceLock<SharedState> = OnceLock::new();

pub struct HookHandle {
    thread_id: u32,
    join: Option<JoinHandle<()>>,
}

impl HookHandle {
    pub fn thread_id(&self) -> u32 {
        self.thread_id
    }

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

/// Yêu cầu thread hook cài lại `WH_KEYBOARD_LL` và `WH_MOUSE_LL` (an toàn sau sleep/wake hoặc khi bật lại từ UI).
pub fn request_rehook(thread_id: u32) {
    if thread_id != 0 {
        unsafe {
            PostThreadMessageW(thread_id, WM_APP_REHOOK, 0, 0);
        }
    }
}

pub fn spawn_hook_thread(state: SharedState, show_event_raw: isize) -> HookHandle {
    let initial_mode = state.mode();
    let _ = HOOK_STATE.set(state);

    let (tid_tx, tid_rx) = std::sync::mpsc::channel::<u32>();

    let join = thread::spawn(move || {
        HOOK_LOCAL.with(|slot| {
            *slot.borrow_mut() = Some(HookLocal::new(initial_mode));
        });

        let tid = unsafe { GetCurrentThreadId() };
        let _ = tid_tx.send(tid);

        let hmod = unsafe { GetModuleHandleW(std::ptr::null()) };
        let mut kb_hook: HHOOK =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hmod, 0) };
        let mut mouse_hook: HHOOK =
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
                && let Some(state) = HOOK_STATE.get()
            {
                state.emit(AppEvent::ShowWindow);
            }

            while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
                if msg.message == WM_QUIT {
                    running = false;
                    break;
                }
                if msg.message == WM_APP_REHOOK {
                    unsafe {
                        if !kb_hook.is_null() {
                            UnhookWindowsHookEx(kb_hook);
                        }
                        if !mouse_hook.is_null() {
                            UnhookWindowsHookEx(mouse_hook);
                        }
                        kb_hook =
                            SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hmod, 0);
                        mouse_hook =
                            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0);
                    }
                    HOOK_LOCAL.with(|slot| {
                        if let Ok(mut guard) = slot.try_borrow_mut()
                            && let Some(local) = guard.as_mut()
                        {
                            local.engine.reset();
                            local.swallowed_vks = [false; 256];
                            local.last_hwnd = (0, None);
                            local.reset_modifiers();
                        }
                    });
                    continue;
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

        HOOK_LOCAL.with(|slot| {
            *slot.borrow_mut() = None;
        });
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

fn query_foreground_flags(local: &mut HookLocal, check_dev: bool) -> (bool, bool) {
    let hwnd: HWND = unsafe { GetForegroundWindow() };
    let hwnd_key = hwnd as isize;
    if hwnd_key == 0 {
        return (false, false);
    }

    if local.last_hwnd.0 == hwnd_key
        && let Some((is_dev, is_ac)) = local.last_hwnd.1
    {
        return (if check_dev { is_dev } else { false }, is_ac);
    }

    if local.last_hwnd.0 != hwnd_key {
        // Đổi cửa sổ → reset bộ đệm để không lẫn từ giữa 2 ứng dụng.
        local.engine.reset();
    }

    let (is_dev, is_ac) = query_process_exe_name(hwnd)
        .map(|name| (is_dev_app_name(&name), is_autocomplete_app_name(&name)))
        .unwrap_or((false, false));

    local.last_hwnd = (hwnd_key, Some((is_dev, is_ac)));
    (if check_dev { is_dev } else { false }, is_ac)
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

fn vk_to_char_layout(vk: u32, scan_code: u32, shift: bool, caps: bool) -> Option<char> {
    let mut key_state = [0u8; 256];
    if shift {
        key_state[VK_SHIFT as usize] = 0x80;
    }
    if caps {
        key_state[VK_CAPITAL as usize] = 0x01;
    }

    let mut buf = [0u16; 4];
    let res = unsafe {
        let fg_hwnd = GetForegroundWindow();
        let fg_tid = if fg_hwnd.is_null() {
            0
        } else {
            GetWindowThreadProcessId(fg_hwnd, std::ptr::null_mut())
        };
        let hkl = GetKeyboardLayout(fg_tid);
        // Flag 0x04: không làm thay đổi trạng thái dead-key của thread.
        ToUnicodeEx(
            vk,
            scan_code,
            key_state.as_ptr(),
            buf.as_mut_ptr(),
            buf.len() as i32,
            0x04,
            hkl,
        )
    };

    if res == 1 && (0x20..=0x7E).contains(&buf[0]) {
        return Some(buf[0] as u8 as char);
    }
    if res < 0 {
        return None;
    }
    vk_to_ascii(vk, shift, caps)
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
                dwExtraInfo: VNICRAB_EXTRA_INFO,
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
                dwExtraInfo: VNICRAB_EXTRA_INFO,
            },
        },
    }
}

/// Gửi `EditAction` trong **1 lần gọi `SendInput`** để đảm bảo thứ tự nguyên tử.
/// Trả về `false` nếu Windows chặn `SendInput` (vd UIPI trên app chạy quyền Admin).
fn send_edit(
    edit: &EditAction,
    trailing_vk: Option<u16>,
    trailing_char: Option<char>,
    fix_autocomplete: bool,
    release_shift: bool,
) -> bool {
    let utf16_len = edit.insert.encode_utf16().count();
    let use_zwnj = fix_autocomplete && edit.backspaces > 0;
    let bs_count = edit.backspaces + usize::from(use_zwnj);
    let extra = usize::from(trailing_vk.is_some())
        + usize::from(trailing_char.is_some())
        + usize::from(use_zwnj);
    let lshift_down = release_shift && edit.backspaces > 0 && is_key_down(VK_LSHIFT as i32);
    let rshift_down = release_shift && edit.backspaces > 0 && is_key_down(VK_RSHIFT as i32);
    let shift_events = (usize::from(lshift_down) + usize::from(rshift_down)) * 2;

    let mut inputs: Vec<INPUT> =
        Vec::with_capacity((bs_count + utf16_len + extra) * 2 + shift_events);

    // Tạm nhả Shift vật lý để tránh gửi `Shift + Backspace` ở các app Electron/Web/editor đặc thù.
    if lshift_down {
        inputs.push(make_vk_input(VK_LSHIFT, true));
    }
    if rshift_down {
        inputs.push(make_vk_input(VK_RSHIFT, true));
    }
    // Chống autocomplete trên thanh địa chỉ trình duyệt / Excel: ghi đè phần gợi ý đang bôi đen bằng ZWNJ rồi xóa luôn.
    if use_zwnj {
        inputs.push(make_unicode_input(0x200C, false));
        inputs.push(make_unicode_input(0x200C, true));
    }
    for _ in 0..bs_count {
        inputs.push(make_vk_input(VK_BACK, false));
        inputs.push(make_vk_input(VK_BACK, true));
    }
    for unit in edit.insert.encode_utf16() {
        inputs.push(make_unicode_input(unit, false));
        inputs.push(make_unicode_input(unit, true));
    }
    if rshift_down {
        inputs.push(make_vk_input(VK_RSHIFT, false));
    }
    if lshift_down {
        inputs.push(make_vk_input(VK_LSHIFT, false));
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

    if inputs.is_empty() {
        return true;
    }

    let sent = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
    sent > 0
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        if matches!(msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
            HOOK_LOCAL.with(|slot| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(local) = guard.as_mut()
                {
                    local.engine.reset();
                }
            });
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
    // Chỉ bỏ qua phím do chính SendInput của VniCrab phát ra để tránh vòng lặp vô hạn,
    // vẫn hỗ trợ RDP, AnyDesk, bàn phím ảo (On-Screen Keyboard / Touch Keyboard).
    if kb.dwExtraInfo == VNICRAB_EXTRA_INFO {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    let Some(state) = HOOK_STATE.get() else {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    };

    let msg = wparam as u32;
    let is_keydown = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    let is_keyup = msg == WM_KEYUP || msg == WM_SYSKEYUP;
    let vk = kb.vkCode;
    let vk_idx = (vk as usize) & 0xFF;

    if is_keyup {
        let swallow = HOOK_LOCAL.with(|slot| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && let Some(local) = guard.as_mut()
            {
                if is_modifier_vk(vk) {
                    local.update_modifier(vk, false);
                }
                if local.swallowed_vks[vk_idx] {
                    local.swallowed_vks[vk_idx] = false;
                    return true;
                }
            }
            false
        });
        if swallow {
            return 1;
        }
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    if !is_keydown {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }

    enum HookDecision {
        PassThrough,
        Swallow,
        SendEdit {
            edit: EditAction,
            trailing_vk: Option<u16>,
            trailing_char: Option<char>,
            fix_autocomplete: bool,
            release_shift: bool,
        },
    }

    let decision = HOOK_LOCAL.with(|slot| {
        let Ok(mut guard) = slot.try_borrow_mut() else {
            return HookDecision::PassThrough;
        };
        let Some(local) = guard.as_mut() else {
            return HookDecision::PassThrough;
        };

        if is_modifier_vk(vk) {
            local.update_modifier(vk, true);
        }

        let ctrl = is_key_down(VK_CONTROL as i32) || mod_recent(local.mod_ctrl, local.mod_ctrl_at);
        let alt = is_key_down(VK_MENU as i32) || mod_recent(local.mod_alt, local.mod_alt_at);
        let shift = is_key_down(VK_SHIFT as i32) || mod_recent(local.mod_shift, local.mod_shift_at);
        let win = is_key_down(VK_LWIN as i32)
            || is_key_down(VK_RWIN as i32)
            || mod_recent(local.mod_win, local.mod_win_at);

        // 1. Chế độ ghi phím chuyển nhanh mới trong UI.
        if state.is_recording_hotkey() {
            if is_modifier_vk(vk) {
                return HookDecision::PassThrough;
            }
            if vk as u16 == VK_ESCAPE {
                state.set_recording_hotkey(false);
                state.emit(AppEvent::HotkeyCancel);
            } else if ctrl || alt || shift {
                let hk = HotkeyConfig {
                    ctrl,
                    alt,
                    shift,
                    vk_code: vk,
                };
                state.set_hotkey_atomic(hk);
                state.set_recording_hotkey(false);
                state.emit(AppEvent::HotkeyRecorded(hk));
            }
            local.swallowed_vks[vk_idx] = true;
            return HookDecision::Swallow;
        }

        // 2. Kiểm tra phím chuyển nhanh (trước nhánh bỏ qua Ctrl/Alt/Win!).
        if state.hotkey().matches(ctrl, alt, shift, vk) {
            let next = state.toggle_enabled_atomic();
            local.engine.reset();
            if !next && local.last_dev_paused {
                local.last_dev_paused = false;
                state.emit(AppEvent::DevAppPausedChanged(false));
            }
            state.emit(AppEvent::EnabledChanged(next));
            local.swallowed_vks[vk_idx] = true;
            return HookDecision::Swallow;
        }

        // 3. Nếu đang tắt bộ gõ hoặc ở trong Terminal/IDE (khi bật tùy chọn tự tắt) → bỏ qua.
        if !state.is_enabled() {
            local.engine.reset();
            if local.last_dev_paused {
                local.last_dev_paused = false;
                state.emit(AppEvent::DevAppPausedChanged(false));
            }
            return HookDecision::PassThrough;
        }

        let (is_dev, is_autocomplete) =
            query_foreground_flags(local, state.auto_disable_dev_apps());
        if local.last_dev_paused != is_dev {
            local.last_dev_paused = is_dev;
            state.emit(AppEvent::DevAppPausedChanged(is_dev));
        }
        if is_dev {
            local.engine.reset();
            return HookDecision::PassThrough;
        }

        // 4. Đang giữ Ctrl / Alt / Win → reset bộ đệm và cho phím đi qua bình thường.
        if ctrl || alt || win {
            local.engine.reset();
            return HookDecision::PassThrough;
        }

        // Bỏ qua các phím modifier đơn lẻ để không làm gián đoạn từ đang gõ.
        if is_modifier_vk(vk) || vk as u16 == VK_CAPITAL {
            return HookDecision::PassThrough;
        }

        let current_mode = state.mode();
        local.engine.set_mode(current_mode);
        local.engine.set_old_tone_style(state.old_tone_style());

        // 5. Xử lý phím điều hướng & Backspace.
        match vk as u16 {
            VK_BACK => {
                local.engine.backspace();
                return HookDecision::PassThrough;
            }
            VK_SPACE => {
                if let Some(edit) = local.engine.commit_delimiter(Some(' ')) {
                    local.swallowed_vks[vk_idx] = true;
                    return HookDecision::SendEdit {
                        edit,
                        trailing_vk: Some(VK_SPACE),
                        trailing_char: None,
                        fix_autocomplete: is_autocomplete,
                        release_shift: shift,
                    };
                }
                return HookDecision::PassThrough;
            }
            VK_TAB => {
                if let Some(edit) = local.engine.commit_delimiter(Some('\t')) {
                    local.swallowed_vks[vk_idx] = true;
                    return HookDecision::SendEdit {
                        edit,
                        trailing_vk: Some(VK_TAB),
                        trailing_char: None,
                        fix_autocomplete: is_autocomplete,
                        release_shift: shift,
                    };
                }
                return HookDecision::PassThrough;
            }
            0x0D /* VK_RETURN */ => {
                if let Some(edit) = local.engine.commit_delimiter(Some('\n')) {
                    local.swallowed_vks[vk_idx] = true;
                    return HookDecision::SendEdit {
                        edit,
                        trailing_vk: Some(0x0D),
                        trailing_char: None,
                        fix_autocomplete: is_autocomplete,
                        release_shift: shift,
                    };
                }
                return HookDecision::PassThrough;
            }
            VK_LEFT => {
                if shift {
                    local.engine.reset();
                } else {
                    local.engine.move_left();
                }
                return HookDecision::PassThrough;
            }
            VK_RIGHT => {
                if shift {
                    local.engine.reset();
                } else {
                    local.engine.move_right();
                }
                return HookDecision::PassThrough;
            }
            VK_HOME => {
                if shift {
                    local.engine.reset();
                } else {
                    local.engine.move_home();
                }
                return HookDecision::PassThrough;
            }
            VK_END => {
                if shift {
                    local.engine.reset();
                } else {
                    local.engine.move_end();
                }
                return HookDecision::PassThrough;
            }
            VK_DELETE => {
                if shift {
                    local.engine.reset();
                } else {
                    local.engine.delete_forward();
                }
                return HookDecision::PassThrough;
            }
            VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT | VK_ESCAPE => {
                local.engine.reset();
                return HookDecision::PassThrough;
            }
            v if (VK_NUMPAD0..=VK_NUMPAD9).contains(&v)
                || matches!(
                    v,
                    VK_MULTIPLY | VK_ADD | VK_SUBTRACT | VK_DECIMAL | VK_DIVIDE
                ) =>
            {
                let edit = local.engine.commit();
                local.engine.reset();
                if let Some(edit) = edit {
                    local.swallowed_vks[vk_idx] = true;
                    return HookDecision::SendEdit {
                        edit,
                        trailing_vk: Some(v),
                        trailing_char: None,
                        fix_autocomplete: is_autocomplete,
                        release_shift: shift,
                    };
                }
                return HookDecision::PassThrough;
            }
            _ => {}
        }

        // 6. Chuyển vkCode → ký tự ASCII theo keyboard layout hiện tại và đưa qua Engine.
        let Some(ch) = vk_to_char_layout(vk, kb.scanCode, shift, is_caps_lock_on()) else {
            local.engine.reset();
            return HookDecision::PassThrough;
        };

        let is_delim = match current_mode {
            crate::config::InputMode::Telex => !ch.is_ascii_alphabetic(),
            crate::config::InputMode::Vni => !ch.is_ascii_alphabetic() && !matches!(ch, '1'..='9'),
        };

        if let Some(edit) = local.engine.process_char(ch) {
            local.swallowed_vks[vk_idx] = true;
            return HookDecision::SendEdit {
                edit,
                trailing_vk: None,
                trailing_char: if is_delim { Some(ch) } else { None },
                fix_autocomplete: is_autocomplete,
                release_shift: shift,
            };
        }

        HookDecision::PassThrough
    });

    match decision {
        HookDecision::PassThrough => unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) },
        HookDecision::Swallow => 1,
        HookDecision::SendEdit {
            edit,
            trailing_vk,
            trailing_char,
            fix_autocomplete,
            release_shift,
        } => {
            if !send_edit(
                &edit,
                trailing_vk,
                trailing_char,
                fix_autocomplete,
                release_shift,
            ) {
                // UIPI chặn SendInput (vd ứng dụng đích chạy quyền Admin) → reset bộ đệm và pass-through phím gốc.
                HOOK_LOCAL.with(|slot| {
                    if let Ok(mut guard) = slot.try_borrow_mut()
                        && let Some(local) = guard.as_mut()
                    {
                        local.engine.reset();
                        local.swallowed_vks[vk_idx] = false;
                    }
                });
                return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
            }
            1
        }
    }
}
