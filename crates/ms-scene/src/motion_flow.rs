//! Pinhole camera projection and exact screen-space motion vectors.

use glam::{Vec2, Vec3};

use crate::bvh::Ray;

/// Sentinel flow vector used when a pixel has no known motion vector.
pub const UNKNOWN_FLOW: f32 = 1e10;

/// Pinhole camera with orthonormal basis and vertical field-of-view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PinholeCamera {
    pub position: Vec3,
    pub forward: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub tan_half_fov: f32,
}

impl PinholeCamera {
    /// Creates a camera positioned at `position`, looking toward `target`.
    pub fn look_at(position: Vec3, target: Vec3, world_up: Vec3, vfov_deg: f32) -> Self {
        let mut to = target - position;
        if !to.is_finite() {
            to = target * 0.5 - position * 0.5;
        }
        let forward = to.try_normalize().unwrap_or(Vec3::NEG_Z);
        let up_hint = world_up.try_normalize().unwrap_or(Vec3::Y);
        let side = forward.cross(up_hint);
        let right = if side.length_squared() > 1e-12 {
            (side - forward * forward.dot(side)).normalize()
        } else {
            forward.any_orthonormal_vector()
        };
        let up = right.cross(forward).normalize();
        let fov = if vfov_deg.is_finite() {
            vfov_deg.clamp(0.01, 179.99)
        } else {
            45.0
        };
        let tan_half_fov = (0.5 * fov.to_radians()).tan();
        Self {
            position,
            forward,
            right,
            up,
            tan_half_fov,
        }
    }

    /// Generates a world-space primary ray through pixel `(px, py)` with subpixel `jitter`.
    #[inline]
    pub fn ray(&self, px: u32, py: u32, width: u32, height: u32, jitter: (f32, f32)) -> Ray {
        let (w, h) = (width.max(1) as f32, height.max(1) as f32);
        let aspect = w / h;
        let ndc_x = ((px as f32 + jitter.0) / w) * 2.0 - 1.0;
        let ndc_y = 1.0 - ((py as f32 + jitter.1) / h) * 2.0;
        let dir = (self.forward
            + self.right * (ndc_x * aspect * self.tan_half_fov)
            + self.up * (ndc_y * self.tan_half_fov))
            .normalize();
        Ray::new(self.position, dir)
    }

    /// Projects a world-space point into NDC `(x, y)` in `[-1, 1]` and view depth `z > 0`.
    /// Returns `None` if the point lies behind the camera or produces non-finite output.
    #[inline]
    pub fn project_ndc(&self, point: Vec3, width: u32, height: u32) -> Option<Vec3> {
        let (w, h) = (width.max(1) as f32, height.max(1) as f32);
        let to = point - self.position;
        let depth = to.dot(self.forward);
        let half_h = depth * self.tan_half_fov;
        if half_h <= 0.0 || !half_h.is_finite() {
            return None;
        }
        let ndc_x = to.dot(self.right) * h / (w * half_h);
        let ndc_y = to.dot(self.up) / half_h;
        let result = Vec3::new(ndc_x, ndc_y, depth);
        result.is_finite().then_some(result)
    }

    /// Projects a world-space point into pixel coordinates `(x, y)` (top-left origin) and depth `z`.
    #[inline]
    pub fn project_pixel(&self, point: Vec3, width: u32, height: u32) -> Option<Vec3> {
        let ndc = self.project_ndc(point, width, height)?;
        let (w, h) = (width.max(1) as f32, height.max(1) as f32);
        Some(Vec3::new(
            (ndc.x + 1.0) * 0.5 * w,
            (1.0 - ndc.y) * 0.5 * h,
            ndc.z,
        ))
    }
}

/// Visibility status of a pixel's surface point in the destination frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MotionVisibility {
    Unknown = 0,
    Outside = 64,
    Hidden = 128,
    Visible = 255,
}

/// Dense screen-space motion vectors and visibility classification for a frame.
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenMotionField {
    pub width: u32,
    pub height: u32,
    pub flow: Vec<Vec2>,
    pub visibility: Vec<MotionVisibility>,
}

impl ScreenMotionField {
    /// Computes forward screen-space motion from `current_cam` to `next_cam`.
    ///
    /// `sample_point(ray)` returns the world-space hit position (and optional moved position
    /// in the next frame) for a primary ray; if `None`, the pixel is marked `Unknown`.
    pub fn compute(
        width: u32,
        height: u32,
        current_cam: &PinholeCamera,
        next_cam: &PinholeCamera,
        mut sample_world_point: impl FnMut(&Ray) -> Option<Vec3>,
        mut is_occluded: impl FnMut(&Ray, f32) -> bool,
    ) -> Self {
        let count = (width as usize).saturating_mul(height as usize);
        let mut flow = Vec::with_capacity(count);
        let mut visibility = Vec::with_capacity(count);

        for py in 0..height {
            for px in 0..width {
                let ray = current_cam.ray(px, py, width, height, (0.5, 0.5));
                let Some(world_pt) = sample_world_point(&ray) else {
                    flow.push(Vec2::splat(UNKNOWN_FLOW));
                    visibility.push(MotionVisibility::Unknown);
                    continue;
                };

                let Some(proj) = next_cam.project_pixel(world_pt, width, height) else {
                    flow.push(Vec2::splat(UNKNOWN_FLOW));
                    visibility.push(MotionVisibility::Outside);
                    continue;
                };

                let cur_center = Vec2::new(px as f32 + 0.5, py as f32 + 0.5);
                let delta = Vec2::new(proj.x - cur_center.x, proj.y - cur_center.y);
                flow.push(delta);

                let in_bounds = proj.x >= 0.0
                    && proj.x < width as f32
                    && proj.y >= 0.0
                    && proj.y < height as f32;
                if !in_bounds {
                    visibility.push(MotionVisibility::Outside);
                    continue;
                }

                let to_pt = world_pt - next_cam.position;
                let dist = to_pt.length();
                if dist <= 1e-6 {
                    visibility.push(MotionVisibility::Visible);
                    continue;
                }
                let next_ray = Ray::new(next_cam.position, to_pt / dist);
                let tol = 0.005 + 0.002 * dist;
                if is_occluded(&next_ray, (dist - tol).max(0.0)) {
                    visibility.push(MotionVisibility::Hidden);
                } else {
                    visibility.push(MotionVisibility::Visible);
                }
            }
        }

        Self {
            width,
            height,
            flow,
            visibility,
        }
    }
}
