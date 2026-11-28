//! `const fn` customization helpers for [`ThemePalette`].

use super::color::{
    RgbaHex, WORST_CASE_LIGHT_MICA_BACKDROP, composite_over_rgb_const, darken_for_contrast_const,
};
use super::types::{AccentPreset, PaletteTone, ThemeBackdrop, ThemePalette};

macro_rules! palette_role_setters {
    ($(($method:ident, $field:ident)),* $(,)?) => {
        $(
            #[doc = concat!("Returns a copy of this palette with [`Self::", stringify!($field), "`] set to `color`.")]
            pub const fn $method(mut self, color: RgbaHex) -> Self {
                self.$field = color;
                self
            }
        )*
    };
}

impl ThemePalette {
    /// Returns a copy of this palette with [`Self::id`] set to `id`.
    pub const fn with_id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }

    /// Returns a copy of this palette with [`Self::name`] set to `name`.
    pub const fn with_name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    /// Returns a copy of this palette with [`Self::description`] set to `description`.
    pub const fn with_description(mut self, description: &'static str) -> Self {
        self.description = description;
        self
    }

    /// Returns a copy of this palette with `id`, `name`, and `description` replaced.
    pub const fn with_meta(
        mut self,
        id: &'static str,
        name: &'static str,
        description: &'static str,
    ) -> Self {
        self.id = id;
        self.name = name;
        self.description = description;
        self
    }

    /// Returns a copy of this palette with [`Self::backdrop`] set to `backdrop`.
    pub const fn with_backdrop(mut self, backdrop: ThemeBackdrop) -> Self {
        self.backdrop = backdrop;
        self
    }

    /// Returns a copy of this palette with [`Self::tone`] set to `tone`.
    pub const fn with_tone(mut self, tone: PaletteTone) -> Self {
        self.tone = tone;
        self
    }

    palette_role_setters!(
        (with_titlebar_bg, titlebar_bg),
        (with_chrome_bg, chrome_bg),
        (with_chrome_elevated, chrome_elevated),
        (with_chrome_hover, chrome_hover),
        (with_chrome_border, chrome_border),
        (with_chrome_text, chrome_text),
        (with_chrome_muted, chrome_muted),
        (with_surface_bg, surface_bg),
        (with_surface_header_bg, surface_header_bg),
        (with_surface_selected, surface_selected),
        (with_surface_hover, surface_hover),
        (with_surface_border, surface_border),
        (with_surface_text, surface_text),
        (with_surface_muted, surface_muted),
        (with_input_bg, input_bg),
        (with_track_bg, track_bg),
        (with_modal_scrim, modal_scrim),
        (with_modal_bg, modal_bg),
        (with_popover_bg, popover_bg),
        (with_accent_color, accent),
        (with_accent_hover, accent_hover),
        (with_accent_active, accent_active),
        (with_accent_foreground, accent_foreground),
        (with_info, info),
        (with_success, success),
        (with_warning, warning),
        (with_warning_foreground, warning_foreground),
        (with_danger, danger),
        (with_danger_foreground, danger_foreground),
        (with_disabled_bg, disabled_bg),
        (with_disabled_text, disabled_text),
        (with_disabled_border, disabled_border),
        (with_focus_ring, focus_ring),
        (with_shadow, shadow),
    );

    /// Returns a copy of this palette with accent and focus-ring roles overridden by `preset`.
    ///
    /// When applied to a [`PaletteTone::Light`] palette, accent hues are calibrated down in
    /// luminance to preserve WCAG AA contrast against light surfaces and white foreground ink.
    pub const fn with_accent(mut self, preset: &AccentPreset) -> Self {
        match self.tone {
            PaletteTone::Dark => {
                self.accent = RgbaHex::rgb(preset.accent);
                self.accent_hover = RgbaHex::rgb(preset.accent_hover);
                self.accent_active = RgbaHex::rgb(preset.accent_active);
                self.accent_foreground = RgbaHex::rgb(preset.accent_foreground);
                self.focus_ring = RgbaHex::rgb(preset.focus_ring);
            }
            PaletteTone::Light => {
                let ref_bg = if self.chrome_elevated.a() == 255 {
                    self.chrome_elevated.rgb_u32()
                } else {
                    // Calibrate translucent light glass accents against the worst-case mid-gray
                    // DWM Mica backdrop rather than assuming a pure-white surface.
                    let worst_chrome =
                        composite_over_rgb_const(self.chrome_bg, WORST_CASE_LIGHT_MICA_BACKDROP);
                    composite_over_rgb_const(self.chrome_elevated, worst_chrome)
                };
                let accent = darken_for_contrast_const(preset.accent, ref_bg, 46);
                let hover = darken_for_contrast_const(preset.accent_hover, ref_bg, 52);
                let active = darken_for_contrast_const(preset.accent_active, ref_bg, 60);
                let ring = darken_for_contrast_const(preset.focus_ring, ref_bg, 46);
                self.accent = RgbaHex::rgb(accent);
                self.accent_hover = RgbaHex::rgb(hover);
                self.accent_active = RgbaHex::rgb(active);
                self.accent_foreground = RgbaHex::rgb(0xFFFFFF);
                self.focus_ring = RgbaHex::rgb(ring);
            }
        }
        self
    }
}
