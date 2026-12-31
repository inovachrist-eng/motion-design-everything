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

/// A 2D scene composed of declarative vector, text, and mask layers.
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
    },
    /// Vector shape: `"rect"`, `"circle"`, `"line"`, or `"path"`.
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
