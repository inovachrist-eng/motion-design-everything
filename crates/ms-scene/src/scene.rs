//! La scène commune : ce qu'une personne ou une IA écrit en JSON, et où chaque chose se trouve à un instant.
use crate::formes::{self, hasard};
use crate::matiere::{couleur, Matiere, MatiereDite};
use glam::{vec2, vec3, Affine3A, EulerRot, Mat4, Quat, Vec3, Vec4};
use serde::{Deserialize, Serialize};

pub type Trois = [f32; 3];

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum UnOu<T, L> {
    Un(T),
    Plusieurs(L),
}
impl<T: Clone> UnOu<T, Vec<T>> {
    pub fn tous(&self) -> Vec<T> {
        match self {
            UnOu::Un(x) => vec![x.clone()],
            UnOu::Plusieurs(l) => l.clone(),
        }
    }
}
type Nombre = UnOu<f32, Trois>;

macro_rules! dite {
    ($(#[$m:meta])* $nom:ident { $($(#[$c:meta])* $champ:ident : $t:ty),* $(,)? }) => {
        $(#[$m])*
        #[derive(Deserialize, Serialize, Clone, Debug, Default)]
        #[serde(default, deny_unknown_fields)]
        pub struct $nom { $($(#[$c])* #[serde(skip_serializing_if = "Option::is_none")] pub $champ: Option<$t>),* }
    };
}

dite!(Scene {
    lieu: String, moment: String, vue: PointDeVue, camera: String, cadre: String, force: f32, trajet: Vec<CleCamera>,
    sol: String, eau: f32, objets: Vec<Objet>, lumieres: Vec<Lumiere>, soleil: Soleil, ciel: Ciel,
    brume: f32, nuages: f32, atmosphere: String, eclat: f32, nettete: Nettete, personnes: u32, couleur: String, image: String,
    fond: UnOu<String, Vec<String>>, nuees: Vec<Nuee>, flou_mouvement: f32, reflets: f32, grain: f32, vignette: f32,
    secousses: Vec<Secousse>, vitesse: f32, temps: Vec<[f32; 2]>,
    calques_2d: Vec<ms_2d::Layer2D>, audio_fft: String,
    mask_behind: f32, shutter_angle: f32,
    proof: ProofDite,
    procedural: ProceduralDite,
    physics: PhysicsDite,
    material_bsdf: BsdfDite,
    hdr_post: HdrPostDite,
});
dite!(ProofDite {
    seed: u64,
    max_triangles: u64,
    max_samples: u32,
    max_frames: u32,
    samples: u32,
});
dite!(ProceduralDite {
    kind: String,
    seed: u64,
    resolution: u32,
    scale: f32,
    amplitude: f32,
});
dite!(PhysicsDite {
    cloth: bool,
    strand: bool,
    fluid: bool,
    substeps: u32,
    seed: u64,
});
dite!(BsdfDite {
    preset: String,
    albedo: Trois,
    roughness: f32,
    metallic: f32,
    ior: f32,
    clearcoat: f32,
    wetness: f32,
});
dite!(HdrPostDite {
    ev100: f32,
    tone_mapper: String,
    bloom_intensity: f32,
    bloom_scatter: f32,
});
dite!(Secousse {
    a: f32,
    force: f32,
    duree: f32,
});
impl Scene {
    /// La force des reflets de studio. Un studio les a d'office : sans eux, l'or n'a rien à refléter.
    pub fn reflets(&self) -> f32 {
        self.reflets
            .unwrap_or((self.sol.as_deref() == Some("studio")) as u32 as f32)
    }

    /// Effective motion-blur factor in `[0, 1]`, preferring `shutter_angle` (0..=360 deg)
    /// on the scene or camera view over legacy `flou_mouvement`.
    pub fn motion_blur_factor(&self) -> f32 {
        self.shutter_angle
            .or_else(|| self.vue.as_ref().and_then(|v| v.shutter_angle))
            .map(motion_blur_shutter_factor)
            .unwrap_or_else(|| self.flou_mouvement.unwrap_or(0.).clamp(0., 1.))
    }

    /// Deterministically verifies scene proof budgets and computes a canonical SHA-256 digest.
    pub fn verify_proof(
        &self,
        width: u32,
        height: u32,
        frames: u32,
    ) -> ms_scene_proof::SceneProofReport {
        let default_budget = ms_scene_proof::ProofBudget::default();
        let proof_cfg = self.proof.as_ref();
        let budget = ms_scene_proof::ProofBudget {
            max_frames: proof_cfg
                .and_then(|p| p.max_frames)
                .filter(|&v| v > 0)
                .unwrap_or(default_budget.max_frames),
            max_triangles: proof_cfg
                .and_then(|p| p.max_triangles)
                .filter(|&v| v > 0)
                .unwrap_or(default_budget.max_triangles),
            max_samples: proof_cfg
                .and_then(|p| p.max_samples)
                .filter(|&v| v > 0)
                .unwrap_or(default_budget.max_samples),
            max_work: default_budget.max_work,
        };
        let samples_per_pixel = proof_cfg
            .and_then(|p| p.samples)
            .filter(|&v| v > 0)
            .unwrap_or(16);
        let spec = ms_scene_proof::SceneProofSpec {
            scene_id: self.lieu.clone().unwrap_or_else(|| "scene".to_string()),
            width,
            height,
            frames,
            samples_per_pixel,
            triangle_count: self
                .objets
                .as_ref()
                .map(|objs| objs.len() as u64)
                .unwrap_or(0),
            seed: proof_cfg.and_then(|p| p.seed).unwrap_or(0),
            shutter_active: self.motion_blur_factor() > 0.0,
            payload_json: serde_json::to_value(self).ok(),
        };
        ms_scene_proof::verify_scene_proof(&spec, &budget)
    }

    #[cfg(feature = "physics")]
    pub fn estimate_physics_budget(
        &self,
        frames: u32,
        fps: f32,
    ) -> ms_physics::PhysicsBudgetReport {
        let cfg = self.physics.as_ref();
        let substeps = cfg.and_then(|p| p.substeps).filter(|&v| v > 0).unwrap_or(4);
        let seed = cfg.and_then(|p| p.seed).unwrap_or(0);
        let cloth = cfg
            .and_then(|p| p.cloth)
            .unwrap_or(false)
            .then_some(ms_physics::ClothConfig {
                cols: 24,
                rows: 24,
                width: 1.0,
                height: 1.0,
                preset: ms_physics::FabricPreset::Cotton,
                substeps,
                seed,
                pin_top_row: true,
            });
        let strand =
            cfg.and_then(|p| p.strand)
                .unwrap_or(false)
                .then_some(ms_physics::StrandConfig {
                    strand_count: 16,
                    segments_per_strand: 12,
                    length: 0.4,
                    preset: ms_physics::FiberPreset::Hair,
                    substeps,
                    seed,
                    pin_roots: true,
                });
        let fluid = cfg
            .and_then(|p| p.fluid)
            .unwrap_or(false)
            .then_some(ms_physics::FluidConfig {
                cells: [32, 32, 32],
                cell_size: 0.05,
                origin: [-0.8, 0.0, -0.8],
                sides: [ms_physics::FluidSide::Wall; 6],
                substeps,
                seed,
            });
        ms_physics::estimate_physics_budget(&ms_physics::PhysicsBudgetSpec {
            cloth,
            strand,
            fluid,
            frames,
            fps,
            max_memory_mb: 512.0,
            max_cpu_ms: 10_000.0,
        })
    }
}
dite!(PointDeVue {
    position: Trois,
    regard: Trois,
    focale: f32,
    shutter_angle: f32
});
dite!(CleCamera {
    a: f32,
    position: Trois,
    regard: Trois,
    focale: f32
});
dite!(Lumiere {
    position: Trois,
    couleur: String,
    force: f32,
    vacille: f32,
    suit: String,
});
dite!(Soleil {
    cote: f32,
    hauteur: f32,
    couleur: String,
    force: f32
});
dite!(Ciel {
    haut: String,
    horizon: String,
    ambiance: f32
});
dite!(Nettete {
    sur: Trois,
    flou: f32
});
dite!(Repete { nombre: UnOu<u32, [u32; 3]>, pas: Trois, zone: [f32; 2], rond: f32, position: f32, taille: [f32; 2], tourne: f32, vide: f32, couloir: f32, graine: f32 });
dite!(Cle {
    a: f32,
    position: Trois,
    tourne: Nombre,
    taille: Nombre,
    elan: String
});
dite!(Objet {
    forme: UnOu<String, Vec<String>>, fichier: String, position: Trois, taille: Nombre, tourne: Nombre,
    matiere: UnOu<MatiereDite, Vec<MatiereDite>>, couleur: UnOu<String, Vec<String>>, lueur: f32, ior: f32, image: String,
    repete: Repete, cles: Vec<Cle>, toupie: Nombre, flotte: f32, marche: [f32; 2], apparait: f32, de: f32, a: f32, pose: bool, role: String,
    nom: String, suit: String, profil: Vec<[f32; 2]>, contour: Vec<[f32; 2]>, carre: f32, arrondi: f32,
    ancre: String, pivot: Trois, plan: String, trous: Vec<Vec<[f32; 2]>>, auto_uv: bool,
});

// Des points, des traits ou un voile : voir `nuee.rs`.
dite!(Nuee {
    genre: String, forme: UnOu<String, Vec<String>>, code: String, image: String, nombre: u32, fil: u32, taille: f32,
    couleur: UnOu<String, Vec<String>>, eclat: f32, opaque: f32, brillance: f32, position: Trois, tourne: Nombre, toupie: Nombre, grandeur: f32,
    desordre: f32, souffle: f32, coule: f32, trace: f32, graine: f32, de: f32, a: f32, cles: Vec<CleNuee>, suit: String,
    egal: f32, motif: UnOu<String, Vec<String>>, trou: UnOu<f32, Vec<f32>>, coin: f32, ecart: f32, balai: f32,
    params: Vec<f32>, donnees: Vec<f32>,
});
dite!(CleNuee {
    a: f32,
    ecart: f32,
    balai: f32,
    forme: String,
    eclat: f32,
    taille: f32,
    desordre: f32,
    souffle: f32,
    trace: f32,
    grandeur: f32,
    position: Trois,
    tourne: Nombre,
    elan: String,
});

const LIEUX: &[(&str, &str)] = &[
    ("desert", include_str!("../lieux/desert.json")),
    ("temple", include_str!("../lieux/temple.json")),
    ("pyramides", include_str!("../lieux/pyramides.json")),
    ("statue", include_str!("../lieux/statue.json")),
    ("ville", include_str!("../lieux/ville.json")),
    ("montagnes", include_str!("../lieux/montagnes.json")),
    ("mer", include_str!("../lieux/mer.json")),
    ("studio", include_str!("../lieux/studio.json")),
    ("village", include_str!("../lieux/village.json")),
    ("foret", include_str!("../lieux/foret.json")),
    ("vide", include_str!("../lieux/vide.json")),
];
pub fn lieux() -> Vec<&'static str> {
    LIEUX.iter().map(|l| l.0).collect()
}
pub fn lieu(nom: &str) -> Option<&'static str> {
    LIEUX.iter().find(|l| l.0 == nom).map(|l| l.1)
}
pub const SOLS: &[&str] = &[
    "studio",
    "poli",
    "sable",
    "dunes",
    "collines",
    "montagnes",
    "herbe",
    "neige",
    "dalles",
    "rue",
    "terre",
    "aucun",
];
pub const MOMENTS: &[&str] = &["aube", "jour", "soir", "nuit"];
pub const CAMERAS: &[&str] = &[
    "avance", "recule", "tourne", "monte", "longe", "orbite", "fixe",
];
pub const ATMOSPHERES: &[&str] = &["neige", "poussiere", "braises", "pluie"];
pub const FRAMINGS: &[&str] = &["large", "moyen", "proche"];
pub const ANCHORS: &[&str] = &["bas", "centre"];
pub const PLANES: &[&str] = &["xz", "xy"];
pub const EASES: &[&str] = &["doux", "droit", "rebond", "lance", "ressort"];
pub const MAX_LIGHTS: usize = 4;
pub const MAX_MATERIALS: usize = 127;
pub const MAX_REPEAT_CIRCLE: u32 = 2000;
pub const MAX_REPEAT_OTHER: u32 = 20000;
pub const MAX_SIZE_METERS: f32 = 5000.0;

/// La lumière d'un instant, prête pour la carte graphique.
#[derive(Clone, Debug)]
pub struct Heure {
    pub soleil: Vec3,
    pub lumiere: Vec3,
    pub horizon: Vec3,
    pub zenith: Vec3,
    pub exposition: f32,
    pub ambiance: f32,
    pub nuit: f32,
    pub lune: bool,
}
fn heure(nom: &str) -> Option<Heure> {
    let h = |s: Trois, l: Trois, ho: Trois, z: Trois, e, a, nuit, lune| Heure {
        soleil: Vec3::from(s).normalize(),
        lumiere: l.into(),
        horizon: ho.into(),
        zenith: z.into(),
        exposition: e,
        ambiance: a,
        nuit,
        lune,
    };
    Some(match nom {
        "aube" => h(
            [0.55, 0.17, -0.75],
            [2.1, 1.15, 0.62],
            [0.72, 0.42, 0.33],
            [0.10, 0.16, 0.33],
            0.95,
            0.6,
            0.62,
            false,
        ),
        "jour" => h(
            [0.6, 0.62, 0.35],
            [2.5, 2.2, 1.8],
            [0.58, 0.68, 0.80],
            [0.13, 0.28, 0.58],
            0.8,
            0.62,
            0.06,
            false,
        ),
        "soir" => h(
            [-0.72, 0.2, -0.55],
            [2.6, 1.25, 0.52],
            [0.78, 0.36, 0.22],
            [0.09, 0.10, 0.27],
            0.95,
            0.55,
            0.62,
            false,
        ),
        "nuit" => h(
            [0.5, 0.42, -0.7],
            [0.36, 0.50, 0.88],
            [0.085, 0.12, 0.24],
            [0.012, 0.022, 0.07],
            1.3,
            0.75,
            1.0,
            true,
        ),
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Oeil {
    pub ro: Vec3,
    pub ta: Vec3,
    pub foc: f32,
    pub roll: f32,
}

/// Une scène relue, complétée par son lieu, sans rien de faux dedans.
pub struct Prete {
    pub scene: Scene,
    pub heure: Heure,
    pub duree: f32,
    pub brume: f32,
    pub objets: Vec<Objet>,
    vue: Oeil,
}

fn choix(quoi: &str, nom: &str, liste: &[&str]) -> Result<(), String> {
    if liste.contains(&nom) {
        Ok(())
    } else {
        Err(format!(
            "{quoi} : « {nom} » n'existe pas. Choix : {}",
            liste.join(", ")
        ))
    }
}

impl Prete {
    pub fn lire(json: &str, duree: f32) -> Result<Prete, String> {
        Self::lire_dans(json, duree, None)
    }

    pub fn lire_dans(
        json: &str,
        duree: f32,
        dossier: Option<&std::path::Path>,
    ) -> Result<Prete, String> {
        let dite: Scene =
            serde_json::from_str(json).map_err(|e| format!("scène illisible : {e}"))?;
        let base: Scene = match &dite.lieu {
            Some(nom) => serde_json::from_str(lieu(nom).ok_or_else(|| {
                format!(
                    "lieu : « {nom} » n'existe pas. Choix : {}",
                    lieux().join(", ")
                )
            })?)
            .map_err(|e| format!("lieu {nom} : {e}"))?,
            None => Scene::default(),
        };
        let mut objets = base.objets.clone().unwrap_or_default();
        if let Some(n) = dite.personnes {
            objets
                .iter_mut()
                .filter(|o| o.role.as_deref() == Some("personnes"))
                .for_each(|o| {
                    if let Some(r) = &mut o.repete {
                        r.nombre = Some(UnOu::Plusieurs([n, 1, 1]));
                    }
                });
            if n == 0 {
                objets.retain(|o| o.role.as_deref() != Some("personnes"));
            }
        }
        for o in &mut objets {
            // Le studio prend la couleur et l'image de la demande.
            match o.role.as_deref() {
                Some("teinte") => {
                    if let Some(c) = &dite.couleur {
                        o.couleur = Some(UnOu::Un(c.clone()))
                    }
                }
                Some("image") => o.image = dite.image.clone(),
                _ => {}
            }
        }
        if dite.image.is_none() {
            objets.retain(|o| o.role.as_deref() != Some("image"));
        }
        objets.extend(dite.objets.clone().unwrap_or_default());
        macro_rules! garde { ($($c:ident),*) => { Scene { objets: None, $($c: dite.$c.clone().or(base.$c.clone())),* } } }
        let mut scene = garde!(
            lieu,
            moment,
            vue,
            camera,
            cadre,
            force,
            trajet,
            sol,
            eau,
            lumieres,
            soleil,
            ciel,
            brume,
            nuages,
            atmosphere,
            eclat,
            nettete,
            personnes,
            couleur,
            image,
            fond,
            nuees,
            flou_mouvement,
            reflets,
            grain,
            vignette,
            secousses,
            vitesse,
            temps,
            audio_fft,
            calques_2d,
            mask_behind,
            shutter_angle,
            proof,
            procedural,
            physics,
            material_bsdf,
            hdr_post
        );
        if dite.lieu.is_some() {
            scene.brume = base.brume;
        }
        scene.sol.get_or_insert("studio".into());
        choix("sol", scene.sol.as_deref().unwrap(), SOLS)?;
        choix(
            "camera",
            scene.camera.as_deref().unwrap_or("avance"),
            CAMERAS,
        )?;
        choix("cadre", scene.cadre.as_deref().unwrap_or("large"), FRAMINGS)?;
        if let Some(a) = &scene.atmosphere {
            choix("atmosphere", a, ATMOSPHERES)?;
        }
        let moment = scene.moment.as_deref().unwrap_or("soir");
        let mut heure = heure(moment).ok_or_else(|| {
            format!(
                "moment : « {moment} » n'existe pas. Choix : {}",
                MOMENTS.join(", ")
            )
        })?;
        if let Some(s) = &scene.soleil {
            if s.cote.is_some() || s.hauteur.is_some() {
                let (c, h) = (
                    s.cote.unwrap_or(-40.).to_radians(),
                    s.hauteur.unwrap_or(25.).clamp(2., 89.).to_radians(),
                );
                heure.soleil = vec3(c.sin() * h.cos(), h.sin(), c.cos() * h.cos());
            }
            if let Some(c) = &s.couleur {
                heure.lumiere = couleur(c)? * 2.6;
            }
            heure.lumiere *= s.force.unwrap_or(1.);
        }
        if let Some(c) = &scene.ciel {
            if let Some(h) = &c.haut {
                heure.zenith = couleur(h)?;
            }
            if let Some(h) = &c.horizon {
                heure.horizon = couleur(h)?;
            }
            heure.ambiance = c.ambiance.unwrap_or(heure.ambiance);
        }
        // Ceux du lieu viennent d'abord ; la personne ne connaît que les siens.
        let du_lieu = objets.len() - dite.objets.as_ref().map_or(0, Vec::len);
        for (k, o) in objets.iter().enumerate() {
            verifie(o)
                .and_then(|()| suite(&objets, o.suit.as_deref()))
                .map_err(|e| match k.checked_sub(du_lieu) {
                    Some(k) => format!("objets[{k}] : {e}"),
                    None => format!("lieu, {} : {e}", o.role.as_deref().unwrap_or("objet")),
                })?;
        }
        for (k, l) in scene.lumieres.iter().flatten().enumerate() {
            suite(&objets, l.suit.as_deref()).map_err(|e| format!("lumieres[{k}] : {e}"))?;
        }
        if let Some(dossier) = dossier {
            for (k, n) in scene.nuees.iter_mut().flatten().enumerate() {
                if let Some(code) = &n.code {
                    n.code = Some(
                        crate::nuee::resoudre_includes(code, dossier)
                            .map_err(|e| format!("nuees[{k}] : {e}"))?,
                    );
                }
            }
        }
        for (k, n) in scene.nuees.iter().flatten().enumerate() {
            n.verifie()
                .and_then(|()| suite(&objets, n.suit.as_deref()))
                .map_err(|e| format!("nuees[{k}] : {e}"))?;
        }
        for c in scene.fond.iter().flat_map(|f| f.tous()) {
            couleur(&c).map_err(|e| format!("fond : {e}"))?;
        }
        let brume = if dite.lieu.is_some() {
            base.brume.unwrap_or(0.01) * dite.brume.unwrap_or(1.)
        } else {
            0.008 * dite.brume.unwrap_or(1.)
        };
        let vue = cadre_de(&scene, &objets);
        Ok(Prete {
            scene,
            heure,
            duree: duree.max(0.1),
            brume,
            objets,
            vue,
        })
    }

    pub fn terrain(&self, x: f32, z: f32) -> f32 {
        formes::terrain(self.scene.sol.as_deref().unwrap_or(""), vec2(x, z))
    }

    /// Remaps real scene time `t` using `scene.temps` piecewise linear curve and `scene.vitesse`.
    pub fn temps_virtuel(&self, t: f32) -> f32 {
        let base = match self.scene.temps.as_ref().filter(|p| !p.is_empty()) {
            Some(pts) => {
                let mut sorted = pts.clone();
                sorted.sort_by(|a, b| a[0].total_cmp(&b[0]));
                if t <= sorted[0][0] {
                    sorted[0][1]
                } else if t >= sorted[sorted.len() - 1][0] {
                    sorted[sorted.len() - 1][1]
                } else {
                    let i = sorted
                        .iter()
                        .rposition(|p| p[0] <= t)
                        .unwrap_or(0)
                        .min(sorted.len() - 2);
                    let (a, b) = (sorted[i], sorted[i + 1]);
                    let k = ((t - a[0]) / (b[0] - a[0]).max(1e-6)).clamp(0., 1.);
                    a[1] + (b[1] - a[1]) * k
                }
            }
            None => t,
        };
        base * self.scene.vitesse.unwrap_or(1.)
    }

    fn applique_secousses(&self, mut o: Oeil, t: f32) -> Oeil {
        if let Some(secousses) = &self.scene.secousses {
            for s in secousses {
                let a = s.a.unwrap_or(0.);
                let duree = s.duree.unwrap_or(0.5).max(1e-4);
                let force = s.force.unwrap_or(0.);
                let dt = t - a;
                if dt >= 0. && dt < duree && force != 0. {
                    let amp = (-5.0 * dt / duree).exp() * force;
                    let off = vec3(
                        (dt * 47.3).sin() * amp,
                        (dt * 53.7 + 1.1).cos() * amp * 0.85,
                        (dt * 41.9 + 2.3).sin() * amp * 0.6,
                    );
                    o.ro += off;
                    o.ta += off * 0.5;
                }
            }
        }
        o
    }

    /// Où est la caméra à cet instant.
    pub fn oeil(&self, t: f32) -> Oeil {
        let tv = self.temps_virtuel(t);
        let souffle = (tv * 0.4).sin() * 0.004;
        let mut o = self.vue;
        if let Some(cles) = self.scene.trajet.as_ref().filter(|c| !c.is_empty()) {
            let pos = |k: &CleCamera| Vec3::from(k.position.unwrap_or(o.ro.into()));
            let reg = |k: &CleCamera| Vec3::from(k.regard.unwrap_or(o.ta.into()));
            let temps: Vec<f32> = cles
                .iter()
                .enumerate()
                .map(|(i, k)| {
                    k.a.unwrap_or(i as f32 / (cles.len().max(2) - 1) as f32 * self.duree)
                })
                .collect();
            let (i, k) = entre(&temps, tv);
            let j = (i + 1).min(cles.len() - 1);
            // Une courbe qui passe par chaque point sans s'y arrêter ; douce au départ et à l'arrivée.
            let k = if cles.len() <= 2 {
                k * k * (3. - 2. * k)
            } else {
                k
            };
            let courbe = |f: &dyn Fn(&CleCamera) -> Vec3| {
                let (a, b) = (f(&cles[i]), f(&cles[j]));
                let (avant, apres) = (
                    f(&cles[i.saturating_sub(1)]),
                    f(&cles[(j + 1).min(cles.len() - 1)]),
                );
                // Deux points pareils à la suite : la caméra s'arrête vraiment, sans dépasser.
                let bord = |x: bool| if x || a == b { 0. } else { 0.5 };
                let (ma, mb) = (
                    (b - avant) * bord(i == 0 || avant == a),
                    (apres - a) * bord(j + 1 >= cles.len() || apres == b),
                );
                let (k2, k3) = (k * k, k * k * k);
                a * (2. * k3 - 3. * k2 + 1.)
                    + ma * (k3 - 2. * k2 + k)
                    + b * (3. * k2 - 2. * k3)
                    + mb * (k3 - k2)
            };
            let foc = |c: &CleCamera| c.focale.unwrap_or(o.foc);
            let f = foc(&cles[i]) + (foc(&cles[j]) - foc(&cles[i])) * k;
            return self.applique_secousses(
                Oeil {
                    ro: courbe(&pos),
                    ta: courbe(&reg),
                    foc: f,
                    roll: souffle,
                },
                t,
            );
        }
        let x = (tv / self.duree).clamp(0., 1.);
        let k = x * 0.7 + x * x * (3. - 2. * x) * 0.3;
        let f = self.scene.force.unwrap_or(1.);
        let d = o.ro - o.ta;
        let loin = d.length();
        let (mut zoom, mut angle, mut haut, mut cote) = (
            match self.scene.cadre.as_deref() {
                Some("moyen") => 0.72,
                Some("proche") => 0.5,
                _ => 1.,
            },
            0f32,
            0f32,
            0f32,
        );
        match self.scene.camera.as_deref().unwrap_or("avance") {
            "recule" => zoom *= 1. - 0.3 * f * (1. - k),
            "tourne" => angle = (k - 0.5) * 0.85 * f,
            "orbite" => angle = (k - 0.5) * std::f32::consts::TAU * f,
            "monte" => {
                haut = k * loin * 0.3 * f;
                zoom *= 1. - 0.08 * k
            }
            "longe" => cote = (k - 0.5) * loin * 0.42 * f,
            "fixe" => {}
            _ => zoom *= 1. - 0.3 * f * k,
        }
        let (s, c) = angle.sin_cos();
        let n = vec2(d.x, d.z).length().max(1e-3);
        let de = vec3(d.z / n * cote, 0., -d.x / n * cote);
        o.ro =
            o.ta + vec3(
                (d.x * c - d.z * s) * zoom,
                d.y * zoom + haut,
                (d.x * s + d.z * c) * zoom,
            ) + de;
        o.ta += de * 0.8 + Vec3::Y * haut * 0.12;
        o.roll = souffle;
        let o = self.applique_secousses(o, t);
        // Jamais dans le sol, quand il y en a un.
        if self.scene.sol.as_deref() == Some("aucun") && self.scene.eau.is_none() {
            return o;
        }
        let mut o = o;
        o.ro.y = o.ro.y.max(
            self.terrain(o.ro.x, o.ro.z)
                .max(self.scene.eau.unwrap_or(-1e3))
                + 0.5 * zoom.min(1.),
        );
        o
    }

    /// Les places d'un objet à cet instant : sa matrice et son hasard. Vide quand il n'est pas là.
    pub fn places(&self, o: &Objet, t: f32) -> Vec<Place> {
        if t < o.de.unwrap_or(-1.) || t > o.a.unwrap_or(f32::MAX) {
            return vec![];
        }
        let Some(repere) = self.repere(o.suit.as_deref(), t) else {
            return vec![];
        };
        let tv = self.temps_virtuel(t);
        let base = Vec3::from(o.position.unwrap_or_default());
        let pose = o.pose.unwrap_or(true) && o.suit.is_none();
        let (mut dep, mut tour, mut gros) = (Vec3::ZERO, trois(&o.tourne), Vec3::ONE);
        if let Some(cles) = o.cles.as_ref().filter(|c| !c.is_empty()) {
            let temps: Vec<f32> = cles.iter().map(|k| k.a.unwrap_or(0.)).collect();
            let (i, k) = entre(&temps, tv);
            let j = (i + 1).min(cles.len() - 1);
            let k = elan(cles[j].elan.as_deref(), k);
            let p = |c: &Cle| c.position.map_or(Vec3::ZERO, |p| Vec3::from(p) - base);
            let r = |c: &Cle| {
                if c.tourne.is_some() {
                    trois(&c.tourne)
                } else {
                    trois(&o.tourne)
                }
            };
            dep = p(&cles[i]).lerp(p(&cles[j]), k);
            tour = r(&cles[i]).lerp(r(&cles[j]), k);
            // Un nombre grossit tout ; trois écrasent ou étirent, chacun sur son axe.
            let g = |c: &Cle| match &c.taille {
                Some(UnOu::Un(x)) => Vec3::splat(*x),
                Some(UnOu::Plusieurs(v)) => (*v).into(),
                None => Vec3::ONE,
            };
            gros = g(&cles[i]).lerp(g(&cles[j]), k);
        }
        tour += trois(&o.toupie) * tv;
        let mut out = vec![];
        for (n, (d, e, r)) in repartis(o).into_iter().enumerate() {
            let g = n as f32;
            let mut p = base + dep + d;
            if let Some([x, z]) = o.marche {
                p += vec3(x, 0., z) * tv;
            }
            if pose {
                p.y += self.terrain(p.x, p.z);
            }
            if o.marche.is_some() {
                p.y += (tv * 2.6 + g * 1.7).sin().abs() * 0.03;
            }
            p.y += o.flotte.unwrap_or(0.) * (tv * 1.3 + g * 2.1).sin();
            let mut e = e * gros;
            if let Some(debut) = o.apparait {
                // L'un après l'autre quand il y en a plusieurs.
                e *= ressort(((tv - debut - g * 0.06) / 0.8).clamp(0., 1.));
            }
            if e.min_element() > 1e-4 {
                let q = Quat::from_euler(
                    EulerRot::YXZ,
                    (tour.y + r).to_radians(),
                    tour.x.to_radians(),
                    tour.z.to_radians(),
                );
                out.push(Place {
                    m: repere * Affine3A::from_scale_rotation_translation(e, q, p),
                    hasard: hasard(g + 1.7),
                    no: n,
                });
            }
        }
        out
    }

    /// L'objet que suit celui-ci, ou cette nuée.
    fn meneur(&self, suit: Option<&str>) -> Option<&Objet> {
        let nom = suit?;
        self.objets.iter().find(|o| o.nom.as_deref() == Some(nom))
    }
    /// Transform of a named object at time `t`, or `None` if absent/hidden.
    pub fn suivi(&self, suit: &str, t: f32) -> Option<Affine3A> {
        self.repere(Some(suit), t)
    }
    /// Où est posé celui qu'on suit. `None` : il n'est pas là.
    fn repere(&self, suit: Option<&str>, t: f32) -> Option<Affine3A> {
        match self.meneur(suit) {
            Some(o) => self.places(o, t).first().map(|p| p.m),
            None => Some(Affine3A::IDENTITY),
        }
    }
    /// L'état d'une nuée, une fois posée sur ce qu'elle suit.
    pub fn etat(&self, n: &Nuee, t: f32) -> crate::nuee::Etat {
        let mut e = n.etat_a(t, self.temps_virtuel(t));
        match self.repere(n.suit.as_deref(), t) {
            Some(m) => e.monde = Mat4::from(m) * e.monde,
            None => e.eclat = 0.,
        }
        e
    }

    pub fn immobile(&self, o: &Objet) -> bool {
        self.meneur(o.suit.as_deref())
            .is_none_or(|m| self.immobile(m))
            && o.cles.is_none()
            && o.toupie.is_none()
            && o.flotte.is_none()
            && o.marche.is_none()
            && o.apparait.is_none()
            && o.de.is_none()
            && o.a.is_none()
    }
}

#[derive(Clone, Debug)]
pub struct Place {
    pub m: Affine3A,
    pub hasard: f32,
    pub no: usize,
}

/// Extracts the 6 normalized frustum planes (left, right, bottom, top, near, far)
/// from a column-major view-projection matrix using WebGPU clip-space depth `[0, w]`.
/// Each plane `(nx, ny, nz, d)` faces inward so points inside satisfy `n·p + d >= 0`.
pub fn frustum_planes(vp: Mat4) -> [Vec4; 6] {
    let l = [vp.row(0), vp.row(1), vp.row(2), vp.row(3)];
    [
        l[3] + l[0], // left
        l[3] - l[0], // right
        l[3] + l[1], // bottom
        l[3] - l[1], // top
        l[2],        // near (z >= 0)
        l[3] - l[2], // far  (z <= w)
    ]
    .map(|p| p / p.truncate().length().max(1e-6))
}

/// Returns `true` if a bounding sphere `(center, radius)` lies inside or intersects the frustum.
/// Never culls objects with zero, negative, or non-finite radius (or non-finite center).
pub fn is_sphere_in_frustum(planes: &[Vec4; 6], center: Vec3, radius: f32) -> bool {
    if !radius.is_finite() || radius <= 0.0 || !center.is_finite() {
        return true;
    }
    planes.iter().all(|p| p.dot(center.extend(1.0)) >= -radius)
}

/// Converts a camera shutter angle in degrees (`0.0..=360.0`) to a normalized motion-blur
/// factor in `0.0..=1.0`. Returns `0.0` when `shutter_angle_deg <= 0.0` or non-finite.
pub fn motion_blur_shutter_factor(shutter_angle_deg: f32) -> f32 {
    if !shutter_angle_deg.is_finite() || shutter_angle_deg <= 0.0 {
        return 0.0;
    }
    (shutter_angle_deg / 360.0).clamp(0.0, 1.0)
}

/// Returns `true` if a 2D element at `depth` is visible in front of the optional 3D depth-matte
/// threshold `mask_behind`. Returns `true` when `mask_behind` is `None` or non-finite, or when
/// `depth` is non-finite.
pub fn depth_matte_visible(depth: f32, mask_behind: Option<f32>) -> bool {
    let Some(threshold) = mask_behind else {
        return true;
    };
    if !threshold.is_finite() || !depth.is_finite() {
        return true;
    }
    depth <= threshold
}

/// Key identifying a mesh + material pair for deterministic draw-batch instancing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DrawKey {
    pub mesh_id: u32,
    pub material_id: u32,
}

/// A group of draw instances sharing the same `DrawKey`, in first-occurrence order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawBatch {
    pub key: DrawKey,
    pub instance_indices: Vec<usize>,
}

impl DrawBatch {
    /// Number of instances grouped into this batch.
    pub fn instance_count(&self) -> usize {
        self.instance_indices.len()
    }
}

/// Groups identical mesh+material draws deterministically, preserving the draw order
/// of first occurrence and the relative order of instances within each batch.
pub fn group_draw_batches(items: &[DrawKey]) -> Vec<DrawBatch> {
    let mut index_by_key: std::collections::HashMap<DrawKey, usize> =
        std::collections::HashMap::new();
    let mut batches: Vec<DrawBatch> = Vec::new();
    for (idx, &key) in items.iter().enumerate() {
        if let Some(&batch_idx) = index_by_key.get(&key) {
            batches[batch_idx].instance_indices.push(idx);
        } else {
            let batch_idx = batches.len();
            index_by_key.insert(key, batch_idx);
            batches.push(DrawBatch {
                key,
                instance_indices: vec![idx],
            });
        }
    }
    batches
}

pub fn parse_bezier(nom: &str) -> Option<[f32; 4]> {
    let inner = nom.strip_prefix("bezier(")?.strip_suffix(')')?;
    let mut parts = inner.split(',').map(|s| s.trim().parse::<f32>().ok());
    let [a, b, c, d] = [
        parts.next()??,
        parts.next()??,
        parts.next()??,
        parts.next()??,
    ];
    if parts.next().is_some() {
        return None;
    }
    [a, b, c, d]
        .into_iter()
        .all(f32::is_finite)
        .then_some([a, b, c, d])
}

pub fn elan_valide(nom: &str) -> bool {
    EASES.contains(&nom) || parse_bezier(nom).is_some()
}

fn cubic_bezier_eval(p1: f32, p2: f32, u: f32) -> f32 {
    let inv = 1. - u;
    3. * inv * inv * u * p1 + 3. * inv * u * u * p2 + u * u * u
}

fn cubic_bezier_deriv(p1: f32, p2: f32, u: f32) -> f32 {
    let inv = 1. - u;
    3. * inv * inv * p1 + 6. * inv * u * (p2 - p1) + 3. * u * u * (1. - p2)
}

fn bezier_curve(x1: f32, y1: f32, x2: f32, y2: f32, k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    if k <= 0. || k >= 1. {
        return k;
    }
    let (mut lo, mut hi) = (0f32, 1f32);
    let mut u = k;
    for _ in 0..6 {
        let x = cubic_bezier_eval(x1, x2, u) - k;
        if x.abs() < 1e-5 {
            break;
        }
        if x < 0. {
            lo = u;
        } else {
            hi = u;
        }
        let d = cubic_bezier_deriv(x1, x2, u);
        let next = if d.abs() > 1e-5 {
            u - x / d
        } else {
            (lo + hi) * 0.5
        };
        u = if next > lo && next < hi {
            next
        } else {
            (lo + hi) * 0.5
        };
    }
    cubic_bezier_eval(y1, y2, u)
}

pub fn elan(nom: Option<&str>, k: f32) -> f32 {
    match nom {
        Some("droit") => k,
        Some("rebond") => ressort(k),
        Some("ressort") => ressort_physique(k),
        Some("lance") => k * k * k,
        Some(s) => {
            if let Some([x1, y1, x2, y2]) = parse_bezier(s) {
                bezier_curve(x1, y1, x2, y2, k)
            } else {
                k * k * (3. - 2. * k)
            }
        }
        None => k * k * (3. - 2. * k),
    }
}
pub fn trois(n: &Option<Nombre>) -> Vec3 {
    match n {
        Some(UnOu::Un(y)) => vec3(0., *y, 0.),
        Some(UnOu::Plusieurs(v)) => (*v).into(),
        None => Vec3::ZERO,
    }
}
fn ressort(k: f32) -> f32 {
    if k <= 0. {
        0.
    } else if k >= 1. {
        1.
    } else {
        1. - (-6.5 * k).exp() * (k * 9.5).cos()
    }
}
fn ressort_physique(k: f32) -> f32 {
    if k <= 0. {
        0.
    } else if k >= 1. {
        1.
    } else {
        1. - (-5.2 * k).exp() * (k * 13.5).cos()
    }
}
fn entre(temps: &[f32], t: f32) -> (usize, f32) {
    let i = temps.iter().rposition(|a| *a <= t).unwrap_or(0);
    match temps.get(i + 1) {
        Some(b) if t > temps[i] => (i, ((t - temps[i]) / (b - temps[i]).max(1e-4)).clamp(0., 1.)),
        _ => (i, 0.),
    }
}

/// Décalage, grosseur et rotation de chaque exemplaire.
pub fn repartis(o: &Objet) -> Vec<(Vec3, f32, f32)> {
    let Some(r) = &o.repete else {
        return vec![(Vec3::ZERO, 1., 0.)];
    };
    let g0 = r.graine.unwrap_or(1.) * 17.3;
    let h = |n: usize, k: f32| hasard(n as f32 * 1.37 + g0 + k * 53.1);
    let pas = Vec3::from(r.pas.unwrap_or([4., 0., 4.]));
    let mut out = vec![];
    let mut mets = |n: usize, d: Vec3, r0: f32| {
        if h(n, 1.) < r.vide.unwrap_or(0.) {
            return;
        }
        let j = r.position.unwrap_or(0.);
        let d = d + vec3((h(n, 2.) - 0.5) * 2. * j, 0., (h(n, 3.) - 0.5) * 2. * j);
        let x = o.position.map_or(0., |p| p[0]) + d.x;
        if x.abs() < r.couloir.unwrap_or(0.) {
            return;
        }
        let [a, b] = r.taille.unwrap_or([1., 1.]);
        // Beaucoup de petits, quelques grands.
        let k = h(n, 4.);
        out.push((
            d,
            a + (b - a) * k * k,
            r0 + (h(n, 5.) - 0.5) * 2. * r.tourne.unwrap_or(0.),
        ));
    };
    match (&r.nombre, r.rond, r.zone) {
        (n, Some(rayon), _) => {
            let n = match n {
                Some(UnOu::Un(n)) => *n,
                Some(UnOu::Plusieurs(v)) => v[0],
                None => 8,
            }
            .min(MAX_REPEAT_CIRCLE) as usize;
            for k in 0..n {
                let a = k as f32 / n as f32 * std::f32::consts::TAU;
                mets(
                    k,
                    vec3(a.sin() * rayon, 0., a.cos() * rayon),
                    a.to_degrees(),
                );
            }
        }
        (Some(UnOu::Plusieurs([x, y, z])), _, None) => {
            let mut n = 0;
            for k in 0..*z {
                for j in 0..*y {
                    for i in 0..*x {
                        let c = |i: u32, n: u32| i as f32 - (n as f32 - 1.) / 2.;
                        mets(
                            n,
                            vec3(c(i, *x) * pas.x, j as f32 * pas.y, c(k, *z) * pas.z),
                            0.,
                        );
                        n += 1;
                    }
                }
            }
        }
        (n, _, zone) => {
            let n = match n {
                Some(UnOu::Un(n)) => *n,
                Some(UnOu::Plusieurs(v)) => v.iter().product(),
                None => 5,
            }
            .min(MAX_REPEAT_OTHER) as usize;
            match zone {
                Some([l, p]) => (0..n).for_each(|k| {
                    mets(k, vec3((h(k, 7.) - 0.5) * l, 0., (h(k, 8.) - 0.5) * p), 0.)
                }),
                None => (0..n).for_each(|k| mets(k, (k as f32 - (n as f32 - 1.) / 2.) * pas, 0.)),
            }
        }
    }
    out
}

/// Celui qu'on suit existe, et personne ne se suit en rond.
fn suite(objets: &[Objet], suit: Option<&str>) -> Result<(), String> {
    let mut nom = suit;
    for _ in 0..=objets.len() {
        let Some(n) = nom else { return Ok(()) };
        nom = objets
            .iter()
            .find(|o| o.nom.as_deref() == Some(n))
            .ok_or_else(|| {
                format!(
                    "« suit » : aucun objet n'a « nom »: « {n} ». Donne ce nom à l'objet à suivre"
                )
            })?
            .suit
            .as_deref();
    }
    Err("« suit » : ces objets se suivent en rond".into())
}

fn verifie(o: &Objet) -> Result<(), String> {
    if o.profil.as_ref().is_some_and(|p| p.len() < 2) {
        return Err("« profil » : au moins deux points [rayon, hauteur]".into());
    }
    if o.contour.as_ref().is_some_and(|p| p.len() < 3) {
        return Err("« contour » : au moins trois points [x, z]".into());
    }
    if let Some(ancre) = &o.ancre {
        choix("ancre", ancre, ANCHORS)?;
    }
    if let Some(plan) = &o.plan {
        choix("plan", plan, PLANES)?;
    }
    if let Some(trous) = &o.trous {
        if trous.iter().any(|t| t.len() < 3) {
            return Err("« trous » : chaque trou doit avoir au moins trois points".into());
        }
    }
    match (&o.forme, &o.fichier) {
        // Un point invisible, que d'autres suivent.
        (None, None) if o.nom.is_some() => {}
        (None, None) => {
            return Err("il manque « forme » (ou « fichier » pour un modèle .glb)".into())
        }
        (Some(_), Some(_)) => return Err("« forme » ou « fichier », pas les deux".into()),
        (Some(f), _) => {
            let noms: Vec<&str> = formes::FORMES.iter().map(|f| f.0).collect();
            for f in f.tous() {
                choix("forme", &f, &noms)?;
            }
        }
        _ => {}
    }
    if let Some(m) = &o.matiere {
        for m in m.tous() {
            Matiere::dite(&m)?;
        }
    }
    if let Some(c) = &o.couleur {
        for c in c.tous() {
            couleur(&c)?;
        }
    }
    let tailles: Vec<f32> = match &o.taille {
        Some(UnOu::Un(x)) => vec![*x],
        Some(UnOu::Plusieurs(v)) => v.to_vec(),
        None => vec![],
    };
    if tailles.iter().any(|x| *x <= 0. || *x > MAX_SIZE_METERS) {
        return Err("« taille » est en mètres, plus grande que 0".into());
    }
    for k in o.cles.iter().flatten() {
        if let Some(e) = &k.elan {
            if !elan_valide(e) {
                return Err(format!(
                    "elan : « {e} » n'existe pas. Choix : doux, droit, rebond, lance, ressort, bezier(x1,y1,x2,y2)"
                ));
            }
        }
        if k.a.is_none() {
            return Err(
                "chaque élément de « cles » a besoin de « a », la seconde où il est atteint".into(),
            );
        }
    }
    let unique = o
        .cles
        .as_ref()
        .is_some_and(|c| c.windows(2).any(|w| w[0].a >= w[1].a));
    if unique {
        Err("« cles » se suit dans l'ordre du temps".into())
    } else {
        Ok(())
    }
}

/// Le point de vue : celui du lieu, celui demandé, ou celui qui montre tous les objets.
fn cadre_de(s: &Scene, objets: &[Objet]) -> Oeil {
    let v = s.vue.clone().unwrap_or_default();
    let (mut bas, mut haut) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    if v.position.is_none() || v.regard.is_none() {
        for o in objets {
            let p = Vec3::from(o.position.unwrap_or_default());
            let t = match &o.taille {
                Some(UnOu::Un(h)) => vec3(h * 0.7, *h, h * 0.7),
                Some(UnOu::Plusieurs(v)) => (*v).into(),
                None => Vec3::splat(1.),
            };
            let r = repartis(o);
            for d in r.iter().take(400) {
                let c = p + d.0;
                bas = bas.min(c - vec3(t.x / 2., 0., t.z / 2.));
                haut = haut.max(c + vec3(t.x / 2., t.y, t.z / 2.));
            }
        }
        if objets.is_empty() {
            (bas, haut) = (vec3(-2., 0., -2.), vec3(2., 2., 2.));
        }
    }
    let foc = v.focale.unwrap_or(1.6);
    let ta = v.regard.map_or_else(|| (bas + haut) / 2., Vec3::from);
    let ro = v.position.map_or_else(
        || {
            // Assez loin pour tout voir, en largeur comme en hauteur, avec un peu d'air.
            let c = haut - bas;
            ta + vec3(-0.34, 0.2, 0.92).normalize()
                * (1.22 * foc * (c.y * 1.1).max((c.x + c.z * 0.5) / 1.78) + c.z * 0.5).max(1.)
        },
        Vec3::from,
    );
    Oeil {
        ro,
        ta,
        foc,
        roll: 0.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3a;

    #[test]
    fn chaque_lieu_se_lit_et_sa_camera_reste_au_dessus_du_sol() {
        for nom in lieux() {
            for camera in CAMERAS {
                let p = Prete::lire(
                    &format!(r#"{{"lieu":"{nom}","camera":"{camera}","cadre":"proche"}}"#),
                    6.,
                )
                .unwrap_or_else(|e| panic!("{nom} : {e}"));
                for t in [0., 3., 6.] {
                    let o = p.oeil(t);
                    assert!(
                        o.ro.is_finite() && (nom == "vide" || o.ro.y > p.terrain(o.ro.x, o.ro.z)),
                        "{nom} {camera} : caméra sous le sol à {t} s"
                    );
                }
            }
        }
    }

    #[test]
    fn la_page_du_skill_nomme_tout_ce_que_le_moteur_connait() {
        let page = concat!(
            include_str!("../../../.agents/skills/mde/references/scene-3d.md"),
            include_str!("../../../.agents/skills/mde/references/scene-hdr.md")
        );
        let formes = formes::FORMES.iter().map(|f| f.0);
        for nom in formes.chain(lieux()).chain(crate::matiere::noms()).chain(
            [
                SOLS,
                MOMENTS,
                CAMERAS,
                ATMOSPHERES,
                crate::nuee::GENRES,
                crate::nuee::MOTIFS,
                crate::nuee::FORMES,
            ]
            .concat(),
        ) {
            // film.mdsl is written in English: the page names the English word of each name of the engine.
            let english = ms_mde_lang::words::words()
                .values
                .values()
                .flatten()
                .find(|(_, engine)| engine == nom)
                .map(|(en, _)| en.clone())
                .unwrap_or_else(|| panic!("{nom} has no English word in schemas/mdsl-words.txt"));
            assert!(
                page.contains(&format!("`{english}`")),
                "scene-3d.md et scene-hdr.md oublient {english} ({nom})"
            );
        }
        // Les exemples des deux pages passent par le langage, puis par le moteur.
        let calque = |bloc: &str| -> serde_json::Value {
            let lu = ms_mde_lang::compile_source(bloc, "film.mdsl", None);
            assert!(lu.ok(), "{bloc}");
            let film: serde_json::Value =
                serde_json::from_str(&ms_mde_lang::to_json(&lu.value, false)).unwrap();
            film["scenes"][0]["layers"][0]["props"].clone()
        };
        let blocs = |page: &str| -> Vec<String> {
            page.replace("\r\n", "\n")
                .split("```mdsl\n")
                .skip(1)
                .map(|b| b.split("```").next().unwrap().to_owned())
                .collect()
        };
        let hdr = include_str!("../../../.agents/skills/mde/references/scene-hdr.md");
        for bloc in blocs(hdr) {
            let props = calque(&bloc);
            assert!(props["nuees"].is_array());
            if let Err(e) = Prete::lire(&props.to_string(), 5.) {
                panic!("exemple de scene-hdr.md : {e}")
            }
        }
        let mut exemples = 0;
        for bloc in blocs(page).iter().filter(|b| b.starts_with("object")) {
            let props = calque(&format!("scene a 5s {{ layer scene-3d {{\n{bloc}\n}} }}"));
            if let Err(e) = Prete::lire(&props.to_string(), 5.) {
                panic!("{e}")
            }
            exemples += 1;
        }
        assert_eq!(exemples, 1);
    }
    #[test]
    fn une_erreur_dit_quoi_corriger() {
        let faux = |j: &str| {
            Prete::lire(j, 5.)
                .err()
                .unwrap_or_else(|| panic!("accepté à tort : {j}"))
        };
        assert!(faux(r#"{"lieu":"lune"}"#).contains("desert"));
        assert!(faux(r#"{"objets":[{"forme":"licorne"}]}"#).contains("objets[0]"));
        assert!(faux(r#"{"objets":[{"position":[0,0,0]}]}"#).contains("forme"));
        assert!(faux(r#"{"objets":[{"forme":"boite","matiere":"beurre"}]}"#).contains("beurre"));
        assert!(faux(r#"{"objets":[{"forme":"boite","coleur":"red"}]}"#).contains("coleur"));
        assert!(
            faux(r#"{"objets":[{"forme":"boite","cles":[{"a":2},{"a":1}]}]}"#).contains("ordre")
        );
    }

    #[test]
    fn un_objet_suit_ses_cles_et_les_copies_ne_bougent_pas_d_une_image_a_l_autre() {
        let p = Prete::lire(r#"{"sol":"aucun","objets":[{"forme":"boite","cles":[{"a":1,"position":[0,0,0]},{"a":3,"position":[4,0,0]}]},{"forme":"sphere","repete":{"nombre":50,"zone":[20,20],"tourne":180}}]}"#, 5.).unwrap();
        let x = |t: f32| p.places(&p.objets[0], t)[0].m.translation.x;
        assert_eq!((x(0.), x(2.), x(4.)), (0., 2., 4.));
        let (a, b) = (p.places(&p.objets[1], 0.), p.places(&p.objets[1], 4.));
        assert_eq!(a.len(), 50);
        assert!(a.iter().zip(&b).all(|(a, b)| a.m == b.m));
    }

    #[test]
    fn deux_points_pareils_tiennent_la_camera_immobile() {
        let p = Prete::lire(
            r#"{"lieu":"vide","trajet":[{"a":0,"position":[5,1,2]},{"a":1,"position":[0,0,8]},{"a":2,"position":[0,0,8]},{"a":3,"position":[7,4,6]}]}"#,
            3.,
        )
        .unwrap();
        for t in [1., 1.3, 1.7, 2.] {
            assert!((p.oeil(t).ro - vec3(0., 0., 8.)).length() < 1e-4);
        }
    }
    #[test]
    fn le_trajet_passe_par_ses_points() {
        let p = Prete::lire(r#"{"trajet":[{"position":[0,2,10],"regard":[0,1,0]},{"position":[5,3,5]},{"position":[9,2,0]}]}"#, 6.).unwrap();
        assert!((p.oeil(3.).ro - vec3(5., 3., 5.)).length() < 1e-3);
        assert!((p.oeil(6.).ro - vec3(9., 2., 0.)).length() < 1e-3);
    }

    #[test]
    fn une_cle_ecrase_ou_etire_sur_un_seul_axe() {
        let p = Prete::lire(r#"{"sol":"aucun","objets":[{"forme":"sphere","cles":[{"a":0,"taille":1},{"a":2,"taille":[1.4,0.5,1.4],"elan":"droit"}]}]}"#, 4.).unwrap();
        let e = |t: f32| {
            p.places(&p.objets[0], t)[0]
                .m
                .to_scale_rotation_translation()
                .0
        };
        assert!((e(0.) - Vec3::ONE).length() < 1e-4);
        assert!((e(1.) - vec3(1.2, 0.75, 1.2)).length() < 1e-4);
        assert!((e(3.) - vec3(1.4, 0.5, 1.4)).length() < 1e-4);
    }

    #[test]
    fn ce_qui_suit_bouge_avec_son_meneur() {
        let p = Prete::lire(r#"{"sol":"aucun","objets":[{"nom":"axe","cles":[{"a":0,"position":[0,0,0]},{"a":2,"position":[4,0,0]}]},{"forme":"boite","position":[0,1,0],"pose":false,"suit":"axe"}]}"#, 4.).unwrap();
        let ou = |t| p.places(&p.objets[1], t)[0].m.translation;
        assert!((ou(2.) - ou(0.) - vec3a(4., 0., 0.)).length() < 1e-4);
        let faux = |j: &str| Prete::lire(j, 4.).err().unwrap_or_default();
        assert!(faux(r#"{"objets":[{"forme":"boite","suit":"personne"}]}"#).contains("personne"));
        assert!(
            faux(r#"{"objets":[{"nom":"a","suit":"b"},{"nom":"b","suit":"a"}]}"#).contains("suit")
        );
    }

    #[test]
    fn temps_virtuel_remaps_with_temps_and_vitesse() {
        let p = Prete::lire(
            r#"{"sol":"aucun","vitesse":2,"temps":[[2,1],[0,0],[4,4]]}"#,
            4.,
        )
        .unwrap();
        assert!((p.temps_virtuel(-1.) - 0.).abs() < 1e-5);
        assert!((p.temps_virtuel(0.) - 0.).abs() < 1e-5);
        assert!((p.temps_virtuel(1.) - 1.).abs() < 1e-5);
        assert!((p.temps_virtuel(2.) - 2.).abs() < 1e-5);
        assert!((p.temps_virtuel(3.) - 5.).abs() < 1e-5);
        assert!((p.temps_virtuel(4.) - 8.).abs() < 1e-5);
        assert!((p.temps_virtuel(9.) - 8.).abs() < 1e-5);
    }

    #[test]
    fn secousses_shake_camera_with_damping() {
        let p = Prete::lire(
            r#"{"sol":"aucun","camera":"fixe","vue":{"position":[0,2,8],"regard":[0,1,0]},"secousses":[{"a":1.0,"force":0.5,"duree":1.0}]}"#,
            4.,
        )
        .unwrap();
        let base = p.oeil(0.5);
        assert!((p.oeil(0.99).ro - base.ro).length() < 1e-4);
        let early = (p.oeil(1.05).ro - base.ro).length();
        let late = (p.oeil(1.85).ro - base.ro).length();
        assert!(early > 0.01, "expected shake offset at t=1.05, got {early}");
        assert!(late < early, "expected damping: early={early}, late={late}");
        assert!((p.oeil(2.1).ro - base.ro).length() < 1e-4);
    }

    #[test]
    fn elan_ressort_and_bezier() {
        assert_eq!(elan(Some("ressort"), 0.), 0.);
        assert_eq!(elan(Some("ressort"), 1.), 1.);
        let mid = elan(Some("ressort"), 0.25);
        assert!(mid > 0.8 && mid < 1.5, "ressort overshoot: {mid}");
        // Linear bezier matches identity
        for k in [0., 0.2, 0.5, 0.8, 1.] {
            let y = elan(Some("bezier(0.25, 0.25, 0.75, 0.75)"), k);
            assert!((y - k).abs() < 1e-2, "linear bezier({k}) = {y}");
        }
        // Standard ease-in-out
        let e = elan(Some("bezier(0.42,0,0.58,1)"), 0.5);
        assert!((e - 0.5).abs() < 0.02, "ease-in-out(0.5) = {e}");
        // Validation in JSON
        Prete::lire(
            r#"{"sol":"aucun","objets":[{"forme":"boite","cles":[{"a":0,"position":[0,0,0]},{"a":1,"position":[1,0,0],"elan":"bezier(0.2,0.8,0.4,1)"}]}]}"#,
            2.,
        )
        .unwrap();
        Prete::lire(
            r#"{"sol":"aucun","objets":[{"forme":"boite","cles":[{"a":0,"position":[0,0,0]},{"a":1,"position":[1,0,0],"elan":"ressort"}]}]}"#,
            2.,
        )
        .unwrap();
        assert!(Prete::lire(
            r#"{"sol":"aucun","objets":[{"forme":"boite","cles":[{"a":0},{"a":1,"elan":"bezier(1,2)"}]}]}"#,
            2.
        )
        .is_err());
    }

    #[test]
    fn spin_accepts_scalar_y_and_three_axis_vector() {
        let p = Prete::lire(
            r#"{
                "sol": "aucun",
                "objets": [
                    {"forme": "boite", "toupie": 30},
                    {"forme": "sphere", "toupie": [10, 28, 12]}
                ],
                "nuees": [
                    {"genre": "points", "nombre": 10, "toupie": 15},
                    {"genre": "points", "nombre": 10, "toupie": [5, 20, -8]}
                ]
            }"#,
            2.,
        )
        .unwrap();
        assert_eq!(trois(&p.objets[0].toupie), vec3(0., 30., 0.));
        assert_eq!(trois(&p.objets[1].toupie), vec3(10., 28., 12.));
        let nuees = p.scene.nuees.as_deref().unwrap();
        assert_eq!(trois(&nuees[0].toupie), vec3(0., 15., 0.));
        assert_eq!(trois(&nuees[1].toupie), vec3(5., 20., -8.));
    }

    #[test]
    fn lumiere_suit_validates_target_and_contour_length() {
        Prete::lire(
            r#"{"sol":"aucun","objets":[{"nom":"torso","forme":"boite"}],"lumieres":[{"position":[0,1,0],"suit":"torso"}]}"#,
            2.,
        )
        .unwrap();
        assert!(Prete::lire(
            r#"{"sol":"aucun","lumieres":[{"position":[0,1,0],"suit":"missing"}]}"#,
            2.
        )
        .is_err());
        assert!(Prete::lire(
            r#"{"sol":"aucun","objets":[{"forme":"polygone","contour":[[0,0],[1,0]]}]}"#,
            2.
        )
        .is_err());
    }

    #[test]
    fn frustum_culling_handles_all_six_planes_and_boundaries() {
        // Camera at origin looking down -Z, vertical FOV 90 deg, aspect 1:1, near 1, far 10.
        let view = Mat4::look_at_rh(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        let proj = Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1.0, 1.0, 10.0);
        let planes = frustum_planes(proj * view);

        // Inside center
        assert!(is_sphere_in_frustum(&planes, vec3(0., 0., -5.), 0.5));

        // Completely outside each of the 6 planes (at z = -5, half-width = half-height = 5)
        assert!(!is_sphere_in_frustum(&planes, vec3(-7., 0., -5.), 0.5)); // left
        assert!(!is_sphere_in_frustum(&planes, vec3(7., 0., -5.), 0.5)); // right
        assert!(!is_sphere_in_frustum(&planes, vec3(0., -7., -5.), 0.5)); // bottom
        assert!(!is_sphere_in_frustum(&planes, vec3(0., 7., -5.), 0.5)); // top
        assert!(!is_sphere_in_frustum(&planes, vec3(0., 0., 0.2), 0.5)); // near
        assert!(!is_sphere_in_frustum(&planes, vec3(0., 0., -12.), 0.5)); // far

        // Intersecting boundaries must NEVER be culled
        assert!(is_sphere_in_frustum(&planes, vec3(-5.4, 0., -5.), 1.0)); // left
        assert!(is_sphere_in_frustum(&planes, vec3(5.4, 0., -5.), 1.0)); // right
        assert!(is_sphere_in_frustum(&planes, vec3(0., -5.4, -5.), 1.0)); // bottom
        assert!(is_sphere_in_frustum(&planes, vec3(0., 5.4, -5.), 1.0)); // top
        assert!(is_sphere_in_frustum(&planes, vec3(0., 0., -0.5), 1.0)); // near
        assert!(is_sphere_in_frustum(&planes, vec3(0., 0., -10.5), 1.0)); // far

        // Zero, negative, or non-finite radius (and non-finite center) must NEVER be culled
        let far_out = vec3(1000., 1000., 1000.);
        for r in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(
                is_sphere_in_frustum(&planes, far_out, r),
                "radius {r} must never be culled"
            );
        }
        assert!(is_sphere_in_frustum(&planes, vec3(f32::NAN, 0., -5.), 1.0));
    }

    #[test]
    fn object_ior_parses_and_remains_backwards_compatible() {
        let legacy = Prete::lire(
            r#"{"sol":"aucun","objets":[{"forme":"sphere","matiere":"verre"}]}"#,
            2.,
        )
        .unwrap();
        assert_eq!(legacy.objets[0].ior, None);

        let custom = Prete::lire(
            r#"{"sol":"aucun","objets":[{"forme":"sphere","matiere":"verre","ior":1.75}]}"#,
            2.,
        )
        .unwrap();
        assert_eq!(custom.objets[0].ior, Some(1.75));
    }

    #[test]
    fn group_draw_batches_preserves_order_and_reduces_draws() {
        assert!(group_draw_batches(&[]).is_empty());

        let k1 = DrawKey {
            mesh_id: 1,
            material_id: 10,
        };
        let k2 = DrawKey {
            mesh_id: 2,
            material_id: 10,
        };
        let k3 = DrawKey {
            mesh_id: 1,
            material_id: 20,
        };
        let items = [k2, k1, k2, k3, k1, k2];
        let batches = group_draw_batches(&items);

        // 6 draws reduced to 3 batches, preserving first-occurrence order: k2, k1, k3
        assert_eq!(batches.len(), 3);
        assert_eq!(batches[0].key, k2);
        assert_eq!(batches[0].instance_indices, vec![0, 2, 5]);
        assert_eq!(batches[0].instance_count(), 3);
        assert_eq!(batches[1].key, k1);
        assert_eq!(batches[1].instance_indices, vec![1, 4]);
        assert_eq!(batches[1].instance_count(), 2);
        assert_eq!(batches[2].key, k3);
        assert_eq!(batches[2].instance_indices, vec![3]);
        assert_eq!(batches[2].instance_count(), 1);
        let total: usize = batches.iter().map(DrawBatch::instance_count).sum();
        assert_eq!(total, items.len());
    }

    #[test]
    fn depth_matte_visible_respects_threshold_and_non_finite() {
        assert!(depth_matte_visible(100.0, None));
        assert!(depth_matte_visible(5.0, Some(10.0)));
        assert!(depth_matte_visible(10.0, Some(10.0)));
        assert!(!depth_matte_visible(10.01, Some(10.0)));
        assert!(depth_matte_visible(100.0, Some(f32::NAN)));
        assert!(depth_matte_visible(100.0, Some(f32::INFINITY)));
        assert!(depth_matte_visible(100.0, Some(f32::NEG_INFINITY)));
        assert!(depth_matte_visible(f32::NAN, Some(5.0)));
        assert!(depth_matte_visible(f32::INFINITY, Some(5.0)));
    }

    #[test]
    fn motion_blur_shutter_factor_clamps_and_handles_edge_cases() {
        assert_eq!(motion_blur_shutter_factor(0.0), 0.0);
        assert_eq!(motion_blur_shutter_factor(-45.0), 0.0);
        assert!((motion_blur_shutter_factor(90.0) - 0.25).abs() < 1e-6);
        assert!((motion_blur_shutter_factor(180.0) - 0.5).abs() < 1e-6);
        assert!((motion_blur_shutter_factor(360.0) - 1.0).abs() < 1e-6);
        assert_eq!(motion_blur_shutter_factor(720.0), 1.0);
        assert_eq!(motion_blur_shutter_factor(f32::NAN), 0.0);
        assert_eq!(motion_blur_shutter_factor(f32::INFINITY), 0.0);
        assert_eq!(motion_blur_shutter_factor(f32::NEG_INFINITY), 0.0);
    }

    #[test]
    fn mask_behind_and_shutter_angle_are_backwards_compatible() {
        let legacy = Prete::lire(r#"{"sol":"aucun","objets":[]}"#, 2.).unwrap();
        assert_eq!(legacy.scene.mask_behind, None);
        assert_eq!(legacy.scene.shutter_angle, None);
        assert_eq!(legacy.scene.motion_blur_factor(), 0.0);
        let serialized = serde_json::to_string(&legacy.scene).unwrap();
        assert!(!serialized.contains("mask_behind"));
        assert!(!serialized.contains("shutter_angle"));

        let legacy_blur =
            Prete::lire(r#"{"sol":"aucun","flou_mouvement":0.4,"objets":[]}"#, 2.).unwrap();
        assert!((legacy_blur.scene.motion_blur_factor() - 0.4).abs() < 1e-6);

        let with_scene_params = Prete::lire(
            r#"{"sol":"aucun","mask_behind":4.5,"shutter_angle":180.0,"objets":[]}"#,
            2.,
        )
        .unwrap();
        assert_eq!(with_scene_params.scene.mask_behind, Some(4.5));
        assert_eq!(with_scene_params.scene.shutter_angle, Some(180.0));
        assert!((with_scene_params.scene.motion_blur_factor() - 0.5).abs() < 1e-6);

        let with_cam_shutter = Prete::lire(
            r#"{"sol":"aucun","vue":{"position":[0,1,5],"shutter_angle":90.0},"objets":[]}"#,
            2.,
        )
        .unwrap();
        assert_eq!(
            with_cam_shutter
                .scene
                .vue
                .as_ref()
                .and_then(|v| v.shutter_angle),
            Some(90.0)
        );
        assert!((with_cam_shutter.scene.motion_blur_factor() - 0.25).abs() < 1e-6);
    }
}
