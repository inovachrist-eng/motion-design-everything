//! Height field over the XZ plane with hierarchical block maximum bounds,
//! bilinear sampling, ray intersection, and triangle mesh extraction.

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Triangle mesh generated from a [`HeightMap`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeightMapMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

/// Ray-heightmap intersection record.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeightMapHit {
    pub t: f32,
    pub position: Vec3,
    pub normal: Vec3,
    pub surface_id: u16,
}

const MAX_SAMPLES: usize = 1 << 24;
const COARSE_BLOCK: usize = 16;
const FINE_BLOCK: usize = 4;

/// Bilinear height field over the XZ plane accelerated by coarse/fine block max bounds.
#[derive(Debug, Clone)]
pub struct HeightMap {
    origin: Vec2,
    cell: f32,
    nx: usize,
    nz: usize,
    heights: Vec<f32>,
    fine_bounds: Vec<f32>,
    coarse_bounds: Vec<f32>,
    low: f32,
    high: f32,
}

fn build_block_maxima(heights: &[f32], nx: usize, nz: usize, block: usize) -> Vec<f32> {
    let cells_x = nx - 1;
    let cells_z = nz - 1;
    let bx_count = cells_x.div_ceil(block);
    let bz_count = cells_z.div_ceil(block);
    let mut out = vec![f32::NEG_INFINITY; bx_count * bz_count];

    for bj in 0..bz_count {
        let j0 = bj * block;
        let j1 = ((bj + 1) * block).min(cells_z);
        for bi in 0..bx_count {
            let i0 = bi * block;
            let i1 = ((bi + 1) * block).min(cells_x);
            let mut m = f32::NEG_INFINITY;
            for j in j0..=j1 {
                let row = j * nx;
                for i in i0..=i1 {
                    let h = heights[row + i];
                    if h > m {
                        m = h;
                    }
                }
            }
            out[bj * bx_count + bi] = m;
        }
    }
    out
}

fn leave_slab(p0: f64, d: f64, first: usize, size: usize, cells: usize) -> f64 {
    if d > 0.0 {
        ((first + size).min(cells) as f64 - p0) / d
    } else if d < 0.0 {
        (first as f64 - p0) / d
    } else {
        f64::INFINITY
    }
}

/// Solves for the first descending root of `a*s^2 + b*s + c = 0` in `[0, len]`,
/// updating `above` to track whether the ray is currently above the surface.
fn first_descent(a: f64, b: f64, c: f64, len: f64, above: &mut bool) -> Option<f64> {
    let at = |s: f64| (a * s + b) * s + c;

    if !*above && c > 0.0 {
        *above = true;
    }

    if *above && c <= 0.0 {
        return Some(0.0);
    }

    let mut roots = [0.0_f64; 2];
    let mut count = 0usize;

    if a.abs() <= 1e-12 {
        if b.abs() > 1e-12 {
            let r = -c / b;
            if r >= 0.0 && r <= len {
                roots[0] = r;
                count = 1;
            }
        }
    } else {
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            let sqrt_d = disc.sqrt();
            let q = -0.5 * (b + b.signum() * sqrt_d);
            if q.abs() > 1e-15 {
                let r1 = q / a;
                let r2 = c / q;
                let (lo, hi) = if r1 < r2 { (r1, r2) } else { (r2, r1) };
                if lo >= 0.0 && lo <= len {
                    roots[count] = lo;
                    count += 1;
                }
                if hi >= 0.0 && hi <= len && (count == 0 || (hi - roots[0]).abs() > 1e-12) {
                    roots[count] = hi;
                    count += 1;
                }
            }
        }
    }

    for &r in &roots[..count] {
        let deriv = 2.0 * a * r + b;
        if *above && deriv <= 0.0 {
            return Some(r);
        }
        if deriv > 0.0 {
            *above = true;
        }
    }

    let end_val = at(len);
    if *above && end_val <= 0.0 {
        return Some(len);
    }
    *above = end_val > 0.0;
    None
}

impl HeightMap {
    /// Builds a [`HeightMap`] by evaluating `height` on an `nx` by `nz` grid starting at `origin`.
    pub fn from_fn<F>(
        origin: Vec2,
        cell: f32,
        nx: usize,
        nz: usize,
        height: F,
    ) -> Result<Self, &'static str>
    where
        F: Fn(Vec2) -> f32,
    {
        if nx < 2 || nz < 2 || nx.checked_mul(nz).is_none_or(|n| n > MAX_SAMPLES) {
            return Err("heightmap requires at least 2 samples per axis and at most 2^24 total");
        }
        if !(1e-4..=1e4).contains(&cell) || !cell.is_finite() {
            return Err("heightmap cell size must be in 1e-4..=1e4");
        }
        if !origin.is_finite() || origin.x.abs() > 1e6 || origin.y.abs() > 1e6 {
            return Err("heightmap origin must be finite and within 1e6");
        }

        let mut heights = Vec::with_capacity(nx * nz);
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;

        for j in 0..nz {
            for i in 0..nx {
                let p = origin + Vec2::new(i as f32, j as f32) * cell;
                let h = height(p);
                if !h.is_finite() || h.abs() > 1e6 {
                    return Err("heightmap sample must be finite and within 1e6");
                }
                if h < low {
                    low = h;
                }
                if h > high {
                    high = h;
                }
                heights.push(h);
            }
        }

        let fine_bounds = build_block_maxima(&heights, nx, nz, FINE_BLOCK);
        let coarse_bounds = build_block_maxima(&heights, nx, nz, COARSE_BLOCK);

        Ok(Self {
            origin,
            cell,
            nx,
            nz,
            heights,
            fine_bounds,
            coarse_bounds,
            low,
            high,
        })
    }

    pub fn origin(&self) -> Vec2 {
        self.origin
    }

    pub fn cell_size(&self) -> f32 {
        self.cell
    }

    pub fn dimensions(&self) -> (usize, usize) {
        (self.nx, self.nz)
    }

    pub fn bounds_y(&self) -> (f32, f32) {
        (self.low, self.high)
    }

    #[inline]
    fn locate(&self, xz: Vec2) -> (usize, usize, f32, f32) {
        let max_i = (self.nx - 2) as f32;
        let max_j = (self.nz - 2) as f32;
        let u = ((xz.x - self.origin.x) / self.cell).clamp(0.0, (self.nx - 1) as f32);
        let v = ((xz.y - self.origin.y) / self.cell).clamp(0.0, (self.nz - 1) as f32);
        let i = u.floor().min(max_i) as usize;
        let j = v.floor().min(max_j) as usize;
        (
            i,
            j,
            (u - i as f32).clamp(0.0, 1.0),
            (v - j as f32).clamp(0.0, 1.0),
        )
    }

    #[inline]
    fn corners(&self, i: usize, j: usize) -> [f32; 4] {
        let r0 = j * self.nx + i;
        let r1 = r0 + self.nx;
        [
            self.heights[r0],
            self.heights[r0 + 1],
            self.heights[r1],
            self.heights[r1 + 1],
        ]
    }

    /// Bilinearly samples the height at world XZ coordinate `xz` (clamped to edges).
    #[inline]
    pub fn sample_height(&self, xz: Vec2) -> f32 {
        if !xz.is_finite() {
            return f32::NAN;
        }
        let (i, j, fx, fz) = self.locate(xz);
        let [h00, h10, h01, h11] = self.corners(i, j);
        let near = h00 + (h10 - h00) * fx;
        let far = h01 + (h11 - h01) * fx;
        near + (far - near) * fz
    }

    /// Computes a smooth upward-pointing unit normal via interpolated central differences.
    pub fn sample_normal(&self, xz: Vec2) -> Vec3 {
        if !xz.is_finite() {
            return Vec3::Y;
        }
        let (i, j, fx, fz) = self.locate(xz);
        let slope = |ci: usize, cj: usize| {
            let west = ci.saturating_sub(1);
            let east = (ci + 1).min(self.nx - 1);
            let south = cj.saturating_sub(1);
            let north = (cj + 1).min(self.nz - 1);
            let at = |x: usize, z: usize| self.heights[z * self.nx + x];
            Vec2::new(
                (at(east, cj) - at(west, cj)) / ((east - west) as f32 * self.cell),
                (at(ci, north) - at(ci, south)) / ((north - south) as f32 * self.cell),
            )
        };
        let near = slope(i, j).lerp(slope(i + 1, j), fx);
        let far = slope(i, j + 1).lerp(slope(i + 1, j + 1), fx);
        let s = near.lerp(far, fz);
        Vec3::new(-s.x, 1.0, -s.y).normalize_or_zero()
    }

    /// Intersects a ray `(origin, dir)` with the bilinear heightmap over `[t_min, t_max]`
    /// using coarse-to-fine block maximum bound skipping.
    pub fn intersect(
        &self,
        origin: Vec3,
        dir: Vec3,
        t_min: f32,
        t_max: f32,
        surface_id: u16,
    ) -> Option<HeightMapHit> {
        if !origin.is_finite()
            || !dir.is_finite()
            || dir == Vec3::ZERO
            || !t_min.is_finite()
            || t_min < 0.0
            || t_max < t_min
        {
            return None;
        }

        let cell = f64::from(self.cell);
        let mut u0 = (f64::from(origin.x) - f64::from(self.origin.x)) / cell;
        let mut v0 = (f64::from(origin.z) - f64::from(self.origin.y)) / cell;
        let du = f64::from(dir.x) / cell;
        let dv = f64::from(dir.z) / cell;
        let y0 = f64::from(origin.y);
        let dy = f64::from(dir.y);

        let mut start = f64::from(t_min);
        let mut end = f64::from(t_max);

        for (p, d, samples) in [(&mut u0, du, self.nx), (&mut v0, dv, self.nz)] {
            let last = (samples - 1) as f64;
            if d == 0.0 {
                if !(*p >= 0.0 && *p <= last) {
                    return None;
                }
                continue;
            }
            let a = -*p / d;
            let b = (last - *p) / d;
            let (near, far) = if a < b { (a, b) } else { (b, a) };
            start = start.max(near);
            end = end.min(far);
        }

        if dy != 0.0 {
            let limit = if dy < 0.0 { self.low } else { self.high };
            let past = (f64::from(limit) + dy.signum() - y0) / dy;
            end = end.min(past);
        } else if y0 > f64::from(self.high) || y0 < f64::from(self.low) {
            return None;
        }

        if !(start <= end && end.is_finite()) {
            return None;
        }

        let cells_x = self.nx - 1;
        let cells_z = self.nz - 1;
        let mut t = start;
        let mut above = false;
        let high = f64::from(self.high);
        if dy < 0.0 && y0 + dy * t > high {
            t = (high - y0) / dy;
            if t > end {
                return None;
            }
            above = true;
        }

        let clamp_cell = |p: f64, cells: usize| (p.max(0.0) as usize).min(cells - 1);
        let mut i = clamp_cell(u0 + du * t, cells_x);
        let mut j = clamp_cell(v0 + dv * t, cells_z);

        let levels = [
            (COARSE_BLOCK, &self.coarse_bounds),
            (FINE_BLOCK, &self.fine_bounds),
        ];

        loop {
            let mut step_size = 1usize;
            let mut skip = false;

            for &(block, bounds) in &levels {
                let bi = i / block;
                let bj = j / block;
                let width = cells_x.div_ceil(block);
                let bound = f64::from(bounds[bj * width + bi]);
                let y = y0 + dy * t;
                if y <= bound {
                    continue;
                }
                let exit = leave_slab(u0, du, bi * block, block, cells_x)
                    .min(leave_slab(v0, dv, bj * block, block, cells_z))
                    .min(end);
                if y0 + dy * exit > bound {
                    step_size = block;
                    skip = true;
                    above = true;
                    break;
                }
            }

            let first_i = (i / step_size) * step_size;
            let first_j = (j / step_size) * step_size;
            let exit_i = leave_slab(u0, du, first_i, step_size, cells_x);
            let exit_j = leave_slab(v0, dv, first_j, step_size, cells_z);
            let exit = exit_i.min(exit_j).min(end).max(t);

            if !skip {
                let [h00, h10, h01, h11] = self.corners(i, j).map(f64::from);
                let b = h10 - h00;
                let c = h01 - h00;
                let d = h11 - h10 - h01 + h00;
                let fu = u0 + du * t - i as f64;
                let fv = v0 + dv * t - j as f64;

                let qa = -d * du * dv;
                let qb = dy - (b * du + c * dv + d * (fu * dv + fv * du));
                let qc = y0 + dy * t - (h00 + b * fu + c * fv + d * fu * fv);

                if let Some(s) = first_descent(qa, qb, qc, exit - t, &mut above) {
                    let hit_t = (t + s).clamp(f64::from(t_min), f64::from(t_max)) as f32;
                    let position = origin + dir * hit_t;
                    if !position.is_finite() {
                        return None;
                    }
                    let normal = self.sample_normal(Vec2::new(position.x, position.z));
                    return Some(HeightMapHit {
                        t: hit_t,
                        position,
                        normal,
                        surface_id,
                    });
                }
            }

            if exit >= end {
                return None;
            }
            t = exit;

            if exit_i <= exit_j {
                if du > 0.0 {
                    i = first_i + step_size;
                    if i >= cells_x {
                        return None;
                    }
                } else {
                    i = first_i.checked_sub(1)?;
                }
                j = clamp_cell(v0 + dv * t, cells_z);
            } else {
                if dv > 0.0 {
                    j = first_j + step_size;
                    if j >= cells_z {
                        return None;
                    }
                } else {
                    j = first_j.checked_sub(1)?;
                }
                i = clamp_cell(u0 + du * t, cells_x);
            }
        }
    }

    /// Extracts an indexed triangle mesh with smooth vertex normals.
    pub fn to_triangle_mesh(&self) -> HeightMapMesh {
        let vertex_count = self.nx * self.nz;
        let mut positions = Vec::with_capacity(vertex_count);
        let mut normals = Vec::with_capacity(vertex_count);
        let mut indices = Vec::with_capacity((self.nx - 1) * (self.nz - 1) * 6);

        for j in 0..self.nz {
            for i in 0..self.nx {
                let x = self.origin.x + i as f32 * self.cell;
                let z = self.origin.y + j as f32 * self.cell;
                let y = self.heights[j * self.nx + i];
                positions.push([x, y, z]);
                let n = self.sample_normal(Vec2::new(x, z));
                normals.push(n.to_array());
            }
        }

        for j in 0..(self.nz - 1) {
            for i in 0..(self.nx - 1) {
                let a = (j * self.nx + i) as u32;
                let b = a + 1;
                let c = a + self.nx as u32;
                let d = c + 1;
                indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }

        HeightMapMesh {
            positions,
            normals,
            indices,
        }
    }
}
