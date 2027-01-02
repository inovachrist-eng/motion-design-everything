//! Scene layout geometry bridge ported from `aqui-studio/src/ui/scene.js`.
//! Provides format dimensions, layout presets, smoothstep interpolation,
//! deadzone cursor smoothing, and native `ms-2d` layer generation.

use ms_2d::spec::Layer2D;
use serde::{Deserialize, Serialize};

/// Crossfade duration between scene layouts (seconds).
pub const LAYOUT_FADE_SEC: f32 = 0.45;

/// Output canvas orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneFormat {
    Vertical,
    Horizontal,
}

impl SceneFormat {
    pub fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Vertical => (1080, 1920),
            Self::Horizontal => (1920, 1080),
        }
    }
}

/// Named framing layout from `MISES` in `scene.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayoutMode {
    Bulle,
    Cote,
    Visage,
    Ecran,
    Entier,
}

/// Axis-aligned rectangle in output canvas coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl LayoutRect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            x: lerp(self.x, other.x, t),
            y: lerp(self.y, other.y, t),
            w: lerp(self.w, other.w, t),
            h: lerp(self.h, other.h, t),
        }
    }
}

/// Full geometry and opacity for both screen-capture and face-cam frames.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SceneLayout {
    pub screen: LayoutRect,
    pub screen_radius: f32,
    pub screen_opacity: f32,
    pub face: LayoutRect,
    pub face_radius: f32,
    pub face_opacity: f32,
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smoothstep easing (`doux` in `scene.js`).
#[inline]
pub fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Resolves the effective layout mode given which video streams exist (`clef`).
pub fn effective_mode(mode: LayoutMode, has_screen: bool, has_face: bool) -> LayoutMode {
    if !has_screen {
        LayoutMode::Visage
    } else if !has_face {
        LayoutMode::Ecran
    } else {
        mode
    }
}

/// Returns the canonical layout geometry from `MISES` in `scene.js`.
pub fn layout_for(format: SceneFormat, mode: LayoutMode) -> SceneLayout {
    match (format, mode) {
        (SceneFormat::Vertical, LayoutMode::Bulle) => SceneLayout {
            screen: LayoutRect::new(24.0, 150.0, 1032.0, 1190.0),
            screen_radius: 30.0,
            screen_opacity: 1.0,
            face: LayoutRect::new(330.0, 1250.0, 420.0, 420.0),
            face_radius: 210.0,
            face_opacity: 1.0,
        },
        (SceneFormat::Vertical, LayoutMode::Cote) => SceneLayout {
            screen: LayoutRect::new(24.0, 150.0, 1032.0, 990.0),
            screen_radius: 30.0,
            screen_opacity: 1.0,
            face: LayoutRect::new(24.0, 1164.0, 1032.0, 732.0),
            face_radius: 30.0,
            face_opacity: 1.0,
        },
        (SceneFormat::Vertical, LayoutMode::Visage) => SceneLayout {
            screen: LayoutRect::new(24.0, 150.0, 1032.0, 990.0),
            screen_radius: 30.0,
            screen_opacity: 0.0,
            face: LayoutRect::new(0.0, 0.0, 1080.0, 1920.0),
            face_radius: 0.0,
            face_opacity: 1.0,
        },
        (SceneFormat::Vertical, LayoutMode::Ecran) => SceneLayout {
            screen: LayoutRect::new(24.0, 150.0, 1032.0, 1620.0),
            screen_radius: 30.0,
            screen_opacity: 1.0,
            face: LayoutRect::new(330.0, 1250.0, 420.0, 420.0),
            face_radius: 210.0,
            face_opacity: 0.0,
        },
        (SceneFormat::Vertical, LayoutMode::Entier) => SceneLayout {
            screen: LayoutRect::new(24.0, 440.0, 1032.0, 581.0),
            screen_radius: 24.0,
            screen_opacity: 1.0,
            face: LayoutRect::new(330.0, 1250.0, 420.0, 420.0),
            face_radius: 210.0,
            face_opacity: 1.0,
        },
        (SceneFormat::Horizontal, LayoutMode::Bulle) => SceneLayout {
            screen: LayoutRect::new(0.0, 0.0, 1920.0, 1080.0),
            screen_radius: 0.0,
            screen_opacity: 1.0,
            face: LayoutRect::new(1552.0, 712.0, 320.0, 320.0),
            face_radius: 160.0,
            face_opacity: 1.0,
        },
        (SceneFormat::Horizontal, LayoutMode::Cote) => SceneLayout {
            screen: LayoutRect::new(32.0, 198.0, 1216.0, 684.0),
            screen_radius: 26.0,
            screen_opacity: 1.0,
            face: LayoutRect::new(1280.0, 32.0, 608.0, 1016.0),
            face_radius: 26.0,
            face_opacity: 1.0,
        },
        (SceneFormat::Horizontal, LayoutMode::Visage) => SceneLayout {
            screen: LayoutRect::new(0.0, 0.0, 1920.0, 1080.0),
            screen_radius: 0.0,
            screen_opacity: 0.0,
            face: LayoutRect::new(0.0, 0.0, 1920.0, 1080.0),
            face_radius: 0.0,
            face_opacity: 1.0,
        },
        (SceneFormat::Horizontal, LayoutMode::Ecran) => SceneLayout {
            screen: LayoutRect::new(0.0, 0.0, 1920.0, 1080.0),
            screen_radius: 0.0,
            screen_opacity: 1.0,
            face: LayoutRect::new(1552.0, 712.0, 320.0, 320.0),
            face_radius: 160.0,
            face_opacity: 0.0,
        },
        (SceneFormat::Horizontal, LayoutMode::Entier) => SceneLayout {
            screen: LayoutRect::new(0.0, 0.0, 1920.0, 1080.0),
            screen_radius: 0.0,
            screen_opacity: 1.0,
            face: LayoutRect::new(1552.0, 712.0, 320.0, 320.0),
            face_radius: 160.0,
            face_opacity: 1.0,
        },
    }
}

/// Interpolates two layouts (`melange` in `scene.js`): hidden layers fade in place.
pub fn interpolate_layout(a: &SceneLayout, b: &SceneLayout, t: f32) -> SceneLayout {
    let ea = if a.screen_opacity > 0.0 { a } else { b };
    let eb = if b.screen_opacity > 0.0 { b } else { a };
    let va = if a.face_opacity > 0.0 { a } else { b };
    let vb = if b.face_opacity > 0.0 { b } else { a };
    SceneLayout {
        screen: ea.screen.lerp(eb.screen, t),
        screen_radius: lerp(ea.screen_radius, eb.screen_radius, t),
        screen_opacity: lerp(a.screen_opacity, b.screen_opacity, t),
        face: va.face.lerp(vb.face, t),
        face_radius: lerp(va.face_radius, vb.face_radius, t),
        face_opacity: lerp(a.face_opacity, b.face_opacity, t),
    }
}

/// Normalized pointer position sample at timestamp `t` (seconds).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CursorSample {
    pub t: f32,
    pub x: f32,
    pub y: f32,
}

/// Deadzone + exponential smoothing cursor follower matching `suivre()` in `scene.js`.
#[derive(Debug, Clone)]
pub struct CursorFollower {
    pub step_sec: f32,
    xs: Vec<f32>,
    ys: Vec<f32>,
}

impl CursorFollower {
    /// Default deadzone threshold (`0.12`).
    pub const DEADZONE: f32 = 0.12;
    /// Default per-step exponential smoothing factor (`0.07`).
    pub const SMOOTHING: f32 = 0.07;

    /// Precomputes the smoothed camera focus track across `[0, duration_sec]`.
    pub fn from_samples(samples: &[CursorSample], step_sec: f32, duration_sec: f32) -> Self {
        let step = step_sec.max(1e-3);
        let n = (duration_sec.max(0.0) / step).ceil() as usize + 1;
        let mut xs = Vec::with_capacity(n);
        let mut ys = Vec::with_capacity(n);
        let mut x = samples.first().map_or(0.5, |s| s.x.clamp(0.0, 1.0));
        let mut y = samples.first().map_or(0.5, |s| s.y.clamp(0.0, 1.0));
        let mut tx = x;
        let mut ty = y;
        let mut j = 0usize;

        for i in 0..n {
            let cur_t = i as f32 * step;
            while j + 1 < samples.len() && samples[j + 1].t <= cur_t {
                j += 1;
            }
            if let Some(c) = samples.get(j) {
                let cx = c.x.clamp(0.0, 1.0);
                let cy = c.y.clamp(0.0, 1.0);
                if (cx - tx).abs() > Self::DEADZONE {
                    tx = cx;
                }
                if (cy - ty).abs() > Self::DEADZONE {
                    ty = cy;
                }
            }
            x += (tx - x) * Self::SMOOTHING;
            y += (ty - y) * Self::SMOOTHING;
            xs.push(x);
            ys.push(y);
        }

        Self {
            step_sec: step,
            xs,
            ys,
        }
    }

    /// Evaluates the smoothed `(x, y)` center in `[0, 1]` at time `t`.
    pub fn at(&self, t: f32) -> (f32, f32) {
        if self.xs.is_empty() {
            return (0.5, 0.5);
        }
        let idx = ((t / self.step_sec).round().max(0.0) as usize).min(self.xs.len() - 1);
        (self.xs[idx], self.ys[idx])
    }
}

/// Generates native `ms-2d` vector frame layers representing a `SceneLayout`.
pub fn layout_frame_layers(
    layout: &SceneLayout,
    format: SceneFormat,
    background_hex: &str,
) -> Vec<Layer2D> {
    let (w, h) = format.dimensions();
    let mut layers = vec![Layer2D::Shape {
        shape: "rect".to_string(),
        x: 0.0,
        y: 0.0,
        width: w as f32,
        height: h as f32,
        radius: 0.0,
        corner_radius: 0.0,
        d: None,
        fill: Some(background_hex.to_string()),
        stroke: None,
        stroke_width: 0.0,
        opacity: 1.0,
        from: None,
        to: None,
        rotate: 0.0,
        scale: 1.0,
        points: Vec::new(),
        anim: None,
    }];
    if layout.screen_opacity > 0.004 {
        layers.push(Layer2D::Shape {
            shape: "rect".to_string(),
            x: layout.screen.x,
            y: layout.screen.y,
            width: layout.screen.w,
            height: layout.screen.h,
            radius: layout.screen_radius,
            corner_radius: layout.screen_radius,
            d: None,
            fill: Some("#262524".to_string()),
            stroke: Some("#3a3836".to_string()),
            stroke_width: 2.0,
            opacity: layout.screen_opacity,
            from: None,
            to: None,
            rotate: 0.0,
            scale: 1.0,
            points: Vec::new(),
            anim: None,
        });
    }
    if layout.face_opacity > 0.004 {
        layers.push(Layer2D::Shape {
            shape: "rect".to_string(),
            x: layout.face.x,
            y: layout.face.y,
            width: layout.face.w,
            height: layout.face.h,
            radius: layout.face_radius,
            corner_radius: layout.face_radius,
            d: None,
            fill: Some("#e88a57".to_string()),
            stroke: Some("#f3eee6".to_string()),
            stroke_width: 3.0,
            opacity: layout.face_opacity,
            from: None,
            to: None,
            rotate: 0.0,
            scale: 1.0,
            points: Vec::new(),
            anim: None,
        });
    }
    layers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoothstep_and_layout_interpolation_behave_correctly() {
        assert_eq!(smoothstep(-1.0), 0.0);
        assert_eq!(smoothstep(0.0), 0.0);
        assert_eq!(smoothstep(1.0), 1.0);
        assert!((smoothstep(0.5) - 0.5).abs() < 1e-6);

        let a = layout_for(SceneFormat::Vertical, LayoutMode::Bulle);
        let b = layout_for(SceneFormat::Vertical, LayoutMode::Cote);
        let mid = interpolate_layout(&a, &b, 0.5);
        assert!((mid.screen.h - 1090.0).abs() < 1e-3);
        assert!((mid.face.w - 726.0).abs() < 1e-3);

        assert_eq!(
            effective_mode(LayoutMode::Bulle, false, true),
            LayoutMode::Visage
        );
        assert_eq!(
            effective_mode(LayoutMode::Bulle, true, false),
            LayoutMode::Ecran
        );
    }

    #[test]
    fn cursor_follower_applies_deadzone_and_smoothing() {
        let samples = vec![
            CursorSample {
                t: 0.0,
                x: 0.5,
                y: 0.5,
            },
            // Within 0.12 deadzone: target must NOT move.
            CursorSample {
                t: 0.1,
                x: 0.58,
                y: 0.55,
            },
            // Outside 0.12 deadzone: target snaps and follower glides toward it.
            CursorSample {
                t: 0.5,
                x: 0.9,
                y: 0.2,
            },
        ];
        let follower = CursorFollower::from_samples(&samples, 1.0 / 30.0, 2.0);
        let (x_dead, y_dead) = follower.at(0.2);
        assert!((x_dead - 0.5).abs() < 1e-5);
        assert!((y_dead - 0.5).abs() < 1e-5);

        let (x_mid, y_mid) = follower.at(0.7);
        assert!(x_mid > 0.5 && x_mid < 0.9);
        assert!(y_mid < 0.5 && y_mid > 0.2);

        let (x_end, y_end) = follower.at(2.0);
        assert!((x_end - 0.9).abs() < 0.05);
        assert!((y_end - 0.2).abs() < 0.05);
    }

    #[test]
    fn generates_2d_layers_for_layout() {
        let layout = layout_for(SceneFormat::Horizontal, LayoutMode::Bulle);
        let layers = layout_frame_layers(&layout, SceneFormat::Horizontal, "#1c1b1a");
        assert_eq!(layers.len(), 3);
    }
}
