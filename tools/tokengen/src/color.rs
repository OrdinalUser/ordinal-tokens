//! OKLCH → sRGB conversion, gamut mapping and WCAG contrast.
//! Matrices from Björn Ottosson's OKLab reference: https://bottosson.github.io/posts/oklab/

/// A colour in OKLCH. `l` in [0, 1], `c` ≥ 0, `h` in degrees.
#[derive(Clone, Copy, Debug)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

/// A final, in-gamut colour: the (possibly chroma-reduced) OKLCH it came from plus 8-bit sRGB.
#[derive(Clone, Copy, Debug)]
pub struct Swatch {
    pub oklch: Oklch,
    pub rgb: [u8; 3],
}

impl Swatch {
    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.rgb[0], self.rgb[1], self.rgb[2])
    }

    /// WCAG 2.x relative luminance.
    pub fn luminance(&self) -> f64 {
        let lin = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let [r, g, b] = self.rgb;
        0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }
}

/// WCAG 2.x contrast ratio between two colours (1–21).
pub fn contrast(a: &Swatch, b: &Swatch) -> f64 {
    let (la, lb) = (a.luminance(), b.luminance());
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Linear sRGB, unclamped (components outside [0, 1] mean out of gamut).
fn to_linear_srgb(c: Oklch) -> [f64; 3] {
    let (a, b) = (c.c * c.h.to_radians().cos(), c.c * c.h.to_radians().sin());
    let l_ = c.l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = c.l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = c.l - 0.0894841775 * a - 1.2914855480 * b;
    let (l, m, s) = (l_.powi(3), m_.powi(3), s_.powi(3));
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ]
}

fn in_gamut(rgb: [f64; 3]) -> bool {
    const EPS: f64 = 1e-4;
    rgb.iter().all(|v| (-EPS..=1.0 + EPS).contains(v))
}

fn encode(v: f64) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let v = if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (v * 255.0).round() as u8
}

/// Map into sRGB by reducing chroma (lightness and hue are kept), then quantise.
/// Binary search is plenty for 8-bit output.
pub fn to_swatch(mut c: Oklch) -> Swatch {
    c.l = c.l.clamp(0.0, 1.0);
    if !in_gamut(to_linear_srgb(c)) {
        let (mut lo, mut hi) = (0.0, c.c);
        for _ in 0..32 {
            let mid = (lo + hi) / 2.0;
            if in_gamut(to_linear_srgb(Oklch { c: mid, ..c })) {
                lo = mid
            } else {
                hi = mid
            }
        }
        c.c = lo;
    }
    let lin = to_linear_srgb(c);
    Swatch {
        oklch: c,
        rgb: [encode(lin[0]), encode(lin[1]), encode(lin[2])],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_and_black() {
        assert_eq!(
            to_swatch(Oklch {
                l: 1.0,
                c: 0.0,
                h: 0.0
            })
            .rgb,
            [255, 255, 255]
        );
        assert_eq!(
            to_swatch(Oklch {
                l: 0.0,
                c: 0.0,
                h: 0.0
            })
            .rgb,
            [0, 0, 0]
        );
    }

    #[test]
    fn contrast_extremes() {
        let w = to_swatch(Oklch {
            l: 1.0,
            c: 0.0,
            h: 0.0,
        });
        let k = to_swatch(Oklch {
            l: 0.0,
            c: 0.0,
            h: 0.0,
        });
        assert!((contrast(&w, &k) - 21.0).abs() < 1e-9);
    }

    #[test]
    fn gamut_mapping_keeps_hue_and_lightness() {
        let s = to_swatch(Oklch {
            l: 0.7,
            c: 0.5,
            h: 150.0,
        });
        assert!(s.oklch.c < 0.5);
        assert!((s.oklch.l - 0.7).abs() < 1e-9 && (s.oklch.h - 150.0).abs() < 1e-9);
    }
}
