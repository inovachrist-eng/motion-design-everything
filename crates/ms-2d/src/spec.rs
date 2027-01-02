//! Declarative 2D scene specification (`Scene2D` / `Layer2D`) for pure-Rust rendering.
use serde::{Deserialize, Serialize};

fn default_size() -> f32 {
    48.0
}

fn default_color() -> String {
    "#ffffff".to_string()
}

fn default_weight() -> u16 {
    400
}

fn default_one() -> f32 {
    1.0
}

fn default_stroke_w() -> f32 {
    2.0
}

fn default_ease() -> String {
    "linear".to_string()
}

/// A single property animation keyframe track evaluated in seconds.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnimTrack {
    /// Starting offset or multiplier value at `start_sec`.
    pub from: f32,
    /// Ending offset or multiplier value at `start_sec + duration_sec`.
    pub to: f32,
    /// Start time in seconds (relative to the layer's local time `t`).
    #[serde(default)]
    pub start_sec: f32,
    /// Transition duration in seconds.
    #[serde(default = "default_one")]
    pub duration_sec: f32,
    /// Easing curve: `"linear"`, `"ease-in"`, `"ease-out"`, `"ease-in-out"`,
    /// `"spring"`, or `"cubic-bezier(x1,y1,x2,y2)"`.
    #[serde(default = "default_ease")]
    pub easing: String,
}

impl AnimTrack {
    /// Evaluates this track at local time `t` (seconds).
    pub fn eval(&self, t: f32) -> f32 {
        if self.duration_sec <= 0.0 {
            return if t >= self.start_sec {
                self.to
            } else {
                self.from
            };
        }
        let raw_p = (t - self.start_sec) / self.duration_sec;
        if raw_p <= 0.0 {
            return self.from;
        }
        if raw_p >= 1.0 {
            return self.to;
        }
        let eased = ease_value(raw_p, &self.easing);
        self.from + (self.to - self.from) * eased
    }
}

/// Declarative keyframe tracks evaluated at time `t` for transform and opacity.
///
/// Translation (`x`, `y`) and rotation (`rotate`) tracks are additive over the
/// layer's base values; `scale` and `opacity` tracks are multiplicative.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct LayerAnim {
    #[serde(default)]
    pub x: Option<AnimTrack>,
    #[serde(default)]
    pub y: Option<AnimTrack>,
    #[serde(default)]
    pub scale: Option<AnimTrack>,
    #[serde(default)]
    pub rotate: Option<AnimTrack>,
    #[serde(default)]
    pub opacity: Option<AnimTrack>,
}

/// Result of evaluating a layer's base transform/opacity with an optional `LayerAnim`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvaluatedTransform {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub rotate: f32,
    pub opacity: f32,
}

impl LayerAnim {
    /// Evaluates animated tracks over base transform and opacity values at time `t`.
    pub fn eval(
        &self,
        base_x: f32,
        base_y: f32,
        base_scale: f32,
        base_rotate: f32,
        base_opacity: f32,
        t: f32,
    ) -> EvaluatedTransform {
        EvaluatedTransform {
            x: self.x.as_ref().map_or(base_x, |tr| base_x + tr.eval(t)),
            y: self.y.as_ref().map_or(base_y, |tr| base_y + tr.eval(t)),
            scale: self
                .scale
                .as_ref()
                .map_or(base_scale, |tr| base_scale * tr.eval(t)),
            rotate: self
                .rotate
                .as_ref()
                .map_or(base_rotate, |tr| base_rotate + tr.eval(t)),
            opacity: self
                .opacity
                .as_ref()
                .map_or(base_opacity, |tr| base_opacity * tr.eval(t)),
        }
    }
}

/// Evaluates a named easing curve at normalized progress `p` (`0.0..=1.0`).
///
/// Supported curves: `"linear"`, `"ease-in"`, `"ease-out"`, `"ease-in-out"`,
/// `"spring"`, and `"cubic-bezier(x1,y1,x2,y2)"`.
pub fn ease_value(p: f32, curve: &str) -> f32 {
    let p = p.clamp(0.0, 1.0);
    let trimmed = curve.trim().to_ascii_lowercase();
    match trimmed.as_str() {
        "linear" | "" => p,
        "ease-in" | "ease_in" => p * p * p,
        "ease-out" | "ease_out" => {
            let inv = 1.0 - p;
            1.0 - inv * inv * inv
        }
        "ease-in-out" | "ease_in_out" => {
            if p < 0.5 {
                4.0 * p * p * p
            } else {
                let f = -2.0 * p + 2.0;
                1.0 - (f * f * f) * 0.5
            }
        }
        "spring" => {
            if p <= 0.0 {
                0.0
            } else if p >= 1.0 {
                1.0
            } else {
                1.0 - (-6.5 * p).exp() * (10.5 * p).cos()
            }
        }
        other => {
            if let Some((x1, y1, x2, y2)) = parse_cubic_bezier(other) {
                cubic_bezier_eval(p, x1, y1, x2, y2)
            } else {
                p
            }
        }
    }
}

fn parse_cubic_bezier(s: &str) -> Option<(f32, f32, f32, f32)> {
    let inner = s.strip_prefix("cubic-bezier(")?.strip_suffix(')')?;
    let mut parts = inner.split(',').map(|part| part.trim().parse::<f32>().ok());
    let x1 = parts.next()??.clamp(0.0, 1.0);
    let y1 = parts.next()??;
    let x2 = parts.next()??.clamp(0.0, 1.0);
    let y2 = parts.next()??;
    if parts.next().is_some() {
        return None;
    }
    Some((x1, y1, x2, y2))
}

fn cubic_bezier_coord(u: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
}

fn cubic_bezier_deriv(u: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * p1 + 6.0 * inv * u * (p2 - p1) + 3.0 * u * u * (1.0 - p2)
}

fn cubic_bezier_eval(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let mut u = x;
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..16 {
        let cur = cubic_bezier_coord(u, x1, x2);
        let err = cur - x;
        if err.abs() < 1e-5 {
            break;
        }
        if err < 0.0 {
            lo = u;
        } else {
            hi = u;
        }
        let d = cubic_bezier_deriv(u, x1, x2);
        if d.abs() > 1e-5 {
            let next = u - err / d;
            if next > lo && next < hi {
                u = next;
                continue;
            }
        }
        u = 0.5 * (lo + hi);
    }
    cubic_bezier_coord(u, y1, y2)
}

/// A 2D scene composed of declarative vector, text, group, image, and mask layers.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Scene2D {
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub background: Option<String>,
    #[serde(default)]
    pub layers: Vec<Layer2D>,
}

/// A single 2D layer drawn in order.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Layer2D {
    /// Hierarchical group composing transform, opacity, optional animation tracks,
    /// and per-child stagger delay (`idx * stagger_sec`).
    Group {
        #[serde(default)]
        x: f32,
        #[serde(default)]
        y: f32,
        #[serde(default = "default_one")]
        scale: f32,
        #[serde(default)]
        rotate: f32,
        #[serde(default = "default_one")]
        opacity: f32,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
        #[serde(default)]
        stagger_sec: f32,
        #[serde(default)]
        anim: Option<LayerAnim>,
        #[serde(default)]
        children: Vec<Layer2D>,
    },
    /// Shaped and anti-aliased text rendered directly via `vello_cpu` + `harfrust`.
    Text {
        content: String,
        x: f32,
        y: f32,
        #[serde(default = "default_size")]
        size: f32,
        #[serde(default = "default_color")]
        color: String,
        #[serde(default = "default_weight")]
        weight: u16,
        #[serde(default)]
        font: Option<String>,
        #[serde(default)]
        align: Option<String>,
        #[serde(default = "default_one")]
        opacity: f32,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
        #[serde(default = "default_one")]
        scale: f32,
        #[serde(default)]
        rotate: f32,
        #[serde(default)]
        max_width: Option<f32>,
        /// Optional split-text mode: `"word"` or `"char"`.
        #[serde(default)]
        split: Option<String>,
        /// Per-token stagger delay in seconds when `split` is set.
        #[serde(default)]
        stagger_sec: f32,
        #[serde(default)]
        anim: Option<LayerAnim>,
    },
    /// Vector shape: `"rect"`, `"circle"`, `"line"`, or `"path"` (with optional SVG `d` data).
    Shape {
        shape: String,
        x: f32,
        y: f32,
        #[serde(default)]
        width: f32,
        #[serde(default)]
        height: f32,
        #[serde(default)]
        radius: f32,
        /// Corner radius for rounded rectangles (falls back to `radius` when `0.0`).
        #[serde(default)]
        corner_radius: f32,
        /// Optional SVG path data parsed via `kurbo::BezPath::from_svg`.
        #[serde(default)]
        d: Option<String>,
        #[serde(default)]
        fill: Option<String>,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default = "default_stroke_w")]
        stroke_width: f32,
        #[serde(default = "default_one")]
        opacity: f32,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
        #[serde(default)]
        rotate: f32,
        #[serde(default = "default_one")]
        scale: f32,
        #[serde(default)]
        points: Vec<[f32; 2]>,
        #[serde(default)]
        anim: Option<LayerAnim>,
    },
    /// Vector clip mask constraining its `children`.
    Mask {
        shape: String,
        x: f32,
        y: f32,
        #[serde(default)]
        width: f32,
        #[serde(default)]
        height: f32,
        #[serde(default)]
        radius: f32,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
        #[serde(default)]
        children: Vec<Layer2D>,
    },
    /// Raster PNG image rendered with cached decoding and optional flip/opacity/transform.
    Image {
        path: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        #[serde(default = "default_one")]
        opacity: f32,
        #[serde(default)]
        rotate: f32,
        #[serde(default = "default_one")]
        scale: f32,
        #[serde(default)]
        flip_x: bool,
        #[serde(default)]
        from: Option<f32>,
        #[serde(default)]
        to: Option<f32>,
        #[serde(default)]
        anim: Option<LayerAnim>,
    },
}

/// Parses `#rgb`, `#rrggbb`, or `#rrggbbaa` hex color strings into straight RGBA8.
/// Falls back to opaque white `[255, 255, 255, 255]` on invalid input.
pub fn parse_hex_color(s: &str) -> [u8; 4] {
    let hex = s.trim().trim_start_matches('#');
    match hex.len() {
        3 => {
            let mut it = hex
                .chars()
                .filter_map(|c| c.to_digit(16).map(|d| (d * 17) as u8));
            match (it.next(), it.next(), it.next()) {
                (Some(r), Some(g), Some(b)) => [r, g, b, 255],
                _ => [255, 255, 255, 255],
            }
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok();
            let g = u8::from_str_radix(&hex[2..4], 16).ok();
            let b = u8::from_str_radix(&hex[4..6], 16).ok();
            match (r, g, b) {
                (Some(r), Some(g), Some(b)) => [r, g, b, 255],
                _ => [255, 255, 255, 255],
            }
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok();
            let g = u8::from_str_radix(&hex[2..4], 16).ok();
            let b = u8::from_str_radix(&hex[4..6], 16).ok();
            let a = u8::from_str_radix(&hex[6..8], 16).ok();
            match (r, g, b, a) {
                (Some(r), Some(g), Some(b), Some(a)) => [r, g, b, a],
                _ => [255, 255, 255, 255],
            }
        }
        _ => [255, 255, 255, 255],
    }
}
