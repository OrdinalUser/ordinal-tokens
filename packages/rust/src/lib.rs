//! Ordinal design tokens.
//!
//! Use **roles**, never raw colours:
//!
//! ```
//! use ordinal_tokens::Flavor;
//!
//! let roles = Flavor::DEFAULT.roles();
//! let (bg, fg) = (roles.primary, roles.on_primary); // text on `x` uses `on_x`
//! assert_eq!(bg.hex.len(), 7);
//! # let _ = fg;
//! ```
//!
//! Everything except the types in this file is generated from `source/**/*.toml`
//! by `tools/tokengen`.

#![no_std]
#![forbid(unsafe_code)]

#[rustfmt::skip] // generated; formatted by tokengen
mod generated;
pub use generated::*;

/// An sRGB colour with its source OKLCH coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    /// `#rrggbb`, lowercase.
    pub hex: &'static str,
    /// OKLCH `[lightness, chroma, hue°]` after gamut mapping.
    pub oklch: [f32; 3],
}

impl Color {
    #[doc(hidden)]
    pub const fn new(r: u8, g: u8, b: u8, hex: &'static str, oklch: [f32; 3]) -> Self {
        Self {
            r,
            g,
            b,
            hex,
            oklch,
        }
    }

    /// `0xRRGGBB`.
    pub const fn to_u32(self) -> u32 {
        (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    /// `[r, g, b]` as 0.0–1.0 floats (sRGB-encoded, not linear).
    pub fn to_f32(self) -> [f32; 3] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
        ]
    }
}

/// One entry of the type scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    /// Font family with fallbacks; first entry is the real font.
    pub family: &'static [&'static str],
    pub size_px: f32,
    pub line_height_px: f32,
    pub weight: u16,
    pub tracking_px: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_flavor_has_roles() {
        for f in Flavor::ALL {
            assert_eq!(Flavor::from_name(f.name()), Some(f));
            assert!(f.roles().surface.hex.starts_with('#'));
        }
    }

    #[test]
    fn hex_matches_rgb() {
        let c = Flavor::DEFAULT.roles().primary;
        let expected = u32::from_str_radix(&c.hex[1..], 16).unwrap();
        assert_eq!(c.to_u32(), expected);
    }
}
