//! Deterministic directional dispersion sea surface synthesis.

use std::f64::consts::TAU;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::field::hash_u32;

const GRAVITY: f64 = 9.81;
const CAPILLARY: f64 = 7.2e-5;

/// Spectral wave band centered on a dominant wavelength.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WaveBand {
    /// Dominant wavelength in meters.
    pub wavelength: f32,
    /// Root-mean-square elevation in meters.
    pub rms: f32,
    /// Log-normal wavenumber spread width.
    pub width: f32,
    /// Primary propagation direction over the XZ plane.
    pub direction: [f32; 2],
    /// Angular spreading exponent (`0` = isotropic).
    pub spread: f32,
}

impl Default for WaveBand {
    fn default() -> Self {
        Self {
            wavelength: 10.0,
            rms: 0.22,
            width: 0.35,
            direction: [1.0, 0.3],
            spread: 4.0,
        }
    }
}

/// Configuration for building a deterministic [`SeaSurface`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeaSpec {
    pub seed: u64,
    pub depth: f32,
    pub bands: Vec<WaveBand>,
}

impl Default for SeaSpec {
    fn default() -> Self {
        Self {
            seed: 2026,
            depth: 18.0,
            bands: vec![
                WaveBand {
                    wavelength: 14.0,
                    rms: 0.28,
                    width: 0.30,
                    direction: [0.95, 0.31],
                    spread: 5.0,
                },
                WaveBand {
                    wavelength: 4.5,
                    rms: 0.09,
                    width: 0.40,
                    direction: [0.65, 0.76],
                    spread: 2.5,
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct SeaComponent {
    dir: [f64; 2],
    k: f64,
    omega: f64,
    amplitude: f64,
    phase: f64,
}

/// Deterministic directional dispersion wave surface.
#[derive(Debug, Clone)]
pub struct SeaSurface {
    components: Vec<SeaComponent>,
    depth: f64,
    seed: u64,
}

fn angular_frequency(k: f64, depth: f64) -> f64 {
    let x = 2.0 * k * depth;
    let tanh_kd = if x < 44.0 {
        let e = x.exp_m1();
        e / (e + 2.0)
    } else {
        1.0
    };
    ((GRAVITY * k + CAPILLARY * k * k * k) * tanh_kd).sqrt()
}

fn seed_unit(seed: u64, index: u32, salt: u32) -> f64 {
    let lo = seed as u32;
    let hi = (seed >> 32) as u32;
    let h =
        hash_u32(hash_u32(lo ^ salt) ^ hash_u32(hi.wrapping_add(index.wrapping_mul(0x9e37_79b9))));
    f64::from(h) / 4_294_967_296.0
}

impl SeaSurface {
    /// Builds a deterministic [`SeaSurface`] from a [`SeaSpec`].
    pub fn new(spec: &SeaSpec) -> Self {
        let depth = f64::from(spec.depth.max(0.05));
        let mut components = Vec::new();
        const SUBWAVES_PER_BAND: usize = 8;

        for (b_idx, band) in spec.bands.iter().enumerate() {
            let base_k = TAU / f64::from(band.wavelength.max(0.05));
            let base_dir = Vec2::from_array(band.direction).normalize_or_zero();
            let base_dir = if base_dir == Vec2::ZERO {
                Vec2::X
            } else {
                base_dir
            };
            let base_angle = f64::from(base_dir.y.atan2(base_dir.x));
            let rms = f64::from(band.rms.max(0.0));
            let width = f64::from(band.width.max(0.01));
            let spread = f64::from(band.spread.max(0.0));
            let angle_sigma = 1.0 / (1.0 + spread).sqrt();

            let mut weights = [0.0_f64; SUBWAVES_PER_BAND];
            let mut weight_sum = 0.0_f64;
            let mut ks = [0.0_f64; SUBWAVES_PER_BAND];
            let mut dirs = [[0.0_f64; 2]; SUBWAVES_PER_BAND];
            let mut phases = [0.0_f64; SUBWAVES_PER_BAND];

            for s_idx in 0..SUBWAVES_PER_BAND {
                let id = (b_idx * 64 + s_idx) as u32;
                let u_k = seed_unit(spec.seed, id, 0x1357_9bdf) * 2.0 - 1.0;
                let u_ang = seed_unit(spec.seed, id, 0x2468_ace0) * 2.0 - 1.0;
                let u_phase = seed_unit(spec.seed, id, 0x9e37_79b9);

                let k = base_k * (u_k * width).exp();
                let ang = base_angle + u_ang * angle_sigma * std::f64::consts::FRAC_PI_2;
                let dir = [ang.cos(), ang.sin()];

                let w = (-0.5 * u_k * u_k).exp() * (-0.5 * u_ang * u_ang).exp();
                ks[s_idx] = k;
                dirs[s_idx] = dir;
                phases[s_idx] = u_phase * TAU;
                weights[s_idx] = w;
                weight_sum += w;
            }

            if weight_sum <= 1e-12 {
                continue;
            }

            for s_idx in 0..SUBWAVES_PER_BAND {
                let variance = rms * rms * (weights[s_idx] / weight_sum);
                let amplitude = (2.0 * variance).sqrt();
                let k = ks[s_idx];
                components.push(SeaComponent {
                    dir: dirs[s_idx],
                    k,
                    omega: angular_frequency(k, depth),
                    amplitude,
                    phase: phases[s_idx],
                });
            }
        }

        Self {
            components,
            depth,
            seed: spec.seed,
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn depth(&self) -> f32 {
        self.depth as f32
    }

    pub fn component_count(&self) -> usize {
        self.components.len()
    }

    /// Evaluates surface elevation (meters) at horizontal point `xz` and time `t` (seconds).
    pub fn elevation(&self, xz: Vec2, t: f32) -> f32 {
        let x = f64::from(xz.x);
        let z = f64::from(xz.y);
        let tf = f64::from(t);
        let mut h = 0.0_f64;
        for c in &self.components {
            let phase = (c.dir[0] * x + c.dir[1] * z) * c.k - c.omega * tf + c.phase;
            h += c.amplitude * phase.sin();
        }
        h as f32
    }

    /// Evaluates analytic surface slope `(dh/dx, dh/dz)` at `xz` and time `t`.
    pub fn slope(&self, xz: Vec2, t: f32) -> Vec2 {
        let x = f64::from(xz.x);
        let z = f64::from(xz.y);
        let tf = f64::from(t);
        let mut sx = 0.0_f64;
        let mut sz = 0.0_f64;
        for c in &self.components {
            let phase = (c.dir[0] * x + c.dir[1] * z) * c.k - c.omega * tf + c.phase;
            let deriv = c.amplitude * c.k * phase.cos();
            sx += c.dir[0] * deriv;
            sz += c.dir[1] * deriv;
        }
        Vec2::new(sx as f32, sz as f32)
    }

    /// Evaluates horizontal choppy crest displacement at `xz` and time `t`.
    pub fn chop_displacement(&self, xz: Vec2, t: f32, choppiness: f32) -> Vec2 {
        let x = f64::from(xz.x);
        let z = f64::from(xz.y);
        let tf = f64::from(t);
        let chop = f64::from(choppiness);
        let mut dx = 0.0_f64;
        let mut dz = 0.0_f64;
        for c in &self.components {
            let phase = (c.dir[0] * x + c.dir[1] * z) * c.k - c.omega * tf + c.phase;
            let shift = -chop * c.amplitude * phase.cos();
            dx += c.dir[0] * shift;
            dz += c.dir[1] * shift;
        }
        Vec2::new(dx as f32, dz as f32)
    }
}
