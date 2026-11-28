//! Curated accent override presets.

use crate::palette::types::AccentPreset;

/// Curated accent override presets.
pub const ACCENT_PRESETS: &[AccentPreset] = &[
    AccentPreset {
        id: "amber",
        name: "Selenium Amber",
        accent: 0xE58A35,
        accent_hover: 0xF59E42,
        accent_active: 0xCC7524,
        accent_foreground: 0x141311,
        focus_ring: 0xE58A35,
    },
    AccentPreset {
        id: "blue",
        name: "Cyanotype Blue",
        accent: 0x5496FA,
        accent_hover: 0x72ACFB,
        accent_active: 0x3E82F6,
        accent_foreground: 0x090D14,
        focus_ring: 0x5496FA,
    },
    AccentPreset {
        id: "emerald",
        name: "Halide Emerald",
        accent: 0x22C55E,
        accent_hover: 0x4ADE80,
        accent_active: 0x16A34A,
        accent_foreground: 0x0A0B0A,
        focus_ring: 0x22C55E,
    },
    AccentPreset {
        id: "cyan",
        name: "Phosphor Cyan",
        accent: 0x22D3EE,
        accent_hover: 0x67E8F9,
        accent_active: 0x06B6D4,
        accent_foreground: 0x090D14,
        focus_ring: 0x22D3EE,
    },
    AccentPreset {
        id: "crimson",
        name: "Errata Crimson",
        accent: 0xF46262,
        accent_hover: 0xF98585,
        accent_active: 0xE84B4B,
        accent_foreground: 0x141311,
        focus_ring: 0xF46262,
    },
];
