//! Une image, étape par étape.
use super::*;

/// Ce qu'il faut savoir pour dessiner une image : qui est vu, par qui, à quel instant.
pub(super) struct Tirage<'a> {
    a: &'a Atelier,
    c: &'a Carte,
    t: f32,
    /// La k-ième part d'une image floue, sur n.
    part: (u32, u32),
    vus: Tranches,
    devant: Tranches,
    verre_trie: Tranches,
    reflets: Tranches,
    ombres: Vec<Tranches>,
    faces: Vec<Tranches>,
}
impl Tirage<'_> {
    fn trace(&self, q: &mut wgpu::RenderPass, tr: &Tranches, images: bool) {
        q.set_vertex_buffer(1, self.a.copies.slice(..));
        for (k, r) in tr {
            let lot = &self.a.lots[*k];
            if images {
                q.set_bind_group(1, &self.a.images[lot.image], &[]);
            }
            q.set_vertex_buffer(0, lot.maille.s.slice(..));
            q.set_index_buffer(lot.maille.i.slice(..), wgpu::IndexFormat::Uint32);
            q.draw_indexed(0..lot.maille.n, 0, r.clone());
        }
    }
    fn garde(&self, tr: &Tranches, f: impl Fn(&Lot) -> bool) -> Tranches {
        tr.iter()
            .filter(|(l, _)| f(&self.a.lots[*l]))
            .cloned()
            .collect()
    }
    fn nuees(&self) -> impl Iterator<Item = (&NueeGpu, &Nuee)> {
        self.a
            .nuees
            .iter()
            .zip(self.a.p.scene.nuees.iter().flatten())
    }
}

/// Une étape de l'image. Un nouvel effet est une nouvelle étape, ajoutée à `ETAPES` : les autres ne changent pas.
trait Etape: Sync {
    fn nom(&self) -> &'static str;
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder);
    fn quand(&self) -> Quand {
        Quand::Toujours
    }
}
/// Une image floue est la moyenne de plusieurs parts : tout n'a pas besoin d'être refait à chacune.
#[derive(Clone, Copy, PartialEq)]
enum Quand {
    Toujours,
    /// Ce qui ne change presque pas pendant une pose : les ombres, les creux.
    PremierePart,
    /// Une fois toutes les parts mêlées.
    DernierePart,
}
impl Quand {
    fn maintenant(self, (k, n): (u32, u32)) -> bool {
        match self {
            Quand::Toujours => true,
            Quand::PremierePart => k == 0,
            Quand::DernierePart => k + 1 == n,
        }
    }
}
const ETAPES: &[&dyn Etape] = &[
    &Ombres, &Reflet, &Creux, &Places, &Objets, &Points, &Melange, &Halo, &Finition,
];

struct Ombres;
impl Etape for Ombres {
    fn nom(&self) -> &'static str {
        "ombres"
    }
    fn quand(&self) -> Quand {
        Quand::PremierePart
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        let du_soleil = x.a.ombres.iter().zip(&x.ombres);
        let des_lampes = x.a.lampes.iter().zip(&x.faces);
        for (k, (cible, tr)) in du_soleil.chain(des_lampes).enumerate() {
            let mut q = passe(e, None, Some((cible, true)));
            q.set_pipeline(&x.c.noyau().ombre);
            q.set_bind_group(0, &x.a.soleils[k].1, &[]);
            x.trace(&mut q, tr, false);
        }
    }
}

/// Ce que voit l'eau, ou un sol poli : la scène à l'envers.
struct Reflet;
impl Etape for Reflet {
    fn nom(&self) -> &'static str {
        "reflet"
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        let Some((coul, prof)) = &x.a.reflet else {
            return;
        };
        let mut q = passe(e, Some((coul, None)), Some((prof, true)));
        q.set_bind_group(0, &x.a.groupe[1], &[]);
        q.set_pipeline(&x.c.noyau().scene_reflet);
        x.trace(&mut q, &x.reflets, true);
        q.set_bind_group(1, &x.a.images[0], &[]);
        q.set_pipeline(&x.c.noyau().ciel_reflet);
        q.draw(0..3, 0..1);
    }
}

/// Les profondeurs, puis l'ombre douce des creux.
struct Creux;
impl Etape for Creux {
    fn nom(&self) -> &'static str {
        "creux"
    }
    fn quand(&self) -> Quand {
        Quand::PremierePart
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        if !x.c.niveau.creux && x.a.p.scene.nettete.is_none() {
            return;
        }
        let n = x.c.noyau();
        {
            let mut q = passe(e, None, Some((&x.a.prof, true)));
            q.set_bind_group(0, &x.a.groupe[2], &[]);
            q.set_pipeline(&n.prof);
            q.set_bind_group(1, &x.a.images[0], &[]);
            x.trace(&mut q, &x.garde(&x.vus, |l| !l.verre), false);
        }
        plein(e, &n.creux, &x.a.passes[0], &x.a.creux[0]);
        plein(e, &n.lisse_creux, &x.a.passes[1], &x.a.creux[1]);
    }
}

/// Où est chaque point d'une nuée : calculé une fois, lu par ses quatre coins.
struct Places;
impl Etape for Places {
    fn nom(&self) -> &'static str {
        "places"
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        if x.a.nuees.iter().all(|g| g.calcul.is_none()) {
            return;
        }
        let mut q = e.begin_compute_pass(&Default::default());
        q.set_bind_group(0, &x.a.groupe[0], &[]);
        for (g, n) in x.nuees() {
            let (Some(calcul), Some(faits)) = (&g.prog.calcul, &g.calcul) else {
                continue;
            };
            if x.a.p.etat(n, x.t).eclat > 0. {
                q.set_bind_group(1, faits, &[]);
                q.set_pipeline(calcul);
                q.dispatch_workgroups(n.nombre().div_ceil(64), 1, 1);
            }
        }
    }
}

/// Les points de lumière, après l'image lissée : un grain doux n'a pas besoin de quatre échantillons par pixel.
struct Points;
impl Etape for Points {
    fn nom(&self) -> &'static str {
        "points"
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        let Some(apart) = &x.a.apart else {
            return;
        };
        if let Some((prof, lit)) = &apart.prof {
            let mut q = passe(e, None, Some((prof, true)));
            q.set_bind_group(0, lit, &[]);
            q.set_pipeline(&x.c.noyau().une_profondeur);
            q.draw(0..3, 0..1);
        }
        let prof = apart.prof.as_ref().map(|p| &p.0);
        let mut q = passe_sur(e, &x.a.couleur, prof, false);
        q.set_bind_group(0, &x.a.groupe[0], &[]);
        for (g, n) in x.nuees() {
            if g.calcul.is_some() && x.a.p.etat(n, x.t).eclat > 0. {
                q.set_bind_group(1, &g.groupe, &[]);
                q.set_pipeline(&g.prog.dessin);
                q.draw(0..4, 0..n.nombre());
            }
        }
    }
}

/// L'image elle-même : les objets, le ciel, les nuées, le verre, ce qui flotte dans l'air.
struct Objets;
impl Etape for Objets {
    fn nom(&self) -> &'static str {
        "image"
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        let (a, n) = (x.a, x.c.noyau());
        let (cible, vers) = match &a.couleur_msaa {
            Some(m) => (m, Some(&a.couleur)),
            None => (&a.couleur, None),
        };
        let garde = a.apart.as_ref().is_some_and(|p| p.prof.is_some());
        let mut q = passe(e, Some((cible, vers)), Some((&a.prof_msaa, garde)));
        q.set_bind_group(0, &a.groupe[0], &[]);
        for (k, prog) in n.scene.iter().enumerate() {
            q.set_pipeline(prog);
            let part = x.garde(&x.devant, |l| !l.verre && l.mince == (k == 1));
            x.trace(&mut q, &part, true);
        }
        q.set_bind_group(1, &a.images[0], &[]);
        q.set_pipeline(&n.ciel);
        q.draw(0..3, 0..1);
        // Ce qui cache d'abord, la lumière ensuite.
        for plein in [true, false] {
            for (g, n) in x.nuees() {
                let deja = a.apart.is_some() && g.calcul.is_some();
                if deja || n.plein() != plein || a.p.etat(n, x.t).eclat <= 0. {
                    continue;
                }
                let (coins, copies) = match n.genre() {
                    "points" | "plaque" => (4, n.nombre()),
                    "traits" => (2 * (n.fil() + 1), n.nombre()),
                    _ => (2 * (n.fil() + 1), n.nombre() - 1),
                };
                q.set_bind_group(1, &g.groupe, &[]);
                q.set_pipeline(&g.prog.dessin);
                q.draw(0..coins, 0..copies);
            }
        }
        // Le verre vient après ce qu'il laisse voir, le plus loin d'abord.
        if !x.verre_trie.is_empty() {
            q.set_pipeline(&n.verre);
            x.trace(&mut q, &x.verre_trie, true);
        }
        if a.grains > 0 {
            q.set_bind_group(1, &a.images[0], &[]);
            q.set_pipeline(&n.grain);
            q.draw(0..4, 0..a.grains);
        }
    }
}

/// Le flou de mouvement : cette part rejoint les autres.
struct Melange;
impl Etape for Melange {
    fn nom(&self) -> &'static str {
        "mélange"
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        let Some((somme, _)) = x.a.somme.as_ref().filter(|_| x.part.1 > 1) else {
            return;
        };
        let mut q = passe_sur(e, somme, None, x.part.0 == 0);
        q.set_pipeline(&x.c.noyau().part);
        q.set_bind_group(0, &x.a.passes[2], &[]);
        q.set_blend_constant(gris(1. / x.part.1 as f64));
        q.draw(0..3, 0..1);
    }
}

/// Ce qui brille déborde autour.
struct Halo;
impl Etape for Halo {
    fn nom(&self) -> &'static str {
        "halo"
    }
    fn quand(&self) -> Quand {
        Quand::DernierePart
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        let (a, n) = (x.a, x.c.noyau());
        let vu = match a.somme.as_ref().filter(|_| x.part.1 > 1) {
            Some((_, g)) => &g[0],
            None => &a.passes[2],
        };
        let Some(g) = &a.grand_halo else {
            plein(e, &n.vif, vu, &a.halo[0]);
            plein(e, &n.flou_h, &a.passes[3], &a.halo[1]);
            plein(e, &n.flou_v, &a.passes[4], &a.halo[0]);
            return;
        };
        plein(e, &n.vif, vu, &g.tailles[0]);
        for k in 1..g.tailles.len() {
            plein(e, &n.descend, &g.lit[k - 1], &g.tailles[k]);
        }
        for k in (1..g.tailles.len()).rev() {
            let mut q = passe_sur(e, &g.tailles[k - 1], None, false);
            q.set_pipeline(&n.monte);
            q.set_bind_group(0, &g.lit[k], &[]);
            q.set_blend_constant(gris(0.8));
            q.draw(0..3, 0..1);
        }
    }
}

/// L'objectif, l'exposition, le grain, et les mots de la page par-dessus.
struct Finition;
impl Etape for Finition {
    fn nom(&self) -> &'static str {
        "finition"
    }
    fn quand(&self) -> Quand {
        Quand::DernierePart
    }
    fn trace(&self, x: &Tirage, e: &mut wgpu::CommandEncoder) {
        let vu = match x.a.somme.as_ref().filter(|_| x.part.1 > 1) {
            Some((_, g)) => &g[1],
            None => &x.a.passes[5],
        };
        plein(e, &x.c.noyau().fin, vu, &x.a.photo_vue);
    }
}

impl Atelier {
    /// Une image à l'instant `t`, la k-ième de n. Les nuées vont de `avant` à `t`. Rend le temps passé à la préparer, en millisecondes.
    pub(super) fn instant(
        &mut self,
        c: &Carte,
        e: &mut wgpu::CommandEncoder,
        noms: &mut Vec<&'static str>,
        [avant, t]: [f32; 2],
        [k_part, parts]: [u32; 2],
    ) -> f32 {
        let depart = std::time::Instant::now();
        let (oeil, ouvert, vp) = self.camera(t);
        let vp_avant = self.camera(avant).2;
        let p = &self.p;
        let rapport = self.l as f32 / self.h as f32;
        let portee = (oeil.ro - oeil.ta).length();
        let coupes = [
            (portee * 0.9).clamp(4., 22.),
            (portee * 2.8).clamp(14., 70.),
            (portee * 9.).clamp(45., 210.),
        ];
        let he = &p.heure;
        let mut soleils = vec![];
        let mut debut = PROCHE;
        for fin in coupes {
            soleils.push(cascade(
                &oeil,
                ouvert,
                rapport,
                debut,
                fin,
                he.soleil,
                c.niveau.ombre as f32,
            ));
            debut = fin * 0.9;
        }
        let mut lamp_p = [Vec4::ZERO; 4];
        let mut lamp_c = [Vec4::ZERO; 4];
        for (k, (q, f, vacille, suit)) in self.lampes_dites.iter().enumerate() {
            let s = 1.
                + vacille
                    * ((t * 9.1).sin() * 0.5 + (t * 23.7).sin() * 0.3 + (t * 5.3).sin() * 0.4);
            let pos = match suit.as_deref() {
                Some(nom) => self.p.suivi(nom, t).map_or(*q, |m| m.transform_point3(*q)),
                None => *q,
            };
            lamp_p[k] = pos.extend(1.);
            lamp_c[k] = (*f * s).extend(1.);
        }
        let m0 = self.miroir.unwrap_or(-1e4);
        let mut vue = Vue {
            vp,
            inverse: vp.inverse(),
            soleil: [soleils[0], soleils[1], soleils[2]],
            ro: oeil.ro.extend(t),
            sun: he.soleil.extend(he.lune as u32 as f32),
            sun_c: he.lumiere.extend(he.ambiance),
            sky_h: he.horizon.extend(p.brume),
            sky_z: he.zenith.extend(he.exposition),
            ecran: Vec4::new(
                self.l as f32,
                self.h as f32,
                p.scene.nuages.unwrap_or(0.4).clamp(0., 1.),
                he.nuit,
            ),
            coupes: Vec4::new(coupes[0], coupes[1], coupes[2], 1.),
            miroir: Vec4::new(
                m0,
                0.,
                self.miroir.is_some() as u32 as f32,
                !self.lampes.is_empty() as u32 as f32,
            ),
            lamp_p,
            lamp_c,
            fond: match &p.scene.fond {
                Some(f) => {
                    let f = f.tous();
                    let lu = |k: usize| {
                        f.get(k)
                            .or(f.last())
                            .and_then(|c| couleur(c).ok())
                            .unwrap_or_default()
                    };
                    let lueur = if f.len() > 2 {
                        lu(2).extend(1.)
                    } else {
                        Vec4::ZERO
                    };
                    [lu(0).extend(1.), lu(1.min(f.len() - 1)).extend(1.), lueur]
                }
                None => [Vec4::ZERO; 3],
            },
            studio: self.studio,
            nombre: Vec4::new(self.lampes_dites.len() as f32, 0., 0., 0.),
        };
        let porteur = &mut self.porteur;
        ecrit(porteur, e, &self.vue[0], bytemuck::bytes_of(&vue));
        // Ce que voit l'eau : la scène à l'envers.
        let vp_reflet = vp
            * Mat4::from_translation(vec3(0., 2. * m0, 0.))
            * Mat4::from_scale(vec3(1., -1., 1.));
        if self.reflet.is_some() {
            vue.vp = vp_reflet;
            vue.inverse = vp_reflet.inverse();
            vue.ro.y = 2. * m0 - oeil.ro.y;
            vue.miroir.y = 1.;
            let r = c.niveau.reflet as f32;
            vue.ecran.x /= r;
            vue.ecran.y /= r;
            ecrit(porteur, e, &self.vue[1], bytemuck::bytes_of(&vue));
        }

        // Qui est vu, par qui.
        let tous: Vec<Vec<(Exemplaire, Vec3, f32)>> = self
            .lots
            .iter()
            .map(|lot| match (&lot.fixes, lot.objet) {
                (Some(f), _) => f.clone(),
                (None, Some((no, k, sur))) => places(p, &p.objets[no], lot, k, sur, t),
                _ => vec![],
            })
            .collect();
        let mut copies: Vec<Exemplaire> = vec![];
        let mut choisit =
            |vp: Option<Mat4>, garde: &dyn Fn(&Lot) -> bool, petit: f32| -> Tranches {
                let plans = vp.map(plans_de);
                self.groupes
                    .iter()
                    .filter(|g| garde(&self.lots[g[0]]))
                    .filter_map(|g| {
                        let a = copies.len() as u32;
                        let mut vus: Vec<_> = g
                            .iter()
                            .flat_map(|k| &tous[*k])
                            .filter(|(_, q, r)| {
                                plans
                                    .as_ref()
                                    .is_none_or(|p| p.iter().all(|f| f.dot(q.extend(1.)) > -*r))
                                    && *r > petit * (*q - oeil.ro).length()
                            })
                            .map(|e| (e.1.distance_squared(oeil.ro), e.0))
                            .collect();
                        // Le plus proche d'abord : ce qui est caché derrière n'est pas calculé.
                        vus.sort_by(|a, b| a.0.total_cmp(&b.0));
                        copies.extend(vus.into_iter().map(|e| e.1));
                        (copies.len() as u32 > a).then_some((g[0], a..copies.len() as u32))
                    })
                    .collect()
            };
        let pixel = pixel(self.h, &oeil);
        let vus = choisit(Some(vp), &|_| true, pixel);
        let reflets = if self.reflet.is_some() {
            choisit(Some(vp_reflet), &|l| !l.eau && !l.verre, pixel * 4.)
        } else {
            vec![]
        };
        let ombres: Vec<Tranches> = soleils
            .iter()
            .map(|s| choisit(Some(*s), &|l| l.porte_ombre, pixel * 3.))
            .collect();
        let faces: Vec<(Mat4, Tranches)> = if self.lampes.is_empty() || self.lampe_faite {
            vec![]
        } else {
            let q = lamp_p[0].truncate();
            use Vec3 as A;
            [
                (A::X, A::NEG_Y),
                (A::NEG_X, A::NEG_Y),
                (A::Y, A::Z),
                (A::NEG_Y, A::NEG_Z),
                (A::Z, A::NEG_Y),
                (A::NEG_Z, A::NEG_Y),
            ]
            .into_iter()
            .map(|(d, u)| {
                // Les faces d'un cube sont vues de dedans : gauche et droite s'échangent.
                let m = Mat4::from_scale(vec3(-1., 1., 1.))
                    * Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1., 0.05, 40.)
                    * Mat4::look_at_rh(q, q + d, -u);
                (m, choisit(Some(m), &|l| l.porte_ombre, 0.))
            })
            .collect()
        };
        // Les objets avant le sol, qui passe presque toujours dessous.
        let mut devant = vus.clone();
        devant.sort_by_key(|(k, _)| self.lots[*k].objet.is_none());
        // Le verre trié du plus loin au plus près de la caméra.
        let mut verre_d: Vec<(f32, (usize, std::ops::Range<u32>))> = devant
            .iter()
            .filter(|(k, _)| self.lots[*k].verre)
            .map(|&(k, ref r)| {
                let d = tous[k]
                    .iter()
                    .map(|(_, q, _)| q.distance_squared(oeil.ro))
                    .fold(0f32, f32::max);
                (d, (k, r.clone()))
            })
            .collect();
        verre_d.sort_by(|a, b| b.0.total_cmp(&a.0));
        let verre_trie: Tranches = verre_d.into_iter().map(|(_, tr)| tr).collect();
        self.lampe_faite = self.lots.iter().all(|l| l.fixes.is_some())
            && self.lampes_dites.first().is_none_or(|l| l.3.is_none());
        if copies.is_empty() {
            copies.push(bytemuck::Zeroable::zeroed());
        }
        let octets: &[u8] = bytemuck::cast_slice(&copies);
        if self.copies.size() < octets.len() as u64 {
            self.copies = c.dev.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (octets.len() * 3 / 2) as u64 / 4 * 4,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        ecrit(porteur, e, &self.copies, octets);
        for (k, m) in soleils.iter().chain(faces.iter().map(|f| &f.0)).enumerate() {
            ecrit(porteur, e, &self.soleils[k].0, bytemuck::bytes_of(m));
        }
        let net = p.scene.nettete.as_ref();
        let sur = net.and_then(|n| n.sur).map_or(oeil.ta, Vec3::from);
        let traits = (p.scene.nuees.iter().flatten()).any(|n| n.genre() != "points");
        let mut fin = Fin {
            ecran: Vec4::new(
                self.l as f32,
                self.h as f32,
                t,
                net.map_or(0., |n| n.flou.unwrap_or(1.).clamp(0., 3.)),
            ),
            regle: Vec4::new(
                he.exposition,
                p.scene.eclat.unwrap_or(0.6).clamp(0., 3.)
                    * if self.grand_halo.is_some() { 0.5 } else { 1. },
                (sur - oeil.ro).length(),
                self.h as f32 / 2. * oeil.foc,
            ),
            matrice: vp.inverse(),
            net: oeil.ro.extend(PROCHE),
            // Le grand halo prend aussi un peu de ce qui brille doucement : un trait fin garde sa lueur. Des points par milliers, eux, se noieraient dedans.
            plus: Vec4::new(
                !self.nuees.is_empty() as u32 as f32,
                if self.grand_halo.is_none() {
                    0.
                } else if traits {
                    0.3
                } else if !self.nuees.is_empty() {
                    0.05
                } else {
                    0.
                },
                0.,
                0.,
            ),
            film: Vec4::new(
                p.scene.grain.unwrap_or(1.).clamp(0., 8.),
                p.scene.vignette.unwrap_or(1.).clamp(0., 3.),
                0.,
                0.,
            ),
        };
        ecrit(porteur, e, &self.fin[1], bytemuck::bytes_of(&fin));
        fin.ecran.w = 0.;
        ecrit(porteur, e, &self.fin[0], bytemuck::bytes_of(&fin));

        let un_metre = self.h as f32 / 2. / (ouvert / 2.).tan();
        let nettete = net.map_or(0., |n| n.flou.unwrap_or(1.).clamp(0., 3.));
        for (g, n) in self.nuees.iter().zip(p.scene.nuees.iter().flatten()) {
            let bouts = [(avant, vp_avant), (t, vp)].map(|(t, vp)| (p.etat(n, t), t, vp));
            let fini = &bouts[1].0;
            let r = RegleNuee {
                e: bouts.map(|(e, t, vp)| EtatGpu {
                    monde: e.monde,
                    vp,
                    b: Vec4::new(e.desordre, e.souffle, e.trace, t),
                    c: Vec4::new(e.forme.0, e.forme.1, e.forme.2, self.morceaux),
                }),
                c1: g.couleurs[0].extend(1.),
                c2: g.couleurs[1].extend(1.),
                a: Vec4::new(
                    n.nombre() as f32,
                    n.fil() as f32,
                    fini.taille,
                    fini.eclat / n.masse(fini.taille),
                ),
                d: Vec4::new(
                    g.lus as f32,
                    n.coule.unwrap_or(0.),
                    n.opaque.unwrap_or(0.).clamp(0., 1.),
                    n.graine.unwrap_or(1.),
                ),
                n: Vec4::new(un_metre, self.l as f32, self.h as f32, fin.regle.z),
                f: Vec4::new(
                    nettete,
                    PROCHE,
                    n.brillance.unwrap_or(0.5).clamp(0., 1.),
                    n.egal.unwrap_or(0.).clamp(0., 1.),
                ),
                motifs: Nuee::par_plaque(&g.motifs),
                trous: Nuee::par_plaque(&n.trous()),
                p: Vec4::new(
                    n.coin.unwrap_or(0.3).clamp(0., 1.),
                    fini.ecart,
                    fini.balai,
                    n.opaque.unwrap_or(0.8).clamp(0., 1.),
                ),
                params: {
                    let mut p = [[0f32; 4]; 4];
                    if let Some(src) = &n.params {
                        for (i, &val) in src.iter().take(16).enumerate() {
                            p[i >> 2][i & 3] = val;
                        }
                    }
                    p
                },
            };
            ecrit(porteur, e, &g.regle, bytemuck::bytes_of(&r));
        }

        let x = Tirage {
            a: self,
            c,
            t,
            part: (k_part, parts),
            vus,
            devant,
            verre_trie,
            reflets,
            ombres,
            faces: faces.into_iter().map(|f| f.1).collect(),
        };
        let mut heure = |e: &mut wgpu::CommandEncoder, nom: &'static str| {
            if let Some(q) = &c.chrono {
                e.write_timestamp(q, noms.len() as u32);
                noms.push(nom);
            }
        };
        heure(e, "entre");
        for etape in ETAPES.iter().filter(|p| p.quand().maintenant(x.part)) {
            etape.trace(&x, e);
            heure(e, etape.nom());
        }
        depart.elapsed().as_secs_f32() * 1000.
    }
}
/// Writes inside the orders, between two instants of the same submission.
fn ecrit(
    porteur: &mut wgpu::util::StagingBelt,
    e: &mut wgpu::CommandEncoder,
    vers: &wgpu::Buffer,
    octets: &[u8],
) {
    if let Some(n) = wgpu::BufferSize::new(octets.len() as u64) {
        porteur.write_buffer(e, vers, 0, n).copy_from_slice(octets);
    }
}
