pub const ICON_SIZE: u32 = 32;
pub const APP_ICON_SIZE: u32 = 64;

const TRAY_CLAW_ON_RGBA: &[u8] = include_bytes!("../assets/tray_claw_on_32.rgba");
const TRAY_CLAW_OFF_RGBA: &[u8] = include_bytes!("../assets/tray_claw_off_32.rgba");
const APP_ICON_RGBA: &[u8] = include_bytes!("../assets/app_icon_64.rgba");

/// Sinh icon RGBA 32×32 cho System Tray (chỉ hiển thị càng cua, nền trong suốt):
/// - `enabled = true`: càng cua sáng nổi bật với chữ **`V`**.
/// - `enabled = false`: càng cua tối đi biểu thị trạng thái tắt.
pub fn render_badge_rgba(enabled: bool) -> Vec<u8> {
    if enabled {
        TRAY_CLAW_ON_RGBA.to_vec()
    } else {
        TRAY_CLAW_OFF_RGBA.to_vec()
    }
}

/// Icon app 64×64 có nền xanh navy bo góc (dùng cho cửa sổ Settings & `.exe`).
pub fn app_icon_rgba() -> &'static [u8] {
    APP_ICON_RGBA
}
