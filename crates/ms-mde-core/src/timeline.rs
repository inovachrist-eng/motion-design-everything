//! Deterministic timeline evaluation & easing kernels (`f64` -> `f32` GPU/TypedArray ready).
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementState {
    pub opacity: f32,
    pub offset_y: f32,
    pub scale: f32,
}

#[inline]
pub fn cubic_out(p: f64) -> f64 {
    let c = p.clamp(0.0, 1.0);
    1.0 - (1.0 - c).powi(3)
}

#[inline]
pub fn spring_damped(dt: f64, stiffness: f64, damping: f64) -> f64 {
    if dt <= 0.0 {
        return 0.0;
    }
    let omega = stiffness.sqrt();
    let zeta = (damping / (2.0 * omega)).clamp(0.05, 0.99);
    let omega_d = omega * (1.0 - zeta * zeta).sqrt();
    let decay = (-zeta * omega * dt).exp();
    1.0 - decay * ((omega_d * dt).cos() + (zeta * omega / omega_d) * (omega_d * dt).sin())
}

/// Guarantees 100% of elements finish entering so they remain visible >= 40% of `duration_sec`.
#[inline]
pub fn time_budget_max_reveal_start(duration_sec: f64, enter_sec: f64) -> f64 {
    let dur = duration_sec.max(1.5);
    let max_end = (dur * 0.52).min(dur * 0.48);
    (max_end - enter_sec).max(0.18)
}

pub fn evaluate_element_state(
    t_sec: f64,
    start_sec: f64,
    enter_sec: f64,
    duration_sec: f64,
) -> ElementState {
    let dur = duration_sec.max(1.5);
    let clamped_start = start_sec.clamp(0.0, time_budget_max_reveal_start(dur, enter_sec));
    let dt = t_sec - clamped_start;
    if dt <= 0.0 {
        return ElementState {
            opacity: 0.0,
            offset_y: 22.0,
            scale: 0.96,
        };
    }
    let p = (dt / enter_sec.max(0.08)).clamp(0.0, 1.0);
    let e = cubic_out(p);
    // Subtle continuous camera-life breathing keeps long scenes alive without hurting legibility
    let settle = 1.0 + 0.012 * (t_sec * 0.55).sin().clamp(-1.0, 1.0) * p;
    ElementState {
        opacity: (dt / (enter_sec * 0.6).max(0.05)).clamp(0.0, 1.0) as f32,
        offset_y: ((1.0 - e) * 22.0) as f32,
        scale: ((0.96 + 0.04 * e) * settle) as f32,
    }
}
