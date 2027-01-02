//! Composable signed distance field (SDF) primitives, boolean operations,
//! recursive scene trees, central-difference normals, and sphere tracing.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Evaluation result of an SDF at a single 3D point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SdfSample {
    pub dist: f32,
    pub surface_id: u16,
}

impl SdfSample {
    #[inline]
    pub fn new(dist: f32, surface_id: u16) -> Self {
        Self { dist, surface_id }
    }

    #[inline]
    pub fn union(self, other: Self) -> Self {
        if self.dist <= other.dist {
            self
        } else {
            other
        }
    }
}

/// Ray-SDF intersection record produced by [`sphere_trace`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SdfHit {
    pub t: f32,
    pub position: Vec3,
    pub normal: Vec3,
    pub surface_id: u16,
    pub steps: u32,
}

/// Built-in analytic SDF primitive shapes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SdfPrimitive {
    Sphere {
        center: [f32; 3],
        radius: f32,
    },
    Box {
        center: [f32; 3],
        half_extents: [f32; 3],
    },
    RoundedBox {
        center: [f32; 3],
        half_extents: [f32; 3],
        radius: f32,
    },
    Cylinder {
        center: [f32; 3],
        radius: f32,
        half_height: f32,
    },
    Capsule {
        a: [f32; 3],
        b: [f32; 3],
        radius: f32,
    },
    Torus {
        center: [f32; 3],
        major_radius: f32,
        minor_radius: f32,
    },
    Plane {
        normal: [f32; 3],
        offset: f32,
    },
}

/// Signed distance to a sphere centered at the origin.
#[inline]
pub fn sd_sphere(p: Vec3, radius: f32) -> f32 {
    p.length() - radius
}

/// Signed distance to an axis-aligned box with half-extents `b`.
#[inline]
pub fn sd_box(p: Vec3, b: Vec3) -> f32 {
    let q = p.abs() - b;
    q.max(Vec3::ZERO).length() + q.x.max(q.y.max(q.z)).min(0.0)
}

/// Signed distance to a rounded box with half-extents `b` and corner radius `r`.
#[inline]
pub fn sd_rounded_box(p: Vec3, b: Vec3, r: f32) -> f32 {
    sd_box(p, b) - r
}

/// Signed distance to a vertical cylinder centered at the origin along +Y.
#[inline]
pub fn sd_cylinder_y(p: Vec3, radius: f32, half_height: f32) -> f32 {
    let dx = (p.x * p.x + p.z * p.z).sqrt() - radius;
    let dy = p.y.abs() - half_height;
    dx.max(dy).min(0.0) + Vec3::new(dx.max(0.0), dy.max(0.0), 0.0).length()
}

/// Signed distance to a capsule segment from `a` to `b` with radius `r`.
#[inline]
pub fn sd_capsule(p: Vec3, a: Vec3, b: Vec3, radius: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = (pa.dot(ba) / ba.dot(ba).max(1e-8)).clamp(0.0, 1.0);
    (pa - ba * h).length() - radius
}

/// Signed distance to a horizontal torus in the XZ plane.
#[inline]
pub fn sd_torus_y(p: Vec3, major_radius: f32, minor_radius: f32) -> f32 {
    let qx = (p.x * p.x + p.z * p.z).sqrt() - major_radius;
    (qx * qx + p.y * p.y).sqrt() - minor_radius
}

/// Signed distance to a plane defined by unit normal `n` and signed offset `offset`.
#[inline]
pub fn sd_plane(p: Vec3, normal: Vec3, offset: f32) -> f32 {
    let n = normal.normalize_or_zero();
    if n == Vec3::ZERO {
        return f32::INFINITY;
    }
    p.dot(n) - offset
}

/// Polynomial smooth minimum for organic blends.
#[inline]
pub fn op_smooth_union(d1: f32, d2: f32, k: f32) -> f32 {
    if !k.is_finite() || k <= 0.0 {
        return d1.min(d2);
    }
    let gap = d2 - d1;
    if gap.abs() >= k {
        return if d1 <= d2 { d1 } else { d2 };
    }
    let h = 0.5 + 0.5 * gap / k;
    d2 * (1.0 - h) + d1 * h - k * h * (1.0 - h)
}

impl SdfPrimitive {
    /// Evaluates the signed distance from `p` to this primitive.
    pub fn eval(&self, p: Vec3) -> f32 {
        match *self {
            SdfPrimitive::Sphere { center, radius } => {
                sd_sphere(p - Vec3::from_array(center), radius)
            }
            SdfPrimitive::Box {
                center,
                half_extents,
            } => sd_box(p - Vec3::from_array(center), Vec3::from_array(half_extents)),
            SdfPrimitive::RoundedBox {
                center,
                half_extents,
                radius,
            } => sd_rounded_box(
                p - Vec3::from_array(center),
                Vec3::from_array(half_extents),
                radius,
            ),
            SdfPrimitive::Cylinder {
                center,
                radius,
                half_height,
            } => sd_cylinder_y(p - Vec3::from_array(center), radius, half_height),
            SdfPrimitive::Capsule { a, b, radius } => {
                sd_capsule(p, Vec3::from_array(a), Vec3::from_array(b), radius)
            }
            SdfPrimitive::Torus {
                center,
                major_radius,
                minor_radius,
            } => sd_torus_y(p - Vec3::from_array(center), major_radius, minor_radius),
            SdfPrimitive::Plane { normal, offset } => sd_plane(p, Vec3::from_array(normal), offset),
        }
    }
}

/// Boolean CSG combination operator for [`SdfNode`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SdfOp {
    Union,
    SmoothUnion { k: f32 },
    Subtract,
    Intersect,
}

impl SdfOp {
    /// Combines two [`SdfSample`] values using this boolean operator.
    #[inline]
    pub fn combine(self, a: SdfSample, b: SdfSample) -> SdfSample {
        match self {
            SdfOp::Union => a.union(b),
            SdfOp::SmoothUnion { k } => {
                let dist = op_smooth_union(a.dist, b.dist, k);
                let surface_id = if a.dist <= b.dist {
                    a.surface_id
                } else {
                    b.surface_id
                };
                SdfSample::new(dist, surface_id)
            }
            SdfOp::Subtract => {
                let negated_b = -b.dist;
                if a.dist >= negated_b {
                    a
                } else {
                    SdfSample::new(negated_b, b.surface_id)
                }
            }
            SdfOp::Intersect => {
                if a.dist >= b.dist {
                    a
                } else {
                    b
                }
            }
        }
    }
}

/// Recursive signed distance field expression tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SdfNode {
    Primitive {
        primitive: SdfPrimitive,
        surface_id: u16,
    },
    Combine {
        op: SdfOp,
        left: Box<SdfNode>,
        right: Box<SdfNode>,
    },
}

impl SdfNode {
    /// Convenience constructor for a primitive leaf node.
    pub fn primitive(primitive: SdfPrimitive, surface_id: u16) -> Self {
        Self::Primitive {
            primitive,
            surface_id,
        }
    }

    /// Convenience constructor for a CSG combination node.
    pub fn combine(op: SdfOp, left: SdfNode, right: SdfNode) -> Self {
        Self::Combine {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    /// Evaluates the SDF tree at point `p`.
    pub fn eval(&self, p: Vec3) -> SdfSample {
        match self {
            SdfNode::Primitive {
                primitive,
                surface_id,
            } => SdfSample::new(primitive.eval(p), *surface_id),
            SdfNode::Combine { op, left, right } => op.combine(left.eval(p), right.eval(p)),
        }
    }
}

/// Estimates the unit surface normal of an SDF at `p` via central differences.
pub fn sdf_normal<F>(p: Vec3, eps: f32, eval: F) -> Vec3
where
    F: Fn(Vec3) -> SdfSample,
{
    let e = eps.max(1e-6);
    let dx = eval(p + Vec3::new(e, 0.0, 0.0)).dist - eval(p - Vec3::new(e, 0.0, 0.0)).dist;
    let dy = eval(p + Vec3::new(0.0, e, 0.0)).dist - eval(p - Vec3::new(0.0, e, 0.0)).dist;
    let dz = eval(p + Vec3::new(0.0, 0.0, e)).dist - eval(p - Vec3::new(0.0, 0.0, e)).dist;
    let n = Vec3::new(dx, dy, dz).normalize_or_zero();
    if n == Vec3::ZERO {
        Vec3::Y
    } else {
        n
    }
}

/// Sphere-traces an SDF along ray `(origin, dir)` over `[t_min, t_max]`.
pub fn sphere_trace<F>(
    origin: Vec3,
    dir: Vec3,
    t_min: f32,
    t_max: f32,
    max_steps: u32,
    hit_epsilon: f32,
    eval: F,
) -> Option<SdfHit>
where
    F: Fn(Vec3) -> SdfSample,
{
    let ray_dir = dir.normalize_or_zero();
    if !origin.is_finite()
        || ray_dir == Vec3::ZERO
        || !t_min.is_finite()
        || t_min < 0.0
        || t_max < t_min
        || !hit_epsilon.is_finite()
        || hit_epsilon <= 0.0
    {
        return None;
    }

    let mut t = t_min;
    for step in 0..max_steps {
        let p = origin + ray_dir * t;
        if !p.is_finite() {
            return None;
        }
        let sample = eval(p);
        if !sample.dist.is_finite() {
            return None;
        }
        if sample.dist <= hit_epsilon {
            let normal = sdf_normal(p, hit_epsilon * 2.0, &eval);
            return Some(SdfHit {
                t,
                position: p,
                normal,
                surface_id: sample.surface_id,
                steps: step + 1,
            });
        }
        t += sample.dist.max(hit_epsilon * 0.5);
        if t > t_max {
            return None;
        }
    }
    None
}
