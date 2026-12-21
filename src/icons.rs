pub const ICON_SIZE: u32 = 32;

const TRAY_VN_RGBA: &[u8] = include_bytes!("../assets/tray_vn_32.rgba");

/// Sinh icon RGBA 32×32:
/// - `enabled = true`: pixel-art cua Rust (`vnicrab`) mang chữ **`V`**.
/// - `enabled = false`: nền xanh `#2563EB` → `#1D4ED8`, chữ trắng **`E`**.
pub fn render_badge_rgba(enabled: bool) -> Vec<u8> {
    if enabled {
        return TRAY_VN_RGBA.to_vec();
    }
    let size = ICON_SIZE as usize;
    let mut rgba = vec![0u8; size * size * 4];
    let ss = 4usize; // supersampling 4×4

    let (r1, g1, b1, r2, g2, b2) = (37.0f32, 99.0, 235.0, 29.0, 78.0, 216.0); // #2563EB -> #1D4ED8

    for y in 0..size {
        for x in 0..size {
            let mut acc_r = 0.0f32;
            let mut acc_g = 0.0f32;
            let mut acc_b = 0.0f32;
            let mut acc_a = 0.0f32;

            for sy in 0..ss {
                for sx in 0..ss {
                    let px = (x as f32 + (sx as f32 + 0.5) / ss as f32) / size as f32;
                    let py = (y as f32 + (sy as f32 + 0.5) / ss as f32) / size as f32;

                    if !inside_rounded_rect(px, py, 0.22) {
                        continue;
                    }

                    let t = (px + py) * 0.5;
                    let mut r = r1 + (r2 - r1) * t;
                    let mut g = g1 + (g2 - g1) * t;
                    let mut b = b1 + (b2 - b1) * t;

                    let is_glyph = if enabled {
                        inside_letter_v(px, py)
                    } else {
                        inside_letter_e(px, py)
                    };
                    if is_glyph {
                        r = 255.0;
                        g = 255.0;
                        b = 255.0;
                    }

                    acc_r += r;
                    acc_g += g;
                    acc_b += b;
                    acc_a += 1.0;
                }
            }

            let samples = (ss * ss) as f32;
            let idx = (y * size + x) * 4;
            if acc_a > 0.0 {
                rgba[idx] = (acc_r / acc_a).round() as u8;
                rgba[idx + 1] = (acc_g / acc_a).round() as u8;
                rgba[idx + 2] = (acc_b / acc_a).round() as u8;
                rgba[idx + 3] = ((acc_a / samples) * 255.0).round() as u8;
            }
        }
    }

    rgba
}

fn inside_rounded_rect(px: f32, py: f32, radius: f32) -> bool {
    let half = 0.5;
    let qx = (px - half).abs() - (half - radius);
    let qy = (py - half).abs() - (half - radius);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    ox * ox + oy * oy <= radius * radius
}

fn inside_letter_v(px: f32, py: f32) -> bool {
    if !(0.22..=0.80).contains(&py) {
        return false;
    }
    let t = (py - 0.22) / (0.80 - 0.22); // 0 top -> 1 bottom
    let left_center = 0.27 + t * 0.23;
    let right_center = 0.73 - t * 0.23;
    let half_w = 0.072;
    (px - left_center).abs() <= half_w || (px - right_center).abs() <= half_w
}

fn inside_letter_e(px: f32, py: f32) -> bool {
    // Vertical spine
    let spine = (0.31..=0.44).contains(&px) && (0.22..=0.78).contains(&py);
    // Top bar
    let top = (0.31..=0.72).contains(&px) && (0.22..=0.33).contains(&py);
    // Middle bar
    let mid = (0.31..=0.66).contains(&px) && (0.45..=0.55).contains(&py);
    // Bottom bar
    let bot = (0.31..=0.72).contains(&px) && (0.67..=0.78).contains(&py);
    spine || top || mid || bot
}
