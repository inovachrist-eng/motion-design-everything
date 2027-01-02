//! Deterministic staggered MAC-grid fluid solver with limited MacCormack velocity
//! advection, conservative van Leer concentration fluxes, and damped Jacobi pressure
//! projection.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Maximum cells permitted along any single grid axis.
pub const MAX_AXIS: usize = 4096;

/// Maximum total cells permitted in a grid (134,217,728).
pub const MAX_CELLS: usize = 1 << 27;

/// Approximate memory footprint per grid cell (bytes), used by budget estimation.
pub const FLUID_BYTES_PER_CELL: u64 = 86;

/// Maximum fluid volume (in cell volumes) allowed to leave a cell in one substep.
const MAX_COURANT: f32 = 4.0;

/// Maximum outflow per concentration transport substep to keep concentrations non-negative.
const SUBSTEP_COURANT: f32 = 0.5;

/// Optimal damping weight for a 7-point 3D Jacobi smoother.
const JACOBI_OMEGA: f32 = 6.0 / 7.0;

/// Number of damped Jacobi sweeps per pressure projection.
const PRESSURE_SWEEPS: usize = 40;

/// Boundary condition for one side of the simulation box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FluidSide {
    /// Impermeable slip wall (zero normal velocity, zero concentration flux).
    Wall,
    /// Open boundary with zero external pressure; inflow carries zero concentration.
    Open,
}

/// Configuration for a [`FluidGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FluidConfig {
    /// Cell counts along `[x, y, z]`. Each must be in `1..=MAX_AXIS`, product `<= MAX_CELLS`.
    pub cells: [usize; 3],
    /// Edge length of a cubic cell (m). Must be in `1e-6..=1e6`.
    pub cell_size: f32,
    /// World-space minimum corner of the grid box (m).
    pub origin: [f32; 3],
    /// Boundary conditions for `[-x, +x, -y, +y, -z, +z]`.
    pub sides: [FluidSide; 6],
    /// Number of substeps per `step()` call. Must be >= 1.
    pub substeps: u32,
    /// Deterministic seed stored with the configuration.
    pub seed: u64,
}

/// Spherical emitter that injects concentration and pulls air toward a target velocity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FluidSource {
    /// Center in world space (m).
    pub position: [f32; 3],
    /// Target air velocity (m/s).
    pub velocity: [f32; 3],
    /// Emitter radius (m). Must be positive with a finite positive square.
    pub radius: f32,
    /// Pull rate (1/s). Fades smoothly as `(1 - (r / radius)^2)^2`.
    pub rate: f32,
}

impl FluidSource {
    fn share(&self, p: Vec3, dt: f32) -> f32 {
        let center = Vec3::from_array(self.position);
        let near = 1.0 - p.distance_squared(center) / (self.radius * self.radius);
        if near <= 0.0 {
            return 0.0;
        }
        1.0 - (-self.rate * (near * near) * dt).exp()
    }
}

/// Validates a [`FluidConfig`] without allocating buffers.
pub fn validate_fluid_config(config: &FluidConfig) -> Result<usize, String> {
    if config.cells.iter().any(|&n| !(1..=MAX_AXIS).contains(&n)) {
        return Err(format!(
            "fluid grid requires 1..={MAX_AXIS} cells along each axis, got {:?}",
            config.cells
        ));
    }
    let total = config.cells[0]
        .checked_mul(config.cells[1])
        .and_then(|c| c.checked_mul(config.cells[2]))
        .filter(|&c| c <= MAX_CELLS)
        .ok_or_else(|| {
            format!(
                "fluid grid exceeds MAX_CELLS ({MAX_CELLS}) for dimensions {:?}",
                config.cells
            )
        })?;
    if !config.cell_size.is_finite() || !(1e-6..=1e6).contains(&config.cell_size) {
        return Err("fluid cell_size must be finite and within 1e-6..=1e6 m".to_string());
    }
    if config.origin.iter().any(|v| !v.is_finite()) {
        return Err("fluid origin must be finite".to_string());
    }
    if config.substeps == 0 {
        return Err("fluid substeps must be at least 1".to_string());
    }
    Ok(total)
}

fn alloc_zeroed<T: Clone + Default>(len: usize) -> Result<Vec<T>, String> {
    let mut v = Vec::new();
    v.try_reserve_exact(len)
        .map_err(|e| format!("fluid grid allocation failed for {len} elements: {e}"))?;
    v.resize(len, T::default());
    Ok(v)
}

/// Staggered MAC-grid velocity and scalar concentration fluid simulation.
#[derive(Debug, Clone)]
pub struct FluidGrid {
    config: FluidConfig,
    /// Current staggered face velocities along x, y, and z.
    faces: [Vec<f32>; 3],
    /// Current scalar concentration per cell (non-negative).
    concentration: Vec<f32>,
    /// Derived cell-center velocities (m/s).
    centres: Vec<Vec3>,
    // Work buffers reused across steps.
    next_faces: [Vec<f32>; 3],
    first_faces: [Vec<f32>; 3],
    next_conc: Vec<f32>,
    spare_conc: Vec<f32>,
    rhs: Vec<f32>,
    pressure: Vec<f32>,
    pressure_next: Vec<f32>,
}

impl FluidGrid {
    /// Allocates a new still, clean fluid box after validating `config`.
    pub fn new(config: FluidConfig) -> Result<Self, String> {
        let cells = validate_fluid_config(&config)?;
        let n = config.cells;
        let alloc_faces = || -> Result<[Vec<f32>; 3], String> {
            let fx = alloc_zeroed((n[0] + 1) * n[1] * n[2])?;
            let fy = alloc_zeroed(n[0] * (n[1] + 1) * n[2])?;
            let fz = alloc_zeroed(n[0] * n[1] * (n[2] + 1))?;
            Ok([fx, fy, fz])
        };

        Ok(Self {
            config,
            faces: alloc_faces()?,
            concentration: alloc_zeroed(cells)?,
            centres: alloc_zeroed(cells)?,
            next_faces: alloc_faces()?,
            first_faces: alloc_faces()?,
            next_conc: alloc_zeroed(cells)?,
            spare_conc: alloc_zeroed(cells)?,
            rhs: alloc_zeroed(cells)?,
            pressure: alloc_zeroed(cells)?,
            pressure_next: alloc_zeroed(cells)?,
        })
    }

    pub fn config(&self) -> &FluidConfig {
        &self.config
    }

    pub fn cells(&self) -> [usize; 3] {
        self.config.cells
    }

    pub fn velocity(&self) -> &[Vec3] {
        &self.centres
    }

    pub fn concentration(&self) -> &[f32] {
        &self.concentration
    }

    /// Returns the total integrated scalar concentration across all cells.
    pub fn total_concentration(&self) -> f64 {
        self.concentration.iter().map(|&c| f64::from(c)).sum()
    }

    /// Root-mean-square residual divergence across all cells (1/s).
    pub fn divergence_rms(&self) -> f32 {
        let n = self.config.cells;
        let mut sum = 0.0_f64;
        for z in 0..n[2] {
            for y in 0..n[1] {
                for x in 0..n[0] {
                    let out = f64::from(net_outflow(&self.faces, n, [x, y, z]));
                    sum += out * out;
                }
            }
        }
        (sum / self.concentration.len() as f64).sqrt() as f32 / self.config.cell_size
    }

    /// FNV-1a hash over all face velocities and cell concentrations for determinism checks.
    pub fn state_hash(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for slice in self
            .faces
            .iter()
            .map(Vec::as_slice)
            .chain(std::iter::once(self.concentration.as_slice()))
        {
            for &val in slice {
                for byte in val.to_bits().to_le_bytes() {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
                }
            }
        }
        hash
    }

    /// Advances the fluid simulation by `dt` seconds with the given `sources`.
    pub fn step(&mut self, dt: f32, sources: &[FluidSource]) -> Result<(), String> {
        if !dt.is_finite() || dt < 0.0 {
            return Err("fluid dt must be finite and non-negative".to_string());
        }
        for s in sources {
            let r2 = s.radius * s.radius;
            if s.position.iter().any(|v| !v.is_finite())
                || s.velocity.iter().any(|v| !v.is_finite())
                || !(s.radius > 0.0 && r2 > 0.0 && r2.is_finite())
                || !s.rate.is_finite()
                || s.rate < 0.0
            {
                return Err("invalid fluid source parameters".to_string());
            }
        }
        if dt == 0.0 {
            return Ok(());
        }

        let sub_dt = dt / self.config.substeps as f32;
        let k = sub_dt / self.config.cell_size;
        if !k.is_finite() {
            return Err("fluid dt is too large for cell_size".to_string());
        }

        for _ in 0..self.config.substeps {
            let outflow = self.max_courant(&self.faces, k)?;
            self.advect_velocity(k);
            self.transport_concentration(k, outflow);
            self.inject_sources(sources, sub_dt)?;
            self.project_pressure()?;
            self.max_courant(&self.next_faces, k)?;
            std::mem::swap(&mut self.faces, &mut self.next_faces);
            std::mem::swap(&mut self.concentration, &mut self.next_conc);
        }

        self.update_centres();
        Ok(())
    }

    fn max_courant(&self, faces: &[Vec<f32>; 3], k: f32) -> Result<f32, String> {
        let n = self.config.cells;
        let mut highest = 0.0_f32;
        for z in 0..n[2] {
            for y in 0..n[1] {
                for x in 0..n[0] {
                    let at = [x, y, z];
                    let mut leaving = 0.0_f32;
                    for (axis, speed) in faces.iter().enumerate() {
                        let (low, step) = face_index(n, axis, at);
                        leaving += (-speed[low]).max(0.0) + speed[low + step].max(0.0);
                    }
                    highest = highest.max(leaving * k);
                }
            }
        }
        if highest <= MAX_COURANT {
            Ok(highest)
        } else {
            Err(format!(
                "fluid Courant number {highest:.3} exceeds limit {MAX_COURANT}; reduce dt or increase substeps"
            ))
        }
    }

    fn advect_velocity(&mut self, k: f32) {
        let n = self.config.cells;
        let sides = self.config.sides;
        let old = &self.faces;

        for axis in 0..3 {
            let mut fn_dim = n;
            fn_dim[axis] += 1;
            let mut offset = Vec3::splat(0.5);
            offset[axis] = 0.0;

            let is_wall = |i: usize| {
                (i == 0 && sides[2 * axis] == FluidSide::Wall)
                    || (i == n[axis] && sides[2 * axis + 1] == FluidSide::Wall)
            };

            // Forward semi-Lagrangian pass with midpoint departure.
            let first = &mut self.first_faces[axis];
            for z in 0..fn_dim[2] {
                for y in 0..fn_dim[1] {
                    for x in 0..fn_dim[0] {
                        let at = [x, y, z];
                        let idx = (z * fn_dim[1] + y) * fn_dim[0] + x;
                        first[idx] = if is_wall(at[axis]) {
                            0.0
                        } else {
                            let p = Vec3::new(x as f32, y as f32, z as f32) + offset;
                            let v = velocity_at(old, n, p);
                            let mid = p - v * (0.5 * k);
                            let dep = p - velocity_at(old, n, mid) * k;
                            sample_field(&old[axis], fn_dim, offset, dep)
                        };
                    }
                }
            }

            // Backward pass and limited MacCormack correction.
            let first = &self.first_faces[axis];
            let next = &mut self.next_faces[axis];
            for z in 0..fn_dim[2] {
                for y in 0..fn_dim[1] {
                    for x in 0..fn_dim[0] {
                        let at = [x, y, z];
                        let idx = (z * fn_dim[1] + y) * fn_dim[0] + x;
                        if is_wall(at[axis]) {
                            next[idx] = 0.0;
                            continue;
                        }
                        let p = Vec3::new(x as f32, y as f32, z as f32) + offset;
                        let v = velocity_at(old, n, p);
                        let mid_back = p + v * (0.5 * k);
                        let dep_back = p + velocity_at(old, n, mid_back) * k;
                        let back = sample_field(first, fn_dim, offset, dep_back);
                        let mid_fwd = p - v * (0.5 * k);
                        let dep_fwd = p - velocity_at(old, n, mid_fwd) * k;
                        let (low, high) = sample_range(&old[axis], fn_dim, offset, dep_fwd);
                        let corrected = first[idx] + 0.5 * (old[axis][idx] - back);
                        next[idx] = corrected.max(low).min(high);
                    }
                }
            }
        }
    }

    fn transport_concentration(&mut self, k: f32, outflow: f32) {
        let n = self.config.cells;
        let substeps = (outflow / SUBSTEP_COURANT).ceil().max(1.0) as usize;
        let sub_k = k / substeps as f32;
        let strides = [1, n[0], n[0] * n[1]];

        for substep in 0..substeps {
            if substep > 0 {
                std::mem::swap(&mut self.next_conc, &mut self.spare_conc);
            }
            let old = if substep == 0 {
                &self.concentration
            } else {
                &self.spare_conc
            };
            for z in 0..n[2] {
                for y in 0..n[1] {
                    for x in 0..n[0] {
                        let at = [x, y, z];
                        let c = (z * n[1] + y) * n[0] + x;
                        let mut gain = 0.0_f32;
                        for axis in 0..3 {
                            let stride = strides[axis];
                            let (low, step) = face_index(n, axis, at);
                            let base = c - at[axis] * stride;
                            let line = |i: usize| old[base + i * stride];
                            let nu_low = self.faces[axis][low] * sub_k;
                            let nu_high = self.faces[axis][low + step] * sub_k;
                            gain += van_leer_flux(line, n[axis], at[axis], nu_low)
                                - van_leer_flux(line, n[axis], at[axis] + 1, nu_high);
                        }
                        self.next_conc[c] = (old[c] + gain).max(0.0);
                    }
                }
            }
        }
    }

    fn inject_sources(&mut self, sources: &[FluidSource], dt: f32) -> Result<(), String> {
        if sources.is_empty() {
            return Ok(());
        }
        let n = self.config.cells;
        let h = self.config.cell_size;
        let origin = Vec3::from_array(self.config.origin);
        let sides = self.config.sides;

        for z in 0..n[2] {
            for y in 0..n[1] {
                for x in 0..n[0] {
                    let c = (z * n[1] + y) * n[0] + x;
                    let p = origin + Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * h;
                    let mut val = self.next_conc[c];
                    for source in sources {
                        val += (1.0 - val).max(0.0) * source.share(p, dt);
                    }
                    if !val.is_finite() {
                        return Err("non-finite fluid concentration update".to_string());
                    }
                    self.next_conc[c] = val;
                }
            }
        }

        for axis in 0..3 {
            let mut fn_dim = n;
            fn_dim[axis] += 1;
            let mut offset = Vec3::splat(0.5);
            offset[axis] = 0.0;
            let faces = &mut self.next_faces[axis];
            for z in 0..fn_dim[2] {
                for y in 0..fn_dim[1] {
                    for x in 0..fn_dim[0] {
                        let at = [x, y, z];
                        if (at[axis] == 0 && sides[2 * axis] == FluidSide::Wall)
                            || (at[axis] == n[axis] && sides[2 * axis + 1] == FluidSide::Wall)
                        {
                            continue;
                        }
                        let idx = (z * fn_dim[1] + y) * fn_dim[0] + x;
                        let p = origin + (Vec3::new(x as f32, y as f32, z as f32) + offset) * h;
                        let mut v = faces[idx];
                        for source in sources {
                            v += (source.velocity[axis] - v) * source.share(p, dt);
                        }
                        faces[idx] = v;
                    }
                }
            }
        }

        Ok(())
    }

    fn project_pressure(&mut self) -> Result<(), String> {
        let n = self.config.cells;
        let sides = self.config.sides;
        let strides = [1, n[0], n[0] * n[1]];

        for z in 0..n[2] {
            for y in 0..n[1] {
                for x in 0..n[0] {
                    let c = (z * n[1] + y) * n[0] + x;
                    self.rhs[c] = net_outflow(&self.next_faces, n, [x, y, z]);
                    self.pressure[c] = 0.0;
                }
            }
        }

        // Damped Jacobi iterations for discrete Poisson equation:
        // (sum of neighbor couplings) * q_i - sum_j q_j = -rhs_i
        for _ in 0..PRESSURE_SWEEPS {
            for z in 0..n[2] {
                for y in 0..n[1] {
                    for x in 0..n[0] {
                        let c = (z * n[1] + y) * n[0] + x;
                        let mut diag = 0.0_f32;
                        let mut sum = 0.0_f32;

                        if x > 0 {
                            diag += 1.0;
                            sum += self.pressure[c - strides[0]];
                        } else if sides[0] == FluidSide::Open {
                            diag += 1.0;
                        }
                        if x + 1 < n[0] {
                            diag += 1.0;
                            sum += self.pressure[c + strides[0]];
                        } else if sides[1] == FluidSide::Open {
                            diag += 1.0;
                        }

                        if y > 0 {
                            diag += 1.0;
                            sum += self.pressure[c - strides[1]];
                        } else if sides[2] == FluidSide::Open {
                            diag += 1.0;
                        }
                        if y + 1 < n[1] {
                            diag += 1.0;
                            sum += self.pressure[c + strides[1]];
                        } else if sides[3] == FluidSide::Open {
                            diag += 1.0;
                        }

                        if z > 0 {
                            diag += 1.0;
                            sum += self.pressure[c - strides[2]];
                        } else if sides[4] == FluidSide::Open {
                            diag += 1.0;
                        }
                        if z + 1 < n[2] {
                            diag += 1.0;
                            sum += self.pressure[c + strides[2]];
                        } else if sides[5] == FluidSide::Open {
                            diag += 1.0;
                        }

                        if diag > 0.0 {
                            let target = (sum - self.rhs[c]) / diag;
                            self.pressure_next[c] =
                                self.pressure[c] + JACOBI_OMEGA * (target - self.pressure[c]);
                        } else {
                            self.pressure_next[c] = 0.0;
                        }
                    }
                }
            }
            std::mem::swap(&mut self.pressure, &mut self.pressure_next);
        }

        // Subtract pressure gradient from faces.
        for axis in 0..3 {
            let mut fn_dim = n;
            fn_dim[axis] += 1;
            let faces = &mut self.next_faces[axis];
            for z in 0..fn_dim[2] {
                for y in 0..fn_dim[1] {
                    for x in 0..fn_dim[0] {
                        let mut at = [x, y, z];
                        let f = at[axis];
                        at[axis] = f.min(n[axis] - 1);
                        let c = (at[2] * n[1] + at[1]) * n[0] + at[0];
                        let grad = if f == 0 {
                            match sides[2 * axis] {
                                FluidSide::Wall => 0.0,
                                FluidSide::Open => self.pressure[c],
                            }
                        } else if f == n[axis] {
                            match sides[2 * axis + 1] {
                                FluidSide::Wall => 0.0,
                                FluidSide::Open => -self.pressure[c],
                            }
                        } else {
                            self.pressure[c] - self.pressure[c - strides[axis]]
                        };
                        let idx = (z * fn_dim[1] + y) * fn_dim[0] + x;
                        let updated = faces[idx] - grad;
                        if !updated.is_finite() {
                            return Err("non-finite fluid velocity update".to_string());
                        }
                        faces[idx] = updated;
                    }
                }
            }
        }

        Ok(())
    }

    fn update_centres(&mut self) {
        let n = self.config.cells;
        for z in 0..n[2] {
            for y in 0..n[1] {
                for x in 0..n[0] {
                    let at = [x, y, z];
                    let mut v = Vec3::ZERO;
                    for axis in 0..3 {
                        let (low, step) = face_index(n, axis, at);
                        v[axis] = 0.5 * (self.faces[axis][low] + self.faces[axis][low + step]);
                    }
                    self.centres[(z * n[1] + y) * n[0] + x] = v;
                }
            }
        }
    }
}

#[inline]
fn face_index(n: [usize; 3], axis: usize, at: [usize; 3]) -> (usize, usize) {
    let mut m = n;
    m[axis] += 1;
    let step = [1, m[0], m[0] * m[1]][axis];
    ((at[2] * m[1] + at[1]) * m[0] + at[0], step)
}

#[inline]
fn net_outflow(faces: &[Vec<f32>; 3], n: [usize; 3], at: [usize; 3]) -> f32 {
    let mut sum = 0.0_f32;
    for (axis, speed) in faces.iter().enumerate() {
        let (low, step) = face_index(n, axis, at);
        sum += speed[low + step] - speed[low];
    }
    sum
}

#[inline]
fn locate(x: f32, n: usize) -> (usize, f32) {
    let x = x.max(0.0).min((n - 1) as f32);
    let i = (x as usize).min(n.saturating_sub(2));
    (i, x - i as f32)
}

#[inline]
fn cell_weights(n: [usize; 3], [x, y, z]: [(usize, f32); 3]) -> (usize, [usize; 3], Vec3) {
    let layer = n[0] * n[1];
    let step = |len: usize, stride: usize| if len > 1 { stride } else { 0 };
    (
        x.0 + y.0 * n[0] + z.0 * layer,
        [step(n[0], 1), step(n[1], n[0]), step(n[2], layer)],
        Vec3::new(x.1, y.1, z.1),
    )
}

#[inline]
fn trilinear(values: &[f32], (b, [sx, sy, sz], w): (usize, [usize; 3], Vec3)) -> f32 {
    let row = |o: usize| values[o] + (values[o + sx] - values[o]) * w.x;
    let plane = |o: usize| row(o) + (row(o + sy) - row(o)) * w.y;
    plane(b) + (plane(b + sz) - plane(b)) * w.z
}

#[inline]
fn sample_field(values: &[f32], dim: [usize; 3], offset: Vec3, p: Vec3) -> f32 {
    let q = p - offset;
    let info = cell_weights(
        dim,
        [
            locate(q.x, dim[0]),
            locate(q.y, dim[1]),
            locate(q.z, dim[2]),
        ],
    );
    trilinear(values, info)
}

#[inline]
fn sample_range(values: &[f32], dim: [usize; 3], offset: Vec3, p: Vec3) -> (f32, f32) {
    let q = p - offset;
    let (b, [sx, sy, sz], _) = cell_weights(
        dim,
        [
            locate(q.x, dim[0]),
            locate(q.y, dim[1]),
            locate(q.z, dim[2]),
        ],
    );
    let corners = [0, sx, sy, sx + sy, sz, sx + sz, sy + sz, sx + sy + sz];
    let mut low = f32::INFINITY;
    let mut high = f32::NEG_INFINITY;
    for off in corners {
        let v = values[b + off];
        low = low.min(v);
        high = high.max(v);
    }
    (low, high)
}

#[inline]
fn velocity_at(faces: &[Vec<f32>; 3], [nx, ny, nz]: [usize; 3], p: Vec3) -> Vec3 {
    let (fx, fy, fz) = (
        locate(p.x, nx + 1),
        locate(p.y, ny + 1),
        locate(p.z, nz + 1),
    );
    let (cx, cy, cz) = (
        locate(p.x - 0.5, nx),
        locate(p.y - 0.5, ny),
        locate(p.z - 0.5, nz),
    );
    Vec3::new(
        trilinear(&faces[0], cell_weights([nx + 1, ny, nz], [fx, cy, cz])),
        trilinear(&faces[1], cell_weights([nx, ny + 1, nz], [cx, fy, cz])),
        trilinear(&faces[2], cell_weights([nx, ny, nz + 1], [cx, cy, fz])),
    )
}

/// Van Leer limited flux crossing face `f` when flow advances by `nu` cell widths.
#[inline]
fn van_leer_flux(line: impl Fn(usize) -> f32, n: usize, f: usize, nu: f32) -> f32 {
    let up = if nu > 0.0 {
        f.checked_sub(1)
    } else {
        Some(f).filter(|&idx| idx < n)
    };
    let Some(up) = up else {
        return 0.0;
    };
    let here = line(up);
    let slope = if up > 0 && up + 1 < n {
        let a = here - line(up - 1);
        let b = line(up + 1) - here;
        if a * b > 0.0 {
            2.0 * a * b / (a + b)
        } else {
            0.0
        }
    } else {
        0.0
    };
    let toward = if nu > 0.0 { 0.5 } else { -0.5 };
    nu * (here + toward * (1.0 - nu.abs()) * slope)
}
