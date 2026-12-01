//! Deterministic, splittable RNG (PCG32 + SplitMix64 seeding).
//! Every stochastic decision in the sim draws from a stream derived from
//! (scenario seed, element id, tick) so runs are reproducible and
//! independent of iteration order / threading.
use crate::fmath::DetMath;

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
    inc: u64,
}

#[inline]
pub fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut r = Rng { state: 0, inc: (splitmix(seed ^ 0xDA3E_39CB_94B9_5BDB) << 1) | 1 };
        r.state = splitmix(seed);
        r.next_u32();
        r
    }
    /// Derive an independent stream from a seed and two keys.
    pub fn stream(seed: u64, a: u64, b: u64) -> Self {
        Rng::new(splitmix(seed ^ splitmix(a.wrapping_mul(0x9E37_79B9) ^ splitmix(b))))
    }
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6364136223846793005).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }
    /// Uniform in [0,1)
    #[inline]
    pub fn f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }
    #[inline]
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
    /// Approx normal(0,1) (Irwin-Hall with 4 samples; cheap and bounded).
    pub fn normal(&mut self) -> f32 {
        (self.f32() + self.f32() + self.f32() + self.f32() - 2.0) * 1.732
    }
    /// Poisson sample. Exact (Knuth) for small lambda, normal approx for large.
    pub fn poisson(&mut self, lambda: f32) -> f32 {
        if lambda <= 0.0 {
            return 0.0;
        }
        if lambda < 30.0 {
            let l = (-lambda).dexp();
            let mut k = 0.0;
            let mut p = 1.0;
            loop {
                p *= self.f32();
                if p <= l {
                    return k;
                }
                k += 1.0;
                if k > 200.0 {
                    return k;
                }
            }
        }
        (lambda + lambda.sqrt() * self.normal()).max(0.0).round()
    }
}
