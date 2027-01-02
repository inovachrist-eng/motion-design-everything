//! Deterministic low-discrepancy sampling with Owen-scrambled Sobol and Halton sequences.

/// Sequence pattern used to distribute samples within pixels and dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SamplePattern {
    #[default]
    Halton,
    Sobol,
}

/// Deterministic, order-independent sampler using Morton-indexed Owen-scrambled Sobol
/// or radical-inverse Halton sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeterministicSampler {
    pattern: SamplePattern,
    digits: u32,
    seed: u32,
}

impl DeterministicSampler {
    pub const PIXEL: u32 = 0;
    pub const LENS: u32 = 2;
    pub const TIME: u32 = 4;
    pub const VOLUME: u32 = 5;
    pub const LIGHT: u32 = 6;
    pub const BOUNCE: u32 = 8;

    /// Creates a deterministic sampler sized for up to `max_samples` samples per pixel.
    pub fn new(pattern: SamplePattern, max_samples: u32, seed: u64) -> Self {
        let digits = (u32::BITS - max_samples.saturating_sub(1).leading_zeros()).min(24);
        let folded_seed = (seed as u32) ^ ((seed >> 32) as u32).rotate_left(13);
        Self {
            pattern,
            digits,
            seed: hash_u32(folded_seed),
        }
    }

    pub fn pattern(&self) -> SamplePattern {
        self.pattern
    }

    /// Interleaves the bits of `x` and `y` into a 64-bit Morton (Z-order) index.
    #[inline]
    pub fn morton_index(x: u32, y: u32) -> u64 {
        spread_bits(x) | (spread_bits(y) << 1)
    }

    /// Returns a deterministic sample in `[0, 1)` for `(x, y, sample, frame, dim)`.
    #[inline]
    pub fn sample_1d(&self, x: u32, y: u32, sample: u32, frame: u32, dim: u32) -> f32 {
        match self.pattern {
            SamplePattern::Sobol => {
                let place =
                    (Self::morton_index(x, y) << self.digits).wrapping_add(u64::from(sample));
                let index = place as u32;
                let tile = (place >> 32) as u32;
                let scramble_seed = hash_u32(self.seed ^ hash_u32(dim / 2).wrapping_add(tile));
                let moment = hash_u32(scramble_seed ^ 0x5851_F42D);
                unit_float(
                    sobol_scrambled(index, dim, scramble_seed)
                        ^ sobol_scrambled(frame, dim, moment),
                )
            }
            SamplePattern::Halton => {
                const PRIMES: [u32; 16] =
                    [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53];
                let base = PRIMES[(dim as usize) % PRIMES.len()];
                let idx = sample.wrapping_add(1).wrapping_add(
                    hash_u32(
                        self.seed
                            ^ x.wrapping_mul(0x9E37_79B9)
                            ^ y.wrapping_mul(0x85EB_CA6B)
                            ^ frame,
                    ) & 0xFFFF,
                );
                radical_inverse(idx, base)
            }
        }
    }

    /// Returns a paired 2D sample in `[0, 1)^2` for dimensions `(dim, dim + 1)`.
    #[inline]
    pub fn sample_2d(&self, x: u32, y: u32, sample: u32, frame: u32, dim: u32) -> (f32, f32) {
        (
            self.sample_1d(x, y, sample, frame, dim),
            self.sample_1d(x, y, sample, frame, dim + 1),
        )
    }
}

#[inline]
fn unit_float(bits: u32) -> f32 {
    (bits >> 8) as f32 / 16_777_216.0
}

#[inline]
fn spread_bits(v: u32) -> u64 {
    let mut v = u64::from(v);
    for (shift, mask) in [
        (16, 0x0000_FFFF_0000_FFFF),
        (8, 0x00FF_00FF_00FF_00FF),
        (4, 0x0F0F_0F0F_0F0F_0F0F),
        (2, 0x3333_3333_3333_3333),
        (1, 0x5555_5555_5555_5555),
    ] {
        v = (v | (v << shift)) & mask;
    }
    v
}

#[inline]
fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

#[inline]
fn owen_scramble(mut x: u32, seed: u32) -> u32 {
    x ^= x.wrapping_mul(0x3D20_ADEA);
    x = x.wrapping_add(seed);
    x = x.wrapping_mul((seed >> 16) | 1);
    x ^= x.wrapping_mul(0x0552_6C56);
    x ^ x.wrapping_mul(0x53A2_2864)
}

#[inline]
fn sobol_scrambled(index: u32, dim: u32, seed: u32) -> u32 {
    let idx = owen_scramble(index.reverse_bits(), seed).reverse_bits();
    let mut digits = idx;
    if dim % 2 == 1 {
        for (shift, mask) in [
            (1, 0xAAAA_AAAA),
            (2, 0xCCCC_CCCC),
            (4, 0xF0F0_F0F0),
            (8, 0xFF00_FF00),
            (16, 0xFFFF_0000_u32),
        ] {
            digits ^= (digits & mask) >> shift;
        }
    }
    owen_scramble(digits, hash_u32(seed.wrapping_add(dim % 2 + 1))).reverse_bits()
}

#[inline]
fn radical_inverse(mut index: u32, base: u32) -> f32 {
    let inv_base = 1.0_f64 / f64::from(base);
    let mut f = inv_base;
    let mut result = 0.0_f64;
    while index > 0 {
        result += f * f64::from(index % base);
        index /= base;
        f *= inv_base;
    }
    result as f32
}
