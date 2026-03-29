use ndarray::{Array3, Axis, Zip};

// Minimal, pure-Rust color conversions for GUI parity and wasm compatibility

pub fn rgb_to_hsv(image: &Array3<f64>) -> Array3<f64> {
    let (_h, w, c) = image.dim();
    let mut out = image.clone(); // Clone to preserve alpha channel if present
    if c < 3 {
        return out;
    }

    // Parallelize over rows on native, sequential on WASM
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(unused_imports)]
    {
        use rayon::prelude::*;
        Zip::from(out.axis_iter_mut(Axis(0)))
            .and(image.axis_iter(Axis(0)))
            .par_for_each(|mut out_row, img_row| {
                for x in 0..w {
                    let r = img_row[[x, 0]].clamp(0.0, 1.0);
                    let g = img_row[[x, 1]].clamp(0.0, 1.0);
                    let b = img_row[[x, 2]].clamp(0.0, 1.0);
                    let max = r.max(g.max(b));
                    let min = r.min(g.min(b));
                    let delta = max - min;
                    let v = max;
                    let s = if max == 0.0 { 0.0 } else { delta / max };
                    let h_deg = if delta == 0.0 {
                        0.0
                    } else if max == r {
                        60.0 * (((g - b) / delta) % 6.0)
                    } else if max == g {
                        60.0 * (((b - r) / delta) + 2.0)
                    } else {
                        60.0 * (((r - g) / delta) + 4.0)
                    };
                    let mut h_norm = h_deg / 360.0;
                    if h_norm < 0.0 {
                        h_norm += 1.0;
                    }
                    out_row[[x, 0]] = h_norm;
                    out_row[[x, 1]] = s;
                    out_row[[x, 2]] = v;
                }
            });
    }

    #[cfg(target_arch = "wasm32")]
    {
        Zip::from(out.axis_iter_mut(Axis(0)))
            .and(image.axis_iter(Axis(0)))
            .for_each(|mut out_row, img_row| {
                for x in 0..w {
                    let r = img_row[[x, 0]].clamp(0.0, 1.0);
                    let g = img_row[[x, 1]].clamp(0.0, 1.0);
                    let b = img_row[[x, 2]].clamp(0.0, 1.0);
                    let max = r.max(g.max(b));
                    let min = r.min(g.min(b));
                    let delta = max - min;
                    let v = max;
                    let s = if max == 0.0 { 0.0 } else { delta / max };
                    let h_deg = if delta == 0.0 {
                        0.0
                    } else if max == r {
                        60.0 * (((g - b) / delta) % 6.0)
                    } else if max == g {
                        60.0 * (((b - r) / delta) + 2.0)
                    } else {
                        60.0 * (((r - g) / delta) + 4.0)
                    };
                    let mut h_norm = h_deg / 360.0;
                    if h_norm < 0.0 {
                        h_norm += 1.0;
                    }
                    out_row[[x, 0]] = h_norm;
                    out_row[[x, 1]] = s;
                    out_row[[x, 2]] = v;
                }
            });
    }
    out
}

pub fn hsv_to_rgb(image: &Array3<f64>) -> Array3<f64> {
    let (_h, w, c) = image.dim();
    let mut out = image.clone(); // Clone to preserve alpha channel if present
    if c < 3 {
        return out;
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[allow(unused_imports)]
    {
        use rayon::prelude::*;
        Zip::from(out.axis_iter_mut(Axis(0)))
            .and(image.axis_iter(Axis(0)))
            .par_for_each(|mut out_row, img_row| {
                for x in 0..w {
                    let h = img_row[[x, 0]].clamp(0.0, 1.0) * 360.0;
                    let s = img_row[[x, 1]].clamp(0.0, 1.0);
                    let v = img_row[[x, 2]].clamp(0.0, 1.0);
                    if s == 0.0 {
                        out_row[[x, 0]] = v;
                        out_row[[x, 1]] = v;
                        out_row[[x, 2]] = v;
                        continue;
                    }
                    let cch = v * s;
                    let xch = cch * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
                    let m = v - cch;
                    let (r1, g1, b1) = match h {
                        h if h < 60.0 => (cch, xch, 0.0),
                        h if h < 120.0 => (xch, cch, 0.0),
                        h if h < 180.0 => (0.0, cch, xch),
                        h if h < 240.0 => (0.0, xch, cch),
                        h if h < 300.0 => (xch, 0.0, cch),
                        _ => (cch, 0.0, xch),
                    };
                    out_row[[x, 0]] = (r1 + m).clamp(0.0, 1.0);
                    out_row[[x, 1]] = (g1 + m).clamp(0.0, 1.0);
                    out_row[[x, 2]] = (b1 + m).clamp(0.0, 1.0);
                }
            });
    }

    #[cfg(target_arch = "wasm32")]
    {
        Zip::from(out.axis_iter_mut(Axis(0)))
            .and(image.axis_iter(Axis(0)))
            .for_each(|mut out_row, img_row| {
                for x in 0..w {
                    let h = img_row[[x, 0]].clamp(0.0, 1.0) * 360.0;
                    let s = img_row[[x, 1]].clamp(0.0, 1.0);
                    let v = img_row[[x, 2]].clamp(0.0, 1.0);
                    if s == 0.0 {
                        out_row[[x, 0]] = v;
                        out_row[[x, 1]] = v;
                        out_row[[x, 2]] = v;
                        continue;
                    }
                    let cch = v * s;
                    let xch = cch * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
                    let m = v - cch;
                    let (r1, g1, b1) = match h {
                        h if h < 60.0 => (cch, xch, 0.0),
                        h if h < 120.0 => (xch, cch, 0.0),
                        h if h < 180.0 => (0.0, cch, xch),
                        h if h < 240.0 => (0.0, xch, cch),
                        h if h < 300.0 => (xch, 0.0, cch),
                        _ => (cch, 0.0, xch),
                    };
                    out_row[[x, 0]] = (r1 + m).clamp(0.0, 1.0);
                    out_row[[x, 1]] = (g1 + m).clamp(0.0, 1.0);
                    out_row[[x, 2]] = (b1 + m).clamp(0.0, 1.0);
                }
            });
    }
    out
}

// sRGB → linear → XYZ (D65) → Lab (CIE 1976)
pub fn rgb_to_lab(image: &Array3<f64>) -> Array3<f64> {
    let (_h, w, c) = image.dim();
    let mut out = image.clone(); // Clone to preserve alpha channel if present
    if c < 3 {
        return out;
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[allow(unused_imports)]
    {
        use rayon::prelude::*;
        Zip::from(out.axis_iter_mut(Axis(0)))
            .and(image.axis_iter(Axis(0)))
            .par_for_each(|mut out_row, img_row| {
                for x in 0..w {
                    let r = srgb_to_linear(img_row[[x, 0]].clamp(0.0, 1.0));
                    let g = srgb_to_linear(img_row[[x, 1]].clamp(0.0, 1.0));
                    let b = srgb_to_linear(img_row[[x, 2]].clamp(0.0, 1.0));
                    let (l, a, bb) = rgb_linear_to_lab(r, g, b);
                    out_row[[x, 0]] = l;
                    out_row[[x, 1]] = a;
                    out_row[[x, 2]] = bb;
                }
            });
    }

    #[cfg(target_arch = "wasm32")]
    {
        Zip::from(out.axis_iter_mut(Axis(0)))
            .and(image.axis_iter(Axis(0)))
            .for_each(|mut out_row, img_row| {
                for x in 0..w {
                    let r = srgb_to_linear(img_row[[x, 0]].clamp(0.0, 1.0));
                    let g = srgb_to_linear(img_row[[x, 1]].clamp(0.0, 1.0));
                    let b = srgb_to_linear(img_row[[x, 2]].clamp(0.0, 1.0));
                    let (l, a, bb) = rgb_linear_to_lab(r, g, b);
                    out_row[[x, 0]] = l;
                    out_row[[x, 1]] = a;
                    out_row[[x, 2]] = bb;
                    // Alpha channel already preserved from clone
                }
            });
    }
    out
}

/// Compute CIEDE2000 color difference between two Lab colors
/// Returns perceptually uniform color distance (ΔE 2000)
pub fn ciede2000(lab1: [f64; 3], lab2: [f64; 3]) -> f64 {
    let (l1, a1, b1) = (lab1[0], lab1[1], lab1[2]);
    let (l2, a2, b2) = (lab2[0], lab2[1], lab2[2]);

    // Step 1: Calculate C1, C2, C_bar (average chroma)
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let c_bar = (c1 + c2) / 2.0;

    // Step 2: Calculate G
    let c_bar7 = c_bar.powi(7);
    let g = 0.5 * (1.0 - (c_bar7 / (c_bar7 + 25.0_f64.powi(7))).sqrt());

    // Step 3: Calculate a' and C'
    let a1_prime = a1 * (1.0 + g);
    let a2_prime = a2 * (1.0 + g);
    let c1_prime = (a1_prime * a1_prime + b1 * b1).sqrt();
    let c2_prime = (a2_prime * a2_prime + b2 * b2).sqrt();

    // Step 4: Calculate h'
    let h1_prime = if b1 == 0.0 && a1_prime == 0.0 {
        0.0
    } else {
        let h = b1.atan2(a1_prime).to_degrees();
        if h >= 0.0 {
            h
        } else {
            h + 360.0
        }
    };
    let h2_prime = if b2 == 0.0 && a2_prime == 0.0 {
        0.0
    } else {
        let h = b2.atan2(a2_prime).to_degrees();
        if h >= 0.0 {
            h
        } else {
            h + 360.0
        }
    };

    // Step 5: Calculate ΔL', ΔC', ΔH'
    let delta_l_prime = l2 - l1;
    let delta_c_prime = c2_prime - c1_prime;

    let delta_h_prime = if c1_prime == 0.0 || c2_prime == 0.0 {
        0.0
    } else {
        let diff = h2_prime - h1_prime;
        if diff.abs() <= 180.0 {
            diff
        } else if diff > 180.0 {
            diff - 360.0
        } else {
            diff + 360.0
        }
    };

    let delta_hh_prime =
        2.0 * (c1_prime * c2_prime).sqrt() * (delta_h_prime / 2.0).to_radians().sin();

    // Step 6: Calculate L_bar', C_bar', h_bar'
    let l_bar_prime = (l1 + l2) / 2.0;
    let c_bar_prime = (c1_prime + c2_prime) / 2.0;

    let h_bar_prime = if c1_prime == 0.0 || c2_prime == 0.0 {
        h1_prime + h2_prime
    } else {
        let sum = h1_prime + h2_prime;
        let diff = (h1_prime - h2_prime).abs();
        if diff <= 180.0 {
            sum / 2.0
        } else if sum < 360.0 {
            (sum + 360.0) / 2.0
        } else {
            (sum - 360.0) / 2.0
        }
    };

    // Step 7: Calculate T
    let t = 1.0 - 0.17 * (h_bar_prime - 30.0).to_radians().cos()
        + 0.24 * (2.0 * h_bar_prime).to_radians().cos()
        + 0.32 * (3.0 * h_bar_prime + 6.0).to_radians().cos()
        - 0.20 * (4.0 * h_bar_prime - 63.0).to_radians().cos();

    // Step 8: Calculate S_L, S_C, S_H
    let l_bar_minus_50_sq = (l_bar_prime - 50.0).powi(2);
    let s_l = 1.0 + (0.015 * l_bar_minus_50_sq) / (20.0 + l_bar_minus_50_sq).sqrt();
    let s_c = 1.0 + 0.045 * c_bar_prime;
    let s_h = 1.0 + 0.015 * c_bar_prime * t;

    // Step 9: Calculate R_T
    let c_bar_prime7 = c_bar_prime.powi(7);
    let r_c = 2.0 * (c_bar_prime7 / (c_bar_prime7 + 25.0_f64.powi(7))).sqrt();
    let delta_theta = 30.0 * (-(((h_bar_prime - 275.0) / 25.0).powi(2))).exp();
    let r_t = -r_c * (2.0 * delta_theta).to_radians().sin();

    // Step 10: Calculate ΔE00
    let k_l = 1.0;
    let k_c = 1.0;
    let k_h = 1.0;

    let term_l = delta_l_prime / (k_l * s_l);
    let term_c = delta_c_prime / (k_c * s_c);
    let term_h = delta_hh_prime / (k_h * s_h);

    (term_l * term_l + term_c * term_c + term_h * term_h + r_t * term_c * term_h).sqrt()
}

fn srgb_to_linear(u: f64) -> f64 {
    if u <= 0.04045 {
        u / 12.92
    } else {
        ((u + 0.055) / 1.055).powf(2.4)
    }
}

fn rgb_linear_to_lab(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    // sRGB D65 → XYZ
    let x = r * 0.4124564 + g * 0.3575761 + b * 0.1804375;
    let y = r * 0.2126729 + g * 0.7151522 + b * 0.0721750;
    let z = r * 0.0193339 + g * 0.1191920 + b * 0.9503041;

    // Normalize by reference white (D65)
    let xr = x / 0.95047;
    let yr = y / 1.00000;
    let zr = z / 1.08883;

    let fx = f_lab(xr);
    let fy = f_lab(yr);
    let fz = f_lab(zr);

    let l = 116.0 * fy - 16.0;
    let a = 500.0 * (fx - fy);
    let b = 200.0 * (fy - fz);
    (l, a, b)
}

fn f_lab(t: f64) -> f64 {
    if t > (6.0_f64 / 29.0).powi(3) {
        t.cbrt()
    } else {
        t / (3.0 * (6.0_f64 / 29.0).powi(2)) + 4.0 / 29.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ciede2000_identical_colors() {
        // Identical colors should have ΔE = 0
        let lab1 = [50.0, 0.0, 0.0];
        let lab2 = [50.0, 0.0, 0.0];
        let delta = ciede2000(lab1, lab2);
        assert!(
            delta < 0.001,
            "Identical colors should have ΔE ≈ 0, got {}",
            delta
        );
    }

    #[test]
    fn test_ciede2000_known_pair() {
        // Known test case from literature: very similar grays
        let lab1 = [50.0, 2.6772, -79.7751];
        let lab2 = [50.0, 0.0, -82.7485];
        let delta = ciede2000(lab1, lab2);
        // Expected ΔE00 ≈ 2.0425 (from CIE paper)
        assert!(
            delta > 1.5 && delta < 2.5,
            "Known pair should have ΔE ≈ 2.04, got {}",
            delta
        );
    }

    #[test]
    fn test_ciede2000_different_colors() {
        // Very different colors should have large ΔE
        let lab1 = [0.0, 0.0, 0.0]; // Black
        let lab2 = [100.0, 0.0, 0.0]; // White
        let delta = ciede2000(lab1, lab2);
        assert!(
            delta > 50.0,
            "Very different colors should have large ΔE, got {}",
            delta
        );
    }
}
