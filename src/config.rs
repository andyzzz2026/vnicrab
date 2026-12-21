use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const APP_NAME: &str = "VniCrab";
pub const CONFIG_DIR_NAME: &str = "vnicrab";
pub const CONFIG_FILE_NAME: &str = "config.json";

/// Danh sách tiến trình Terminal / IDE (so sánh chữ thường).
pub const DEV_APPS: &[&str] = &[
    "windowsterminal.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "code.exe",
    "idea64.exe",
    "pycharm64.exe",
    "devenv.exe",
];

/// Danh sách tiến trình có ô nhập autocomplete (thanh địa chỉ trình duyệt, Excel).
pub const AUTOCOMPLETE_APPS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "firefox.exe",
    "opera.exe",
    "vivaldi.exe",
    "browser.exe",
    "excel.exe",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InputMode {
    #[default]
    Telex,
    #[serde(rename = "VNI", alias = "Vni")]
    Vni,
}

impl InputMode {
    pub fn as_u8(self) -> u8 {
        match self {
            InputMode::Telex => 0,
            InputMode::Vni => 1,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => InputMode::Vni,
            _ => InputMode::Telex,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            InputMode::Telex => "Telex",
            InputMode::Vni => "VNI",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub vk_code: u32,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        // Mặc định: Alt + Z (VK_Z = 0x5A = 90)
        Self {
            ctrl: false,
            alt: true,
            shift: false,
            vk_code: 0x5A,
        }
    }
}

impl HotkeyConfig {
    pub fn matches(&self, ctrl: bool, alt: bool, shift: bool, vk_code: u32) -> bool {
        self.ctrl == ctrl && self.alt == alt && self.shift == shift && self.vk_code == vk_code
    }

    /// Đóng gói thành u64 để hook đọc/ghi lock-free.
    pub fn pack(self) -> u64 {
        let mods = (self.ctrl as u64) | ((self.alt as u64) << 1) | ((self.shift as u64) << 2);
        mods | ((self.vk_code as u64) << 8)
    }

    pub fn unpack(bits: u64) -> Self {
        Self {
            ctrl: (bits & 0b001) != 0,
            alt: (bits & 0b010) != 0,
            shift: (bits & 0b100) != 0,
            vk_code: (bits >> 8) as u32,
        }
    }

    pub fn format_label(self) -> String {
        let mut parts: Vec<String> = Vec::with_capacity(4);
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        parts.push(vk_code_name(self.vk_code));
        parts.join(" + ")
    }
}

pub fn vk_code_name(vk: u32) -> String {
    match vk {
        0x30..=0x39 => ((vk as u8) as char).to_string(),
        0x41..=0x5A => ((vk as u8) as char).to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        0x20 => "Space".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Enter".to_string(),
        0x1B => "Esc".to_string(),
        0x08 => "Backspace".to_string(),
        0x2D => "Insert".to_string(),
        0x2E => "Delete".to_string(),
        0x24 => "Home".to_string(),
        0x23 => "End".to_string(),
        0x21 => "PgUp".to_string(),
        0x22 => "PgDn".to_string(),
        0x25 => "Left".to_string(),
        0x26 => "Up".to_string(),
        0x27 => "Right".to_string(),
        0x28 => "Down".to_string(),
        0xC0 => "`".to_string(),
        0xBD => "-".to_string(),
        0xBB => "=".to_string(),
        0xDB => "[".to_string(),
        0xDD => "]".to_string(),
        0xDC => "\\".to_string(),
        0xBA => ";".to_string(),
        0xDE => "'".to_string(),
        0xBC => ",".to_string(),
        0xBE => ".".to_string(),
        0xBF => "/".to_string(),
        _ => format!("VK_{vk:02X}"),
    }
}

pub fn is_dev_app_name(exe_name: &str) -> bool {
    let lower = exe_name.to_ascii_lowercase();
    DEV_APPS.iter().any(|&app| app == lower)
}

pub fn is_autocomplete_app_name(exe_name: &str) -> bool {
    let lower = exe_name.to_ascii_lowercase();
    AUTOCOMPLETE_APPS.iter().any(|&app| app == lower)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub enabled: bool,
    pub mode: InputMode,
    pub hotkey: HotkeyConfig,
    pub auto_disable_dev_apps: bool,
    pub start_with_windows: bool,
    pub old_tone_style: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: InputMode::Telex,
            hotkey: HotkeyConfig::default(),
            auto_disable_dev_apps: true,
            start_with_windows: false,
            old_tone_style: false,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join(CONFIG_DIR_NAME).join(CONFIG_FILE_NAME))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::from_json(&content)
    }

    pub fn from_json(json: &str) -> Self {
        serde_json::from_str(json).unwrap_or_default()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = self.to_json() {
            let _ = fs::write(path, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_and_fallback() {
        let cfg = AppConfig {
            enabled: false,
            mode: InputMode::Vni,
            hotkey: HotkeyConfig {
                ctrl: true,
                alt: false,
                shift: true,
                vk_code: 0x56, // V
            },
            auto_disable_dev_apps: false,
            start_with_windows: true,
            old_tone_style: true,
        };
        let json = cfg.to_json().unwrap();
        let parsed = AppConfig::from_json(&json);
        assert_eq!(parsed, cfg);

        let fallback = AppConfig::from_json("{ invalid json");
        assert_eq!(fallback, AppConfig::default());
    }

    #[test]
    fn hotkey_pack_format_and_match() {
        let hk = HotkeyConfig::default();
        assert_eq!(hk.format_label(), "Alt + Z");
        assert!(hk.matches(false, true, false, 0x5A));
        assert!(!hk.matches(true, true, false, 0x5A));
        assert_eq!(HotkeyConfig::unpack(hk.pack()), hk);

        let hk2 = HotkeyConfig {
            ctrl: true,
            alt: false,
            shift: true,
            vk_code: 0x56,
        };
        assert_eq!(hk2.format_label(), "Ctrl + Shift + V");
        assert_eq!(HotkeyConfig::unpack(hk2.pack()), hk2);

        let hk3 = HotkeyConfig {
            ctrl: true,
            alt: true,
            shift: false,
            vk_code: 0x20,
        };
        assert_eq!(hk3.format_label(), "Ctrl + Alt + Space");
        assert_eq!(vk_code_name(0x70), "F1");
        assert_eq!(vk_code_name(0x7B), "F12");
    }

    #[test]
    fn dev_app_detection_case_insensitive() {
        assert!(is_dev_app_name("WindowsTerminal.exe"));
        assert!(is_dev_app_name("windowsterminal.EXE"));
        assert!(is_dev_app_name("cmd.exe"));
        assert!(is_dev_app_name("powershell.exe"));
        assert!(is_dev_app_name("pwsh.exe"));
        assert!(is_dev_app_name("Code.exe"));
        assert!(is_dev_app_name("idea64.exe"));
        assert!(is_dev_app_name("pycharm64.exe"));
        assert!(is_dev_app_name("devenv.exe"));
        assert!(!is_dev_app_name("notepad.exe"));
        assert!(!is_dev_app_name("chrome.exe"));
        assert!(!is_dev_app_name("explorer.exe"));
        assert!(is_autocomplete_app_name("chrome.exe"));
        assert!(is_autocomplete_app_name("MSEDGE.EXE"));
        assert!(is_autocomplete_app_name("EXCEL.exe"));
        assert!(!is_autocomplete_app_name("notepad.exe"));
    }
}
