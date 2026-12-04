//! Hex parsing and WCAG 2.2 colour maths.

use sync_labs_ui_tokens::Rgba;

/// Parses `#rrggbb` (alpha `ff`) or `#rrggbbaa`, in either case.
pub fn parse_hex(s: &str) -> Option<Rgba> {
    let h = s.strip_prefix('#')?;
    if !(h.len() == 6 || h.len() == 8) || !h.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    let a = if h.len() == 8 { byte(6)? } else { 255 };
    Some(Rgba(byte(0)?, byte(2)?, byte(4)?, a))
}

fn linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(c: [u8; 3]) -> f32 {
    0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2])
}

/// WCAG contrast ratio, 1.0 to 21.0, symmetric in its arguments.
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Composites `fg` over an opaque `bg`; `alpha` (0..=1) multiplies the alpha channel of `fg`.
pub fn blend(fg: Rgba, alpha: f32, bg: [u8; 3]) -> [u8; 3] {
    let a = (f32::from(fg.3) / 255.0 * alpha).clamp(0.0, 1.0);
    let mix = |f: u8, b: u8| (f32::from(f) * a + f32::from(b) * (1.0 - a)).round() as u8;
    [mix(fg.0, bg[0]), mix(fg.1, bg[1]), mix(fg.2, bg[2])]
}
