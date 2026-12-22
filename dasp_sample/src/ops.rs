pub mod f32 {
    /// Newton-Raphson square root implementation for f32.
    /// Uses bit manipulation for initial guess, then 3 iterations for ~6-7 decimal places.
    /// Accuracy: ~6-7 decimal places
    #[cfg(not(feature = "std"))]
    pub fn sqrt(x: f32) -> f32 {
        if x < 0.0 || x.is_nan() {
            return f32::NAN;
        }
        if x == 0.0 || x.is_infinite() {
            return x; // preserves +0.0, -0.0, and +inf
        }

        // Initial guess from bit manipulation: halve exponent, shift mantissa
        let bits = x.to_bits();
        let exp = (bits >> 23) & 0xff;
        let mant = bits & 0x7fffff;

        let unbiased = exp as i32 - 127;
        let sqrt_exp = (unbiased / 2 + 127) as u32;
        let guess_bits = (sqrt_exp << 23) | (mant >> 1);
        let mut guess = f32::from_bits(guess_bits);

        for _ in 0..3 {
            guess = 0.5 * (guess + x / guess);
        }
        guess
    }
    #[cfg(feature = "std")]
    #[inline]
    pub fn sqrt(x: f32) -> f32 {
        x.sqrt()
    }
}

pub mod f64 {
    /// Newton-Raphson square root implementation for f64.
    /// Uses bit manipulation for initial guess, then 4 iterations for ~14-15 decimal places.
    /// Accuracy: ~14-15 decimal places
    #[cfg(not(feature = "std"))]
    pub fn sqrt(x: f64) -> f64 {
        if x < 0.0 || x.is_nan() {
            return f64::NAN;
        }
        if x == 0.0 || x.is_infinite() {
            return x; // preserves +0.0, -0.0, and +inf
        }

        // Initial guess from bit manipulation: halve exponent, shift mantissa
        let bits = x.to_bits();
        let exp = (bits >> 52) & 0x7ff;
        let mant = bits & 0x000f_ffff_ffff_ffff;

        let unbiased = exp as i32 - 1023;
        let sqrt_exp = (unbiased / 2 + 1023) as u64;
        let guess_bits = (sqrt_exp << 52) | (mant >> 1);
        let mut guess = f64::from_bits(guess_bits);

        for _ in 0..4 {
            guess = 0.5 * (guess + x / guess);
        }
        guess
    }
    #[cfg(feature = "std")]
    #[inline]
    pub fn sqrt(x: f64) -> f64 {
        x.sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::{f32 as ops_f32, f64 as ops_f64};

    #[test]
    fn test_sqrt_special_values() {
        let inf32 = ops_f32::sqrt(f32::INFINITY);
        assert!(inf32.is_infinite() && inf32.is_sign_positive());
        assert!(ops_f32::sqrt(f32::NEG_INFINITY).is_nan());
        assert!(ops_f32::sqrt(f32::NAN).is_nan());
        assert!(ops_f32::sqrt(-1.0).is_nan());
        assert_eq!(ops_f32::sqrt(0.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(ops_f32::sqrt(-0.0).to_bits(), (-0.0f32).to_bits());

        let inf64 = ops_f64::sqrt(f64::INFINITY);
        assert!(inf64.is_infinite() && inf64.is_sign_positive());
        assert!(ops_f64::sqrt(f64::NEG_INFINITY).is_nan());
        assert!(ops_f64::sqrt(f64::NAN).is_nan());
        assert!(ops_f64::sqrt(-1.0).is_nan());
        assert_eq!(ops_f64::sqrt(0.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(ops_f64::sqrt(-0.0).to_bits(), (-0.0f64).to_bits());
    }
}
