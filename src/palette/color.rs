//! Packed RGBA color representation, alpha compositing, and WCAG 2.1 contrast helpers.

use gpui_kit::Hsla;

/// 32-bit packed RGBA color (`0xRRGGBBAA`) supporting opaque and translucent surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbaHex(pub u32);

impl RgbaHex {
    /// Constructs an opaque color from a 24-bit `0xRRGGBB` hex literal.
    pub const fn rgb(hex: u32) -> Self {
        Self((hex << 8) | 0xFF)
    }

    /// Constructs a color from a 32-bit `0xRRGGBBAA` hex literal.
    pub const fn rgba(hex: u32) -> Self {
        Self(hex)
    }

    /// Returns the red channel (`0..=255`).
    pub const fn r(self) -> u8 {
        ((self.0 >> 24) & 0xFF) as u8
    }

    /// Returns the green channel (`0..=255`).
    pub const fn g(self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    /// Returns the blue channel (`0..=255`).
    pub const fn b(self) -> u8 {
        ((self.0 >> 8) & 0xFF) as u8
    }

    /// Returns the alpha channel (`0..=255`).
    pub const fn a(self) -> u8 {
        (self.0 & 0xFF) as u8
    }

    /// Converts this packed RGBA hex value into a GPUI [`Hsla`] color.
    pub fn hsla(self) -> Hsla {
        gpui_kit::rgba(self.0).into()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) const fn rgb_u32(self) -> u32 {
        self.0 >> 8
    }
}

const SRGB_LIN_LUT: [u32; 17] = [
    0, 5182, 14444, 29557, 51269, 80220, 116971, 162029, 215861, 278894, 351533, 434154, 527115,
    630757, 745404, 871367, 1_000_000,
];

const fn srgb_to_linear_approx(c: u8) -> u32 {
    let idx = (c >> 4) as usize;
    let rem = (c & 15) as u32;
    if idx >= 16 {
        SRGB_LIN_LUT[16]
    } else {
        let base = SRGB_LIN_LUT[idx];
        let next = SRGB_LIN_LUT[idx + 1];
        base + ((next - base) * rem) / 16
    }
}

const fn luminance_approx(rgb: u32) -> u32 {
    let r = srgb_to_linear_approx(((rgb >> 16) & 0xFF) as u8) as u64;
    let g = srgb_to_linear_approx(((rgb >> 8) & 0xFF) as u8) as u64;
    let b = srgb_to_linear_approx((rgb & 0xFF) as u8) as u64;
    ((2126 * r + 7152 * g + 722 * b) / 10_000) as u32
}

/// Worst-case mid-gray desktop backdrop (`#4D4D4D`) used to bound dark Mica translucency.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const WORST_CASE_DARK_MICA_BACKDROP: u32 = 0x4D4D4D;

/// Worst-case mid-gray desktop backdrop (`#6D6D6D`) used to bound light Mica translucency
/// and calibrate `PaletteTone::Light` accent overrides when `chrome_elevated.a() < 255`.
pub(crate) const WORST_CASE_LIGHT_MICA_BACKDROP: u32 = 0x6D6D6D;

/// Composites `fg` over an opaque `0xRRGGBB` background at compile time.
pub(crate) const fn composite_over_rgb_const(fg: RgbaHex, bg_rgb: u32) -> u32 {
    let alpha = fg.a() as u32;
    let inv = 255 - alpha;
    let bg_r = (bg_rgb >> 16) & 0xFF;
    let bg_g = (bg_rgb >> 8) & 0xFF;
    let bg_b = bg_rgb & 0xFF;
    let r = (fg.r() as u32 * alpha + bg_r * inv + 127) / 255;
    let g = (fg.g() as u32 * alpha + bg_g * inv + 127) / 255;
    let b = (fg.b() as u32 * alpha + bg_b * inv + 127) / 255;
    (r << 16) | (g << 8) | b
}

pub(crate) const fn darken_for_contrast_const(fg_rgb: u32, bg_rgb: u32, min_tenths: u32) -> u32 {
    let mut r = (fg_rgb >> 16) & 0xFF;
    let mut g = (fg_rgb >> 8) & 0xFF;
    let mut b = fg_rgb & 0xFF;
    let bg_lum = luminance_approx(bg_rgb);
    let mut step = 0usize;
    while step < 32 {
        let candidate = (r << 16) | (g << 8) | b;
        let fg_lum = luminance_approx(candidate);
        let (hi, lo) = if fg_lum >= bg_lum {
            (fg_lum + 50_000, bg_lum + 50_000)
        } else {
            (bg_lum + 50_000, fg_lum + 50_000)
        };
        if (hi as u64) * 10 >= (lo as u64) * (min_tenths as u64) || (r == 0 && g == 0 && b == 0) {
            return candidate;
        }
        r = (r * 235) / 255;
        g = (g * 235) / 255;
        b = (b * 235) / 255;
        step += 1;
    }
    (r << 16) | (g << 8) | b
}

/// Converts an 8-bit sRGB channel (`0..=255`) into linear-light luminance component.
fn srgb_to_linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Composites `fg` over an opaque `bg` using standard source-over alpha blending.
pub fn composite_over(fg: RgbaHex, bg: RgbaHex) -> RgbaHex {
    let alpha = f64::from(fg.a()) / 255.0;
    let inv = 1.0 - alpha;
    let r = (f64::from(fg.r()) * alpha + f64::from(bg.r()) * inv).round() as u8;
    let g = (f64::from(fg.g()) * alpha + f64::from(bg.g()) * inv).round() as u8;
    let b = (f64::from(fg.b()) * alpha + f64::from(bg.b()) * inv).round() as u8;
    RgbaHex::rgba((u32::from(r) << 24) | (u32::from(g) << 16) | (u32::from(b) << 8) | 0xFF)
}

/// Computes the WCAG 2.1 relative luminance (`0.0..=1.0`) of an opaque color.
pub fn relative_luminance(color: RgbaHex) -> f64 {
    0.2126 * srgb_to_linear(color.r())
        + 0.7152 * srgb_to_linear(color.g())
        + 0.0722 * srgb_to_linear(color.b())
}

/// Computes the WCAG 2.1 contrast ratio (`1.0..=21.0`) between two colors.
///
/// Translucent foregrounds are composited over `bg` first; if `bg` itself is
/// translucent, callers should composite `bg` over an opaque backdrop first.
pub fn contrast_ratio(fg: RgbaHex, bg: RgbaHex) -> f64 {
    let fg_resolved = if fg.a() < 255 {
        composite_over(fg, bg)
    } else {
        fg
    };
    let l1 = relative_luminance(fg_resolved);
    let l2 = relative_luminance(bg);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}
