//! D'un objet écrit en JSON à des exemplaires posés dans le monde.
use super::*;

impl Atelier {
    pub(super) fn objet(
        c: &mut Carte,
        o: &Objet,
        no: usize,
        dossier: &Path,
        range: &mut dyn FnMut(Matiere) -> Result<u32, String>,
        images: &mut Vec<wgpu::BindGroup>,
        lots: &mut Vec<Lot>,
    ) -> Result<(), String> {
        let max = c.niveau.image;
        let dites = o.matiere.as_ref().map(|m| m.tous()).unwrap_or_default();
        let couleurs = o.couleur.as_ref().map(|m| m.tous()).unwrap_or_default();
        let regle = |k: usize, base: Matiere| -> Result<Matiere, String> {
            let mut m = dites.get(k).map(Matiere::dite).transpose()?.unwrap_or(base);
            if let Some(c) = couleurs.get(k) {
                m.teinte(couleur(c)?);
            }
            if let Some(l) = o.lueur {
                m.c[3] = l.clamp(0., 50.);
            }
            if let Some(ior) = o.ior {
                if m.verre() {
                    m.d[2] = crate::matiere::clamp_ior(ior);
                }
            }
            Ok(m)
        };
        if let Some(f) = &o.fichier {
            for (k, m) in modele::modele(&dossier.join(f))?.into_iter().enumerate() {
                let image = match &m.image {
                    Some(i) => {
                        images.push(c.image(i));
                        images.len() - 1
                    }
                    None => 0,
                };
                let mat_val = regle(k, m.matiere)?;
                let verre = mat_val.verre();
                let mat = range(mat_val)?;
                let maille = c.maille(&format!("{} {k}", dossier.join(f).display()), || m.maille);
                lots.push(Lot {
                    grosseur: grosseur(o, Vec3::ONE, true),
                    maille,
                    image,
                    mats: [mat; 4],
                    objet: Some((no, 0, 1)),
                    fixes: None,
                    porte_ombre: !verre,
                    eau: false,
                    mince: true,
                    verre,
                });
            }
            return Ok(());
        }
        let formes = o.forme.as_ref().map(|f| f.tous()).unwrap_or_default();
        let (mut image, mut rapport) = (0, 1.);
        if let Some(f) = &o.image {
            let i = modele::image(&dossier.join(f), max)?;
            rapport = i.l as f32 / i.h as f32;
            images.push(c.image(&i));
            image = images.len() - 1;
        }
        for (k, nom) in formes.iter().enumerate() {
            let cotes = match &o.taille {
                Some(UnOu::Plusieurs(v)) => Some(Vec3::from(*v)),
                Some(UnOu::Un(h)) if nom == "ecran" => Some(vec3(h * rapport, *h, 0.045 * h)),
                _ => None,
            };
            if matches!(nom.as_str(), "photo" | "ecran") && image == 0 {
                return Err(format!("« {nom} » a besoin de « image »"));
            }
            // Une boîte garde des arêtes fines à toute taille : elle est faite à ses vraies mesures.
            let mesure = matches!(nom.as_str(), "boite" | "mur" | "ecran") && cotes.is_some();
            let propre = o.profil.as_deref().filter(|_| nom == "profil");
            let poly = o.contour.as_deref().filter(|_| nom == "polygone");
            let cle = if let Some(p) = propre {
                format!("profil {p:?} {:?} {:?}", o.carre, o.arrondi)
            } else if let Some(c) = poly {
                format!("polygone {c:?} {:?} {:?}", o.trous, o.plan)
            } else if mesure {
                format!("{nom} {:?} {:?}", cotes.unwrap(), o.arrondi)
            } else {
                nom.clone()
            };
            let maille = c.maille(&cle, || {
                if let Some(p) = propre {
                    return formes::profil(
                        p,
                        o.carre.unwrap_or(0.).clamp(0., 1.),
                        o.arrondi.unwrap_or(0.01).max(0.),
                    );
                }
                if let Some(c) = poly {
                    return formes::polygone_avec_options(
                        c,
                        o.trous.as_deref().unwrap_or(&[]),
                        o.plan.as_deref().unwrap_or("xz"),
                    );
                }
                formes::forme_avec_arrondi(nom, cotes.filter(|_| mesure), o.arrondi)
                    .expect("forme vérifiée")
            });
            let mut mats = [0; 4];
            let par_defaut = FORMES
                .iter()
                .find(|f| f.0 == nom)
                .expect("forme vérifiée")
                .2;
            let mut verre = false;
            for (j, base) in par_defaut.iter().enumerate() {
                let m = regle(j, Matiere::nommee(base).expect("matière connue"))?;
                verre |= m.verre();
                mats[j] = range(m)?;
            }
            let g = if mesure || propre.is_some() && o.taille.is_none() {
                Vec3::ONE
            } else if nom == "photo" {
                let h = match &o.taille {
                    Some(UnOu::Un(h)) => *h,
                    Some(UnOu::Plusieurs(v)) => v[1],
                    None => 1.,
                };
                vec3(h * rapport, h, 1.)
            } else {
                grosseur(o, maille.haut, false)
            };
            lots.push(Lot {
                maille,
                image,
                mats,
                objet: Some((no, k, formes.len())),
                grosseur: g,
                fixes: None,
                porte_ombre: nom != "herbe" && nom != "feu" && !verre,
                verre,
                eau: false,
                mince: matches!(
                    nom.as_str(),
                    "photo" | "profil" | "palmier" | "sapin" | "herbe" | "bateau" | "feu" | "vase"
                ),
            });
        }
        Ok(())
    }
}

/// Which lots can share one draw order: same mesh, same picture, same way of being drawn. Glass keeps its order.
pub(super) fn groupes(lots: &[Lot]) -> Vec<Vec<usize>> {
    let cle = |l: &Lot| {
        (
            std::rc::Rc::as_ptr(&l.maille),
            l.image,
            l.porte_ombre,
            l.eau,
            l.mince,
            l.objet.is_some(),
        )
    };
    let mut rangs = HashMap::new();
    let mut tous: Vec<Vec<usize>> = vec![];
    for (k, l) in lots.iter().enumerate() {
        if !l.verre {
            let r = *rangs.entry(cle(l)).or_insert(tous.len());
            if r < tous.len() {
                tous[r].push(k);
                continue;
            }
        }
        tous.push(vec![k]);
    }
    tous
}

pub(super) fn exemplaire(m: glam::Affine3A, g: Vec3, mats: [u32; 4], hasard: f32) -> Exemplaire {
    let m = Mat4::from(m) * Mat4::from_scale(g);
    let e = vec3(
        m.x_axis.truncate().length(),
        m.y_axis.truncate().length(),
        m.z_axis.truncate().length(),
    );
    Exemplaire {
        m: [m.row(0).into(), m.row(1).into(), m.row(2).into()],
        mats,
        ech: e.extend(hasard).into(),
    }
}
pub(super) fn exemplaire_decale(
    m: glam::Affine3A,
    g: Vec3,
    shift: Vec3,
    mats: [u32; 4],
    hasard: f32,
) -> Exemplaire {
    let m = Mat4::from(m) * Mat4::from_scale(g) * Mat4::from_translation(shift);
    let e = vec3(
        m.x_axis.truncate().length(),
        m.y_axis.truncate().length(),
        m.z_axis.truncate().length(),
    );
    Exemplaire {
        m: [m.row(0).into(), m.row(1).into(), m.row(2).into()],
        mats,
        ech: e.extend(hasard).into(),
    }
}
pub(super) fn places(
    p: &Prete,
    o: &Objet,
    lot: &Lot,
    forme: usize,
    sur: usize,
    t: f32,
) -> Vec<(Exemplaire, Vec3, f32)> {
    let shift = if let Some(pv) = o.pivot {
        -Vec3::from(pv)
    } else if o.pose == Some(false) || o.ancre.as_deref() == Some("centre") {
        vec3(0., -lot.maille.centre.y, 0.)
    } else {
        Vec3::ZERO
    };
    p.places(o, t)
        .into_iter()
        .filter(|q| sur < 2 || q.no * 7 % 11 % sur == forme)
        .map(|q| {
            let e = exemplaire_decale(q.m, lot.grosseur, shift, lot.mats, q.hasard);
            let m =
                Mat4::from(q.m) * Mat4::from_scale(lot.grosseur) * Mat4::from_translation(shift);
            (
                e,
                m.transform_point3(lot.maille.centre),
                lot.maille.rayon * e.ech[0].max(e.ech[1]).max(e.ech[2]),
            )
        })
        .collect()
}
/// De combien grossir une forme pour lui donner la taille demandée, en mètres.
pub(super) fn grosseur(o: &Objet, haut: Vec3, un: bool) -> Vec3 {
    let haut = if un {
        Vec3::ONE
    } else {
        haut.max(Vec3::splat(1e-3))
    };
    match &o.taille {
        Some(UnOu::Un(h)) => Vec3::splat(h / haut.y),
        Some(UnOu::Plusieurs(v)) => Vec3::from(*v) / haut,
        None => Vec3::splat(1. / if haut.y > 1.3 { 1. } else { haut.y }),
    }
}

/// Le fond de studio : un sol qui remonte en arrondi, sans ligne d'horizon.
pub(super) fn cyclo() -> Maille {
    let mut m = Maille::default();
    let (l, avant, arriere, r, haut) = (120., 60., -4., 5., 60.);
    let mut prof: Vec<(f32, f32, Vec3)> = vec![(avant, 0., Vec3::Y), (arriere, 0., Vec3::Y)];
    prof.extend(
        (1..=24)
            .map(|k| (k as f32 / 24. * std::f32::consts::FRAC_PI_2).sin_cos())
            .map(|(s, c)| (arriere - r * s, r - r * c, vec3(0., c, s))),
    );
    prof.push((arriere - r, haut, Vec3::Z));
    for (z, y, n) in &prof {
        for x in [-l, l] {
            m.sommet(vec3(x, *y, *z), *n, Vec2::ZERO, 0);
        }
    }
    for k in 0..prof.len() as u32 - 1 {
        let a = k * 2;
        m.i.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
    }
    m
}

/// Neige, poussière, braises, pluie : combien de grains, et comment ils tombent.
pub(super) fn atmosphere(p: &Prete) -> (Matiere, u32) {
    let (genre, force, boite, vit, erre, taille, n) = match p.scene.atmosphere.as_deref() {
        Some("neige") => (
            0.,
            0.9,
            [26., 14., 26.],
            [0.25, -1.1, 0.1],
            0.35,
            0.028,
            5000,
        ),
        Some("poussiere") => (
            1.,
            0.16,
            [16., 8., 16.],
            [0.12, 0.02, 0.05],
            0.4,
            0.010,
            900,
        ),
        Some("braises") => (2., 0.95, [14., 9., 14.], [0.15, 0.85, 0.], 0.5, 0.012, 700),
        Some("pluie") => (3., 0.16, [22., 14., 22.], [0.7, -11., 0.], 0., 0.006, 6000),
        _ => return (bytemuck::Zeroable::zeroed(), 0),
    };
    let o: Oeil = p.oeil(0.);
    let d = (o.ta - o.ro).normalize_or(Vec3::NEG_Z);
    (
        Matiere {
            a: [force, 0., 0., genre],
            b: [boite[0], boite[1], boite[2], 0.],
            c: [vit[0], vit[1], vit[2], erre],
            d: [d.x, 0., d.z, taille],
        },
        n,
    )
}
