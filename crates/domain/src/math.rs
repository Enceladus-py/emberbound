//! Exact maths for gameplay (#410): the same bits on every device.
//!
//! `f32::sin`, `atan2` and friends call the platform's maths library, which
//! rounds differently on different systems (glibc versions, Android, the
//! web), so one seed could play out differently on two devices. Gameplay
//! code calls these instead: they are the pure-Rust `libm`, identical
//! everywhere. Glam's own angle maths uses `libm` too, through Bevy's `libm`
//! feature. `clippy.toml` disallows the std methods so none slip back in.

/// A float the exact maths takes: `f32` or `f64`.
pub trait Real: Copy {
    #[doc(hidden)]
    fn apply(self, f32: fn(f32) -> f32, f64: fn(f64) -> f64) -> Self;
    #[doc(hidden)]
    fn apply2(self, other: Self, f32: fn(f32, f32) -> f32, f64: fn(f64, f64) -> f64) -> Self;
}

impl Real for f32 {
    fn apply(self, f: fn(f32) -> f32, _: fn(f64) -> f64) -> Self {
        f(self)
    }
    fn apply2(self, other: Self, f: fn(f32, f32) -> f32, _: fn(f64, f64) -> f64) -> Self {
        f(self, other)
    }
}

impl Real for f64 {
    fn apply(self, _: fn(f32) -> f32, f: fn(f64) -> f64) -> Self {
        f(self)
    }
    fn apply2(self, other: Self, _: fn(f32, f32) -> f32, f: fn(f64, f64) -> f64) -> Self {
        f(self, other)
    }
}

macro_rules! unary {
    ($($(#[$doc:meta])* $name:ident: $f32:ident, $f64:ident;)*) => {$(
        $(#[$doc])*
        #[inline]
        pub fn $name<T: Real>(x: T) -> T {
            x.apply(libm::$f32, libm::$f64)
        }
    )*};
}

macro_rules! binary {
    ($($(#[$doc:meta])* $name:ident: $f32:ident, $f64:ident;)*) => {$(
        $(#[$doc])*
        #[inline]
        pub fn $name<T: Real>(x: T, y: T) -> T {
            x.apply2(y, libm::$f32, libm::$f64)
        }
    )*};
}

unary! {
    sin: sinf, sin;
    cos: cosf, cos;
    tan: tanf, tan;
    asin: asinf, asin;
    acos: acosf, acos;
    atan: atanf, atan;
    sinh: sinhf, sinh;
    cosh: coshf, cosh;
    tanh: tanhf, tanh;
    asinh: asinhf, asinh;
    acosh: acoshf, acosh;
    atanh: atanhf, atanh;
    exp: expf, exp;
    exp2: exp2f, exp2;
    exp_m1: expm1f, expm1;
    ln: logf, log;
    ln_1p: log1pf, log1p;
    log2: log2f, log2;
    log10: log10f, log10;
    cbrt: cbrtf, cbrt;
}

binary! {
    /// `y.atan2(x)`, as `atan2(y, x)`.
    atan2: atan2f, atan2;
    /// `x.powf(y)`.
    powf: powf, pow;
    /// `x.hypot(y)`.
    hypot: hypotf, hypot;
}

/// `x.log(base)`.
#[inline]
pub fn log<T: Real>(x: T, base: T) -> T {
    x.apply2(base, |x, b| libm::logf(x) / libm::logf(b), |x, b| libm::log(x) / libm::log(b))
}

/// `x.sin_cos()`.
#[inline]
pub fn sin_cos<T: Real>(x: T) -> (T, T) {
    (sin(x), cos(x))
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)] // compares with std on purpose
mod tests {
    use super::*;

    #[test]
    fn the_exact_maths_agrees_with_std_to_within_rounding() {
        for i in -400..400 {
            let x = i as f32 * 0.037;
            assert!((sin(x) - x.sin()).abs() < 1e-6, "{x}");
            assert!((atan2(x, 1.5) - x.atan2(1.5)).abs() < 1e-6, "{x}");
            assert!((exp(x / 4.0) - (x / 4.0).exp()).abs() < 1e-4 * (x / 4.0).exp(), "{x}");
        }
        let (s, c) = sin_cos(0.5_f64);
        assert!((s - 0.5_f64.sin()).abs() < 1e-12 && (c - 0.5_f64.cos()).abs() < 1e-12);
    }

    /// The bits of a few values, fixed: these must never change between
    /// devices or toolchains, or seeded runs would differ.
    #[test]
    fn the_exact_maths_gives_the_same_bits_everywhere() {
        let bits = [sin(1.0_f32), atan2(0.3_f32, -0.7), asin(0.42_f32), exp(2.5_f32), hypot(3.0_f32, 4.5)]
            .map(f32::to_bits);
        assert_eq!(bits, EXPECTED, "got {bits:08x?}");
    }

    const EXPECTED: [u32; 5] = [0x3f576aa4, 0x402f261b, 0x3eddec8b, 0x4142eb7f, 0x40ad1104];
}
