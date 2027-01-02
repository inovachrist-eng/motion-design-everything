//! Deterministic whitewater foam, spray, bubble, and rock wetness simulation.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::field::hash_u32;

/// Lifecycle state of a shore whitewater tracer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShoreTracerKind {
    Bubble,
    Foam,
    Spray,
}

/// Configuration parameters for [`ShoreState`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShoreConfig {
    pub seed: u64,
    pub max_tracers: usize,
    pub gravity: f32,
    pub drag: f32,
    pub bubble_rise: f32,
    pub surface_band: f32,
    pub impact_threshold: f32,
    pub dry_time: f32,
    pub bubble_lifetime: f32,
    pub foam_lifetime: f32,
    pub spray_lifetime: f32,
    pub splash_wetting: f32,
}

impl Default for ShoreConfig {
    fn default() -> Self {
        Self {
            seed: 9001,
            max_tracers: 2048,
            gravity: 9.81,
            drag: 0.6,
            bubble_rise: 0.22,
            surface_band: 0.04,
            impact_threshold: 0.25,
            dry_time: 12.0,
            bubble_lifetime: 2.0,
            foam_lifetime: 4.0,
            spray_lifetime: 2.5,
            splash_wetting: 0.35,
        }
    }
}

/// A single whitewater tracer particle.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShoreTracer {
    pub id: u64,
    pub kind: ShoreTracerKind,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub age: f32,
    pub lifetime: f32,
}

/// Deterministic whitewater tracer and rock wetness simulation state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShoreState {
    pub config: ShoreConfig,
    pub tracers: Vec<ShoreTracer>,
    pub wetness: f32,
    pub tick: u64,
    pub next_id: u64,
    pub expired_count: u64,
    pub rejected_count: u64,
}

const DRY_EPSILON: f32 = 1.0 / 1024.0;

impl ShoreState {
    /// Creates a fresh [`ShoreState`] with no tracers and zero wetness.
    pub fn new(config: ShoreConfig) -> Self {
        Self {
            config,
            tracers: Vec::new(),
            wetness: 0.0,
            tick: 0,
            next_id: 0,
            expired_count: 0,
            rejected_count: 0,
        }
    }

    /// Creates a [`ShoreState`] with a custom initial wetness clamped to `[0, 1]`.
    pub fn with_wetness(config: ShoreConfig, wetness: f32) -> Self {
        let mut state = Self::new(config);
        state.wetness = wetness.clamp(0.0, 1.0);
        state
    }

    fn unit_rand(&self, salt: u32) -> f32 {
        let lo = self.config.seed as u32;
        let hi = (self.config.seed >> 32) as u32;
        let t = self.tick as u32;
        let h =
            hash_u32(hash_u32(lo ^ t) ^ hash_u32(hi.wrapping_add(salt.wrapping_mul(0x9e37_79b9))));
        (h as f32) * (1.0 / 4_294_967_296.0)
    }

    /// Spawns a tracer if below `config.max_tracers`; otherwise increments `rejected_count`.
    pub fn spawn(&mut self, kind: ShoreTracerKind, position: Vec3, velocity: Vec3) -> bool {
        if self.tracers.len() >= self.config.max_tracers {
            self.rejected_count = self.rejected_count.saturating_add(1);
            return false;
        }
        let lifetime = match kind {
            ShoreTracerKind::Bubble => self.config.bubble_lifetime.max(0.05),
            ShoreTracerKind::Foam => self.config.foam_lifetime.max(0.05),
            ShoreTracerKind::Spray => self.config.spray_lifetime.max(0.05),
        };
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.tracers.push(ShoreTracer {
            id,
            kind,
            position: position.to_array(),
            velocity: velocity.to_array(),
            age: 0.0,
            lifetime,
        });
        true
    }

    /// Advances tracers and rock wetness by `dt` seconds against a scalar water
    /// level, horizontal/vertical water velocity, and rock signed distance function.
    pub fn step<F>(&mut self, dt: f32, water_level: f32, water_vel: Vec3, rock_sdf: F)
    where
        F: Fn(Vec3) -> f32,
    {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }

        // Exponential drying of rock wetness.
        let dry_factor = if self.config.dry_time > 0.0 {
            (-dt / self.config.dry_time).exp()
        } else {
            0.0
        };
        self.wetness = (self.wetness * dry_factor).clamp(0.0, 1.0);
        if self.wetness < DRY_EPSILON {
            self.wetness = 0.0;
        }

        let eps = 0.02_f32;
        let rock_normal = |p: Vec3| -> Vec3 {
            let dx =
                rock_sdf(p + Vec3::new(eps, 0.0, 0.0)) - rock_sdf(p - Vec3::new(eps, 0.0, 0.0));
            let dy =
                rock_sdf(p + Vec3::new(0.0, eps, 0.0)) - rock_sdf(p - Vec3::new(0.0, eps, 0.0));
            let dz =
                rock_sdf(p + Vec3::new(0.0, 0.0, eps)) - rock_sdf(p - Vec3::new(0.0, 0.0, eps));
            let n = Vec3::new(dx, dy, dz).normalize_or_zero();
            if n == Vec3::ZERO {
                Vec3::Y
            } else {
                n
            }
        };

        // Advect, transition, and retire existing tracers.
        let band = self.config.surface_band.max(1e-4);
        let release_band = band * 2.0;
        let mut alive = Vec::with_capacity(self.tracers.len());
        let mut newly_expired = 0u64;
        let mut splash_hits = 0u32;

        for mut tracer in self.tracers.drain(..) {
            tracer.age += dt;
            if tracer.age >= tracer.lifetime {
                newly_expired += 1;
                continue;
            }

            let mut pos = Vec3::from_array(tracer.position);
            let mut vel = Vec3::from_array(tracer.velocity);
            let mut kind = tracer.kind;

            match kind {
                ShoreTracerKind::Bubble => {
                    let target_vel = water_vel + Vec3::Y * self.config.bubble_rise;
                    let blend = (dt * 6.0).clamp(0.0, 1.0);
                    vel = vel.lerp(target_vel, blend);
                    pos += vel * dt;
                    let dist_to_water = pos.y - water_level;
                    if dist_to_water.abs() <= band {
                        kind = ShoreTracerKind::Foam;
                    } else if dist_to_water > release_band {
                        kind = ShoreTracerKind::Spray;
                    }
                }
                ShoreTracerKind::Foam => {
                    vel = water_vel;
                    pos += vel * dt;
                    let dist_to_water = pos.y - water_level;
                    if dist_to_water.abs() <= release_band {
                        pos.y = water_level;
                    } else if dist_to_water < -release_band {
                        kind = ShoreTracerKind::Bubble;
                    } else {
                        kind = ShoreTracerKind::Spray;
                    }
                }
                ShoreTracerKind::Spray => {
                    let drag_scale = (-self.config.drag.max(0.0) * dt).exp();
                    vel = vel * drag_scale + Vec3::NEG_Y * (self.config.gravity * dt);
                    pos += vel * dt;

                    let d_rock = rock_sdf(pos);
                    if d_rock <= 0.0 {
                        splash_hits = splash_hits.saturating_add(1);
                        newly_expired += 1;
                        continue;
                    }

                    if pos.y <= water_level {
                        pos.y = water_level;
                        if vel.y < -1.0 {
                            kind = ShoreTracerKind::Bubble;
                        } else {
                            kind = ShoreTracerKind::Foam;
                        }
                    }
                }
            }

            // Push out slightly if bubble/foam drifted inside rock.
            let d_rock = rock_sdf(pos);
            if d_rock < 0.0 {
                let n = rock_normal(pos);
                pos += n * (-d_rock + 0.005);
            }

            tracer.kind = kind;
            tracer.position = pos.to_array();
            tracer.velocity = vel.to_array();
            alive.push(tracer);
        }

        self.tracers = alive;
        self.expired_count = self.expired_count.saturating_add(newly_expired);

        // Raise rock wetness from landing spray impacts.
        for _ in 0..splash_hits {
            self.wetness =
                (self.wetness + (1.0 - self.wetness) * self.config.splash_wetting).clamp(0.0, 1.0);
        }

        // Emit impact tracers where fast water strikes the rock surface near the waterline.
        let probe_point = Vec3::new(0.0, water_level, 0.0);
        let probe_dist = rock_sdf(probe_point);
        if probe_dist.abs() <= 2.0 {
            let normal = rock_normal(probe_point);
            let impact_speed = (-water_vel.dot(normal)).max(0.0);
            if impact_speed > self.config.impact_threshold {
                let strength =
                    ((impact_speed - self.config.impact_threshold) / 1.5).clamp(0.0, 1.0);
                self.wetness = (self.wetness + strength * dt * 2.0).clamp(0.0, 1.0);

                if self.unit_rand(1) < (strength * dt * 12.0).clamp(0.0, 1.0) {
                    let spread = Vec3::new(
                        (self.unit_rand(2) - 0.5) * 0.6,
                        0.8 + self.unit_rand(3) * 0.8,
                        (self.unit_rand(4) - 0.5) * 0.6,
                    );
                    let emit_pos = probe_point + normal * (-probe_dist + 0.03);
                    let emit_vel = normal * impact_speed + spread;
                    let kind = if self.unit_rand(5) < 0.45 {
                        ShoreTracerKind::Spray
                    } else if self.unit_rand(6) < 0.7 {
                        ShoreTracerKind::Foam
                    } else {
                        ShoreTracerKind::Bubble
                    };
                    let _ = self.spawn(kind, emit_pos, emit_vel);
                }
            }
        }

        self.tick = self.tick.saturating_add(1);
    }
}
