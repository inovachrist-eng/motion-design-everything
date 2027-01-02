//! Deterministic procedural physical fields: wind velocity with gusts and
//! turbulence, plus directional multi-harmonic wave height and gradient fields.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

/// Deterministic integer hash used for lattice noise.
#[inline]
pub fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline]
fn hash_lattice_3d(ix: i32, iy: i32, iz: i32, seed: u32) -> f32 {
    let h = hash_u32(
        seed ^ hash_u32(ix as u32)
            ^ hash_u32((iy as u32).wrapping_mul(0x9e37_79b9))
            ^ hash_u32((iz as u32).wrapping_mul(0x85eb_ca6b)),
    );
    (h as f32) * (1.0 / 4_294_967_296.0)
}

#[inline]
fn hash_lattice_2d(ix: i32, iz: i32, seed: u32) -> f32 {
    let h = hash_u32(seed ^ hash_u32(ix as u32) ^ hash_u32((iz as u32).wrapping_mul(0x9e37_79b9)));
    (h as f32) * (1.0 / 4_294_967_296.0)
}

#[inline]
fn smooth_fade(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smoothstep interpolation on `[edge0, edge1]`.
#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = edge1 - edge0;
    if denom.abs() <= f32::EPSILON {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / denom).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Deterministic 3D value noise in `[0, 1)`.
pub fn value_noise_3d(p: Vec3, seed: u32) -> f32 {
    let ix = p.x.floor() as i32;
    let iy = p.y.floor() as i32;
    let iz = p.z.floor() as i32;

    let fx = smooth_fade(p.x - ix as f32);
    let fy = smooth_fade(p.y - iy as f32);
    let fz = smooth_fade(p.z - iz as f32);

    let c000 = hash_lattice_3d(ix, iy, iz, seed);
    let c100 = hash_lattice_3d(ix + 1, iy, iz, seed);
    let c010 = hash_lattice_3d(ix, iy + 1, iz, seed);
    let c110 = hash_lattice_3d(ix + 1, iy + 1, iz, seed);
    let c001 = hash_lattice_3d(ix, iy, iz + 1, seed);
    let c101 = hash_lattice_3d(ix + 1, iy, iz + 1, seed);
    let c011 = hash_lattice_3d(ix, iy + 1, iz + 1, seed);
    let c111 = hash_lattice_3d(ix + 1, iy + 1, iz + 1, seed);

    let x00 = lerp(c000, c100, fx);
    let x10 = lerp(c010, c110, fx);
    let x01 = lerp(c001, c101, fx);
    let x11 = lerp(c011, c111, fx);

    let y0 = lerp(x00, x10, fy);
    let y1 = lerp(x01, x11, fy);

    lerp(y0, y1, fz)
}

/// Deterministic 2D value noise in `[0, 1)`.
pub fn value_noise_2d(p: Vec2, seed: u32) -> f32 {
    let ix = p.x.floor() as i32;
    let iz = p.y.floor() as i32;

    let fx = smooth_fade(p.x - ix as f32);
    let fz = smooth_fade(p.y - iz as f32);

    let c00 = hash_lattice_2d(ix, iz, seed);
    let c10 = hash_lattice_2d(ix + 1, iz, seed);
    let c01 = hash_lattice_2d(ix, iz + 1, seed);
    let c11 = hash_lattice_2d(ix + 1, iz + 1, seed);

    let x0 = lerp(c00, c10, fx);
    let x1 = lerp(c01, c11, fx);

    lerp(x0, x1, fz)
}

/// Deterministic 3D hash-lattice fractional Brownian motion in `[0, 1]`.
pub fn fbm3(p: Vec3, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0_f32;
    let mut norm = 0.0_f32;
    let mut amp = 0.5_f32;
    let mut freq = 1.0_f32;
    for octave in 0..octaves {
        let octave_seed = seed.wrapping_add(octave.wrapping_mul(0x9e37_79b9));
        sum += value_noise_3d(p * freq, octave_seed) * amp;
        norm += amp;
        freq *= 2.02;
        amp *= 0.5;
    }
    if norm > 0.0 {
        sum / norm
    } else {
        0.0
    }
}

/// Deterministic 2D hash-lattice fractional Brownian motion in `[0, 1]`.
pub fn fbm2(p: Vec2, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0_f32;
    let mut norm = 0.0_f32;
    let mut amp = 0.5_f32;
    let mut freq = 1.0_f32;
    for octave in 0..octaves {
        let octave_seed = seed.wrapping_add(octave.wrapping_mul(0x7f4a_7c15));
        sum += value_noise_2d(p * freq, octave_seed) * amp;
        norm += amp;
        freq *= 2.03;
        amp *= 0.5;
    }
    if norm > 0.0 {
        sum / norm
    } else {
        0.0
    }
}

/// Time-evolving 3D wind velocity field with base drift, periodic gusts, and
/// deterministic 3D hash-lattice fBM turbulence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindField {
    pub base_velocity: Vec3,
    pub gust_amplitude: f32,
    pub gust_frequency_hz: f32,
    pub turbulence_scale: f32,
    pub seed: u32,
}

impl Default for WindField {
    fn default() -> Self {
        Self {
            base_velocity: Vec3::new(3.5, 0.0, 1.2),
            gust_amplitude: 1.8,
            gust_frequency_hz: 0.25,
            turbulence_scale: 0.35,
            seed: 1337,
        }
    }
}

impl WindField {
    /// Creates a new [`WindField`] with an explicit deterministic seed.
    pub fn new(
        base_velocity: Vec3,
        gust_amplitude: f32,
        gust_frequency_hz: f32,
        turbulence_scale: f32,
    ) -> Self {
        Self {
            base_velocity,
            gust_amplitude,
            gust_frequency_hz,
            turbulence_scale,
            seed: 1337,
        }
    }

    /// Evaluates the instantaneous wind vector at world position `p` and time `t` (seconds).
    pub fn sample(&self, p: Vec3, t: f32) -> Vec3 {
        let phase = t * self.gust_frequency_hz * TAU;
        let gust =
            0.55 * phase.sin() + 0.30 * (phase * 1.73 + 1.1).sin() + 0.15 * (phase * 3.1).cos();
        let dir = self.base_velocity.normalize_or_zero();
        let drifted = self.base_velocity + dir * (gust * self.gust_amplitude);

        let turb_p = p * self.turbulence_scale - self.base_velocity * (t * 0.15);
        let nx = fbm3(turb_p, 2, self.seed) * 2.0 - 1.0;
        let ny = fbm3(
            turb_p + Vec3::new(11.3, 4.7, -8.1),
            2,
            self.seed.wrapping_add(17),
        ) * 2.0
            - 1.0;
        let nz = fbm3(
            turb_p + Vec3::new(-5.2, 17.1, 3.4),
            2,
            self.seed.wrapping_add(31),
        ) * 2.0
            - 1.0;
        let turb_amp = 0.35 * self.gust_amplitude;

        drifted + Vec3::new(nx, ny * 0.35, nz) * turb_amp
    }

    /// Normalized gust envelope at the origin, clamped to `[0.2, 2.5]`.
    pub fn gust_envelope(&self, t: f32) -> f32 {
        let speed = self.sample(Vec3::ZERO, t).length();
        let base = self.base_velocity.length().max(0.1);
        (speed / base).clamp(0.2, 2.5)
    }
}

/// A single directional harmonic component inside a [`WaveField`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveHarmonic {
    pub direction: Vec2,
    pub amplitude: f32,
    pub wavelength: f32,
    pub speed: f32,
    pub phase_offset: f32,
}

/// Directional multi-harmonic wave height and gradient field over the XZ plane.
#[derive(Debug, Clone, PartialEq)]
pub struct WaveField {
    pub harmonics: Vec<WaveHarmonic>,
    pub seed: u32,
}

impl Default for WaveField {
    fn default() -> Self {
        Self {
            harmonics: vec![
                WaveHarmonic {
                    direction: Vec2::new(1.0, 0.25).normalize(),
                    amplitude: 0.35,
                    wavelength: 12.0,
                    speed: 2.8,
                    phase_offset: 0.0,
                },
                WaveHarmonic {
                    direction: Vec2::new(0.75, 0.66).normalize(),
                    amplitude: 0.16,
                    wavelength: 6.4,
                    speed: 2.1,
                    phase_offset: 1.15,
                },
                WaveHarmonic {
                    direction: Vec2::new(-0.32, 0.95).normalize(),
                    amplitude: 0.08,
                    wavelength: 3.1,
                    speed: 1.5,
                    phase_offset: 2.4,
                },
            ],
            seed: 4242,
        }
    }
}

impl WaveField {
    /// Creates a [`WaveField`] with a single primary swell plus two derived harmonics.
    pub fn from_primary(amplitude: f32, wavelength: f32, speed: f32, direction: Vec2) -> Self {
        let d = direction.normalize_or_zero();
        let d = if d == Vec2::ZERO { Vec2::X } else { d };
        let d2 = Vec2::new(d.x * 0.85 - d.y * 0.52, d.x * 0.52 + d.y * 0.85).normalize();
        let d3 = Vec2::new(d.x * 0.45 + d.y * 0.89, -d.x * 0.89 + d.y * 0.45).normalize();
        Self {
            harmonics: vec![
                WaveHarmonic {
                    direction: d,
                    amplitude: amplitude * 0.65,
                    wavelength: wavelength.max(0.1),
                    speed,
                    phase_offset: 0.0,
                },
                WaveHarmonic {
                    direction: d2,
                    amplitude: amplitude * 0.25,
                    wavelength: (wavelength / 1.65).max(0.1),
                    speed: speed * 1.25,
                    phase_offset: 0.8,
                },
                WaveHarmonic {
                    direction: d3,
                    amplitude: amplitude * 0.10,
                    wavelength: (wavelength / 2.85).max(0.1),
                    speed: speed * 1.6,
                    phase_offset: 1.9,
                },
            ],
            seed: 4242,
        }
    }

    /// Evaluates the surface elevation `y` at horizontal coordinate `xz` and time `t`.
    pub fn height(&self, xz: Vec2, t: f32) -> f32 {
        let mut h = 0.0_f32;
        for band in &self.harmonics {
            let d = band.direction.normalize_or_zero();
            let k = TAU / band.wavelength.max(0.1);
            let phase = xz.dot(d) * k - t * band.speed * k + band.phase_offset;
            h += band.amplitude * phase.sin();
        }
        h
    }

    /// Evaluates the analytic horizontal gradient `(dh/dx, dh/dz)` at `xz` and time `t`.
    pub fn gradient(&self, xz: Vec2, t: f32) -> Vec2 {
        let mut grad = Vec2::ZERO;
        for band in &self.harmonics {
            let d = band.direction.normalize_or_zero();
            let k = TAU / band.wavelength.max(0.1);
            let phase = xz.dot(d) * k - t * band.speed * k + band.phase_offset;
            let slope = band.amplitude * k * phase.cos();
            grad += d * slope;
        }
        grad
    }

    /// Evaluates surface elevation and analytic gradient together.
    pub fn sample(&self, xz: Vec2, t: f32) -> (f32, Vec2) {
        (self.height(xz, t), self.gradient(xz, t))
    }

    /// Returns a foam intensity estimate in `[0, 1]` driven by crest height and fBM noise.
    pub fn foam(&self, xz: Vec2, t: f32) -> f32 {
        let max_amp: f32 = self.harmonics.iter().map(|h| h.amplitude.abs()).sum();
        if max_amp <= f32::EPSILON {
            return 0.0;
        }
        let normalized_h = (self.height(xz, t) / max_amp) * 0.5 + 0.5;
        let crest = smoothstep(0.38, 0.92, normalized_h);
        let noise = fbm2(xz * 3.2 - Vec2::splat(t * 0.35), 3, self.seed);
        (crest * smoothstep(0.42, 0.78, noise)).clamp(0.0, 1.0)
    }
}
