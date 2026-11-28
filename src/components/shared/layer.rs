//! Centralized deferred overlay z-ordering (`LayerPriority`) and palette-aware shadows.

use gpui_kit::{BoxShadow, Styled, px};

use crate::palette::ThemePalette;

/// Centralized z-index priorities for deferred overlay layers.
///
/// Guarantees consistent stacking across sheets, modals, popups, toasts, and tooltips:
/// `SHEET (15) < MODAL (20) < POPUP (100) < TOAST (150) < TOOLTIP (200)`.
pub struct LayerPriority;

impl LayerPriority {
    /// Edge-docked sheet layer priority (`15`, above `gpui_base::Dialog` `10` and below `MODAL`).
    pub const SHEET: usize = 15;
    /// In-window modal backdrop and alert dialog priority (`20`).
    pub const MODAL: usize = 20;
    /// Popover, dropdown, and context menu priority (`100`).
    pub const POPUP: usize = 100;
    /// Toast stack overlay priority (`150`).
    pub const TOAST: usize = 150;
    /// Tooltip overlay priority (`200`).
    pub const TOOLTIP: usize = 200;

    /// Returns the priority for a nested popup/submenu at `depth` (`POPUP + depth`).
    pub const fn popup_depth(depth: usize) -> usize {
        Self::POPUP + depth
    }
}

/// Returns elevation box shadows derived from `palette.shadow`, or an empty `Vec`
/// when `palette.shadow.a() == 0` (such as Windows High Contrast themes).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::palette::{CHRONOPHOTOGRAPHIC, HIGH_CONTRAST_DARK};
/// use chronophoto_ui::prelude::*;
///
/// assert!(!shadow_for_palette(&CHRONOPHOTOGRAPHIC).is_empty());
/// assert!(shadow_for_palette(&HIGH_CONTRAST_DARK).is_empty());
/// ```
pub fn shadow_for_palette(palette: &ThemePalette) -> Vec<BoxShadow> {
    if palette.shadow.a() == 0 {
        return Vec::new();
    }
    let color = palette.shadow.hsla();
    vec![
        BoxShadow::new(px(0.0), px(4.0), color)
            .blur_radius(px(12.0))
            .spread_radius(px(-2.0)),
        BoxShadow::new(px(0.0), px(2.0), color)
            .blur_radius(px(4.0))
            .spread_radius(px(-1.0)),
    ]
}

/// Applies [`shadow_for_palette`] to `el` when `palette.shadow.a() > 0`, omitting shadows
/// entirely in High Contrast palettes.
pub fn apply_shadow_for_palette<S: Styled>(el: S, palette: &ThemePalette) -> S {
    let shadows = shadow_for_palette(palette);
    if shadows.is_empty() {
        el
    } else {
        el.shadow(shadows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{CHRONOPHOTOGRAPHIC, HIGH_CONTRAST_DARK, HIGH_CONTRAST_LIGHT};

    #[test]
    fn layer_priority_table_orders_overlays_and_matches_base_popup() {
        const {
            assert!(LayerPriority::SHEET < LayerPriority::MODAL);
            assert!(LayerPriority::MODAL < LayerPriority::POPUP);
            assert!(LayerPriority::POPUP < LayerPriority::TOAST);
            assert!(LayerPriority::TOAST < LayerPriority::TOOLTIP);
        }
        assert_eq!(LayerPriority::POPUP, gpui_kit::base::POPUP_PRIORITY);
        assert_eq!(LayerPriority::popup_depth(2), 102);
    }

    #[test]
    fn shadow_for_palette_omits_shadows_when_alpha_is_zero() {
        assert!(!shadow_for_palette(&CHRONOPHOTOGRAPHIC).is_empty());
        assert!(shadow_for_palette(&HIGH_CONTRAST_DARK).is_empty());
        assert!(shadow_for_palette(&HIGH_CONTRAST_LIGHT).is_empty());
    }
}
