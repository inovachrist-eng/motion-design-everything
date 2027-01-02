//! Les matières : une couleur, un grain, une façon de prendre la lumière.
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Ce que lit la carte graphique, 64 octets.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Matiere {
    /// Couleur sombre, et le genre de dessin.
    pub a: [f32; 4],
    /// Couleur claire, et la finesse du dessin.
    pub b: [f32; 4],
    /// Brillance, dureté du reflet, relief, lueur.
    pub c: [f32; 4],
    /// Reflet du ciel, souplesse au vent, transparence à la lumière, rugosité (0 : tirée de la dureté du reflet).
    pub d: [f32; 4],
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum MatiereDite {
    Nom(String),
    Reglee(Reglee),
}
/// Default physical index of refraction for glass materials.
pub const DEFAULT_GLASS_IOR: f32 = 1.5;
/// Minimum allowed index of refraction (air / vacuum).
pub const MIN_IOR: f32 = 1.0;
/// Maximum allowed index of refraction (diamond-like high-dispersion dielectric).
pub const MAX_IOR: f32 = 2.5;

/// Clamps an index of refraction into `1.0..=2.5`, falling back to `1.5` for non-finite values.
pub fn clamp_ior(ior: f32) -> f32 {
    if ior.is_finite() {
        ior.clamp(MIN_IOR, MAX_IOR)
    } else {
        DEFAULT_GLASS_IOR
    }
}

/// Normal-incidence dielectric Fresnel reflectance `F0 = ((n - 1) / (n + 1))²`.
pub fn fresnel_f0_from_ior(ior: f32) -> f32 {
    let n = clamp_ior(ior);
    let r = (n - 1.0) / (n + 1.0);
    r * r
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Reglee {
    pub nom: Option<String>,
    pub couleur: Option<String>,
    pub brillance: Option<f32>,
    pub reflet: Option<f32>,
    pub relief: Option<f32>,
    pub lueur: Option<f32>,
    pub finesse: Option<f32>,
    pub rugosite: Option<f32>,
    pub ior: Option<f32>,
}

type Ligne = (
    &'static str,
    f32,
    [f32; 3],
    [f32; 3],
    [f32; 4],
    [f32; 4],
    f32,
);
/// nom, genre, sombre, clair, [brillance, dureté, relief, lueur], [reflet, souplesse, translucide, 0], finesse
const MATIERES: &[Ligne] = &[
    (
        "platre",
        0.,
        [0.74, 0.72, 0.68],
        [0.80, 0.78, 0.74],
        [0.10, 30., 0.0, 0.],
        [0.02, 0., 0., 0.],
        1.,
    ),
    (
        "mat",
        0.,
        [0.60, 0.58, 0.55],
        [0.62, 0.60, 0.57],
        [0.02, 16., 0.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "plastique",
        0.,
        [0.70, 0.70, 0.70],
        [0.72, 0.72, 0.72],
        [0.55, 70., 0.0, 0.],
        [0.10, 0., 0., 0.],
        1.,
    ),
    (
        "noir",
        0.,
        [0.022, 0.022, 0.026],
        [0.028, 0.028, 0.032],
        [0.35, 60., 0.0, 0.],
        [0.08, 0., 0., 0.],
        1.,
    ),
    (
        "sable",
        1.,
        [0.56, 0.31, 0.165],
        [0.68, 0.41, 0.235],
        [0.02, 16., 1.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "neige",
        1.,
        [0.80, 0.85, 0.93],
        [0.90, 0.93, 0.98],
        [0.12, 40., 0.5, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "gres",
        2.,
        [0.50, 0.31, 0.18],
        [0.66, 0.43, 0.26],
        [0.05, 16., 1.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "calcaire",
        2.,
        [0.60, 0.55, 0.45],
        [0.78, 0.72, 0.60],
        [0.05, 16., 1.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "granit",
        3.,
        [0.045, 0.050, 0.060],
        [0.11, 0.115, 0.13],
        [0.55, 26., 1.0, 0.],
        [0.05, 0., 0., 0.],
        1.,
    ),
    (
        "marbre",
        3.,
        [0.52, 0.51, 0.50],
        [0.82, 0.81, 0.79],
        [0.45, 60., 0.15, 0.],
        [0.07, 0., 0., 0.],
        0.25,
    ),
    (
        "or",
        4.,
        [1.0, 0.56, 0.22],
        [1.0, 0.68, 0.36],
        [1.5, 60., 0.25, 0.],
        [0.85, 0., 0., 0.],
        1.,
    ),
    (
        "cuivre",
        4.,
        [0.86, 0.42, 0.26],
        [0.95, 0.54, 0.36],
        [1.3, 50., 0.3, 0.],
        [0.80, 0., 0., 0.],
        1.,
    ),
    (
        "metal",
        4.,
        [0.56, 0.58, 0.61],
        [0.68, 0.70, 0.73],
        [1.3, 90., 0.12, 0.],
        [0.85, 0., 0., 0.],
        1.,
    ),
    (
        "roche",
        5.,
        [0.36, 0.20, 0.11],
        [0.52, 0.31, 0.18],
        [0.05, 16., 1.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "pierre-grise",
        5.,
        [0.15, 0.145, 0.14],
        [0.32, 0.31, 0.30],
        [0.08, 16., 1.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "terre",
        5.,
        [0.33, 0.19, 0.11],
        [0.47, 0.29, 0.18],
        [0.02, 16., 0.45, 0.],
        [0., 0., 0., 0.],
        1.6,
    ),
    (
        "eau",
        6.,
        [0.010, 0.045, 0.055],
        [0.02, 0.09, 0.10],
        [1.2, 160., 1.0, 0.],
        [1., 0., 0., 0.],
        1.,
    ),
    (
        "facade",
        7.,
        [0.10, 0.105, 0.12],
        [0.22, 0.19, 0.17],
        [0.4, 30., 0., 0.],
        [0.05, 0., 0., 0.],
        1.,
    ),
    (
        "montagne",
        8.,
        [0.13, 0.115, 0.11],
        [0.24, 0.21, 0.19],
        [0.04, 16., 1.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "image",
        9.,
        [1., 1., 1.],
        [1., 1., 1.],
        [0.02, 16., 0., 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "ecran",
        10.,
        [1., 1., 1.],
        [1., 1., 1.],
        [0.4, 90., 0., 0.95],
        [0.03, 0., 0., 0.],
        1.,
    ),
    (
        "lin",
        11.,
        [0.50, 0.44, 0.35],
        [0.68, 0.61, 0.49],
        [0.02, 16., 0.6, 0.],
        [0., 0., 0.25, 0.],
        1.,
    ),
    (
        "nuit",
        11.,
        [0.035, 0.050, 0.105],
        [0.055, 0.080, 0.155],
        [0.05, 16., 0.6, 0.],
        [0., 0., 0.1, 0.],
        1.,
    ),
    (
        "turquoise",
        11.,
        [0.05, 0.40, 0.36],
        [0.07, 0.54, 0.48],
        [0.05, 16., 0.6, 0.],
        [0., 0., 0.2, 0.],
        1.,
    ),
    (
        "rouge",
        11.,
        [0.38, 0.045, 0.03],
        [0.52, 0.075, 0.05],
        [0.05, 16., 0.6, 0.],
        [0., 0., 0.2, 0.],
        1.,
    ),
    (
        "bois",
        12.,
        [0.12, 0.062, 0.030],
        [0.26, 0.15, 0.080],
        [0.12, 20., 0.8, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "ecorce",
        12.,
        [0.09, 0.060, 0.040],
        [0.22, 0.155, 0.11],
        [0.02, 16., 1.6, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "feuille",
        13.,
        [0.030, 0.085, 0.018],
        [0.10, 0.20, 0.045],
        [0.10, 24., 0.7, 0.],
        [0., 0.05, 0.7, 0.],
        1.,
    ),
    (
        "herbe",
        13.,
        [0.045, 0.10, 0.018],
        [0.17, 0.25, 0.055],
        [0.06, 24., 0.5, 0.],
        [0., 0.14, 0.7, 0.],
        1.,
    ),
    (
        "prairie",
        5.,
        [0.055, 0.090, 0.022],
        [0.14, 0.19, 0.055],
        [0.02, 16., 0.8, 0.],
        [0., 0., 0., 0.],
        0.7,
    ),
    (
        "rue",
        14.,
        [0.024, 0.027, 0.033],
        [0.036, 0.040, 0.048],
        [0.35, 50., 1.0, 0.],
        [0.9, 0., 0., 0.],
        1.,
    ),
    (
        "poli",
        14.,
        [0.020, 0.021, 0.024],
        [0.024, 0.025, 0.028],
        [0.30, 90., 0., 0.],
        [1., 0., 0., 0.],
        0.,
    ),
    (
        "flamme",
        15.,
        [1.0, 0.30, 0.05],
        [1.0, 0.72, 0.28],
        [0., 16., 0., 5.],
        [0., 0.12, 0., 0.],
        1.,
    ),
    (
        "lampe",
        0.,
        [1.0, 0.70, 0.36],
        [1.0, 0.70, 0.36],
        [0., 16., 0., 6.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "tuile",
        16.,
        [0.30, 0.095, 0.050],
        [0.46, 0.17, 0.090],
        [0.06, 16., 1.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "dalles",
        17.,
        [0.30, 0.20, 0.125],
        [0.46, 0.32, 0.20],
        [0.10, 24., 1.0, 0.],
        [0., 0., 0., 0.],
        1.,
    ),
    (
        "peau",
        0.,
        [0.105, 0.052, 0.030],
        [0.15, 0.078, 0.046],
        [0.22, 14., 0., 0.],
        [0., 0., 0.15, 0.],
        1.,
    ),
    (
        "graphite",
        4.0,
        [0.085, 0.088, 0.095],
        [0.1, 0.104, 0.112],
        [1.0, 90.0, 0.1, 0.0],
        [0.85, 0.0, 0.0, 0.34],
        1.,
    ),
    (
        "chrome",
        4.0,
        [0.78, 0.8, 0.82],
        [0.82, 0.84, 0.86],
        [1.4, 200.0, 0.0, 0.0],
        [0.9, 0.0, 0.0, 0.05],
        1.,
    ),
    (
        "brosse",
        19.0,
        [0.5, 0.51, 0.53],
        [0.6, 0.61, 0.63],
        [1.2, 60.0, 0.0, 0.0],
        [0.85, 0.0, 0.0, 0.22],
        1.,
    ),
    (
        "laque",
        0.0,
        [0.01, 0.01, 0.012],
        [0.012, 0.012, 0.014],
        [0.6, 200.0, 0.0, 0.0],
        [0.12, 0.0, 0.0, 0.07],
        1.,
    ),
    (
        "verre",
        18.0,
        [0.7, 0.85, 0.95],
        [0.75, 0.9, 1.0],
        [1.0, 300.0, 0.0, 0.0],
        [0.0, 0.0, DEFAULT_GLASS_IOR, 0.03],
        1.,
    ),
];

pub fn noms() -> Vec<&'static str> {
    MATIERES.iter().map(|m| m.0).collect()
}

/// `#rrggbb` ou `#rgb`, en lumière linéaire.
pub fn couleur(hex: &str) -> Result<Vec3, String> {
    let h = hex.trim_start_matches('#');
    let h: String = if h.len() == 3 {
        h.chars().flat_map(|c| [c, c]).collect()
    } else {
        h.into()
    };
    let n = u32::from_str_radix(&h, 16)
        .ok()
        .filter(|_| h.len() == 6)
        .ok_or_else(|| format!("couleur « {hex} » : écris-la comme #c9502e"))?;
    Ok(
        Vec3::new((n >> 16) as f32, (n >> 8 & 255) as f32, (n & 255) as f32)
            .map(|c| (c / 255.).powf(2.2)),
    )
}

impl Matiere {
    pub fn verre(&self) -> bool {
        self.a[3] == 18.
    }
    /// Effective index of refraction for glass materials (default `1.5`, clamped `1.0..=2.5`).
    pub fn ior(&self) -> f32 {
        if self.verre() && self.d[2].is_finite() && self.d[2] > 0.0 {
            clamp_ior(self.d[2])
        } else {
            DEFAULT_GLASS_IOR
        }
    }
    pub fn nommee(nom: &str) -> Option<Matiere> {
        MATIERES
            .iter()
            .find(|m| m.0 == nom)
            .map(|(_, g, a, b, c, d, f)| Matiere {
                a: [a[0], a[1], a[2], *g],
                b: [b[0], b[1], b[2], *f],
                c: *c,
                d: *d,
            })
    }
    pub fn dite(m: &MatiereDite) -> Result<Matiere, String> {
        let r = match m {
            MatiereDite::Nom(n) => Reglee {
                nom: Some(n.clone()),
                ..Default::default()
            },
            MatiereDite::Reglee(r) => r.clone(),
        };
        let nom = r.nom.as_deref().unwrap_or("platre");
        let mut m = Matiere::nommee(nom).ok_or_else(|| {
            format!(
                "matiere : « {nom} » n'existe pas. Choix : {}",
                noms().join(", ")
            )
        })?;
        if let Some(c) = &r.couleur {
            m.teinte(couleur(c)?);
        }
        let met = |x: Option<f32>, k: &mut f32| {
            if let Some(x) = x {
                *k = x.clamp(0., 50.)
            }
        };
        met(r.brillance, &mut m.c[0]);
        met(r.relief, &mut m.c[2]);
        met(r.lueur, &mut m.c[3]);
        met(r.reflet, &mut m.d[0]);
        met(r.finesse, &mut m.b[3]);
        met(r.rugosite.map(|r| r.clamp(0.02, 1.)), &mut m.d[3]);
        if let Some(ior) = r.ior {
            if m.verre() {
                m.d[2] = clamp_ior(ior);
            }
        } else if m.verre() && !(m.d[2].is_finite() && m.d[2] >= MIN_IOR) {
            m.d[2] = DEFAULT_GLASS_IOR;
        }
        Ok(m)
    }
    /// Garde le grain, change la couleur : la nuance entre sombre et clair reste.
    pub fn teinte(&mut self, c: Vec3) {
        let (a, b) = (Vec3::from_slice(&self.a), Vec3::from_slice(&self.b));
        let k = if self.a[3] == 0. {
            0.96
        } else {
            (a.element_sum() / b.element_sum().max(1e-4)).clamp(0.4, 1.)
        };
        self.a[..3].copy_from_slice(&(c * k).to_array());
        self.b[..3].copy_from_slice(&c.to_array());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_ior_defaults_to_1_5_and_clamps() {
        let g = Matiere::nommee("verre").expect("glass exists");
        assert!(g.verre());
        assert_eq!(g.ior(), DEFAULT_GLASS_IOR);
        assert_eq!(g.d[2], 1.5);

        let by_name = Matiere::dite(&MatiereDite::Nom("verre".into())).unwrap();
        assert_eq!(by_name.ior(), 1.5);

        let low: MatiereDite = serde_json::from_str(r#"{"nom":"verre","ior":0.5}"#).unwrap();
        assert_eq!(Matiere::dite(&low).unwrap().ior(), MIN_IOR);

        let high: MatiereDite = serde_json::from_str(r#"{"nom":"verre","ior":3.5}"#).unwrap();
        assert_eq!(Matiere::dite(&high).unwrap().ior(), MAX_IOR);

        let water: MatiereDite = serde_json::from_str(r#"{"nom":"verre","ior":1.33}"#).unwrap();
        assert!((Matiere::dite(&water).unwrap().ior() - 1.33).abs() < 1e-6);

        assert_eq!(clamp_ior(f32::NAN), DEFAULT_GLASS_IOR);
        assert_eq!(clamp_ior(f32::INFINITY), DEFAULT_GLASS_IOR);
        assert_eq!(clamp_ior(f32::NEG_INFINITY), DEFAULT_GLASS_IOR);
        assert_eq!(clamp_ior(0.2), MIN_IOR);
        assert_eq!(clamp_ior(4.0), MAX_IOR);
    }

    #[test]
    fn fresnel_f0_matches_dielectric_formula() {
        assert!((fresnel_f0_from_ior(1.0) - 0.0).abs() < 1e-6);
        assert!((fresnel_f0_from_ior(1.5) - 0.04).abs() < 1e-6);
        assert!((fresnel_f0_from_ior(2.5) - (1.5_f32 / 3.5).powi(2)).abs() < 1e-6);
        assert!((fresnel_f0_from_ior(0.1) - 0.0).abs() < 1e-6);
        assert!((fresnel_f0_from_ior(9.9) - (1.5_f32 / 3.5).powi(2)).abs() < 1e-6);
    }

    #[test]
    fn non_glass_translucency_is_preserved_for_backwards_compatibility() {
        let leaf: MatiereDite = serde_json::from_str(r#"{"nom":"feuille","ior":2.0}"#).unwrap();
        let m = Matiere::dite(&leaf).unwrap();
        assert!(!m.verre());
        assert!((m.d[2] - 0.7).abs() < 1e-6);
    }
}
