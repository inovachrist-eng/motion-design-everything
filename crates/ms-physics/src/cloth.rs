//! Deterministic woven cloth simulation solved with extended position-based dynamics (XPBD).
//!
//! Each substep applies gravity and implicit normal aerodynamic drag, solves stretch and
//! bending along whole weft and warp yarns with direct tridiagonal/pentadiagonal solvers,
//! resolves diagonal shear springs, and enforces static signed-distance-field contact with
//! Coulomb friction. The solver uses only `+`, `-`, `*`, `/`, and `sqrt`, so identical inputs
//! always produce bit-identical states.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Maximum number of vertices allowed in a single cloth sheet (4,194,304).
pub const MAX_CLOTH_VERTICES: usize = 1 << 22;

/// Keeps normalized directions finite when two vertices nearly coincide.
const MIN_LENGTH: f32 = 1e-9;

/// Smallest spring compliance relative to inverse vertex mass to avoid pivot cancellation.
const MIN_COMPLIANCE: f32 = 1e-4;

/// Named fabric presets with representative SI physical properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FabricPreset {
    Silk,
    Cotton,
    Linen,
    Denim,
    Canvas,
}

/// Physical properties of a fabric in SI units, independent of grid resolution.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fabric {
    /// Mass per unit area (kg/m²).
    pub area_density: f32,
    /// Stretch stiffness along columns (N/m).
    pub weft_stiffness: f32,
    /// Stretch stiffness along rows (N/m).
    pub warp_stiffness: f32,
    /// Resistance to in-plane shear skewing (N/m).
    pub shear_stiffness: f32,
    /// Bending rigidity per unit width (N·m).
    pub bending_rigidity: f32,
    /// Internal Rayleigh-like damping time constant (s).
    pub damping: f32,
    /// Coulomb friction coefficient against colliders.
    pub friction: f32,
    /// Aerodynamic drag coefficient normal to the sheet.
    pub drag: f32,
    /// Sheet thickness (m). Contact keeps the midsurface half of this away from colliders.
    pub thickness: f32,
}

impl Fabric {
    pub const SILK: Self = Self {
        area_density: 0.06,
        weft_stiffness: 2000.0,
        warp_stiffness: 3000.0,
        shear_stiffness: 15.0,
        bending_rigidity: 2.5e-6,
        damping: 0.5e-3,
        friction: 0.25,
        drag: 1.2,
        thickness: 0.15e-3,
    };

    pub const COTTON: Self = Self {
        area_density: 0.14,
        weft_stiffness: 2500.0,
        warp_stiffness: 3500.0,
        shear_stiffness: 60.0,
        bending_rigidity: 8.0e-6,
        damping: 2.0e-3,
        friction: 0.45,
        drag: 1.1,
        thickness: 0.3e-3,
    };

    pub const LINEN: Self = Self {
        area_density: 0.19,
        weft_stiffness: 6000.0,
        warp_stiffness: 8000.0,
        shear_stiffness: 80.0,
        bending_rigidity: 2.2e-5,
        damping: 2.0e-3,
        friction: 0.4,
        drag: 1.0,
        thickness: 0.4e-3,
    };

    pub const DENIM: Self = Self {
        area_density: 0.38,
        weft_stiffness: 7500.0,
        warp_stiffness: 11000.0,
        shear_stiffness: 180.0,
        bending_rigidity: 8.0e-5,
        damping: 4.0e-3,
        friction: 0.55,
        drag: 1.0,
        thickness: 0.9e-3,
    };

    pub const CANVAS: Self = Self {
        area_density: 0.42,
        weft_stiffness: 9000.0,
        warp_stiffness: 12000.0,
        shear_stiffness: 220.0,
        bending_rigidity: 1.8e-4,
        damping: 4.5e-3,
        friction: 0.6,
        drag: 1.05,
        thickness: 1.0e-3,
    };

    /// Returns SI properties corresponding to a [`FabricPreset`].
    pub fn from_preset(preset: FabricPreset) -> Self {
        match preset {
            FabricPreset::Silk => Self::SILK,
            FabricPreset::Cotton => Self::COTTON,
            FabricPreset::Linen => Self::LINEN,
            FabricPreset::Denim => Self::DENIM,
            FabricPreset::Canvas => Self::CANVAS,
        }
    }

    /// Returns this fabric carrying `factor` kg of water per kg of dry cloth (clamped >= 0).
    /// Wet fabric is heavier, limper, damps faster, and grips colliders more strongly.
    pub fn wet(self, factor: f32) -> Self {
        let water = factor.max(0.0);
        Self {
            area_density: self.area_density * (1.0 + water),
            bending_rigidity: self.bending_rigidity / (1.0 + water),
            damping: self.damping * (1.0 + 2.0 * water),
            friction: self.friction * (1.0 + 0.5 * water),
            ..self
        }
    }

    /// Validates that physical properties are finite and in legal ranges.
    pub fn validate(&self) -> Result<(), &'static str> {
        let positive = [
            self.area_density,
            self.weft_stiffness,
            self.warp_stiffness,
            self.shear_stiffness,
            self.bending_rigidity,
        ];
        let nonnegative = [self.damping, self.friction, self.drag, self.thickness];
        if positive.iter().all(|v| v.is_finite() && *v > 0.0)
            && nonnegative.iter().all(|v| v.is_finite() && *v >= 0.0)
        {
            Ok(())
        } else {
            Err("fabric requires finite positive density/stiffness and non-negative damping/friction/drag/thickness")
        }
    }
}

/// Configuration for building a [`ClothSim`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ClothConfig {
    /// Vertex count along the weft (columns) axis. Must be >= 2.
    pub cols: usize,
    /// Vertex count along the warp (rows) axis. Must be >= 2.
    pub rows: usize,
    /// Physical sheet width along columns (m).
    pub width: f32,
    /// Physical sheet height along rows (m).
    pub height: f32,
    /// Base fabric material preset.
    pub preset: FabricPreset,
    /// XPBD solver substeps per `step()` call. Must be >= 1.
    pub substeps: u32,
    /// Deterministic seed used for subtle initial micro-perturbation when desired.
    pub seed: u64,
    /// When true, the top row (`row == 0`) is pinned in place for hanging drape stability.
    #[serde(default)]
    pub pin_top_row: bool,
}

/// Deterministic cloth simulation state and solver.
#[derive(Debug, Clone)]
pub struct ClothSim {
    pub positions: Vec<Vec3>,
    pub velocities: Vec<Vec3>,
    cols: usize,
    rows: usize,
    dx: f32,
    dy: f32,
    fabric: Fabric,
    substeps: u32,
    gravity: Vec3,
    air_density: f32,
    inv_mass: Vec<f32>,
    seed: u64,
    // Reusable solver scratch buffers (allocated once).
    old_positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    yarn_chain_dir: Vec<Vec3>,
    yarn_chain_upper: Vec<f32>,
    yarn_chain_load: Vec<f32>,
    bend_near: Vec<f32>,
    bend_far: Vec<f32>,
    bend_pivot: Vec<f32>,
    bend_rhs: Vec<Vec3>,
    yarn_now: Vec<Vec3>,
    yarn_old: Vec<Vec3>,
    yarn_inv_mass: Vec<f32>,
}

/// Properties for a single 1D yarn direction.
#[derive(Clone, Copy)]
struct YarnProps {
    rest: f32,
    stretch: f32,
    bend: f32,
}

/// Simple deterministic SplitMix64 generator for symmetric micro-perturbation.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl ClothSim {
    /// Creates a new cloth sheet from `config`.
    ///
    /// When `config.pin_top_row` is `true`, the sheet starts hanging vertically in the XY plane
    /// with row 0 pinned at `y = config.height` and a deterministic tiny z-offset from `seed`.
    /// When `false`, the sheet starts flat in the XZ plane at `y = 1.0`.
    pub fn new(config: ClothConfig) -> Result<Self, &'static str> {
        let fabric = Fabric::from_preset(config.preset);
        Self::with_fabric(config, fabric)
    }

    /// Creates a new cloth sheet with an explicit [`Fabric`] (e.g. a wetted preset).
    pub fn with_fabric(config: ClothConfig, fabric: Fabric) -> Result<Self, &'static str> {
        let vertices = config.cols.saturating_mul(config.rows);
        if config.cols < 2 || config.rows < 2 || vertices > MAX_CLOTH_VERTICES {
            return Err("cloth requires cols >= 2, rows >= 2, and at most 4194304 vertices");
        }
        if !config.width.is_finite()
            || !config.height.is_finite()
            || config.width <= 0.0
            || config.height <= 0.0
        {
            return Err("cloth width and height must be finite and positive");
        }
        if config.substeps == 0 {
            return Err("cloth substeps must be at least 1");
        }
        fabric.validate()?;

        let dx = config.width / (config.cols - 1) as f32;
        let dy = config.height / (config.rows - 1) as f32;
        let cell_mass = fabric.area_density * (dx * dy);
        let corner_inv = 1.0 / (cell_mass * 0.25);
        if !corner_inv.is_finite() || corner_inv == 0.0 {
            return Err("cloth vertex masses and inverse masses must be finite and positive");
        }

        let mut positions = Vec::with_capacity(vertices);
        let mut velocities = vec![Vec3::ZERO; vertices];
        let mut inv_mass = Vec::with_capacity(vertices);
        let mut rng = config.seed;

        for row in 0..config.rows {
            for col in 0..config.cols {
                let u = col as f32 * dx - 0.5 * config.width;
                let v = row as f32 * dy;
                let p = if config.pin_top_row {
                    let jitter = if row == 0 {
                        0.0
                    } else {
                        ((splitmix64(&mut rng) >> 40) as f32 / ((1u32 << 24) as f32) - 0.5) * 1e-4
                    };
                    Vec3::new(u, config.height - v, jitter)
                } else {
                    Vec3::new(u, 1.0, v - 0.5 * config.height)
                };
                positions.push(p);

                let share_x = if col == 0 || col + 1 == config.cols {
                    0.5
                } else {
                    1.0
                };
                let share_y = if row == 0 || row + 1 == config.rows {
                    0.5
                } else {
                    1.0
                };
                let mass = cell_mass * share_x * share_y;
                inv_mass.push(1.0 / mass);
            }
        }

        if config.pin_top_row {
            for col in 0..config.cols {
                inv_mass[col] = 0.0;
                velocities[col] = Vec3::ZERO;
            }
        }

        let max_len = config.cols.max(config.rows);
        Ok(Self {
            positions,
            velocities,
            cols: config.cols,
            rows: config.rows,
            dx,
            dy,
            fabric,
            substeps: config.substeps,
            gravity: Vec3::new(0.0, -9.81, 0.0),
            air_density: 1.2,
            inv_mass,
            seed: config.seed,
            old_positions: vec![Vec3::ZERO; vertices],
            normals: vec![Vec3::ZERO; vertices],
            yarn_chain_dir: vec![Vec3::ZERO; max_len.saturating_sub(1)],
            yarn_chain_upper: vec![0.0; max_len.saturating_sub(1)],
            yarn_chain_load: vec![0.0; max_len.saturating_sub(1)],
            bend_near: vec![0.0; max_len.saturating_sub(1)],
            bend_far: vec![0.0; max_len.saturating_sub(1)],
            bend_pivot: vec![0.0; max_len.saturating_sub(1)],
            bend_rhs: vec![Vec3::ZERO; max_len.saturating_sub(1)],
            yarn_now: vec![Vec3::ZERO; max_len],
            yarn_old: vec![Vec3::ZERO; max_len],
            yarn_inv_mass: vec![0.0; max_len],
        })
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn vertices(&self) -> usize {
        self.positions.len()
    }

    pub fn fabric(&self) -> &Fabric {
        &self.fabric
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn set_gravity(&mut self, gravity: Vec3) {
        self.gravity = gravity;
    }

    pub fn set_air_density(&mut self, air_density: f32) {
        self.air_density = air_density.max(0.0);
    }

    #[inline]
    pub fn index(&self, col: usize, row: usize) -> usize {
        assert!(
            col < self.cols && row < self.rows,
            "cloth index out of bounds"
        );
        row * self.cols + col
    }

    fn vertex_mass(&self, col: usize, row: usize) -> f32 {
        let sx = if col == 0 || col + 1 == self.cols {
            0.5
        } else {
            1.0
        };
        let sy = if row == 0 || row + 1 == self.rows {
            0.5
        } else {
            1.0
        };
        self.fabric.area_density * self.dx * self.dy * sx * sy
    }

    /// Pins a vertex at its current position and zeroes its velocity.
    pub fn pin(&mut self, col: usize, row: usize) {
        let i = self.index(col, row);
        self.inv_mass[i] = 0.0;
        self.velocities[i] = Vec3::ZERO;
    }

    /// Releases a previously pinned vertex.
    pub fn unpin(&mut self, col: usize, row: usize) {
        let i = self.index(col, row);
        self.inv_mass[i] = 1.0 / self.vertex_mass(col, row);
    }

    /// Pins the entire top row (`row == 0`).
    pub fn pin_top_row(&mut self) {
        for col in 0..self.cols {
            self.pin(col, 0);
        }
    }

    /// Returns true if the vertex at `(col, row)` is pinned.
    pub fn is_pinned(&self, col: usize, row: usize) -> bool {
        self.inv_mass[self.index(col, row)] == 0.0
    }

    /// Computes unit surface normal from neighboring vertices, or zero if degenerate.
    pub fn normal(&self, col: usize, row: usize) -> Vec3 {
        let c0 = col.saturating_sub(1);
        let c1 = (col + 1).min(self.cols - 1);
        let r0 = row.saturating_sub(1);
        let r1 = (row + 1).min(self.rows - 1);
        let along_row = self.positions[row * self.cols + c1] - self.positions[row * self.cols + c0];
        let along_col = self.positions[r1 * self.cols + col] - self.positions[r0 * self.cols + col];
        along_col.cross(along_row).normalize_or_zero()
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

    /// Advances the cloth by `dt` seconds under uniform `wind` velocity and a static `sdf`
    /// collider returning signed distance in meters (positive outside, negative inside).
    pub fn step(
        &mut self,
        dt: f32,
        wind: Vec3,
        sdf: impl Fn(Vec3) -> f32,
    ) -> Result<(), &'static str> {
        if !dt.is_finite() || dt < 0.0 {
            return Err("cloth dt must be finite and non-negative");
        }
        if !wind.is_finite() || !self.gravity.is_finite() || !self.air_density.is_finite() {
            return Err("cloth wind, gravity, and air density must be finite");
        }
        if dt == 0.0 {
            return Ok(());
        }

        let h = dt / self.substeps as f32;
        let h2 = h * h;
        let f = &self.fabric;
        let stiffest = MIN_COMPLIANCE / (f.area_density * self.dx * self.dy);

        let weft_props = YarnProps {
            rest: self.dx,
            stretch: (self.dx / (f.weft_stiffness * self.dy * h2)).max(stiffest),
            bend: (self.dx * self.dx * self.dx / (f.bending_rigidity * self.dy * h2)).max(stiffest),
        };
        let warp_props = YarnProps {
            rest: self.dy,
            stretch: (self.dy / (f.warp_stiffness * self.dx * h2)).max(stiffest),
            bend: (self.dy * self.dy * self.dy / (f.bending_rigidity * self.dx * h2)).max(stiffest),
        };
        let diag2 = self.dx * self.dx + self.dy * self.dy;
        let shear_rest = diag2.sqrt();
        let shear_compliance = 2.0 * self.dx * self.dy / (f.shear_stiffness * diag2 * h2);
        let damping = f.damping / h;
        let fall = self.gravity * h;
        let drag_coeff = 0.5 * self.air_density * f.drag / f.area_density * h;
        let clearance = 0.5 * f.thickness;
        let friction = f.friction;

        if !weft_props.stretch.is_finite()
            || !weft_props.bend.is_finite()
            || !warp_props.stretch.is_finite()
            || !warp_props.bend.is_finite()
            || !shear_compliance.is_finite()
            || !damping.is_finite()
        {
            return Err("cloth solver coefficients out of range");
        }

        // Compute normals once per frame for aerodynamic drag.
        if drag_coeff > 0.0 {
            for row in 0..self.rows {
                for col in 0..self.cols {
                    self.normals[row * self.cols + col] = self.normal(col, row);
                }
            }
        }

        for _ in 0..self.substeps {
            // 1. Predict positions with gravity and implicit normal drag.
            for i in 0..self.positions.len() {
                let w = self.inv_mass[i];
                let old = self.positions[i];
                self.old_positions[i] = old;
                if w > 0.0 {
                    let mut v = self.velocities[i] + fall;
                    if drag_coeff > 0.0 {
                        let n = self.normals[i];
                        let rel = wind.dot(n) - v.dot(n);
                        let drag = drag_coeff * rel.abs();
                        v += n * (rel * drag / (1.0 + drag));
                    }
                    self.velocities[i] = v;
                    self.positions[i] = old + v * h;
                }
            }

            // 2. Direct banded solve along all weft (row) yarns.
            for row in 0..self.rows {
                let softness = if row == 0 || row + 1 == self.rows {
                    2.0
                } else {
                    1.0
                };
                let n = self.cols;
                let base = row * self.cols;
                for c in 0..n {
                    let idx = base + c;
                    self.yarn_now[c] = self.positions[idx];
                    self.yarn_old[c] = self.old_positions[idx];
                    self.yarn_inv_mass[c] = self.inv_mass[idx];
                }
                self.solve_yarn(n, weft_props, softness, damping);
                for c in 0..n {
                    self.positions[base + c] = self.yarn_now[c];
                }
            }

            // 3. Direct banded solve along all warp (column) yarns.
            for col in 0..self.cols {
                let softness = if col == 0 || col + 1 == self.cols {
                    2.0
                } else {
                    1.0
                };
                let n = self.rows;
                for r in 0..n {
                    let idx = r * self.cols + col;
                    self.yarn_now[r] = self.positions[idx];
                    self.yarn_old[r] = self.old_positions[idx];
                    self.yarn_inv_mass[r] = self.inv_mass[idx];
                }
                self.solve_yarn(n, warp_props, softness, damping);
                for r in 0..n {
                    self.positions[r * self.cols + col] = self.yarn_now[r];
                }
            }

            // 4. Diagonal shear springs.
            for row in 0..self.rows - 1 {
                for col in 0..self.cols - 1 {
                    let a = row * self.cols + col;
                    let b = a + 1;
                    let c = a + self.cols;
                    let d = c + 1;
                    self.solve_shear_pair(a, d, shear_rest, shear_compliance, damping);
                    self.solve_shear_pair(b, c, shear_rest, shear_compliance, damping);
                }
            }

            // 5. SDF collision resolution with Coulomb friction and velocity update.
            let inv_h = 1.0 / h;
            for i in 0..self.positions.len() {
                if self.inv_mass[i] == 0.0 {
                    continue;
                }
                let mut p = self.positions[i];
                if !p.is_finite() {
                    return Err("non-finite cloth position");
                }
                let dist = sdf(p);
                if dist.is_nan() || dist == f32::NEG_INFINITY {
                    return Err("invalid SDF distance in cloth solver");
                }
                if dist < clearance {
                    let normal = sdf_normal(p, &sdf)?;
                    let depth = clearance - dist;
                    p += normal * depth;
                    let old = self.old_positions[i];
                    let slip = p - old;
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
                    self.positions[i] = p;
                }
                let next_v = (p - self.old_positions[i]) * inv_h;
                if !next_v.is_finite() {
                    return Err("non-finite cloth velocity");
                }
                self.velocities[i] = next_v;
            }
        }

        Ok(())
    }

    /// Solves one XPBD shear spring between vertex indices `a` and `b`.
    #[inline]
    fn solve_shear_pair(&mut self, a: usize, b: usize, rest: f32, compliance: f32, damping: f32) {
        let wa = self.inv_mass[a];
        let wb = self.inv_mass[b];
        if wa + wb == 0.0 {
            return;
        }
        let pa = self.positions[a];
        let pb = self.positions[b];
        let qa = self.old_positions[a];
        let qb = self.old_positions[b];
        let d = pb - pa;
        let len = d.length().max(MIN_LENGTH);
        let rate = d.dot(d - (qb - qa)) / len;
        let error = len - rest + damping * rate;
        let denom = ((1.0 + damping) * (wa + wb) + compliance) * len;
        let pull = error / denom;
        self.positions[a] = pa + d * (wa * pull);
        self.positions[b] = pb - d * (wb * pull);
    }

    /// Solves bending (direct pentadiagonal LDL^T) and stretch (direct tridiagonal Newton)
    /// along the first `n` entries of the scratch yarn buffers.
    fn solve_yarn(&mut self, n: usize, props: YarnProps, softness: f32, damping: f32) {
        let scale = 1.0 / (1.0 + damping);
        let segs = n - 1;

        // --- Bending (direct LDL^T solve on second differences) ---
        if segs > 1 {
            let bend_comp = props.bend * softness * scale;
            let mut d1 = 1.0_f32;
            let mut d2 = 1.0_f32;
            let mut y1 = Vec3::ZERO;
            let mut y2 = Vec3::ZERO;
            for k in 1..segs {
                let w0 = self.yarn_inv_mass[k - 1];
                let w1 = self.yarn_inv_mass[k];
                let w2 = self.yarn_inv_mass[k + 1];
                let near = if k > 1 { 1.0 } else { 0.0 };
                let far = if k > 2 { 1.0 } else { 0.0 };
                let prev_near = if k > 1 { self.bend_near[k - 1] } else { 0.0 };
                let l2 = far * w0 / d2;
                let l1 = (near * -2.0 * (w0 + w1) - l2 * d2 * prev_near) / d1;
                let diag = (w0 + 4.0 * w1 + w2 + bend_comp) - l1 * l1 * d1 - l2 * l2 * d2;
                let pivot = 1.0 / diag;
                self.bend_near[k] = l1;
                self.bend_far[k] = l2;
                self.bend_pivot[k] = pivot;

                let s_now = (self.yarn_now[k - 1] - self.yarn_now[k])
                    + (self.yarn_now[k + 1] - self.yarn_now[k]);
                let s_old = (self.yarn_old[k - 1] - self.yarn_old[k])
                    + (self.yarn_old[k + 1] - self.yarn_old[k]);
                let err = s_now + (s_now - s_old) * damping;
                let y = -err * scale - y1 * l1 - y2 * l2;
                self.bend_rhs[k] = y;
                y2 = y1;
                y1 = y;
                d2 = d1;
                d1 = diag;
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
                let w = self.yarn_inv_mass[k + 1];
                self.yarn_now[k + 1] += ((m - m1) + (m2 - m1)) * w;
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
            self.yarn_now[0] += m2 * self.yarn_inv_mass[0];
        }

        // --- Stretch (direct tridiagonal Newton solve) ---
        let stretch_comp = props.stretch * softness * scale;
        let mut prev_dir = Vec3::ZERO;
        let mut prev_pivot = 0.0_f32;
        let mut prev_load = 0.0_f32;
        for k in 0..segs {
            let w0 = self.yarn_inv_mass[k];
            let w1 = self.yarn_inv_mass[k + 1];
            let d = self.yarn_now[k + 1] - self.yarn_now[k];
            let moved = d - (self.yarn_old[k + 1] - self.yarn_old[k]);
            let len = d.length().max(MIN_LENGTH);
            let dir = d / len;
            let rate = dir.dot(moved);
            let cosine = prev_dir.dot(dir);
            let lower = -w0 * cosine;
            let upper = lower * prev_pivot;
            let pivot = 1.0 / (w0 + w1 + stretch_comp - lower * upper);
            let err = (props.rest - len - damping * rate) * scale;
            let load = (err - lower * prev_load) * pivot;
            self.yarn_chain_dir[k] = dir;
            self.yarn_chain_upper[k] = upper;
            self.yarn_chain_load[k] = load;
            prev_dir = dir;
            prev_pivot = pivot;
            prev_load = load;
        }

        let mut next_pull = Vec3::ZERO;
        let mut next_upper = 0.0_f32;
        let mut tension = 0.0_f32;
        for k in (0..segs).rev() {
            tension = self.yarn_chain_load[k] - next_upper * tension;
            let pull = self.yarn_chain_dir[k] * tension;
            self.yarn_now[k + 1] += (pull - next_pull) * self.yarn_inv_mass[k + 1];
            next_pull = pull;
            next_upper = self.yarn_chain_upper[k];
        }
        self.yarn_now[0] -= next_pull * self.yarn_inv_mass[0];
    }
}

/// Finite-difference tetrahedral SDF normal with validity check.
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
