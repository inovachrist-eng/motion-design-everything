//! Bounding volume hierarchies over boxes and triangles, with watertight ray-triangle intersection.

use std::io::{self, ErrorKind};

use glam::{DVec3, Vec3};

/// Axis-aligned bounding box in 3D space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub const EMPTY: Self = Self {
        min: Vec3::INFINITY,
        max: Vec3::NEG_INFINITY,
    };

    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    pub fn from_triangle(a: Vec3, b: Vec3, c: Vec3) -> Self {
        Self {
            min: a.min(b).min(c) + 0.0,
            max: a.max(b).max(c) + 0.0,
        }
    }

    #[inline]
    pub fn is_valid(&self) -> bool {
        self.min.is_finite() && self.max.is_finite() && self.min.cmple(self.max).all()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y || self.min.z > self.max.z
    }

    #[inline]
    pub fn grow(&mut self, other: &Self) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
    }

    #[inline]
    pub fn union(&self, other: &Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    #[inline]
    pub fn center(&self) -> Vec3 {
        self.min * 0.5 + self.max * 0.5
    }

    /// Half surface area (`xy + yz + zx`) in `f64` to avoid overflow on large boxes.
    #[inline]
    pub fn half_area(&self) -> f64 {
        if self.is_empty() {
            return 0.0;
        }
        let d = self.max.as_dvec3() - self.min.as_dvec3();
        d.x * d.y + d.y * d.z + d.z * d.x
    }

    /// Slab intersection test returning the near entry distance if hit within `[0, t_max]`.
    #[inline]
    pub fn intersect(&self, ray: &Ray, inv_dir: Vec3, t_max: f32) -> Option<f32> {
        let mut t_near = 0.0_f32;
        let mut t_far = t_max;
        let reach = (self.min - ray.origin)
            .abs()
            .max((self.max - ray.origin).abs())
            .max_element()
            .max(f32::MIN_POSITIVE);
        let pad = reach * BOX_PAD;

        for axis in 0..3 {
            let lo = self.min[axis] - pad - ray.origin[axis];
            let hi = self.max[axis] + pad - ray.origin[axis];
            let inv = inv_dir[axis];
            let (first, last) = if inv < 0.0 { (hi, lo) } else { (lo, hi) };
            let t0 = first * inv;
            let t1 = last * inv;
            if t0 > t_near {
                t_near = t0;
            }
            if t1 < t_far {
                t_far = t1;
            }
        }
        let near = t_near * (1.0 - BOX_PAD);
        if near <= t_far * (1.0 + BOX_PAD) && near <= t_max {
            Some(near)
        } else {
            None
        }
    }
}

/// Ray with origin and direction (direction does not need to be unit length).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

impl Ray {
    #[inline]
    pub fn new(origin: Vec3, dir: Vec3) -> Self {
        Self { origin, dir }
    }

    #[inline]
    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + self.dir * t
    }

    #[inline]
    fn is_valid(&self) -> bool {
        self.origin.is_finite() && self.dir.is_finite() && self.dir != Vec3::ZERO
    }
}

const BOX_PAD: f32 = 16.0 * f32::EPSILON;
const SAH_BINS: usize = 16;
const MAX_LEAF_SIZE: usize = 4;

fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, msg)
}

/// Watertight ray-triangle intersection (shear-based in ray coordinate frame).
///
/// Returns `Some((t, (u, v)))` where `t` is in `[0, t_max)` and `(u, v)` are the
/// barycentric weights of vertices `b` and `c`. Works for both windings.
#[inline]
pub fn ray_triangle(ray: &Ray, t_max: f32, a: Vec3, b: Vec3, c: Vec3) -> Option<(f32, (f32, f32))> {
    if !ray.is_valid() || t_max <= 0.0 || t_max.is_nan() {
        return None;
    }

    // Choose dominant ray axis so kz is always the largest magnitude component.
    let abs_d = ray.dir.abs();
    let kz = if abs_d.x > abs_d.y && abs_d.x > abs_d.z {
        0
    } else if abs_d.y > abs_d.z {
        1
    } else {
        2
    };
    let mut kx = (kz + 1) % 3;
    let mut ky = (kx + 1) % 3;
    if ray.dir[kz] < 0.0 {
        std::mem::swap(&mut kx, &mut ky);
    }

    // Shear constants.
    let sz = 1.0 / ray.dir[kz];
    let sx = ray.dir[kx] * sz;
    let sy = ray.dir[ky] * sz;

    // Translate vertices relative to ray origin in permuted space.
    let ta = a - ray.origin;
    let tb = b - ray.origin;
    let tc = c - ray.origin;

    let ax = ta[kx] - sx * ta[kz];
    let ay = ta[ky] - sy * ta[kz];
    let bx = tb[kx] - sx * tb[kz];
    let by = tb[ky] - sy * tb[kz];
    let cx = tc[kx] - sx * tc[kz];
    let cy = tc[ky] - sy * tc[kz];

    // Scaled barycentric edge functions with f64 fallback on exact tie/near-zero.
    let mut u = cx * by - cy * bx;
    let mut v = ax * cy - ay * cx;
    let mut w = bx * ay - by * ax;

    if u == 0.0 || v == 0.0 || w == 0.0 {
        let ax64 = f64::from(ta[kx]) - f64::from(sx) * f64::from(ta[kz]);
        let ay64 = f64::from(ta[ky]) - f64::from(sy) * f64::from(ta[kz]);
        let bx64 = f64::from(tb[kx]) - f64::from(sx) * f64::from(tb[kz]);
        let by64 = f64::from(tb[ky]) - f64::from(sy) * f64::from(tb[kz]);
        let cx64 = f64::from(tc[kx]) - f64::from(sx) * f64::from(tc[kz]);
        let cy64 = f64::from(tc[ky]) - f64::from(sy) * f64::from(tc[kz]);
        u = (cx64 * by64 - cy64 * bx64) as f32;
        v = (ax64 * cy64 - ay64 * cx64) as f32;
        w = (bx64 * ay64 - by64 * ax64) as f32;
    }

    if (u < 0.0 || v < 0.0 || w < 0.0) && (u > 0.0 || v > 0.0 || w > 0.0) {
        return None;
    }

    let det = u + v + w;
    if det == 0.0 {
        return None;
    }

    let az = sz * ta[kz];
    let bz = sz * tb[kz];
    let cz = sz * tc[kz];
    let t_scaled = u * az + v * bz + w * cz;

    let inv_det = 1.0 / det;
    let t = t_scaled * inv_det;
    if !(t >= 0.0 && t < t_max) {
        return None;
    }

    // `u` weights vertex `a`, `v` weights vertex `b`, `w` weights vertex `c`.
    let b_weight = v * inv_det;
    let c_weight = w * inv_det;
    Some((t, (b_weight, c_weight)))
}

#[derive(Debug, Clone)]
enum BvhNodeKind {
    Internal { left: usize, right: usize },
    Leaf { start: usize, count: usize },
}

#[derive(Debug, Clone)]
struct BvhNode {
    bounds: Aabb,
    kind: BvhNodeKind,
}

#[derive(Clone, Copy)]
struct BuildItem {
    bounds: Aabb,
    center: Vec3,
    index: u32,
}

/// Binary Surface-Area-Heuristic (SAH) bounding volume hierarchy over boxes.
#[derive(Debug, Clone)]
pub struct Bvh {
    nodes: Vec<BvhNode>,
    order: Vec<u32>,
}

impl Bvh {
    /// Builds a deterministic SAH BVH from finite, non-inverted bounding boxes.
    pub fn new(boxes: &[Aabb]) -> io::Result<Self> {
        if boxes.is_empty() {
            return Ok(Self {
                nodes: Vec::new(),
                order: Vec::new(),
            });
        }

        let mut items = Vec::with_capacity(boxes.len());
        for (i, b) in boxes.iter().enumerate() {
            if !b.is_valid() {
                return Err(invalid("BVH boxes must be finite with min <= max"));
            }
            let clean = Aabb::new(b.min + 0.0, b.max + 0.0);
            items.push(BuildItem {
                bounds: clean,
                center: clean.center(),
                index: i as u32,
            });
        }

        let mut nodes = Vec::with_capacity(boxes.len().saturating_mul(2));
        let mut order = Vec::with_capacity(boxes.len());
        build_node(&mut items, &mut nodes, &mut order);
        Ok(Self { nodes, order })
    }

    /// Returns the nearest hit `(t, box_index)` in `[0, t_max)`. Ties resolve to the lower index.
    pub fn closest_hit(
        &self,
        ray: &Ray,
        t_max: f32,
        mut test: impl FnMut(u32, f32) -> Option<f32>,
    ) -> Option<(f32, u32)> {
        self.closest_with(ray, t_max, |idx, limit| test(idx, limit).map(|t| (t, ())))
            .map(|(t, idx, ())| (t, idx))
    }

    /// Variant of [`Self::closest_hit`] that carries a payload from the primitive test.
    pub fn closest_with<T>(
        &self,
        ray: &Ray,
        t_max: f32,
        mut test: impl FnMut(u32, f32) -> Option<(f32, T)>,
    ) -> Option<(f32, u32, T)> {
        if self.nodes.is_empty() || !ray.is_valid() || t_max <= 0.0 || t_max.is_nan() {
            return None;
        }
        let inv_dir = Vec3::new(1.0 / ray.dir.x, 1.0 / ray.dir.y, 1.0 / ray.dir.z);
        let mut best_t = t_max;
        let mut best: Option<(f32, u32, T)> = None;
        let mut stack = vec![0_usize];

        while let Some(node_idx) = stack.pop() {
            let node = &self.nodes[node_idx];
            if node.bounds.intersect(ray, inv_dir, best_t).is_none() {
                continue;
            }
            match node.kind {
                BvhNodeKind::Leaf { start, count } => {
                    for &prim in &self.order[start..start + count] {
                        if let Some((t, payload)) = test(prim, best_t) {
                            if t >= 0.0 && t < best_t {
                                best_t = t;
                                best = Some((t, prim, payload));
                            } else if t == best_t {
                                if let Some((_, cur_idx, _)) = &best {
                                    if prim < *cur_idx {
                                        best = Some((t, prim, payload));
                                    }
                                }
                            }
                        }
                    }
                }
                BvhNodeKind::Internal { left, right } => {
                    let hit_l = self.nodes[left].bounds.intersect(ray, inv_dir, best_t);
                    let hit_r = self.nodes[right].bounds.intersect(ray, inv_dir, best_t);
                    match (hit_l, hit_r) {
                        (Some(tl), Some(tr)) => {
                            if tl <= tr {
                                stack.push(right);
                                stack.push(left);
                            } else {
                                stack.push(left);
                                stack.push(right);
                            }
                        }
                        (Some(_), None) => stack.push(left),
                        (None, Some(_)) => stack.push(right),
                        (None, None) => {}
                    }
                }
            }
        }
        best
    }

    /// Returns `true` as soon as any primitive hit occurs before `t_max`.
    pub fn any_hit(&self, ray: &Ray, t_max: f32, mut test: impl FnMut(u32, f32) -> bool) -> bool {
        if self.nodes.is_empty() || !ray.is_valid() || t_max <= 0.0 || t_max.is_nan() {
            return false;
        }
        let inv_dir = Vec3::new(1.0 / ray.dir.x, 1.0 / ray.dir.y, 1.0 / ray.dir.z);
        let mut stack = vec![0_usize];

        while let Some(node_idx) = stack.pop() {
            let node = &self.nodes[node_idx];
            if node.bounds.intersect(ray, inv_dir, t_max).is_none() {
                continue;
            }
            match node.kind {
                BvhNodeKind::Leaf { start, count } => {
                    for &prim in &self.order[start..start + count] {
                        if test(prim, t_max) {
                            return true;
                        }
                    }
                }
                BvhNodeKind::Internal { left, right } => {
                    stack.push(right);
                    stack.push(left);
                }
            }
        }
        false
    }

    /// Refits node bounds in place without rebuilding the tree topology.
    pub fn refit(&mut self, boxes: &[Aabb]) -> io::Result<()> {
        if boxes.len() != self.order.len() {
            return Err(invalid("BVH refit requires the same number of boxes"));
        }
        if !boxes.iter().all(Aabb::is_valid) {
            return Err(invalid("BVH boxes must be finite with min <= max"));
        }
        for i in (0..self.nodes.len()).rev() {
            let bounds = match self.nodes[i].kind {
                BvhNodeKind::Leaf { start, count } => {
                    let mut b = Aabb::EMPTY;
                    for &prim in &self.order[start..start + count] {
                        b.grow(&boxes[prim as usize]);
                    }
                    b
                }
                BvhNodeKind::Internal { left, right } => {
                    self.nodes[left].bounds.union(&self.nodes[right].bounds)
                }
            };
            self.nodes[i].bounds = bounds;
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

fn build_node(items: &mut [BuildItem], nodes: &mut Vec<BvhNode>, order: &mut Vec<u32>) -> usize {
    let mut bounds = Aabb::EMPTY;
    let mut center_bounds = Aabb::EMPTY;
    for item in items.iter() {
        bounds.grow(&item.bounds);
        center_bounds.min = center_bounds.min.min(item.center);
        center_bounds.max = center_bounds.max.max(item.center);
    }

    let node_idx = nodes.len();
    nodes.push(BvhNode {
        bounds,
        kind: BvhNodeKind::Leaf { start: 0, count: 0 },
    });

    if items.len() <= MAX_LEAF_SIZE {
        let start = order.len();
        for item in items.iter() {
            order.push(item.index);
        }
        nodes[node_idx].kind = BvhNodeKind::Leaf {
            start,
            count: items.len(),
        };
        return node_idx;
    }

    let extent = center_bounds.max - center_bounds.min;
    let parent_area = bounds.half_area().max(f64::MIN_POSITIVE);
    let mut best_cost = f64::INFINITY;
    let mut best_axis = 0_usize;
    let mut best_split = 0_usize;

    for axis in 0..3 {
        if extent[axis] <= 0.0 {
            continue;
        }
        let mut bin_bounds = [Aabb::EMPTY; SAH_BINS];
        let mut bin_counts = [0_usize; SAH_BINS];
        let scale = SAH_BINS as f32 / extent[axis];

        for item in items.iter() {
            let mut b = ((item.center[axis] - center_bounds.min[axis]) * scale) as usize;
            if b >= SAH_BINS {
                b = SAH_BINS - 1;
            }
            bin_bounds[b].grow(&item.bounds);
            bin_counts[b] += 1;
        }

        let mut left_area = [0.0_f64; SAH_BINS - 1];
        let mut left_count = [0_usize; SAH_BINS - 1];
        let mut acc_box = Aabb::EMPTY;
        let mut acc_cnt = 0_usize;
        for i in 0..SAH_BINS - 1 {
            acc_box.grow(&bin_bounds[i]);
            acc_cnt += bin_counts[i];
            left_area[i] = acc_box.half_area();
            left_count[i] = acc_cnt;
        }

        let mut acc_box = Aabb::EMPTY;
        let mut acc_cnt = 0_usize;
        for i in (1..SAH_BINS).rev() {
            acc_box.grow(&bin_bounds[i]);
            acc_cnt += bin_counts[i];
            let lc = left_count[i - 1];
            if lc == 0 || acc_cnt == 0 {
                continue;
            }
            let cost = 1.0
                + (left_area[i - 1] * lc as f64 + acc_box.half_area() * acc_cnt as f64)
                    / parent_area;
            if cost < best_cost {
                best_cost = cost;
                best_axis = axis;
                best_split = i;
            }
        }
    }

    let mid = if best_cost.is_finite() {
        let scale = SAH_BINS as f32 / extent[best_axis];
        let min_c = center_bounds.min[best_axis];
        let mut left_idx = 0_usize;
        let mut right_idx = items.len();
        while left_idx < right_idx {
            let mut b = ((items[left_idx].center[best_axis] - min_c) * scale) as usize;
            if b >= SAH_BINS {
                b = SAH_BINS - 1;
            }
            if b < best_split {
                left_idx += 1;
            } else {
                right_idx -= 1;
                items.swap(left_idx, right_idx);
            }
        }
        if left_idx == 0 || left_idx == items.len() {
            items.len() / 2
        } else {
            left_idx
        }
    } else {
        items.len() / 2
    };

    let (left_slice, right_slice) = items.split_at_mut(mid);
    let left = build_node(left_slice, nodes, order);
    let right = build_node(right_slice, nodes, order);
    nodes[node_idx].kind = BvhNodeKind::Internal { left, right };
    node_idx
}

/// BVH specialized for indexed triangle meshes.
#[derive(Debug, Clone)]
pub struct TriangleBvh {
    bvh: Bvh,
    positions: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
}

impl TriangleBvh {
    /// Builds a triangle BVH from vertex positions and triangle index triples.
    pub fn new(positions: &[Vec3], triangles: &[[u32; 3]]) -> io::Result<Self> {
        let mut boxes = Vec::with_capacity(triangles.len());
        for tri in triangles {
            let [Some(&a), Some(&b), Some(&c)] = tri.map(|idx| positions.get(idx as usize)) else {
                return Err(invalid("triangle index out of range"));
            };
            let bb = Aabb::from_triangle(a, b, c);
            if !bb.is_valid() {
                return Err(invalid("triangle corners must be finite"));
            }
            boxes.push(bb);
        }
        let bvh = Bvh::new(&boxes)?;
        Ok(Self {
            bvh,
            positions: positions.to_vec(),
            triangles: triangles.to_vec(),
        })
    }

    /// Returns the nearest hit `(t, triangle_index, (u, v))` in `[0, t_max)`.
    pub fn closest_hit(&self, ray: &Ray, t_max: f32) -> Option<(f32, u32, (f32, f32))> {
        self.bvh.closest_with(ray, t_max, |tri_idx, limit| {
            let [i0, i1, i2] = self.triangles[tri_idx as usize];
            ray_triangle(
                ray,
                limit,
                self.positions[i0 as usize],
                self.positions[i1 as usize],
                self.positions[i2 as usize],
            )
        })
    }

    /// Returns `true` if any triangle intersects the ray in `[0, t_max)`.
    pub fn any_hit(&self, ray: &Ray, t_max: f32) -> bool {
        self.bvh.any_hit(ray, t_max, |tri_idx, limit| {
            let [i0, i1, i2] = self.triangles[tri_idx as usize];
            ray_triangle(
                ray,
                limit,
                self.positions[i0 as usize],
                self.positions[i1 as usize],
                self.positions[i2 as usize],
            )
            .is_some()
        })
    }

    /// Refits bounds after vertex positions move without changing topology.
    pub fn refit(&mut self, positions: &[Vec3]) -> io::Result<()> {
        if positions.len() != self.positions.len() {
            return Err(invalid("refit requires the same number of vertices"));
        }
        let mut boxes = Vec::with_capacity(self.triangles.len());
        for tri in &self.triangles {
            let [a, b, c] = tri.map(|idx| positions[idx as usize]);
            let bb = Aabb::from_triangle(a, b, c);
            if !bb.is_valid() {
                return Err(invalid("triangle corners must be finite"));
            }
            boxes.push(bb);
        }
        self.bvh.refit(&boxes)?;
        self.positions.copy_from_slice(positions);
        Ok(())
    }

    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }
}

/// Computes an exact triangle normal in `f64`, returning `None` if degenerate.
pub(crate) fn triangle_normal_f64(a: Vec3, b: Vec3, c: Vec3) -> Option<Vec3> {
    let ab: DVec3 = b.as_dvec3() - a.as_dvec3();
    let ac: DVec3 = c.as_dvec3() - a.as_dvec3();
    let cross = ab.cross(ac);
    let area2 = cross.length_squared();
    let mut sides = [
        ab.length_squared(),
        ac.length_squared(),
        (c.as_dvec3() - b.as_dvec3()).length_squared(),
    ];
    sides.sort_unstable_by(f64::total_cmp);
    (area2 > 1e-14 * sides[0] * sides[1]).then(|| (cross / area2.sqrt()).as_vec3())
}
