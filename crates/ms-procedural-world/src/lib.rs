#![forbid(unsafe_code)]

//! Deterministic procedural physical fields, analytic SDF primitives,
//! heightmaps, dispersion sea synthesis, and shore whitewater simulation.

pub mod field;
pub mod heightmap;
pub mod sdf;
pub mod sea;
pub mod shore;

pub use field::{
    fbm2, fbm3, hash_u32, smoothstep, value_noise_2d, value_noise_3d, WaveField, WaveHarmonic,
    WindField,
};
pub use heightmap::{HeightMap, HeightMapHit, HeightMapMesh};
pub use sdf::{
    op_smooth_union, sd_box, sd_capsule, sd_cylinder_y, sd_plane, sd_rounded_box, sd_sphere,
    sd_torus_y, sdf_normal, sphere_trace, SdfHit, SdfNode, SdfOp, SdfPrimitive, SdfSample,
};
pub use sea::{SeaSpec, SeaSurface, WaveBand};
pub use shore::{ShoreConfig, ShoreState, ShoreTracer, ShoreTracerKind};

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::json;

fn default_kind() -> String {
    "sea".to_string()
}

fn default_seed() -> u64 {
    2026
}

fn default_resolution() -> usize {
    32
}

fn default_scale() -> f32 {
    1.0
}

fn default_amplitude() -> f32 {
    0.5
}

/// Evaluation specification accepted by the `ms-procedural-world --eval` CLI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProceduralWorldSpec {
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default = "default_seed")]
    pub seed: u64,
    #[serde(default = "default_resolution")]
    pub resolution: usize,
    #[serde(default = "default_scale")]
    pub scale: f32,
    #[serde(default = "default_amplitude")]
    pub amplitude: f32,
}

impl Default for ProceduralWorldSpec {
    fn default() -> Self {
        Self {
            kind: default_kind(),
            seed: default_seed(),
            resolution: default_resolution(),
            scale: default_scale(),
            amplitude: default_amplitude(),
        }
    }
}

/// Summary output produced by [`eval_procedural_world`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProceduralEvalSummary {
    pub kind: String,
    pub seed: u64,
    pub resolution: usize,
    pub sample_count: usize,
    pub min_height: f32,
    pub max_height: f32,
    pub mean_height: f32,
    pub triangle_count: usize,
    pub preview_samples: Vec<f32>,
}

/// A single cataloged procedural primitive, field, solver, or material preset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrimitiveEntry {
    pub name: String,
    pub description: String,
    pub default_params: serde_json::Value,
}

/// Full catalog of 0.7.8 procedural world building blocks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrimitiveCatalog {
    pub schema_version: u32,
    pub fields: Vec<PrimitiveEntry>,
    pub sdf_primitives: Vec<PrimitiveEntry>,
    pub heightmap: Vec<PrimitiveEntry>,
    pub sea: Vec<PrimitiveEntry>,
    pub shore: Vec<PrimitiveEntry>,
    pub bsdf_presets: Vec<PrimitiveEntry>,
}

fn entry(name: &str, description: &str, default_params: serde_json::Value) -> PrimitiveEntry {
    PrimitiveEntry {
        name: name.to_string(),
        description: description.to_string(),
        default_params,
    }
}

/// Returns the complete catalog of procedural fields, SDF primitives, heightmap
/// tools, sea/shore solvers, and BSDF material presets.
pub fn list_procedural_primitives() -> PrimitiveCatalog {
    PrimitiveCatalog {
        schema_version: 1,
        fields: vec![
            entry(
                "wind_field",
                "Time-evolving 3D wind velocity field with gusts and hash-lattice fBM turbulence",
                json!({
                    "base_velocity": [3.5, 0.0, 1.2],
                    "gust_amplitude": 1.8,
                    "gust_frequency_hz": 0.25,
                    "turbulence_scale": 0.35
                }),
            ),
            entry(
                "wave_field",
                "Directional multi-harmonic wave height, analytic gradient, and foam intensity field",
                json!({
                    "amplitude": 0.35,
                    "wavelength": 12.0,
                    "speed": 2.8,
                    "direction": [1.0, 0.25]
                }),
            ),
        ],
        sdf_primitives: vec![
            entry(
                "sphere",
                "Analytic sphere SDF defined by center and radius",
                json!({ "center": [0.0, 0.0, 0.0], "radius": 1.0 }),
            ),
            entry(
                "box",
                "Axis-aligned box SDF defined by center and half-extents",
                json!({ "center": [0.0, 0.0, 0.0], "half_extents": [1.0, 1.0, 1.0] }),
            ),
            entry(
                "rounded_box",
                "Axis-aligned box SDF with uniform corner rounding radius",
                json!({ "center": [0.0, 0.0, 0.0], "half_extents": [1.0, 1.0, 1.0], "radius": 0.15 }),
            ),
            entry(
                "cylinder",
                "Vertical capped cylinder SDF along +Y",
                json!({ "center": [0.0, 0.0, 0.0], "radius": 0.75, "half_height": 1.0 }),
            ),
            entry(
                "capsule",
                "Line-segment capsule SDF between endpoints a and b",
                json!({ "a": [0.0, 0.0, 0.0], "b": [0.0, 1.5, 0.0], "radius": 0.35 }),
            ),
            entry(
                "torus",
                "Horizontal torus SDF lying in the XZ plane",
                json!({ "center": [0.0, 0.0, 0.0], "major_radius": 1.2, "minor_radius": 0.35 }),
            ),
            entry(
                "plane",
                "Infinite half-space plane SDF defined by normal and signed offset",
                json!({ "normal": [0.0, 1.0, 0.0], "offset": 0.0 }),
            ),
        ],
        heightmap: vec![
            entry(
                "heightmap",
                "Bilinear XZ height field with coarse/fine block max bounds, ray intersection, and mesh extraction",
                json!({ "origin": [0.0, 0.0], "cell": 0.5, "nx": 32, "nz": 32 }),
            ),
        ],
        sea: vec![
            entry(
                "sea_surface",
                "Deterministic directional dispersion wave surface with elevation, slope, and chop displacement",
                json!({
                    "seed": 2026,
                    "depth": 18.0,
                    "bands": [
                        { "wavelength": 14.0, "rms": 0.28, "width": 0.30, "direction": [0.95, 0.31], "spread": 5.0 }
                    ]
                }),
            ),
        ],
        shore: vec![
            entry(
                "shore_state",
                "Deterministic whitewater bubble/foam/spray tracer and exponential rock wetness solver",
                json!({
                    "seed": 9001,
                    "max_tracers": 2048,
                    "dry_time": 12.0,
                    "impact_threshold": 0.25,
                    "splash_wetting": 0.35
                }),
            ),
        ],
        bsdf_presets: vec![
            entry(
                "water_dielectric",
                "Clear seawater dielectric preset with IOR 1.333 and low surface roughness",
                json!({ "ior": 1.333, "roughness": 0.04, "metallic": 0.0, "albedo": [0.05, 0.24, 0.32] }),
            ),
            entry(
                "wet_basalt",
                "Dark volcanic coastal rock darkened by wetness with crisp specular coat",
                json!({ "ior": 1.52, "roughness": 0.18, "metallic": 0.0, "albedo": [0.11, 0.12, 0.13] }),
            ),
            entry(
                "sea_foam",
                "High-albedo aerated whitewater foam scattering preset",
                json!({ "ior": 1.33, "roughness": 0.72, "metallic": 0.0, "albedo": [0.88, 0.91, 0.93] }),
            ),
            entry(
                "brushed_metal",
                "Conductive brushed metal preset for maritime structures and props",
                json!({ "ior": 1.5, "roughness": 0.28, "metallic": 0.95, "albedo": [0.76, 0.78, 0.80] }),
            ),
            entry(
                "dry_sand",
                "Diffuse granular coastal sand preset",
                json!({ "ior": 1.45, "roughness": 0.88, "metallic": 0.0, "albedo": [0.74, 0.67, 0.54] }),
            ),
        ],
    }
}

/// Evaluates a [`ProceduralWorldSpec`] into a deterministic heightmap summary.
pub fn eval_procedural_world(spec: &ProceduralWorldSpec) -> Result<ProceduralEvalSummary, String> {
    let resolution = spec.resolution.clamp(2, 256);
    let scale = if spec.scale.is_finite() && spec.scale > 0.0 {
        spec.scale
    } else {
        1.0
    };
    let amplitude = if spec.amplitude.is_finite() {
        spec.amplitude
    } else {
        0.5
    };
    let cell = scale / (resolution - 1) as f32;
    let seed32 = (spec.seed as u32) ^ ((spec.seed >> 32) as u32);

    let map = match spec.kind.as_str() {
        "sea" | "sea_surface" => {
            let sea_spec = SeaSpec {
                seed: spec.seed,
                depth: 18.0,
                bands: vec![
                    WaveBand {
                        wavelength: (scale * 0.45).max(0.25),
                        rms: amplitude.abs() * 0.6,
                        width: 0.3,
                        direction: [0.95, 0.31],
                        spread: 4.0,
                    },
                    WaveBand {
                        wavelength: (scale * 0.18).max(0.15),
                        rms: amplitude.abs() * 0.25,
                        width: 0.4,
                        direction: [0.6, 0.8],
                        spread: 2.0,
                    },
                ],
            };
            let sea = SeaSurface::new(&sea_spec);
            HeightMap::from_fn(Vec2::ZERO, cell, resolution, resolution, |p| {
                sea.elevation(p, 0.0)
            })
        }
        "wave" | "wave_field" => {
            let waves = WaveField::from_primary(
                amplitude,
                (scale * 0.5).max(0.2),
                1.8,
                Vec2::new(1.0, 0.25),
            );
            HeightMap::from_fn(Vec2::ZERO, cell, resolution, resolution, |p| {
                waves.height(p, 0.0)
            })
        }
        "terrain" | "heightmap" | "fbm" => {
            HeightMap::from_fn(Vec2::ZERO, cell, resolution, resolution, |p| {
                (fbm2(p / scale.max(0.1) * 4.0, 4, seed32) * 2.0 - 1.0) * amplitude
            })
        }
        other => {
            return Err(format!(
                "unsupported procedural world kind '{other}'; expected sea, wave_field, or terrain"
            ));
        }
    }
    .map_err(|e| e.to_string())?;

    let (min_height, max_height) = map.bounds_y();
    let sample_count = resolution * resolution;
    let mut sum = 0.0_f64;
    let mut preview_samples = Vec::with_capacity(8);

    for j in 0..resolution {
        for i in 0..resolution {
            let p = Vec2::new(i as f32 * cell, j as f32 * cell);
            let h = map.sample_height(p);
            sum += f64::from(h);
            if preview_samples.len() < 8 {
                preview_samples.push(h);
            }
        }
    }

    let mean_height = (sum / sample_count as f64) as f32;
    let triangle_count = (resolution - 1) * (resolution - 1) * 2;

    Ok(ProceduralEvalSummary {
        kind: spec.kind.clone(),
        seed: spec.seed,
        resolution,
        sample_count,
        min_height,
        max_height,
        mean_height,
        triangle_count,
        preview_samples,
    })
}
