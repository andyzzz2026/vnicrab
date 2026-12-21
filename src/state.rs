use crate::config::{AppConfig, HotkeyConfig, InputMode};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const WM_APP_EVENT: u32 = WM_APP + 100;

#[derive(Debug, Clone)]
pub enum AppEvent {
    ToggleEnabled,
    EnabledChanged(bool),
    SetMode(InputMode),
    HotkeyRecorded(HotkeyConfig),
    HotkeyCancel,
    ShowWindow,
    Quit,
}

/// Trạng thái chia sẻ giữa UI, system tray và thread hook bàn phím.
/// Các trường nóng được đọc trong `WH_KEYBOARD_LL` đều là atomic (lock-free).
#[derive(Clone)]
pub struct SharedState {
    pub enabled: Arc<AtomicBool>,
    pub auto_disable_dev_apps: Arc<AtomicBool>,
    pub is_recording_hotkey: Arc<AtomicBool>,
    mode: Arc<AtomicU8>,
    hotkey_bits: Arc<AtomicU64>,
    config: Arc<Mutex<AppConfig>>,
    event_tx: Sender<AppEvent>,
    wake_hwnd: Arc<AtomicIsize>,
}

impl SharedState {
    pub fn new(config: AppConfig, event_tx: Sender<AppEvent>) -> Self {
        let enabled = config.enabled;
        let auto_disable_dev_apps = config.auto_disable_dev_apps;
        let mode = config.mode.as_u8();
        let hotkey_bits = config.hotkey.pack();

        Self {
            enabled: Arc::new(AtomicBool::new(enabled)),
            auto_disable_dev_apps: Arc::new(AtomicBool::new(auto_disable_dev_apps)),
            is_recording_hotkey: Arc::new(AtomicBool::new(false)),
            mode: Arc::new(AtomicU8::new(mode)),
            hotkey_bits: Arc::new(AtomicU64::new(hotkey_bits)),
            config: Arc::new(Mutex::new(config)),
            event_tx,
            wake_hwnd: Arc::new(AtomicIsize::new(0)),
        }
    }

    pub fn set_wake_hwnd(&self, hwnd: HWND) {
        self.wake_hwnd.store(hwnd as isize, Ordering::Release);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, val: bool) {
        self.enabled.store(val, Ordering::Relaxed);
        if let Ok(mut cfg) = self.config.lock() {
            cfg.enabled = val;
            cfg.save();
        }
    }

    pub fn toggle_enabled(&self) -> bool {
        let next = !self.is_enabled();
        self.set_enabled(next);
        next
    }

    pub fn mode(&self) -> InputMode {
        InputMode::from_u8(self.mode.load(Ordering::Relaxed))
    }

    pub fn set_mode(&self, mode: InputMode) {
        self.mode.store(mode.as_u8(), Ordering::Relaxed);
        if let Ok(mut cfg) = self.config.lock() {
            cfg.mode = mode;
            cfg.save();
        }
    }

    pub fn hotkey(&self) -> HotkeyConfig {
        HotkeyConfig::unpack(self.hotkey_bits.load(Ordering::Relaxed))
    }

    pub fn set_hotkey(&self, hotkey: HotkeyConfig) {
        self.hotkey_bits.store(hotkey.pack(), Ordering::Relaxed);
        if let Ok(mut cfg) = self.config.lock() {
            cfg.hotkey = hotkey;
            cfg.save();
        }
    }

    pub fn auto_disable_dev_apps(&self) -> bool {
        self.auto_disable_dev_apps.load(Ordering::Relaxed)
    }

    pub fn set_auto_disable_dev_apps(&self, val: bool) {
        self.auto_disable_dev_apps.store(val, Ordering::Relaxed);
        if let Ok(mut cfg) = self.config.lock() {
            cfg.auto_disable_dev_apps = val;
            cfg.save();
        }
    }

    pub fn set_start_with_windows(&self, val: bool) {
        if let Ok(mut cfg) = self.config.lock() {
            cfg.start_with_windows = val;
            cfg.save();
        }
    }

    pub fn is_recording_hotkey(&self) -> bool {
        self.is_recording_hotkey.load(Ordering::Relaxed)
    }

    pub fn set_recording_hotkey(&self, val: bool) {
        self.is_recording_hotkey.store(val, Ordering::Relaxed);
    }

    pub fn emit(&self, event: AppEvent) {
        let _ = self.event_tx.send(event);
        let hwnd = self.wake_hwnd.load(Ordering::Acquire);
        if hwnd != 0 {
            unsafe {
                PostMessageW(hwnd as HWND, WM_APP_EVENT, 0, 0);
            }
        }
    }

    pub fn snapshot(&self) -> AppConfig {
        self.config
            .lock()
            .map(|c| c.clone())
            .unwrap_or_default()
    }
}
