//! Physically based BSDF material evaluation, presets, and water-film darkening.

use glam::Vec3;

const PI: f32 = std::f32::consts::PI;
const WATER_IOR: f32 = 1.333;

/// Preset categories for common physical surface materials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BsdfPreset {
    #[default]
    Matte,
    Limestone,
    WetSand,
    BrushedMetal,
    PolishedGold,
    ClearcoatedPaint,
    Glass,
    Cotton,
    Silk,
    Wool,
    Velvet,
}

impl BsdfPreset {
    /// Parses a preset name case-insensitively.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "matte" | "default" => Some(Self::Matte),
            "limestone" | "stone" | "pierre" => Some(Self::Limestone),
            "wet_sand" | "wetsand" | "sand" | "sable" => Some(Self::WetSand),
            "brushed_metal" | "metal" => Some(Self::BrushedMetal),
            "polished_gold" | "gold" | "or" => Some(Self::PolishedGold),
            "clearcoat" | "clearcoated_paint" | "paint" | "laque" => Some(Self::ClearcoatedPaint),
            "glass" | "verre" => Some(Self::Glass),
            "cotton" | "coton" => Some(Self::Cotton),
            "silk" | "soie" => Some(Self::Silk),
            "wool" | "laine" => Some(Self::Wool),
            "velvet" | "velours" => Some(Self::Velvet),
            _ => None,
        }
    }
}

/// Layered surface material parameters used for GGX microfacet BSDF evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BsdfMaterial {
    pub albedo: Vec3,
    pub roughness: f32,
    pub metallic: f32,
    pub specular: f32,
    pub ior: f32,
    pub clearcoat: f32,
    pub wetness: f32,
}

impl Default for BsdfMaterial {
    fn default() -> Self {
        Self {
            albedo: Vec3::splat(0.5),
            roughness: 0.5,
            metallic: 0.0,
            specular: 0.04,
            ior: 1.5,
            clearcoat: 0.0,
            wetness: 0.0,
        }
    }
}

impl BsdfMaterial {
    pub fn matte(albedo: Vec3, roughness: f32) -> Self {
        Self {
            albedo,
            roughness: roughness.clamp(0.04, 1.0),
            metallic: 0.0,
            specular: 0.04,
            ior: 1.5,
            clearcoat: 0.0,
            wetness: 0.0,
        }
    }

    /// Returns a copy darkened and smoothed by a surface water film according to
    /// the Angstrom internal-reflection darkening model.
    ///
    /// Porous dielectrics darken early (`wetness` in `0.0..=0.6`) while their
    /// smooth glossy water film develops later (`wetness` in `0.3..=1.0`).
    /// Metals keep their albedo and reflectance and only become smoother.
    pub fn wetted(&self, wetness: f32) -> Self {
        let w = if wetness.is_finite() {
            wetness.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if w == 0.0 || w.is_nan() {
            return *self;
        }
        let soaked = smoothstep(0.0, 0.6, w);
        let film = smoothstep(0.3, 1.0, w);
        let porous = (1.0 - self.metallic).clamp(0.0, 1.0);
        let escape = 1.0 / (WATER_IOR * WATER_IOR);
        let a = Vec3::new(
            self.albedo.x.clamp(0.0, 1.0),
            self.albedo.y.clamp(0.0, 1.0),
            self.albedo.z.clamp(0.0, 1.0),
        );
        let dark = a * escape / (Vec3::ONE - a * (1.0 - escape));
        let new_roughness = lerp(self.roughness, self.roughness.min(0.12), film);
        Self {
            albedo: self.albedo.lerp(dark, soaked * porous),
            roughness: new_roughness,
            metallic: self.metallic,
            specular: lerp(self.specular, 0.0204, film * porous),
            ior: lerp(self.ior, WATER_IOR, film * porous),
            clearcoat: self.clearcoat.max(film * 0.35 * porous),
            wetness: w,
        }
    }
}

/// Builds a [`BsdfMaterial`] initialized from a [`BsdfPreset`] and optional base color override.
pub fn bsdf_from_preset(preset: BsdfPreset, albedo_override: Option<Vec3>) -> BsdfMaterial {
    let base = match preset {
        BsdfPreset::Matte => BsdfMaterial::matte(Vec3::splat(0.55), 0.72),
        BsdfPreset::Limestone => BsdfMaterial {
            albedo: Vec3::new(0.68, 0.64, 0.56),
            roughness: 0.78,
            metallic: 0.0,
            specular: 0.04,
            ior: 1.54,
            clearcoat: 0.0,
            wetness: 0.0,
        },
        BsdfPreset::WetSand => BsdfMaterial {
            albedo: Vec3::new(0.62, 0.52, 0.38),
            roughness: 0.65,
            metallic: 0.0,
            specular: 0.04,
            ior: 1.52,
            clearcoat: 0.0,
            wetness: 0.0,
        }
        .wetted(0.85),
        BsdfPreset::BrushedMetal => BsdfMaterial {
            albedo: Vec3::new(0.76, 0.78, 0.80),
            roughness: 0.32,
            metallic: 1.0,
            specular: 0.04,
            ior: 1.5,
            clearcoat: 0.0,
            wetness: 0.0,
        },
        BsdfPreset::PolishedGold => BsdfMaterial {
            albedo: Vec3::new(1.0, 0.78, 0.34),
            roughness: 0.14,
            metallic: 1.0,
            specular: 0.04,
            ior: 1.5,
            clearcoat: 0.0,
            wetness: 0.0,
        },
        BsdfPreset::ClearcoatedPaint => BsdfMaterial {
            albedo: Vec3::new(0.16, 0.32, 0.68),
            roughness: 0.42,
            metallic: 0.08,
            specular: 0.04,
            ior: 1.5,
            clearcoat: 0.9,
            wetness: 0.0,
        },
        BsdfPreset::Glass => BsdfMaterial {
            albedo: Vec3::new(0.95, 0.98, 1.0),
            roughness: 0.05,
            metallic: 0.0,
            specular: 0.04,
            ior: 1.52,
            clearcoat: 0.0,
            wetness: 0.0,
        },
        BsdfPreset::Cotton => BsdfMaterial::matte(Vec3::new(0.78, 0.76, 0.72), 0.92),
        BsdfPreset::Silk => BsdfMaterial {
            albedo: Vec3::new(0.74, 0.22, 0.28),
            roughness: 0.35,
            metallic: 0.0,
            specular: 0.05,
            ior: 1.56,
            clearcoat: 0.15,
            wetness: 0.0,
        },
        BsdfPreset::Wool => BsdfMaterial::matte(Vec3::new(0.45, 0.42, 0.38), 0.98),
        BsdfPreset::Velvet => BsdfMaterial {
            albedo: Vec3::new(0.28, 0.08, 0.14),
            roughness: 0.85,
            metallic: 0.0,
            specular: 0.03,
            ior: 1.45,
            clearcoat: 0.0,
            wetness: 0.0,
        },
    };
    if let Some(color) = albedo_override {
        let mut out = base;
        out.albedo = color;
        if preset == BsdfPreset::WetSand {
            return BsdfMaterial {
                albedo: color,
                roughness: 0.65,
                metallic: 0.0,
                specular: 0.04,
                ior: 1.52,
                clearcoat: 0.0,
                wetness: 0.0,
            }
            .wetted(0.85);
        }
        out
    } else {
        base
    }
}

/// Evaluates the combined diffuse + GGX specular + clearcoat BSDF (in 1/sr, without `n·l`).
///
/// `normal` points out of the surface, `view_dir` toward the viewer, and `light_dir` toward the light.
pub fn evaluate_bsdf(
    material: &BsdfMaterial,
    normal: Vec3,
    view_dir: Vec3,
    light_dir: Vec3,
) -> Vec3 {
    let mat = if material.wetness > 0.0 {
        material.wetted(material.wetness)
    } else {
        *material
    };

    let n = normal.normalize_or(Vec3::Y);
    let v = view_dir.normalize_or_zero();
    let l = light_dir.normalize_or_zero();
    let ndl = n.dot(l);
    let ndv = n.dot(v);
    if ndl <= 0.0 || ndv <= 0.0 {
        return Vec3::ZERO;
    }

    let h = (l + v).normalize_or_zero();
    let ndh = n.dot(h).max(0.0);
    let vdh = v.dot(h).max(0.0);

    let ior = mat.ior.clamp(1.0, 3.0);
    let f0_ior = ((ior - 1.0) / (ior + 1.0)).powi(2);
    let base_spec = mat.specular.max(f0_ior).clamp(0.0, 0.25);
    let f0 = Vec3::splat(base_spec).lerp(mat.albedo, mat.metallic.clamp(0.0, 1.0));
    let fresnel = schlick_fresnel(f0, vdh);

    let spec = if ndh > 0.0 {
        let alpha = (mat.roughness * mat.roughness).clamp(0.002, 1.0);
        let d = ggx_ndf(n, h, ndh, alpha);
        let vis = smith_ggx_visibility(ndl, ndv, alpha);
        fresnel * (d * vis)
    } else {
        Vec3::ZERO
    };

    let dielectric = (1.0 - mat.metallic).clamp(0.0, 1.0);
    let kd = (Vec3::ONE - fresnel) * dielectric;
    let diffuse = kd * mat.albedo / PI;

    let mut total = diffuse + spec;

    if mat.clearcoat > 0.0 && ndh > 0.0 {
        let cc = mat.clearcoat.clamp(0.0, 1.0);
        let cc_alpha = 0.01_f32;
        let cc_d = ggx_ndf(n, h, ndh, cc_alpha);
        let cc_vis = smith_ggx_visibility(ndl, ndv, cc_alpha);
        let cc_f = schlick_fresnel(Vec3::splat(0.04), vdh);
        total = total * (1.0 - cc * cc_f.x) + cc_f * (cc * cc_d * cc_vis);
    }

    total
}

#[inline]
fn schlick_fresnel(f0: Vec3, cos_theta: f32) -> Vec3 {
    let x = (1.0 - cos_theta.clamp(0.0, 1.0)).max(0.0);
    let x2 = x * x;
    let x5 = x2 * x2 * x;
    f0 + (Vec3::ONE - f0) * x5
}

#[inline]
fn ggx_ndf(n: Vec3, h: Vec3, ndh: f32, alpha: f32) -> f32 {
    let a2 = alpha * alpha;
    let k = alpha / (n.cross(h).length_squared() + ndh * ndh * a2);
    k * k / PI
}

#[inline]
fn smith_ggx_visibility(ndl: f32, ndv: f32, alpha: f32) -> f32 {
    let a2 = alpha * alpha;
    let g_l = (ndl * ndl * (1.0 - a2) + a2).sqrt();
    let g_v = (ndv * ndv * (1.0 - a2) + a2).sqrt();
    let denom = ndl * g_v + ndv * g_l;
    if denom > 0.0 {
        0.5 / denom
    } else {
        0.0
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
