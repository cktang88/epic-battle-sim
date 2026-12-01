//! Deterministic transcendental math. The platform libms differ in the last bit (glibc on native,
//! a port of musl in the wasm target's std), and the simulation is chaotic, so a one-ulp difference
//! in a `sin` becomes a different battle within a few minutes of contact. Every transcendental in
//! the simulation goes through the pure-Rust `libm` crate instead, which gives identical results on
//! every target, so the CLI and the web viewer (WASM) run the same battle bit for bit.
//!
//! Use the `d`-prefixed methods (`x.dsin()`, `y.datan2(x)`, `b.dpowf(e)`, ...) in place of the std
//! ones; `tests/fmath_guard.rs` fails if a std transcendental call reappears in `src/`. Exact IEEE
//! operations (`sqrt`, `abs`, `floor`, `round`, `min`/`max`, `powi`, `to_degrees`, ...) are already
//! identical across targets and stay as they are.

pub trait DetMath: Sized {
    fn dsin(self) -> Self;
    fn dcos(self) -> Self;
    fn dtan(self) -> Self;
    fn dasin(self) -> Self;
    fn dacos(self) -> Self;
    fn datan(self) -> Self;
    fn datan2(self, x: Self) -> Self;
    fn dsin_cos(self) -> (Self, Self);
    fn dexp(self) -> Self;
    fn dexp2(self) -> Self;
    fn dln(self) -> Self;
    fn dlog2(self) -> Self;
    fn dlog10(self) -> Self;
    fn dpowf(self, e: Self) -> Self;
    fn dtanh(self) -> Self;
    fn dhypot(self, y: Self) -> Self;
}

macro_rules! det_impl {
    ($t:ty, $sin:ident, $cos:ident, $tan:ident, $asin:ident, $acos:ident, $atan:ident, $atan2:ident, $sincos:ident,
     $exp:ident, $exp2:ident, $log:ident, $log2:ident, $log10:ident, $pow:ident, $tanh:ident, $hypot:ident) => {
        impl DetMath for $t {
            #[inline] fn dsin(self) -> Self { libm::$sin(self) }
            #[inline] fn dcos(self) -> Self { libm::$cos(self) }
            #[inline] fn dtan(self) -> Self { libm::$tan(self) }
            #[inline] fn dasin(self) -> Self { libm::$asin(self) }
            #[inline] fn dacos(self) -> Self { libm::$acos(self) }
            #[inline] fn datan(self) -> Self { libm::$atan(self) }
            #[inline] fn datan2(self, x: Self) -> Self { libm::$atan2(self, x) }
            #[inline] fn dsin_cos(self) -> (Self, Self) { libm::$sincos(self) }
            #[inline] fn dexp(self) -> Self { libm::$exp(self) }
            #[inline] fn dexp2(self) -> Self { libm::$exp2(self) }
            #[inline] fn dln(self) -> Self { libm::$log(self) }
            #[inline] fn dlog2(self) -> Self { libm::$log2(self) }
            #[inline] fn dlog10(self) -> Self { libm::$log10(self) }
            #[inline] fn dpowf(self, e: Self) -> Self { libm::$pow(self, e) }
            #[inline] fn dtanh(self) -> Self { libm::$tanh(self) }
            #[inline] fn dhypot(self, y: Self) -> Self { libm::$hypot(self, y) }
        }
    };
}
det_impl!(f32, sinf, cosf, tanf, asinf, acosf, atanf, atan2f, sincosf, expf, exp2f, logf, log2f, log10f, powf, tanhf, hypotf);
det_impl!(f64, sin, cos, tan, asin, acos, atan, atan2, sincos, exp, exp2, log, log2, log10, pow, tanh, hypot);
