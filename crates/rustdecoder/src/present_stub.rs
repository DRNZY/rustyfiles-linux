//! Non-Windows stand-in for picture presentation (issue 2): the converter
//! is a D3D11 shader. The pure size helpers keep their Windows behaviour so
//! probes and layouts are identical; conversion itself does not exist here.

/// Size of a picture of `w` x `h` after turning it by `rotation` degrees.
pub fn rotated_size(w: u32, h: u32, rotation: u16) -> (u32, u32) {
    if rotation == 90 || rotation == 270 { (h, w) } else { (w, h) }
}

/// The largest size with the aspect ratio of `w` x `h` that fits `max_w` x `max_h` (never above
/// the original size).
pub fn fit(w: u32, h: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    let scale = (max_w as f64 / w as f64).min(max_h as f64 / h as f64).min(1.0);
    (((w as f64 * scale).round() as u32).max(1), ((h as f64 * scale).round() as u32).max(1))
}
