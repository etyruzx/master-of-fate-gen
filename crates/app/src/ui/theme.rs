//! The gothic palette. Every color in the interface derives from these
//! functions so the visual identity stays coherent and adjustable.

use gpui::{Rgba, rgb, rgba};

/// Near-black primary background.
pub fn background() -> Rgba {
    rgb(0x080709)
}

/// Slightly lifted panel background.
pub fn background_secondary() -> Rgba {
    rgb(0x110C10)
}

/// Deep burgundy wash.
pub fn burgundy() -> Rgba {
    rgb(0x35101C)
}

/// Crimson accent.
pub fn crimson() -> Rgba {
    rgb(0x8F1D32)
}

/// Antique gold detail.
pub fn antique_gold() -> Rgba {
    rgb(0xA88B58)
}

/// Desaturated warm text.
pub fn primary_text() -> Rgba {
    rgb(0xD8D0CB)
}

/// Muted secondary text.
pub fn secondary_text() -> Rgba {
    rgb(0x777078)
}

/// Gold at low opacity, for ornamental rules and borders.
pub fn gold_faint() -> Rgba {
    rgba(0xA88B5866)
}

/// Crimson at low opacity, for veils and glows.
pub fn crimson_veil() -> Rgba {
    rgba(0x8F1D3233)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_the_specified_hex_values() {
        let cases = [
            (background(), 0x080709),
            (background_secondary(), 0x110C10),
            (burgundy(), 0x35101C),
            (crimson(), 0x8F1D32),
            (antique_gold(), 0xA88B58),
            (primary_text(), 0xD8D0CB),
            (secondary_text(), 0x777078),
        ];
        for (color, hex) in cases {
            assert_eq!(color, rgb(hex), "palette drift for {hex:#08x}");
        }
    }
}
