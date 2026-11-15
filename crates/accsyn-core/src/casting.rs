//! Safe casting helpers for bounded conversions used across all AccSyn crates.

/// Converts `f32` to `u8` by clamping to `[0.0, 255.0]` before truncating.
/// Use when the caller guarantees the value represents a small index or count.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[must_use]
pub fn f32_to_u8_clamped(value: f32) -> u8 {
    value.clamp(0.0, f32::from(u8::MAX)) as u8
}

/// Converts `f32` to `u16` by clamping to `[0.0, f16::MAX]` before truncating.
/// Use when the caller guarantees the value represents a moderate sized index or count.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[must_use]
pub fn f32_to_u16_clamped(value: f32) -> u16 {
    value.clamp(0.0, f32::from(u16::MAX)) as u16
}

/// Converts `f32` to `u32` by clamping to `[0.0, u32::MAX]` before truncating.
/// Use when the caller guarantees the value is a non-negative index or enum repr.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
#[must_use]
pub fn f32_to_u32_clamped(value: f32) -> u32 {
    // u32::MAX as f32 rounds up to 2^32 due to f32 precision; as-cast from f32 to u32
    // saturates at u32::MAX (Rust 1.45+ guaranteed), so the clamp is still correct.
    value.clamp(0.0, u32::MAX as f32) as u32
}

/// Converts `f32` to `usize` by clamping to `[0.0, usize::MAX]` before truncating.
/// Use for delay samples or other audio buffer offsets derived from f32 math.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
#[must_use]
pub fn f32_to_usize_clamped(value: f32) -> usize {
    // usize::MAX as f32 rounds up to 2^64 on 64-bit targets due to f32 precision; as-cast from f32
    // to usize saturates at usize::MAX (Rust 1.45+ guaranteed), so the clamp is still correct.
    value.clamp(0.0, usize::MAX as f32) as usize
}

/// Converts `f64` to `f32` by clamping to `[f32::MIN, f32::MAX]` before truncating.
/// Use when the caller guarantees the value can not exceed `f32::MAX`
#[allow(clippy::cast_possible_truncation)]
#[must_use]
pub fn f64_to_f32_clamped(value: f64) -> f32 {
    value.clamp(f64::from(f32::MIN), f64::from(f32::MAX)) as f32
}

/// Converts `f64` to `u32` by clamping to `[0.0, u32::MAX]` before truncating.
/// Use when the caller guarantees the value is a non-negative audio parameter (e.g., sample rate).
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
#[must_use]
pub fn f64_to_u32_clamped(value: f64) -> u32 {
    // f64 can represent u32::MAX exactly (unlike f32), so the clamp bound is precise.
    value.clamp(0.0, f64::from(u32::MAX)) as u32
}

/// Converts `i32` to `u8` by clamping to `[0, 255]` before converting.
/// Use for wave shape indices and similar small UI-sourced integers.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[must_use]
pub fn i32_to_u8_clamped(value: i32) -> u8 {
    value.clamp(0, i32::from(u8::MAX)) as u8
}

/// Converts `u32` to `u8` by clamping to `[0, 255]` before truncating.
/// Use when the caller guarantees the value is a non-negative index or count that may exceed a byte.
#[allow(clippy::cast_possible_truncation)]
#[must_use]
pub fn u32_to_u8_clamped(value: u32) -> u8 {
    value.clamp(0, u32::from(u8::MAX)) as u8
}

/// Converts `u32` to `i32` by clamping to `[0, i32::MAX]` before casting.
/// Use when the caller guarantees the value is non-negative but may exceed `i32::MAX`.
#[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
#[must_use]
pub fn u32_to_i32_clamped(value: u32) -> i32 {
    // i32::MAX is a compile-time-known non-negative constant, so the bound cast can't lose sign;
    // the result is post-clamped to i32::MAX, so the final cast back to i32 can't wrap either.
    value.clamp(0, i32::MAX as u32) as i32
}

/// Converts `usize` to `i32` by clamping to `[0, i32::MAX]` before casting.
/// Use when the caller guarantees the value is non-negative but may exceed `i32::MAX`.
#[allow(
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation
)]
#[must_use]
pub fn usize_to_i32_clamped(value: usize) -> i32 {
    // i32::MAX is a compile-time-known non-negative constant, so the bound cast can't lose sign;
    // the result is post-clamped to i32::MAX, so the final cast back to i32 can't wrap either.
    value.clamp(0, i32::MAX as usize) as i32
}

/// Converts `i32` to `i8` by clamping to `[-128, 127]` before truncating.
/// Use for cents/interval-style offsets known to be domain-bounded within a byte.
#[allow(clippy::cast_possible_truncation)]
#[must_use]
pub fn i32_to_i8_clamped(value: i32) -> i8 {
    value.clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8
}

/// Converts `f64` to `i32` by clamping to `[i32::MIN, i32::MAX]` before truncating.
/// Use when the caller guarantees the value is a signed audio parameter derived from f64 math.
#[allow(clippy::cast_possible_truncation)]
#[must_use]
pub fn f64_to_i32_clamped(value: f64) -> i32 {
    // f64 can represent both i32::MIN and i32::MAX exactly (unlike f32), so the clamp bounds are precise.
    value.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

/// Converts `f64` to `u16` by clamping to `[0.0, u16::MAX]` before truncating.
/// Use when the caller guarantees the value is a non-negative moderate-sized index or count derived from f64 math.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[must_use]
pub fn f64_to_u16_clamped(value: f64) -> u16 {
    value.clamp(0.0, f64::from(u16::MAX)) as u16
}

/// Converts `f32` to `i16` by clamping to `[i16::MIN, i16::MAX]` before truncating.
/// Use for signed cents/offset-style values known to fit within i16 range.
#[allow(clippy::cast_possible_truncation)]
#[must_use]
pub fn f32_to_i16_clamped(value: f32) -> i16 {
    // i16::MIN and i16::MAX are both exactly representable in f32, so the clamp bounds are precise.
    value.clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16
}

/// Converts `f32` to `i32` by clamping to `[i32::MIN, i32::MAX]` before truncating.
/// Use when the caller guarantees the value represents a display-scale integer derived from f32 math.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
#[must_use]
pub fn f32_to_i32_clamped(value: f32) -> i32 {
    // i32::MAX as f32 rounds up past the representable range due to f32 precision; as-cast from f32 to i32
    // saturates at i32::MIN/i32::MAX (Rust 1.45+ guaranteed), so the clamp is still correct.
    value.clamp(i32::MIN as f32, i32::MAX as f32) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::f32s_are_equal;

    #[test]
    fn f32_to_u8_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f32_to_u8_clamped(-1.0), 0);
        assert_eq!(f32_to_u8_clamped(0.0), 0);
        assert_eq!(f32_to_u8_clamped(128.4), 128);
        assert_eq!(f32_to_u8_clamped(255.0), 255);
        assert_eq!(f32_to_u8_clamped(256.0), 255);
        assert_eq!(f32_to_u8_clamped(f32::MAX), 255);
    }

    #[test]
    fn f32_to_u8_clamped_maps_non_finite_input_to_a_clamp_bound() {
        // `f32::clamp` propagates NaN as-is; the `as u8` cast then saturates NaN to 0, matching
        // Rust's documented float-to-int cast behavior (NaN -> 0) rather than panicking.
        assert_eq!(f32_to_u8_clamped(f32::NAN), 0);
        assert_eq!(f32_to_u8_clamped(f32::INFINITY), 255);
        assert_eq!(f32_to_u8_clamped(f32::NEG_INFINITY), 0);
    }

    #[test]
    fn f32_to_u16_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f32_to_u16_clamped(-1.0), 0);
        assert_eq!(f32_to_u16_clamped(0.0), 0);
        assert_eq!(f32_to_u16_clamped(12345.6), 12345);
        assert_eq!(f32_to_u16_clamped(65535.0), 65535);
        assert_eq!(f32_to_u16_clamped(70000.0), 65535);
    }

    #[test]
    fn f32_to_u16_clamped_maps_non_finite_input_to_a_clamp_bound() {
        assert_eq!(f32_to_u16_clamped(f32::NAN), 0);
        assert_eq!(f32_to_u16_clamped(f32::INFINITY), 65535);
        assert_eq!(f32_to_u16_clamped(f32::NEG_INFINITY), 0);
    }

    #[test]
    fn f32_to_u32_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f32_to_u32_clamped(-1.0), 0);
        assert_eq!(f32_to_u32_clamped(0.0), 0);
        assert_eq!(f32_to_u32_clamped(1000.0), 1000);
        assert_eq!(f32_to_u32_clamped(f32::MAX), u32::MAX);
    }

    #[test]
    fn f32_to_u32_clamped_maps_non_finite_input_to_a_clamp_bound() {
        assert_eq!(f32_to_u32_clamped(f32::NAN), 0);
        assert_eq!(f32_to_u32_clamped(f32::INFINITY), u32::MAX);
        assert_eq!(f32_to_u32_clamped(f32::NEG_INFINITY), 0);
    }

    #[test]
    fn f32_to_usize_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f32_to_usize_clamped(-1.0), 0);
        assert_eq!(f32_to_usize_clamped(0.0), 0);
        assert_eq!(f32_to_usize_clamped(2048.0), 2048);
        assert_eq!(f32_to_usize_clamped(f32::MAX), usize::MAX);
    }

    #[test]
    fn f32_to_usize_clamped_maps_non_finite_input_to_a_clamp_bound() {
        assert_eq!(f32_to_usize_clamped(f32::NAN), 0);
        assert_eq!(f32_to_usize_clamped(f32::INFINITY), usize::MAX);
        assert_eq!(f32_to_usize_clamped(f32::NEG_INFINITY), 0);
    }

    #[test]
    fn f64_to_f32_clamped_covers_in_range_and_over_range_values() {
        let expected = 0.0;
        assert!(f32s_are_equal(f64_to_f32_clamped(0.0), expected));
        let expected = 1.5;
        assert!(f32s_are_equal(f64_to_f32_clamped(1.5), expected));
        assert!(f32s_are_equal(f64_to_f32_clamped(f64::MAX), f32::MAX));
        assert!(f32s_are_equal(f64_to_f32_clamped(f64::MIN), f32::MIN));
    }

    #[test]
    fn f64_to_u32_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f64_to_u32_clamped(-1.0), 0);
        assert_eq!(f64_to_u32_clamped(0.0), 0);
        assert_eq!(f64_to_u32_clamped(48000.0), 48000);
        assert_eq!(f64_to_u32_clamped(f64::from(u32::MAX)), u32::MAX);
        assert_eq!(f64_to_u32_clamped(f64::from(u32::MAX) + 1000.0), u32::MAX);
    }

    #[test]
    fn i32_to_u8_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(i32_to_u8_clamped(-1), 0);
        assert_eq!(i32_to_u8_clamped(0), 0);
        assert_eq!(i32_to_u8_clamped(200), 200);
        assert_eq!(i32_to_u8_clamped(255), 255);
        assert_eq!(i32_to_u8_clamped(256), 255);
        assert_eq!(i32_to_u8_clamped(i32::MIN), 0);
        assert_eq!(i32_to_u8_clamped(i32::MAX), 255);
    }

    #[test]
    fn u32_to_u8_clamped_covers_in_range_and_over_range_values() {
        assert_eq!(u32_to_u8_clamped(0), 0);
        assert_eq!(u32_to_u8_clamped(200), 200);
        assert_eq!(u32_to_u8_clamped(255), 255);
        assert_eq!(u32_to_u8_clamped(256), 255);
        assert_eq!(u32_to_u8_clamped(u32::MAX), 255);
    }

    #[test]
    fn u32_to_i32_clamped_covers_in_range_and_over_range_values() {
        assert_eq!(u32_to_i32_clamped(0), 0);
        assert_eq!(u32_to_i32_clamped(1000), 1000);
        assert_eq!(
            u32_to_i32_clamped(u32::try_from(i32::MAX).unwrap()),
            i32::MAX
        );
        assert_eq!(u32_to_i32_clamped(u32::MAX), i32::MAX);
    }

    #[test]
    fn usize_to_i32_clamped_covers_in_range_and_over_range_values() {
        assert_eq!(u32_to_i32_clamped(0), 0);
        assert_eq!(u32_to_i32_clamped(1000), 1000);
        assert_eq!(
            u32_to_i32_clamped(u32::try_from(i32::MAX).unwrap()),
            i32::MAX
        );
        assert_eq!(u32_to_i32_clamped(u32::MAX), i32::MAX);
    }

    #[test]
    fn i32_to_i8_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(i32_to_i8_clamped(-200), -128);
        assert_eq!(i32_to_i8_clamped(-128), -128);
        assert_eq!(i32_to_i8_clamped(-1), -1);
        assert_eq!(i32_to_i8_clamped(0), 0);
        assert_eq!(i32_to_i8_clamped(127), 127);
        assert_eq!(i32_to_i8_clamped(200), 127);
        assert_eq!(i32_to_i8_clamped(i32::MIN), -128);
        assert_eq!(i32_to_i8_clamped(i32::MAX), 127);
    }

    #[test]
    fn f64_to_i32_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f64_to_i32_clamped(-1000.0), -1000);
        assert_eq!(f64_to_i32_clamped(0.0), 0);
        assert_eq!(f64_to_i32_clamped(1000.0), 1000);
        assert_eq!(f64_to_i32_clamped(f64::from(i32::MIN)), i32::MIN);
        assert_eq!(f64_to_i32_clamped(f64::from(i32::MAX)), i32::MAX);
        assert_eq!(f64_to_i32_clamped(f64::from(i32::MIN) - 1000.0), i32::MIN);
        assert_eq!(f64_to_i32_clamped(f64::from(i32::MAX) + 1000.0), i32::MAX);
    }

    #[test]
    fn f64_to_i32_clamped_maps_non_finite_input_to_a_clamp_bound() {
        assert_eq!(f64_to_i32_clamped(f64::NAN), 0);
        assert_eq!(f64_to_i32_clamped(f64::INFINITY), i32::MAX);
        assert_eq!(f64_to_i32_clamped(f64::NEG_INFINITY), i32::MIN);
    }

    #[test]
    fn f64_to_u16_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f64_to_u16_clamped(-1.0), 0);
        assert_eq!(f64_to_u16_clamped(0.0), 0);
        assert_eq!(f64_to_u16_clamped(12345.6), 12345);
        assert_eq!(f64_to_u16_clamped(65535.0), 65535);
        assert_eq!(f64_to_u16_clamped(70000.0), 65535);
    }

    #[test]
    fn f64_to_u16_clamped_maps_non_finite_input_to_a_clamp_bound() {
        assert_eq!(f64_to_u16_clamped(f64::NAN), 0);
        assert_eq!(f64_to_u16_clamped(f64::INFINITY), 65535);
        assert_eq!(f64_to_u16_clamped(f64::NEG_INFINITY), 0);
    }

    #[test]
    fn f32_to_i16_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f32_to_i16_clamped(-40000.0), i16::MIN);
        assert_eq!(f32_to_i16_clamped(-1.0), -1);
        assert_eq!(f32_to_i16_clamped(0.0), 0);
        assert_eq!(f32_to_i16_clamped(1200.0), 1200);
        assert_eq!(f32_to_i16_clamped(40000.0), i16::MAX);
        assert_eq!(f32_to_i16_clamped(f32::from(i16::MIN)), i16::MIN);
        assert_eq!(f32_to_i16_clamped(f32::from(i16::MAX)), i16::MAX);
    }

    #[test]
    fn f32_to_i16_clamped_maps_non_finite_input_to_a_clamp_bound() {
        assert_eq!(f32_to_i16_clamped(f32::NAN), 0);
        assert_eq!(f32_to_i16_clamped(f32::INFINITY), i16::MAX);
        assert_eq!(f32_to_i16_clamped(f32::NEG_INFINITY), i16::MIN);
    }

    #[test]
    fn f32_to_i32_clamped_covers_negative_in_range_and_over_range_values() {
        assert_eq!(f32_to_i32_clamped(-1000.0), -1000);
        assert_eq!(f32_to_i32_clamped(0.0), 0);
        assert_eq!(f32_to_i32_clamped(1000.0), 1000);
        assert_eq!(f32_to_i32_clamped(f32::MIN), i32::MIN);
        assert_eq!(f32_to_i32_clamped(f32::MAX), i32::MAX);
    }

    #[test]
    fn f32_to_i32_clamped_maps_non_finite_input_to_a_clamp_bound() {
        assert_eq!(f32_to_i32_clamped(f32::NAN), 0);
        assert_eq!(f32_to_i32_clamped(f32::INFINITY), i32::MAX);
        assert_eq!(f32_to_i32_clamped(f32::NEG_INFINITY), i32::MIN);
    }
}
