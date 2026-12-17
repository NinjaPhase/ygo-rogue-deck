//! Small helpers shared across screens: timing curves and number text.

/// How far `x` is from `a` to `b`, as 0..1 (clamped).
pub fn progress(x: f32, a: f32, b: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

pub fn ease_out_cubic(p: f32) -> f32 {
    1.0 - (1.0 - p).powi(3)
}

/// Overshoots past 1 and settles back.
pub fn ease_out_back(p: f32) -> f32 {
    let c = 1.7;
    1.0 + (c + 1.0) * (p - 1.0).powi(3) + c * (p - 1.0).powi(2)
}

/// Eases in and out (0..1 to 0..1, flat at both ends).
pub fn smoothstep(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

/// `n` with commas between thousands ("12,345"); below 0 shows as 0.
pub fn grouped(n: impl Into<i64>) -> String {
    let s = n.into().max(0).to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_thousands_and_clamps_negatives() {
        assert_eq!(grouped(0u32), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(1234567u32), "1,234,567");
        assert_eq!(grouped(-5), "0");
    }

    #[test]
    fn curves_run_from_zero_to_one() {
        assert_eq!(progress(-1.0, 0.0, 2.0), 0.0);
        assert_eq!(progress(1.0, 0.0, 2.0), 0.5);
        assert_eq!(progress(3.0, 0.0, 2.0), 1.0);
        for f in [ease_out_cubic, ease_out_back, smoothstep] {
            assert!(f(0.0).abs() < 1e-6 && (f(1.0) - 1.0).abs() < 1e-6);
        }
    }
}
