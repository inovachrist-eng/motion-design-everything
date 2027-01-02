//! Deterministic strand and fiber simulation with XPBD distance/bending constraints
//! and Reynolds-number cylinder aerodynamic drag.
//!
//! Each substep applies gravity and implicit cylinder drag (fitted across Stokes to
//! inertial regimes using only `+`, `-`, `*`, `/`, and `sqrt`), solves bending along
//! each whole strand with a direct pentadiagonal LDL^T solver, iterates tridiagonal
//! stretch sweeps until lengths settle, and resolves static SDF contacts with friction.

use std::f32::consts::PI;

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Maximum total vertices allowed in a strand bundle (4,194,304).
pub const MAX_STRAND_VERTICES: usize = 1 << 22;

/// Keeps normalized directions finite when two vertices nearly coincide.
const MIN_LENGTH: f32 = 1e-9;

/// Smallest spring compliance relative to inverse vertex mass.
const MIN_COMPLIANCE: f32 = 1e-4;

/// Relative segment-length tolerance accepted by the iterative stretch solver.
const TOLERANCE: f32 = 1e-2;

/// Maximum Newton stretch passes per substep.
const MAX_PASSES: usize = 8;

/// Maximum positional projection rounds if strong wind prevents Newton convergence.
const REACH_ROUNDS: usize = 64;

/// Cylinder drag fit coefficients: `Cd = a + b / sqrt(Re) + c / Re` (Re ~ 0.1..300).
const DRAG_COEFFS: [f32; 3] = [1.05, 3.5, 5.0];

/// Named fiber presets with representative SI physical properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FiberPreset {
    Hair,
    Silk,
    Cotton,
    Nylon,
    SteelWire,
}

/// Physical properties of a round fiber or filament in SI units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fiber {
    /// Outer diameter (m). Controls aerodynamic drag and collider clearance.
    pub diameter: f32,
    /// Mass per unit length (kg/m).
    pub linear_density: f32,
    /// Axial stretch stiffness (N).
    pub stretch_stiffness: f32,
    /// Bending rigidity (N·m²).
    pub bending_rigidity: f32,
    /// Internal damping time constant (s).
    pub damping: f32,
    /// Coulomb friction coefficient against colliders.
    pub friction: f32,
}

impl Fiber {
    pub const HAIR: Self = Self::solid(0.07e-3, 1320.0, 4.0e9);

    pub const SILK: Self = Self {
        diameter: 0.2e-3,
        linear_density: 25e-6,
        stretch_stiffness: 200.0,
        bending_rigidity: 2.0e-9,
        damping: 0.5e-3,
        friction: 0.2,
    };

    pub const COTTON: Self = Self {
        diameter: 0.25e-3,
        linear_density: 30e-6,
        stretch_stiffness: 100.0,
        bending_rigidity: 4.0e-9,
        damping: 2.0e-3,
        friction: 0.3,
    };

    pub const NYLON: Self = Self::solid(0.3e-3, 1140.0, 2.0e9);

    pub const STEEL_WIRE: Self = Self::solid(0.2e-3, 7850.0, 200.0e9);

    /// Builds a solid circular filament from diameter (m), density (kg/m³), and Young's modulus (Pa).
    pub const fn solid(diameter: f32, density: f32, youngs_modulus: f32) -> Self {
        let area = 0.25 * PI * diameter * diameter;
        Self {
            diameter,
            linear_density: density * area,
            stretch_stiffness: youngs_modulus * area,
            bending_rigidity: youngs_modulus * area * diameter * diameter / 16.0,
            damping: 1.0e-3,
            friction: 0.3,
        }
    }

    /// Returns SI properties corresponding to a [`FiberPreset`].
    pub fn from_preset(preset: FiberPreset) -> Self {
        match preset {
            FiberPreset::Hair => Self::HAIR,
            FiberPreset::Silk => Self::SILK,
            FiberPreset::Cotton => Self::COTTON,
            FiberPreset::Nylon => Self::NYLON,
            FiberPreset::SteelWire => Self::STEEL_WIRE,
        }
    }

    /// Validates that fiber properties are finite and in legal ranges.
    pub fn validate(&self) -> Result<(), &'static str> {
        let positive = [
            self.diameter,
            self.linear_density,
            self.stretch_stiffness,
            self.bending_rigidity,
        ];
        let nonnegative = [self.damping, self.friction];
        if positive.iter().all(|v| v.is_finite() && *v > 0.0)
            && nonnegative.iter().all(|v| v.is_finite() && *v >= 0.0)
        {
            Ok(())
        } else {
            Err("fiber requires finite positive diameter/density/stiffness and non-negative damping/friction")
        }
    }
}

/// Configuration for building a [`StrandBundle`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrandConfig {
    /// Number of strands in the bundle.
    pub strand_count: usize,
    /// Number of segments per strand (`nodes = segments_per_strand + 1`). Must be >= 1.
    pub segments_per_strand: usize,
    /// Rest length of each strand (m). Must be finite and positive.
    pub length: f32,
    /// Base fiber preset.
    pub preset: FiberPreset,
    /// Solver substeps per `step()` call. Must be >= 1.
    pub substeps: u32,
    /// Deterministic seed controlling strand spacing variation.
    pub seed: u64,
    /// When true, root nodes (`node == 0`) are pinned in place.
    #[serde(default = "default_pin_roots")]
    pub pin_roots: bool,
}

fn default_pin_roots() -> bool {
    true
}

/// Deterministic bundle of fibers simulated with XPBD and Reynolds cylinder drag.
#[derive(Debug, Clone)]
pub struct StrandBundle {
    pub positions: Vec<Vec3>,
    pub velocities: Vec<Vec3>,
    strand_count: usize,
    nodes: usize,
    spacing: Vec<f32>,
    fiber: Fiber,
    substeps: u32,
    gravity: Vec3,
    air_density: f32,
    air_viscosity: f32,
    inv_mass: Vec<f32>,
    seed: u64,
    // Reusable scratch buffers for single-strand solving.
    s_now: Vec<Vec3>,
    s_old: Vec<Vec3>,
    s_vel: Vec<Vec3>,
    s_w: Vec<f32>,
    tension: Vec<f32>,
    chain_dir: Vec<Vec3>,
    chain_upper: Vec<f32>,
    chain_load: Vec<f32>,
    bend_near: Vec<f32>,
    bend_far: Vec<f32>,
    bend_pivot: Vec<f32>,
    bend_rhs: Vec<Vec3>,
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl StrandBundle {
    /// Creates a new strand bundle from `config`.
    pub fn new(config: StrandConfig) -> Result<Self, &'static str> {
        let fiber = Fiber::from_preset(config.preset);
        Self::with_fiber(config, fiber)
    }

    /// Creates a new strand bundle with explicit [`Fiber`] properties.
    pub fn with_fiber(config: StrandConfig, fiber: Fiber) -> Result<Self, &'static str> {
        let nodes = config
            .segments_per_strand
            .checked_add(1)
            .ok_or("strand segment count overflow")?;
        let vertices = config.strand_count.saturating_mul(nodes);
        if nodes < 2 || vertices > MAX_STRAND_VERTICES {
            return Err("strands require >= 1 segment each and at most 4194304 vertices in total");
        }
        if !config.length.is_finite() || config.length <= 0.0 {
            return Err("strand length must be finite and positive");
        }
        if config.substeps == 0 {
            return Err("strand substeps must be at least 1");
        }
        fiber.validate()?;

        let seg_len = config.length / config.segments_per_strand as f32;
        if !seg_len.is_finite() || seg_len <= 0.0 {
            return Err("strand segment length must be finite and positive");
        }
        let end_inv = 1.0 / (fiber.linear_density * seg_len * 0.5);
        if !end_inv.is_finite() || end_inv == 0.0 {
            return Err("strand vertex masses and inverse masses must be finite and positive");
        }

        let mut positions = Vec::with_capacity(vertices);
        let velocities = vec![Vec3::ZERO; vertices];
        let mut inv_mass = Vec::with_capacity(vertices);
        let spacing = vec![seg_len; config.strand_count];
        let mut rng = config.seed;

        let span = (config.strand_count.saturating_sub(1)) as f32 * 0.015;
        for s in 0..config.strand_count {
            let root_x = s as f32 * 0.015 - 0.5 * span;
            let root_z = ((splitmix64(&mut rng) >> 40) as f32 / ((1u32 << 24) as f32) - 0.5) * 0.01;
            let root = Vec3::new(root_x, config.length + 0.5, root_z);
            for node in 0..nodes {
                positions.push(root - Vec3::Y * (node as f32 * seg_len));
                let is_end = node == 0 || node + 1 == nodes;
                let mass = fiber.linear_density * seg_len * if is_end { 0.5 } else { 1.0 };
                let w = if config.pin_roots && node == 0 {
                    0.0
                } else {
                    1.0 / mass
                };
                inv_mass.push(w);
            }
        }

        let segs = nodes - 1;
        Ok(Self {
            positions,
            velocities,
            strand_count: config.strand_count,
            nodes,
            spacing,
            fiber,
            substeps: config.substeps,
            gravity: Vec3::new(0.0, -9.81, 0.0),
            air_density: 1.2,
            air_viscosity: 1.8e-5,
            inv_mass,
            seed: config.seed,
            s_now: vec![Vec3::ZERO; nodes],
            s_old: vec![Vec3::ZERO; nodes],
            s_vel: vec![Vec3::ZERO; nodes],
            s_w: vec![0.0; nodes],
            tension: vec![0.0; segs],
            chain_dir: vec![Vec3::ZERO; segs],
            chain_upper: vec![0.0; segs],
            chain_load: vec![0.0; segs],
            bend_near: vec![0.0; segs],
            bend_far: vec![0.0; segs],
            bend_pivot: vec![0.0; segs],
            bend_rhs: vec![Vec3::ZERO; segs],
        })
    }

    pub fn count(&self) -> usize {
        self.strand_count
    }

    pub fn nodes(&self) -> usize {
        self.nodes
    }

    pub fn fiber(&self) -> &Fiber {
        &self.fiber
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn set_gravity(&mut self, gravity: Vec3) {
        self.gravity = gravity;
    }

    pub fn set_air(&mut self, density: f32, viscosity: f32) {
        self.air_density = density.max(0.0);
        self.air_viscosity = viscosity.max(0.0);
    }

    #[inline]
    pub fn index(&self, strand: usize, node: usize) -> usize {
        assert!(
            strand < self.strand_count && node < self.nodes,
            "strand index out of bounds"
        );
        strand * self.nodes + node
    }

    fn vertex_mass(&self, strand: usize, node: usize) -> f32 {
        let end = node == 0 || node + 1 == self.nodes;
        self.fiber.linear_density * self.spacing[strand] * if end { 0.5 } else { 1.0 }
    }

    pub fn pin(&mut self, strand: usize, node: usize) {
        let i = self.index(strand, node);
        self.inv_mass[i] = 0.0;
        self.velocities[i] = Vec3::ZERO;
    }

    pub fn unpin(&mut self, strand: usize, node: usize) {
        let i = self.index(strand, node);
        self.inv_mass[i] = 1.0 / self.vertex_mass(strand, node);
    }

    /// Unit tangent along the strand at `node`, or zero if degenerate.
    pub fn tangent(&self, strand: usize, node: usize) -> Vec3 {
        let a = self.index(strand, node.saturating_sub(1));
        let b = self.index(strand, (node + 1).min(self.nodes - 1));
        (self.positions[b] - self.positions[a]).normalize_or_zero()
    }

    /// FNV-1a hash over all raw position and velocity `f32` bits for determinism checks.
    pub fn state_hash(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for v in self.positions.iter().chain(self.velocities.iter()) {
            for comp in [v.x, v.y, v.z] {
                for byte in comp.to_bits().to_le_bytes() {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
                }
            }
        }
        hash
    }

    /// Advances all strands by `dt` seconds under uniform `wind` velocity and static `sdf`.
    pub fn step(
        &mut self,
        dt: f32,
        wind: Vec3,
        sdf: impl Fn(Vec3) -> f32,
    ) -> Result<(), &'static str> {
        if !dt.is_finite() || dt < 0.0 {
            return Err("strand dt must be finite and non-negative");
        }
        if !wind.is_finite() || !self.gravity.is_finite() {
            return Err("strand wind and gravity must be finite");
        }
        if dt == 0.0 {
            return Ok(());
        }

        let h = dt / self.substeps as f32;
        let h2 = h * h;
        let f = &self.fiber;
        let inertia = self.air_density * f.diameter;
        let per_mass = 0.5 * h / f.linear_density;
        let [c_sq, c_rt, c_lin] = DRAG_COEFFS;
        let drag = [
            c_sq * inertia * per_mass,
            c_rt * (inertia * self.air_viscosity).sqrt() * per_mass,
            c_lin * self.air_viscosity * per_mass,
        ];
        let stretch_unit = 1.0 / (f.stretch_stiffness * h2);
        let bend_unit = 1.0 / (f.bending_rigidity * h2);
        let stiffest_unit = MIN_COMPLIANCE / f.linear_density;
        let damping = f.damping / h;
        let fall = self.gravity * h;
        let clearance = 0.5 * f.diameter;
        let friction = f.friction;
        let inv_h = 1.0 / h;

        if !stretch_unit.is_finite()
            || !bend_unit.is_finite()
            || !damping.is_finite()
            || drag.iter().any(|d| !d.is_finite())
        {
            return Err("strand solver coefficients out of range");
        }

        let nodes = self.nodes;
        let segs = nodes - 1;

        for s in 0..self.strand_count {
            let base = s * nodes;
            let rest = self.spacing[s];
            let stiffest = stiffest_unit / rest;
            let stretch_comp = (rest * stretch_unit).max(stiffest);
            let bend_comp = (rest * rest * rest * bend_unit).max(stiffest);

            for i in 0..nodes {
                self.s_now[i] = self.positions[base + i];
                self.s_vel[i] = self.velocities[base + i];
                self.s_w[i] = self.inv_mass[base + i];
            }

            // Factor bending system once for all substeps of this strand.
            if segs > 1 {
                let scale = 1.0 / (1.0 + damping);
                let bc = bend_comp * scale;
                let mut d1 = 1.0_f32;
                let mut d2 = 1.0_f32;
                for k in 1..segs {
                    let w0 = self.s_w[k - 1];
                    let w1 = self.s_w[k];
                    let w2 = self.s_w[k + 1];
                    let near = if k > 1 { 1.0 } else { 0.0 };
                    let far = if k > 2 { 1.0 } else { 0.0 };
                    let prev_near = if k > 1 { self.bend_near[k - 1] } else { 0.0 };
                    let l2 = far * w0 / d2;
                    let l1 = (near * -2.0 * (w0 + w1) - l2 * d2 * prev_near) / d1;
                    let diag = (w0 + 4.0 * w1 + w2 + bc) - l1 * l1 * d1 - l2 * l2 * d2;
                    self.bend_near[k] = l1;
                    self.bend_far[k] = l2;
                    self.bend_pivot[k] = 1.0 / diag;
                    d2 = d1;
                    d1 = diag;
                }
            }

            for _ in 0..self.substeps {
                // 1. Predict with gravity and implicit Reynolds cylinder drag.
                for i in 0..nodes {
                    let here = self.s_now[i];
                    let v = self.s_vel[i];
                    let w = self.s_w[i];
                    self.s_old[i] = here;
                    if w > 0.0 {
                        let before = if i > 0 { self.s_old[i - 1] } else { here };
                        let after = self.s_now[(i + 1).min(segs)];
                        let along = after - before;
                        let len2 = along.length_squared().max(MIN_LENGTH * MIN_LENGTH);
                        let rel = wind - v;
                        let proj = rel.dot(along) / len2;
                        let across = rel - along * proj;
                        let speed = across.length();
                        let viscous = drag[1] * speed.sqrt() + drag[2];
                        let grip = drag[0] * speed + viscous;
                        let slide = 0.5 * viscous;
                        let rel_post = rel - fall;
                        let proj_post = proj - fall.dot(along) / len2;
                        let along_part = along * proj_post;
                        let across_part = rel_post - along_part;
                        let gain = across_part * (grip / (1.0 + grip))
                            + along_part * (slide / (1.0 + slide));
                        let next_v = v + fall + gain;
                        self.s_vel[i] = next_v;
                        self.s_now[i] = here + next_v * h;
                    }
                }

                // 2. Straighten bending with factored LDL^T system.
                self.solve_bending(segs, damping);

                // 3. Repeated Newton tridiagonal stretch solve with reach fallback.
                self.solve_stretch_settled(nodes, rest, stretch_comp, damping);

                // 4. SDF contact resolution and velocity update.
                for i in 0..nodes {
                    if self.s_w[i] == 0.0 {
                        continue;
                    }
                    let mut p = self.s_now[i];
                    if !p.is_finite() {
                        return Err("non-finite strand position");
                    }
                    let dist = sdf(p);
                    if dist.is_nan() || dist == f32::NEG_INFINITY {
                        return Err("invalid SDF distance in strand solver");
                    }
                    if dist < clearance {
                        let normal = sdf_normal(p, &sdf)?;
                        let depth = clearance - dist;
                        p += normal * depth;
                        let slip = p - self.s_old[i];
                        let tangent_slip = slip - normal * slip.dot(normal);
                        let grip = friction * depth;
                        let slip_len = tangent_slip.length();
                        if slip_len > 0.0 {
                            let factor = if slip_len > grip {
                                grip / slip_len
                            } else {
                                1.0
                            };
                            p -= tangent_slip * factor;
                        }
                        self.s_now[i] = p;
                    }
                    let next_v = (p - self.s_old[i]) * inv_h;
                    if !next_v.is_finite() {
                        return Err("non-finite strand velocity");
                    }
                    self.s_vel[i] = next_v;
                }
            }

            for i in 0..nodes {
                self.positions[base + i] = self.s_now[i];
                self.velocities[base + i] = self.s_vel[i];
            }
        }

        Ok(())
    }

    fn solve_bending(&mut self, segs: usize, damping: f32) {
        if segs <= 1 {
            return;
        }
        let scale = 1.0 / (1.0 + damping);
        let mut y1 = Vec3::ZERO;
        let mut y2 = Vec3::ZERO;
        for k in 1..segs {
            let s_now = (self.s_now[k - 1] - self.s_now[k]) + (self.s_now[k + 1] - self.s_now[k]);
            let s_old = (self.s_old[k - 1] - self.s_old[k]) + (self.s_old[k + 1] - self.s_old[k]);
            let err = s_now + (s_now - s_old) * damping;
            let y = -err * scale - y1 * self.bend_near[k] - y2 * self.bend_far[k];
            self.bend_rhs[k] = y;
            y2 = y1;
            y1 = y;
        }
        let mut m1 = Vec3::ZERO;
        let mut m2 = Vec3::ZERO;
        let mut near = 0.0_f32;
        let mut far0 = 0.0_f32;
        let mut far1 = 0.0_f32;
        for k in (0..segs).rev() {
            let m = if k > 0 {
                self.bend_rhs[k] * self.bend_pivot[k] - m1 * near - m2 * far1
            } else {
                Vec3::ZERO
            };
            self.s_now[k + 1] += ((m - m1) + (m2 - m1)) * self.s_w[k + 1];
            m2 = m1;
            m1 = m;
            if k > 0 {
                near = self.bend_near[k];
                far1 = far0;
                far0 = self.bend_far[k];
            } else {
                near = 0.0;
                far1 = far0;
                far0 = 0.0;
            }
        }
        self.s_now[0] += m2 * self.s_w[0];
    }

    fn solve_stretch_settled(&mut self, nodes: usize, rest: f32, stretch_comp: f32, damping: f32) {
        let segs = nodes - 1;
        let scale = 1.0 / (1.0 + damping);
        let comp = stretch_comp * scale;
        self.tension.fill(0.0);

        let short2 = (rest * (1.0 - TOLERANCE)) * (rest * (1.0 - TOLERANCE));
        let long2 = (rest * (1.0 + TOLERANCE)) * (rest * (1.0 + TOLERANCE));
        let mut loose = true;

        for _ in 0..MAX_PASSES {
            if !loose {
                return;
            }
            let mut prev_dir = Vec3::ZERO;
            let mut prev_pivot = 0.0_f32;
            let mut prev_load = 0.0_f32;
            let mut worst = 0.0_f32;
            for k in 0..segs {
                let w0 = self.s_w[k];
                let w1 = self.s_w[k + 1];
                let d = self.s_now[k + 1] - self.s_now[k];
                let moved = d - (self.s_old[k + 1] - self.s_old[k]);
                let len = d.length().max(MIN_LENGTH);
                let dir = d / len;
                let rate = dir.dot(moved);
                let cosine = prev_dir.dot(dir);
                let lower = -w0 * cosine;
                let upper = lower * prev_pivot;
                let pivot = 1.0 / (w0 + w1 + comp - lower * upper);
                let err = (rest - len - damping * rate) * scale - comp * self.tension[k];
                worst = worst.max(err.abs());
                let load = (err - lower * prev_load) * pivot;
                self.chain_dir[k] = dir;
                self.chain_upper[k] = upper;
                self.chain_load[k] = load;
                prev_dir = dir;
                prev_pivot = pivot;
                prev_load = load;
            }

            if worst <= TOLERANCE * rest {
                return;
            }

            let mut next_pull = Vec3::ZERO;
            let mut next_upper = 0.0_f32;
            let mut delta_t = 0.0_f32;
            let mut any_off = false;
            for k in (0..segs).rev() {
                delta_t = self.chain_load[k] - next_upper * delta_t;
                self.tension[k] += delta_t;
                let pull = self.chain_dir[k] * delta_t;
                self.s_now[k + 1] += (pull - next_pull) * self.s_w[k + 1];
                next_pull = pull;
                next_upper = self.chain_upper[k];
            }
            self.s_now[0] -= next_pull * self.s_w[0];

            for k in 0..segs {
                let d2 = (self.s_now[k + 1] - self.s_now[k]).length_squared();
                if d2 < short2 || d2 > long2 {
                    any_off = true;
                    break;
                }
            }
            loose = any_off;
        }

        // Fallback positional correction if large gusts prevented Newton convergence.
        if loose {
            for _ in 0..REACH_ROUNDS {
                let mut moved = false;
                for k in 0..segs {
                    moved |= self.follow(k, k + 1, rest);
                }
                for k in (0..segs).rev() {
                    moved |= self.follow(k + 1, k, rest);
                }
                if !moved {
                    break;
                }
            }
        }
    }

    #[inline]
    fn follow(&mut self, a: usize, b: usize, rest: f32) -> bool {
        if self.s_w[b] == 0.0 {
            return false;
        }
        let d = self.s_now[b] - self.s_now[a];
        let len = d.length().max(MIN_LENGTH);
        if (len - rest).abs() <= TOLERANCE * rest {
            return false;
        }
        let excess = 1.0 - rest / len;
        self.s_now[b] -= d * excess;
        true
    }
}

fn sdf_normal(p: Vec3, sdf: &impl Fn(Vec3) -> f32) -> Result<Vec3, &'static str> {
    let eps = 5e-4_f32;
    let d1 = sdf(p + Vec3::new(eps, -eps, -eps));
    let d2 = sdf(p + Vec3::new(-eps, -eps, eps));
    let d3 = sdf(p + Vec3::new(-eps, eps, -eps));
    let d4 = sdf(p + Vec3::new(eps, eps, eps));
    if !(d1.is_finite() && d2.is_finite() && d3.is_finite() && d4.is_finite()) {
        return Err("non-finite SDF normal sample");
    }
    let g = Vec3::new(d1 - d2 - d3 + d4, -d1 - d2 + d3 + d4, -d1 + d2 - d3 + d4);
    let len = g.length();
    if !len.is_finite() || len == 0.0 {
        return Ok(Vec3::Y);
    }
    Ok(g / len)
}
