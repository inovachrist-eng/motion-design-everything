//! Triangle mesh acceleration with smooth shading normals, shadow origin lift,
//! manifold edge reporting, and procedural `Maille` builders.

use std::collections::HashMap;
use std::io::{self, ErrorKind};

use glam::{DVec3, Vec2, Vec3};

use crate::bvh::{triangle_normal_f64, Ray, TriangleBvh};
use crate::maille::Maille;

const MAX_COORDINATE: f32 = 1e18;
const SHADOW_LIFT: f32 = 32.0 * f32::EPSILON;

fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, msg)
}

fn usable(p: Vec3) -> bool {
    p.is_finite() && p.abs().max_element() <= MAX_COORDINATE
}

/// Closest ray intersection record on a [`TriangleMesh`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshHit {
    pub t: f32,
    pub position: Vec3,
    pub geometric_normal: Vec3,
    pub shading_normal: Vec3,
    pub uv: Option<Vec2>,
    pub surface_id: u16,
    pub triangle_id: u32,
    pub bary: Vec2,
}

/// Topological connectivity summary over the edges of a [`TriangleMesh`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeReport {
    /// Edges belonging to exactly one triangle.
    pub boundary: usize,
    /// Edges shared by more than two triangles.
    pub non_manifold: usize,
    /// Edges shared by two triangles with conflicting winding order.
    pub misoriented: usize,
}

/// Indexed triangle mesh backed by a SAH [`TriangleBvh`].
#[derive(Debug, Clone)]
pub struct TriangleMesh {
    positions: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    surface_id: u16,
    offset_limit: f32,
    bvh: TriangleBvh,
}

impl TriangleMesh {
    /// Constructs a validated triangle mesh and builds its acceleration structure.
    pub fn new(
        positions: Vec<Vec3>,
        triangles: Vec<[u32; 3]>,
        surface_id: u16,
    ) -> io::Result<Self> {
        if !positions.iter().all(|&p| usable(p)) {
            return Err(invalid("mesh positions must be finite and <= 1e18"));
        }
        for tri in &triangles {
            let [Some(&a), Some(&b), Some(&c)] = tri.map(|i| positions.get(i as usize)) else {
                return Err(invalid("triangle index out of range"));
            };
            if triangle_normal_f64(a, b, c).is_none() {
                return Err(invalid("degenerate triangle with zero area"));
            }
        }
        let bvh = TriangleBvh::new(&positions, &triangles)?;
        Ok(Self {
            positions,
            triangles,
            normals: Vec::new(),
            uvs: Vec::new(),
            surface_id,
            offset_limit: f32::INFINITY,
            bvh,
        })
    }

    /// Computes area-weighted smooth vertex normals from the incident triangles.
    pub fn with_smooth_normals(mut self) -> Self {
        let mut sums = vec![DVec3::ZERO; self.positions.len()];
        for tri in &self.triangles {
            let [a, b, c] = tri.map(|i| self.positions[i as usize].as_dvec3());
            let weighted = (b - a).cross(c - a);
            for &idx in tri {
                sums[idx as usize] += weighted;
            }
        }
        self.normals = sums
            .into_iter()
            .map(|n| n.normalize_or_zero().as_vec3())
            .collect();
        self
    }

    /// Sets explicit per-vertex normals (normalized automatically).
    pub fn with_normals(mut self, normals: Vec<Vec3>) -> io::Result<Self> {
        if normals.len() != self.positions.len() || !normals.iter().all(|n| n.is_finite()) {
            return Err(invalid("mesh requires one finite normal per vertex"));
        }
        self.normals = normals.into_iter().map(Vec3::normalize_or_zero).collect();
        Ok(self)
    }

    /// Sets per-vertex texture coordinates.
    pub fn with_uvs(mut self, uvs: Vec<Vec2>) -> io::Result<Self> {
        if uvs.len() != self.positions.len() || !uvs.iter().all(|v| v.is_finite()) {
            return Err(invalid("mesh requires one finite uv per vertex"));
        }
        self.uvs = uvs;
        Ok(self)
    }

    /// Limits the maximum distance [`Self::shadow_origin`] may lift a shadow ray origin.
    pub fn with_shadow_offset_limit(mut self, limit: f32) -> io::Result<Self> {
        if limit.is_nan() || limit < 0.0 {
            return Err(invalid("shadow offset limit must be non-negative"));
        }
        self.offset_limit = limit;
        Ok(self)
    }

    pub fn positions(&self) -> &[Vec3] {
        &self.positions
    }

    pub fn triangles(&self) -> &[[u32; 3]] {
        &self.triangles
    }

    pub fn normals(&self) -> &[Vec3] {
        &self.normals
    }

    pub fn surface_id(&self) -> u16 {
        self.surface_id
    }

    /// Traces a ray against the mesh and returns the closest hit in `[0, t_max)`.
    pub fn intersect(&self, ray: &Ray, t_max: f32) -> Option<MeshHit> {
        let (t, tri_idx, (u, v)) = self.bvh.closest_hit(ray, t_max)?;
        let tri = self.triangles[tri_idx as usize];
        let [a, b, c] = tri.map(|i| self.positions[i as usize]);
        let w = 1.0 - u - v;
        let geometric_normal = triangle_normal_f64(a, b, c).unwrap_or(Vec3::Y);
        let shading_normal = if self.normals.len() == self.positions.len() {
            let n = self.normals[tri[0] as usize] * w
                + self.normals[tri[1] as usize] * u
                + self.normals[tri[2] as usize] * v;
            n.normalize_or(geometric_normal)
        } else {
            geometric_normal
        };
        let uv = if self.uvs.len() == self.positions.len() {
            Some(
                self.uvs[tri[0] as usize] * w
                    + self.uvs[tri[1] as usize] * u
                    + self.uvs[tri[2] as usize] * v,
            )
        } else {
            None
        };
        let position = a * w + b * u + c * v;
        Some(MeshHit {
            t,
            position,
            geometric_normal,
            shading_normal,
            uv,
            surface_id: self.surface_id,
            triangle_id: tri_idx,
            bary: Vec2::new(u, v),
        })
    }

    /// Returns `true` if any triangle blocks the ray within `[0, t_max)`.
    pub fn any_hit(&self, ray: &Ray, t_max: f32) -> bool {
        self.bvh.any_hit(ray, t_max)
    }

    /// Lifts a shadow ray origin off the flat triangle plane toward the smooth surface
    /// to avoid self-shadowing artifacts on curved meshes.
    pub fn shadow_origin(&self, hit: &MeshHit, toward_light: Vec3) -> Vec3 {
        let side = if hit.geometric_normal.dot(toward_light) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let n = hit.geometric_normal * side;
        let scale = hit.position.abs().max_element().max(1.0);
        let base_eps = SHADOW_LIFT * scale;

        let mut smooth_lift = 0.0_f32;
        if self.normals.len() == self.positions.len() {
            let tri = self.triangles[hit.triangle_id as usize];
            let [a, b, c] = tri.map(|i| self.positions[i as usize]);
            let [na, nb, nc] = tri.map(|i| self.normals[i as usize]);
            let w = 1.0 - hit.bary.x - hit.bary.y;
            let project = |p: Vec3, vn: Vec3| {
                let d = (hit.position - p).dot(vn);
                if d < 0.0 {
                    hit.position - vn * d
                } else {
                    hit.position
                }
            };
            let approx =
                project(a, na) * w + project(b, nb) * hit.bary.x + project(c, nc) * hit.bary.y;
            smooth_lift = (approx - hit.position).dot(n).max(0.0);
        }

        let offset = (base_eps + smooth_lift).min(self.offset_limit.max(base_eps));
        hit.position + n * offset
    }

    /// Analyzes edge connectivity across the mesh (merging vertices with identical bit positions).
    pub fn edges(&self) -> EdgeReport {
        let key_of = |p: Vec3| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
        let mut counts: HashMap<([u32; 3], [u32; 3]), (usize, i32)> = HashMap::new();

        for tri in &self.triangles {
            let pts = tri.map(|i| key_of(self.positions[i as usize]));
            for e in 0..3 {
                let k0 = pts[e];
                let k1 = pts[(e + 1) % 3];
                let (canon, dir) = if k0 <= k1 {
                    ((k0, k1), 1)
                } else {
                    ((k1, k0), -1)
                };
                let entry = counts.entry(canon).or_insert((0, 0));
                entry.0 += 1;
                entry.1 += dir;
            }
        }

        let mut boundary = 0;
        let mut non_manifold = 0;
        let mut misoriented = 0;
        for &(count, net_dir) in counts.values() {
            if count == 1 {
                boundary += 1;
            } else if count > 2 {
                non_manifold += 1;
            } else if net_dir != 0 {
                misoriented += 1;
            }
        }
        EdgeReport {
            boundary,
            non_manifold,
            misoriented,
        }
    }

    /// Converts this mesh into a renderable [`Maille`].
    pub fn to_maille(&self, material_slot: u32) -> Maille {
        let mut out = Maille::default();
        let has_normals = self.normals.len() == self.positions.len();
        let has_uvs = self.uvs.len() == self.positions.len();
        for (i, &p) in self.positions.iter().enumerate() {
            let n = if has_normals {
                self.normals[i]
            } else {
                Vec3::Y
            };
            let uv = if has_uvs { self.uvs[i] } else { Vec2::ZERO };
            out.sommet(p, n, uv, material_slot);
        }
        for tri in &self.triangles {
            out.i.extend_from_slice(tri);
        }
        out
    }
}

/// Converts a procedural [`ms_procedural_world::HeightMap`] into a [`Maille`] ready for rendering.
#[cfg(feature = "procedural-world")]
pub fn heightmap_to_maille(
    heightmap: &ms_procedural_world::HeightMap,
    material_slot: u32,
) -> Maille {
    let extracted = heightmap.to_triangle_mesh();
    let mut maille = Maille::default();
    let count = extracted.positions.len();
    maille.s.reserve(count);
    maille.i.reserve(extracted.indices.len());

    let side = (count as f32).sqrt().max(1.0);
    for (idx, p) in extracted.positions.iter().enumerate() {
        let n = extracted
            .normals
            .get(idx)
            .copied()
            .unwrap_or([0.0, 1.0, 0.0]);
        let u = (idx as f32 % side) / side;
        let v = (idx as f32 / side).floor() / side;
        maille.sommet(
            Vec3::from_array(*p),
            Vec3::from_array(n).normalize_or(Vec3::Y),
            Vec2::new(u, v),
            material_slot,
        );
    }
    maille.i.extend_from_slice(&extracted.indices);
    maille
}

/// Builds a subdivided XZ plane [`Maille`] displaced vertically by a height function.
pub fn sdf_plane_to_maille(
    half_extent: f32,
    segments: u32,
    material_slot: u32,
    height_fn: impl Fn(Vec2) -> f32,
) -> Maille {
    let seg = segments.max(1) as usize;
    let stride = seg + 1;
    let span = (half_extent.max(0.01)) * 2.0;
    let step = span / seg as f32;
    let eps = (step * 0.25).max(1e-3);

    let mut maille = Maille::default();
    maille.s.reserve(stride * stride);
    maille.i.reserve(seg * seg * 6);

    for j in 0..stride {
        let z = -half_extent + j as f32 * step;
        let v = j as f32 / seg as f32;
        for i in 0..stride {
            let x = -half_extent + i as f32 * step;
            let u = i as f32 / seg as f32;
            let y = height_fn(Vec2::new(x, z));
            let hx = height_fn(Vec2::new(x + eps, z)) - height_fn(Vec2::new(x - eps, z));
            let hz = height_fn(Vec2::new(x, z + eps)) - height_fn(Vec2::new(x, z - eps));
            let normal = Vec3::new(-hx, 2.0 * eps, -hz).normalize_or(Vec3::Y);
            maille.sommet(Vec3::new(x, y, z), normal, Vec2::new(u, v), material_slot);
        }
    }

    for j in 0..seg {
        for i in 0..seg {
            let a = (j * stride + i) as u32;
            let b = a + 1;
            let c = a + stride as u32;
            let d = c + 1;
            maille.i.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    maille
}
