//! Les nuées : des milliers de points, des traits qui se tracent, un voile. Leur forme est un nom, une image, ou une fonction écrite à la main.
use crate::matiere::couleur;
use crate::scene::{elan, trois, Nuee, UnOu};
use glam::{vec3, EulerRot, Mat4, Quat, Vec3};
use wgpu::naga;

pub const GENRES: &[&str] = &["points", "traits", "voile", "plaque"];
/// Ce qui est gravé sur une plaque de verre.
pub const MOTIFS: &[&str] = &["grille", "cercles", "rayons", "points", "uni"];
pub const FORMES: &[&str] = &[
    "sphere", "anneau", "helice", "plan", "vague", "galaxie", "tunnel", "nuage", "cube", "meduse",
    "flux", "circuit", "ruban",
];
pub const MAX_INCLUDE_DEPTH: usize = 4;
pub const MAX_POINTS: u64 = 1_000_000;
pub const MAX_TRAITS_SEGMENTS: u64 = 2_000_000;
pub const MAX_FIL: u64 = 1000;
pub const MAX_VOILE_COUNT: u64 = 1000;
pub const MAX_PLAQUE_COUNT: u32 = 60;
pub const MAX_PLAQUE_SLOTS: usize = 4;
pub const MAX_PARAMS: usize = 16;

fn parse_include_line(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix("//")?.trim_start();
    let rest = rest.strip_prefix("@include")?.trim_start();
    let (quote, rest) = if let Some(r) = rest.strip_prefix('"') {
        ('"', r)
    } else {
        let r = rest.strip_prefix('\'')?;
        ('\'', r)
    };
    let end = rest.find(quote)?;
    let path = &rest[..end];
    if rest[end + 1..].trim().is_empty() && !path.is_empty() {
        Some(path)
    } else {
        None
    }
}

/// Resolves `// @include "./file.wgsl"` directives relative to `dossier`.
/// Rejects absolute paths, `..` components, or paths escaping `dossier`, up to depth 4.
pub fn resoudre_includes(code: &str, dossier: &std::path::Path) -> Result<String, String> {
    resoudre_includes_rec(code, dossier, 0)
}

fn resoudre_includes_rec(
    code: &str,
    dossier: &std::path::Path,
    depth: usize,
) -> Result<String, String> {
    let mut out = String::with_capacity(code.len());
    for line in code.lines() {
        if let Some(rel) = parse_include_line(line) {
            if depth >= MAX_INCLUDE_DEPTH {
                return Err(format!(
                    "@include « {rel} » : profondeur maximale ({MAX_INCLUDE_DEPTH}) dépassée"
                ));
            }
            let p = std::path::Path::new(rel);
            if p.is_absolute()
                || p.components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                return Err(format!(
                    "@include « {rel} » : chemin refusé (doit rester dans le dossier de la scène)"
                ));
            }
            let base = dossier
                .canonicalize()
                .map_err(|e| format!("dossier « {} » : {e}", dossier.display()))?;
            let cible = dossier
                .join(p)
                .canonicalize()
                .map_err(|e| format!("@include « {rel} » : {e}"))?;
            if !cible.starts_with(&base) {
                return Err(format!(
                    "@include « {rel} » : chemin hors du dossier de la scène"
                ));
            }
            let contenu =
                std::fs::read_to_string(&cible).map_err(|e| format!("@include « {rel} » : {e}"))?;
            out.push_str(&resoudre_includes_rec(&contenu, dossier, depth + 1)?);
            out.push('\n');
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok(out)
}

impl Nuee {
    pub fn genre(&self) -> &str {
        self.genre.as_deref().unwrap_or("points")
    }
    /// Ses formes, dans l'ordre où « cles » les nomme.
    pub fn formes(&self) -> Vec<String> {
        match (&self.forme, &self.code, &self.image) {
            (Some(f), _, _) => f.tous(),
            (_, Some(_), _) => vec!["code".into()],
            (_, _, Some(_)) => vec!["image".into()],
            _ => vec!["sphere".into()],
        }
    }
    pub fn nombre(&self) -> u32 {
        self.nombre.unwrap_or(match self.genre() {
            "points" => 20000,
            "traits" => 400,
            "plaque" => 1,
            _ => 97,
        })
    }
    pub fn fil(&self) -> u32 {
        self.fil
            .unwrap_or(if self.genre() == "voile" { 160 } else { 64 })
    }
    /// Combien de fois la nuée se couvre elle-même. Divisé par cela, l'éclat ne dépend plus du nombre : 1 se lit bien partout.
    pub fn masse(&self, taille: f32) -> f32 {
        match self.genre() {
            "points" => {
                let n = self.nombre() as f32;
                let base = 0.7 + n * taille * taille * 0.9;
                if self.nombre() > 50_000 {
                    base * (n / 50_000.0).sqrt()
                } else {
                    base
                }
            }
            "traits" => 0.8 + self.nombre() as f32 * taille * 0.35,
            _ => 1.,
        }
    }
    pub fn motifs(&self) -> Vec<String> {
        self.motif.as_ref().map_or(vec!["uni".into()], |m| m.tous())
    }
    pub fn trous(&self) -> Vec<f32> {
        self.trou.as_ref().map_or(vec![0.], |t| t.tous())
    }
    /// Une liste courte, répétée d'une plaque à l'autre.
    pub fn par_plaque(l: &[f32]) -> glam::Vec4 {
        let lu = |k: usize| l.get(k % l.len().max(1)).copied().unwrap_or(0.);
        match l.len() {
            3 => glam::vec4(lu(0), lu(1), lu(2), -1.),
            _ => glam::vec4(lu(0), lu(1), lu(2), lu(3)),
        }
    }
    pub fn plein(&self) -> bool {
        self.genre() == "voile" && self.opaque.unwrap_or(0.) >= 0.99
    }

    /// Le programme de la carte pour cette nuée. Le même texte donne le même programme.
    pub fn programme(&self) -> String {
        let code = self.code.as_deref().unwrap_or("");
        let has_shape = code.contains("fn shape(");
        let has_forme = code.contains("fn forme(");
        let code_fn = if has_shape { "shape" } else { "forme" };
        let cas: String = self
            .formes()
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let appel = match f.as_str() {
                    "code" => format!("{code_fn}(k, s, t)"),
                    "image" => "f_image(id)".into(),
                    f => format!("f_{f}(k, s, t)"),
                };
                format!("case {i}: {{ return {appel}; }} ")
            })
            .collect();
        // Sans « eclaire » / « shade » / « light », chaque trait garde la couleur et l'éclat de la nuée.
        let eclaire = if code.contains("fn eclaire(") {
            ""
        } else if code.contains("fn shade(") {
            "fn eclaire(k: f32, s: f32, t: f32) -> vec2f { return shade(k, s, t); }"
        } else if code.contains("fn light(") {
            "fn eclaire(k: f32, s: f32, t: f32) -> vec2f { return light(k, s, t); }"
        } else {
            "fn eclaire(k: f32, s: f32, t: f32) -> vec2f { return vec2f(-1., 1.); }"
        };
        let _ = has_forme;
        format!(
            "{}{}\n{}\n{eclaire}\nfn choisie(i: i32, id: u32, k: f32, s: f32, t: f32) -> vec3f {{ switch i {{ {cas}default: {{ return vec3f(0.); }} }} }}\n{}",
            include_str!("shaders/commun.wgsl"),
            include_str!("shaders/nuee.wgsl"),
            code,
            include_str!("shaders/nuee-dessin.wgsl")
        )
    }

    pub fn verifie(&self) -> Result<(), String> {
        let choix = |quoi: &str, nom: &str, liste: &[&str]| {
            if liste.contains(&nom) {
                Ok(())
            } else {
                Err(format!(
                    "{quoi} : « {nom} » n'existe pas. Choix : {}",
                    liste.join(", ")
                ))
            }
        };
        choix("genre", self.genre(), GENRES)?;
        let formes = self.formes();
        for f in &formes {
            match f.as_str() {
                "code" if self.code.is_none() => {
                    return Err("la forme « code » a besoin de « code »".into())
                }
                "image" if self.image.is_none() => {
                    return Err("la forme « image » a besoin de « image »".into())
                }
                "image" if self.genre() != "points" => {
                    return Err("une image se dessine en « points », pas autrement".into())
                }
                "code" | "image" => {}
                f => choix("forme", f, &[FORMES, &["code", "image"]].concat())?,
            }
        }
        if self.genre() == "plaque" {
            for m in self.motifs() {
                choix("motif", &m, MOTIFS)?;
            }
            if self.motifs().len() > MAX_PLAQUE_SLOTS
                || self.trous().len() > MAX_PLAQUE_SLOTS
                || self.nombre() > MAX_PLAQUE_COUNT
            {
                return Err(
                    "une pile de plaques : 60 au plus, avec 4 motifs et 4 trous qui se répètent"
                        .into(),
                );
            }
        }
        let (n, fil) = (self.nombre() as u64, self.fil() as u64);
        let trop = match self.genre() {
            "plaque" => false,
            "points" => n > MAX_POINTS,
            "traits" => n * fil > MAX_TRAITS_SEGMENTS || fil > MAX_FIL,
            _ => n > MAX_VOILE_COUNT || fil > MAX_FIL,
        };
        if trop || (n < 2 && self.genre() != "plaque") || n < 1 || fil < 2 {
            return Err("« nombre » : un million de points au plus ; pour des traits, nombre × fil jusqu'à deux millions ; pour un voile, 1000 au plus".into());
        }
        for c in self.couleur.iter().flat_map(|c| c.tous()) {
            couleur(&c)?;
        }
        let mut avant = f32::MIN;
        for c in self.cles.iter().flatten() {
            let a = c.a.ok_or(
                "chaque élément de « cles » a besoin de « a », la seconde où il est atteint",
            )?;
            if a <= avant {
                return Err("« cles » se suit dans l'ordre du temps".into());
            }
            avant = a;
            if let Some(e) = &c.elan {
                if !crate::scene::elan_valide(e) {
                    return Err(format!(
                        "elan : « {e} » n'existe pas. Choix : doux, droit, rebond, lance, ressort, bezier(x1,y1,x2,y2)"
                    ));
                }
            }
            if let Some(f) = &c.forme {
                if !formes.contains(f) {
                    return Err(format!("cles : « {f} » n'est pas dans « forme » de cette nuée ({}). Écris « forme » avec toutes ses formes, dans l'ordre", formes.join(", ")));
                }
            }
        }
        if let Some(code) = &self.code {
            // Le programme tout prêt est juste : une faute ne peut venir que de la main.
            if !code.contains("fn shape(") && !code.contains("fn forme(") {
                return Err(
                    "« code » : il faut une fonction « fn shape(k: f32, s: f32, t: f32) -> vec3f » (ou « fn forme »)"
                        .into(),
                );
            }
            let p = self.programme();
            let dit = |e: String| {
                format!(
                    "« code » ne se lit pas : {}",
                    e.lines().take(8).collect::<Vec<_>>().join("\n")
                )
            };
            let m = naga::front::wgsl::parse_str(&p).map_err(|e| dit(e.emit_to_string(&p)))?;
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&m)
            .map_err(|e| dit(e.emit_to_string(&p)))?;
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn etat(&self, t: f32) -> Etat {
        self.etat_a(t, t)
    }

    pub fn etat_a(&self, t_vis: f32, t_anim: f32) -> Etat {
        let t = t_anim;
        let cles = self.cles.as_deref().unwrap_or(&[]);
        // Une valeur suit ses clés à elle ; avant la première, elle part de celle de la nuée.
        let suit = |base: Vec3, lit: &dyn Fn(&crate::scene::CleNuee) -> Option<Vec3>| -> Vec3 {
            let mut avant = (0f32, base);
            for c in cles {
                let Some(v) = lit(c) else { continue };
                let a = c.a.unwrap_or(0.);
                if t < a {
                    let k = ((t - avant.0) / (a - avant.0).max(1e-4)).clamp(0., 1.);
                    return avant.1.lerp(v, elan(c.elan.as_deref(), k));
                }
                avant = (a, v);
            }
            avant.1
        };
        let un = |base: f32, lit: &dyn Fn(&crate::scene::CleNuee) -> Option<f32>| {
            suit(Vec3::splat(base), &|c| lit(c).map(Vec3::splat)).x
        };
        let formes = self.formes();
        let no = |f: &str| formes.iter().position(|x| x == f).unwrap_or(0) as f32;
        let mut forme = (0., 0., 0.);
        let mut avant = 0f32;
        for c in cles {
            let Some(f) = &c.forme else { continue };
            let a = c.a.unwrap_or(0.);
            if t < a {
                forme.1 = no(f);
                forme.2 = if forme.0 == forme.1 {
                    0.
                } else {
                    ((t - avant) / (a - avant).max(1e-4)).clamp(0., 1.)
                };
                break;
            }
            forme = (no(f), no(f), 0.);
            avant = a;
        }
        let mut tour = suit(trois(&self.tourne), &|c| {
            c.tourne.as_ref().map(|_| trois(&c.tourne))
        });
        tour.y += self.toupie.unwrap_or(0.) * t;
        let place = suit(Vec3::from(self.position.unwrap_or_default()), &|c| {
            c.position.map(Vec3::from)
        });
        let gros = un(self.grandeur.unwrap_or(1.), &|c| c.grandeur);
        let q = Quat::from_euler(
            EulerRot::YXZ,
            tour.y.to_radians(),
            tour.x.to_radians(),
            tour.z.to_radians(),
        );
        let la = t_vis >= self.de.unwrap_or(-1.) && t_vis <= self.a.unwrap_or(f32::MAX);
        Etat {
            monde: Mat4::from_scale_rotation_translation(Vec3::splat(gros), q, place),
            forme,
            eclat: if la {
                un(self.eclat.unwrap_or(1.), &|c| c.eclat)
            } else {
                0.
            },
            taille: un(
                self.taille.unwrap_or(match self.genre() {
                    "points" => 0.008,
                    _ => 0.006,
                }),
                &|c| c.taille,
            ),
            desordre: un(self.desordre.unwrap_or(0.), &|c| c.desordre),
            souffle: un(self.souffle.unwrap_or(0.), &|c| c.souffle),
            trace: un(self.trace.unwrap_or(1.), &|c| c.trace),
            ecart: un(self.ecart.unwrap_or(0.4), &|c| c.ecart),
            balai: un(self.balai.unwrap_or(-9.), &|c| c.balai),
        }
    }

    pub fn couleurs(&self) -> Result<[Vec3; 2], String> {
        let c = match &self.couleur {
            Some(UnOu::Un(c)) => vec![c.clone()],
            Some(UnOu::Plusieurs(l)) if !l.is_empty() => l.clone(),
            _ => vec!["#ffffff".into()],
        };
        Ok([couleur(&c[0])?, couleur(c.get(1).unwrap_or(&c[0]))?])
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Etat {
    pub monde: Mat4,
    /// D'où, vers où, et où il en est du passage.
    pub forme: (f32, f32, f32),
    pub eclat: f32,
    pub taille: f32,
    pub desordre: f32,
    pub souffle: f32,
    pub trace: f32,
    /// D'une plaque à la suivante, et où passe la lumière qui les balaie.
    pub ecart: f32,
    pub balai: f32,
}

/// Les points clairs d'une image, rangés du haut vers le bas : un mot blanc sur noir, un logo, une silhouette.
pub fn points_d_image(i: &crate::modele::Image, nombre: u32) -> Result<Vec<[f32; 4]>, String> {
    let (l, h) = (i.l as f32, i.h as f32);
    let clairs: Vec<u32> = (0..i.l * i.h)
        .filter(|k| {
            let p = &i.rgba[*k as usize * 4..][..4];
            (p[0] as u32 + p[1] as u32 + p[2] as u32) * p[3] as u32 > 3 * 115 * 255
        })
        .collect();
    if clairs.is_empty() {
        return Err(
            "l'image n'a rien de clair : il faut du clair sur du noir ou du transparent".into(),
        );
    }
    let hasard = crate::formes::hasard;
    Ok((0..nombre)
        .map(|n| {
            let k = clairs
                [((n as f32 + 0.5) / nombre as f32 * clairs.len() as f32) as usize % clairs.len()];
            let (x, y) = (
                (k % i.l) as f32 + hasard(n as f32 * 0.37),
                (k / i.l) as f32 + hasard(n as f32 * 0.73 + 5.),
            );
            let p = vec3((x - l / 2.) / (h / 2.), (h / 2. - y) / (h / 2.), 0.);
            p.extend(0.).into()
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use crate::scene::Prete;

    #[test]
    fn chaque_forme_donne_un_programme_juste() {
        let liste = super::FORMES.join("\",\"");
        for genre in super::GENRES {
            // « code » présent : le programme entier est relu, formes toutes prêtes comprises.
            let r = Prete::lire(
                &format!(
                    r#"{{"lieu":"vide","nuees":[{{"genre":"{genre}","nombre":60,"forme":["{liste}","code"],"code":"fn forme(k: f32, s: f32, t: f32) -> vec3f {{ return vec3f(k, s, sin(t)); }}"}}]}}"#
                ),
                3.,
            );
            if let Err(e) = r {
                panic!("{genre} : {e}");
            }
        }
    }
    #[test]
    fn une_faute_est_dite_avec_ses_mots() {
        let faux = |j: &str| {
            Prete::lire(&format!(r#"{{"nuees":[{j}]}}"#), 3.)
                .err()
                .unwrap_or_else(|| panic!("accepté à tort : {j}"))
        };
        assert!(faux(r#"{"forme":"licorne"}"#).contains("meduse"));
        assert!(faux(r#"{"forme":"licorne"}"#).contains("nuees[0]"));
        assert!(faux(r#"{"forme":"sphere","cles":[{"a":1,"forme":"cube"}]}"#).contains("sphere"));
        assert!(faux(r#"{"genre":"traits","image":"a.png"}"#).contains("points"));
        assert!(
            faux(r#"{"code":"fn forme(k: f32, s: f32, t: f32) -> vec3f { return k; }"}"#)
                .contains("code")
        );
        assert!(faux(r#"{"code":"fn autre() {}"}"#).contains("fn forme"));
    }
    #[test]
    fn une_nuee_suit_ses_cles() {
        let p = Prete::lire(r#"{"nuees":[{"forme":["sphere","meduse"],"desordre":2,"cles":[{"a":1,"forme":"sphere"},{"a":2,"desordre":0,"elan":"droit"},{"a":3,"forme":"meduse"}]}]}"#, 5.).unwrap();
        let n = &p.scene.nuees.as_ref().unwrap()[0];
        assert_eq!(n.etat(1.).desordre, 1.);
        assert_eq!(n.etat(4.).desordre, 0.);
        assert_eq!(n.etat(1.).forme, (0., 1., 0.));
        assert_eq!(n.etat(2.).forme, (0., 1., 0.5));
        assert_eq!(n.etat(3.5).forme, (1., 1., 0.));
    }

    #[test]
    fn une_pile_de_plaques_s_ouvre_et_dit_ses_fautes() {
        let lu = |n: &str| Prete::lire(&format!(r#"{{"lieu":"vide","nuees":[{n}]}}"#), 5.);
        let p = lu(r#"{"genre":"plaque","nombre":3,"motif":["grille","points"],"trou":0.5,"cles":[{"a":0,"ecart":0.2},{"a":2,"ecart":1}]}"#).unwrap();
        let n = &p.scene.nuees.as_ref().unwrap()[0];
        assert_eq!((p.etat(n, 0.).ecart, p.etat(n, 3.).ecart), (0.2, 1.));
        assert_eq!(
            crate::scene::Nuee::par_plaque(&n.trous()),
            glam::Vec4::splat(0.5)
        );
        let faute = lu(r#"{"genre":"plaque","motif":"losange"}"#).err().unwrap();
        assert!(faute.contains("losange") && faute.contains("cercles"));
        // La couleur et l'éclat de chaque trait, écrits à la main.
        lu(r#"{"genre":"traits","egal":1,"code":"fn forme(k: f32, s: f32, t: f32) -> vec3f { return vec3f(k, s, 0.); }\nfn eclaire(k: f32, s: f32, t: f32) -> vec2f { return vec2f(k, s); }"}"#).unwrap();
    }

    #[test]
    fn params_et_donnees_valident_en_wgsl() {
        Prete::lire(
            r#"{"lieu":"vide","nuees":[{"genre":"traits","nombre":16,"params":[1.0,2.5,0.3,4.0],"donnees":[0,0,0,1,1,0,0,1],"code":"fn forme(k: f32, s: f32, t: f32) -> vec3f { let p = lus[u32(s) % max(u32(U.d.x), 1u)].xyz; return p * param(0u) + vec3f(param(1u), param(2u), sin(t * param(3u))); }"}]}"#,
            3.,
        )
        .unwrap();
    }

    #[test]
    fn includes_wgsl_sont_resolus_et_securises() {
        let dir = std::env::temp_dir().join(format!("ms_scene_inc_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("common.wgsl"),
            "fn helper(x: f32) -> f32 { return x * 2.; }",
        )
        .unwrap();
        std::fs::write(
            dir.join("d1.wgsl"),
            "// @include './d2.wgsl'\nfn f1() -> f32 { return 1.; }",
        )
        .unwrap();
        std::fs::write(
            dir.join("d2.wgsl"),
            "// @include './d3.wgsl'\nfn f2() -> f32 { return 2.; }",
        )
        .unwrap();
        std::fs::write(
            dir.join("d3.wgsl"),
            "// @include './d4.wgsl'\nfn f3() -> f32 { return 3.; }",
        )
        .unwrap();
        std::fs::write(
            dir.join("d4.wgsl"),
            "// @include './d5.wgsl'\nfn f4() -> f32 { return 4.; }",
        )
        .unwrap();
        std::fs::write(dir.join("d5.wgsl"), "fn f5() -> f32 { return 5.; }").unwrap();

        let expanded = super::resoudre_includes(
            "// @include \"./common.wgsl\"\nfn forme(k: f32, s: f32, t: f32) -> vec3f { return vec3f(helper(k), s, t); }",
            &dir,
        )
        .unwrap();
        assert!(expanded.contains("fn helper("));
        assert!(super::resoudre_includes("// @include \"../secret.wgsl\"", &dir).is_err());
        assert!(super::resoudre_includes("// @include \"/etc/passwd\"", &dir).is_err());
        assert!(super::resoudre_includes("// @include \"./d1.wgsl\"", &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
