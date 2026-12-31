//! Ce que voit la caméra, ce qui bouge dans l'image, et combien d'instants il faut mêler.
use super::*;

impl Atelier {
    /// Native 2D overlay layers rendered by `ms-2d` on top of the 3D scene when present.
    pub fn calques_2d(&self) -> &[ms_2d::Layer2D] {
        self.p.scene.calques_2d.as_deref().unwrap_or(&[])
    }

    /// Ce que voit la caméra à cet instant : elle, son ouverture, et de quoi passer du monde à l'image.
    pub(super) fn camera(&self, t: f32) -> (Oeil, f32, Mat4) {
        let oeil = self.p.oeil(t);
        let rapport = self.l as f32 / self.h as f32;
        // Une image debout voit aussi large qu'une image couchée voit haut.
        let ouvert = 2.
            * (0.5 / oeil.foc
                * if rapport < 1. {
                    (1. / rapport).min(1.5)
                } else {
                    1.
                })
            .atan();
        let droit = Mat4::from_rotation_z(oeil.roll);
        let v = droit * Mat4::look_at_rh(oeil.ro, oeil.ta, Vec3::Y);
        (
            oeil,
            ouvert,
            Mat4::perspective_rh(ouvert, rapport, PROCHE, 700.) * v,
        )
    }

    /// Returns concise frustum-clipping warnings for active named objects at time `t`.
    pub fn warnings(&self, t: f32) -> Vec<String> {
        let (_, _, vp) = self.camera(t);
        let mut out = vec![];
        for (no, o) in self.p.objets.iter().enumerate() {
            let Some(nom) = o.nom.as_deref() else {
                continue;
            };
            let places = self.p.places(o, t);
            if places.is_empty() {
                continue;
            }
            let lot = self
                .lots
                .iter()
                .find(|l| l.objet.is_some_and(|(idx, _, _)| idx == no));
            let Some(l) = lot else {
                continue;
            };
            let half = l.maille.haut * 0.5;
            let (bmin, bmax, scale) = (l.maille.centre - half, l.maille.centre + half, l.grosseur);
            let mut found: Option<String> = None;
            'places: for place in &places {
                let m = Mat4::from(place.m) * Mat4::from_scale(scale);
                for x in [bmin.x, bmax.x] {
                    for y in [bmin.y, bmax.y] {
                        for z in [bmin.z, bmax.z] {
                            let c = vp * m.transform_point3(vec3(x, y, z)).extend(1.);
                            if c.w <= 0. {
                                found = Some(format!("object \"{nom}\" behind camera at {t:.2}s"));
                                break 'places;
                            }
                            let ndc = c.truncate() / c.w;
                            if ndc.x < -1.02 {
                                found = Some(format!(
                                    "object \"{nom}\" clips left frame (ndc_x={:.2}) at {t:.2}s",
                                    ndc.x
                                ));
                                break 'places;
                            } else if ndc.x > 1.02 {
                                found = Some(format!(
                                    "object \"{nom}\" clips right frame (ndc_x={:.2}) at {t:.2}s",
                                    ndc.x
                                ));
                                break 'places;
                            } else if ndc.y < -1.02 {
                                found = Some(format!(
                                    "object \"{nom}\" clips bottom frame (ndc_y={:.2}) at {t:.2}s",
                                    ndc.y
                                ));
                                break 'places;
                            } else if ndc.y > 1.02 {
                                found = Some(format!(
                                    "object \"{nom}\" clips top frame (ndc_y={:.2}) at {t:.2}s",
                                    ndc.y
                                ));
                                break 'places;
                            }
                        }
                    }
                }
            }
            if let Some(w) = found {
                out.push(w);
            }
        }
        out
    }

    /// Dessine l'instant `t`. L'image est lue plus tard, pendant que la suivante se dessine.
    /// Avec `flou_mouvement`, ce qui bouge est la moyenne de plusieurs instants ; ce qui ne bouge pas n'en coûte qu'un.
    pub fn dessine(&mut self, c: &Carte, t: f32) {
        let pose = self.p.scene.flou_mouvement.unwrap_or(0.).clamp(0., 1.) / self.ips.max(1.);
        let compte = |d: f32| ((d / PAS_FLOU).ceil() as u32).clamp(1, PARTS);
        let [n, tous] = if self.somme.is_some() {
            self.bouge(t - pose / 2., t + pose / 2.).map(compte)
        } else {
            [1, 1]
        };
        self.morceaux = (tous as f32 / n as f32).round();
        let part = pose / n as f32;
        let mut calcul = 0.;
        let mut noms = vec![];
        // Without a card, the processor imitates one: each instant is long enough on its own.
        let ensemble = if c.niveau.lissage > 1 {
            (POINTS_ENVOI / (self.l * self.h)).max(1)
        } else {
            1
        };
        let mut e = c.dev.create_command_encoder(&Default::default());
        for k in 0..n {
            let a = t - pose / 2. + part * k as f32;
            calcul += self.instant(c, &mut e, &mut noms, [a.max(0.), a.max(0.) + part], [k, n]);
            if (k + 1).is_multiple_of(ensemble) && k + 1 < n {
                let suite = c.dev.create_command_encoder(&Default::default());
                self.porteur.finish_and_recall_on_submit(&e);
                c.queue.submit([std::mem::replace(&mut e, suite).finish()]);
            }
        }
        self.porteur.finish_and_recall_on_submit(&e);
        self.prets.push(e.finish());
        if c.niveau.lissage == 1 {
            // The imitated card of Linux reads a picture it has not finished when both travel together: black tiles.
            c.queue.submit(self.prets.drain(..));
        }
        if let Some(q) = &c.chrono {
            c.queue.submit(self.prets.drain(..));
            dit_chrono(c, q, &noms);
            eprintln!("instants {n}  processeur {calcul:.1} ms");
        }
    }

    /// Le plus grand chemin fait dans l'image entre deux instants, en pixels, hors nuées de points et de traits : elles ont leur flou à elles.
    /// First by what the camera sees at one of the two instants, then by everything, hidden or not.
    pub(super) fn bouge(&self, a: f32, b: f32) -> [f32; 2] {
        let (a, b) = (a.max(0.), b.max(0.));
        let ((oa, _, va), (ob, _, vb)) = (self.camera(a), self.camera(b));
        let moitie = vec2(self.l as f32, self.h as f32) / 2.;
        let ecart = |p: Vec3, q: Vec3| {
            let (x, y) = (va * p.extend(1.), vb * q.extend(1.));
            if x.w < PROCHE || y.w < PROCHE {
                return 0.;
            }
            let (x, y) = (x.truncate() / x.w, y.truncate() / y.w);
            if x.x.abs().min(y.x.abs()) > 1.1 || x.y.abs().min(y.y.abs()) > 1.1 {
                return 0.;
            }
            ((x - y).truncate() * moitie).length()
        };
        // The same rule as `choisit`: inside the picture, and larger than a pixel.
        let voit = |vp: Mat4, o: Oeil| {
            let (plans, petit) = (plans_de(vp), pixel(self.h, &o));
            move |c: Vec3, r: f32| {
                plans.iter().all(|f| f.dot(c.extend(1.)) > -r) && r > petit * (c - o.ro).length()
            }
        };
        let (vu_a, vu_b) = (voit(va, oa), voit(vb, ob));
        let mut plus = [0f32; 2];
        let mut note = |d: f32, vu: bool| {
            plus[1] = plus[1].max(d);
            if vu {
                plus[0] = plus[0].max(d);
            }
        };
        let bouts = |m: Mat4, r: f32| {
            [Vec3::ZERO, Vec3::X * r, Vec3::Y * r, Vec3::Z * r].map(|d| m.transform_point3(d))
        };
        let mut un_objet = false;
        for lot in &self.lots {
            if let Some(f) = &lot.fixes {
                un_objet |= f.iter().any(|(_, c, r)| vu_a(*c, *r) || vu_b(*c, *r));
                continue;
            }
            let Some((no, ..)) = lot.objet else {
                continue;
            };
            let o = &self.p.objets[no];
            let r = (lot.maille.haut * lot.grosseur).max_element();
            let boule = |m: Mat4| {
                let m = m * Mat4::from_scale(lot.grosseur);
                let e = [m.x_axis, m.y_axis, m.z_axis].map(|x| x.truncate().length());
                (
                    m.transform_point3(lot.maille.centre),
                    lot.maille.rayon * e[0].max(e[1]).max(e[2]),
                )
            };
            let (x, y) = (self.p.places(o, a), self.p.places(o, b));
            // Beyond 200 copies they are not all measured: the camera answers for the others.
            un_objet |= x.len().max(y.len()) > 200;
            for x in x.iter().chain(&y).take(400) {
                let (c, r) = boule(x.m.into());
                un_objet |= vu_a(c, r) || vu_b(c, r);
            }
            for (x, y) in x.iter().zip(&y).take(200) {
                let (x, y) = (x.m.into(), y.m.into());
                let ((c, k), (d, l)) = (boule(x), boule(y));
                let vu = vu_a(c, k) || vu_b(d, l);
                for (p, q) in bouts(x, r).into_iter().zip(bouts(y, r)) {
                    note(ecart(p, q), vu);
                }
            }
        }
        // La caméra, vue sur ce qui est près du sujet.
        if !self.lots.is_empty() {
            let (inv, loin) = (va.inverse(), (oa.ro - oa.ta).length() * 0.6);
            for k in 0..9 {
                let q = inv.project_point3(
                    vec3((k % 3) as f32 - 1., (k / 3) as f32 - 1., 0.9) * vec3(0.9, 0.9, 1.),
                );
                let p = oa.ro + (q - oa.ro).normalize_or_zero() * loin;
                note(ecart(p, p), un_objet);
            }
        }
        for n in (self.p.scene.nuees.iter().flatten())
            .filter(|n| matches!(n.genre(), "voile" | "plaque"))
        {
            let (x, y) = (self.p.etat(n, a), self.p.etat(n, b));
            let vu = x.eclat > 0. || y.eclat > 0.;
            for (p, q) in bouts(x.monde, 1.).into_iter().zip(bouts(y.monde, 1.)) {
                note(ecart(p, q), vu);
            }
        }
        plus
    }
}
/// How small a thing is before it is not drawn, for each metre away from the camera.
pub(super) fn pixel(h: u32, o: &Oeil) -> f32 {
    0.7 / (h as f32 * o.foc)
}

/// La boîte de lumière qui couvre une tranche de ce que voit la caméra, calée sur la grille pour ne pas scintiller.
pub(super) fn cascade(
    o: &Oeil,
    ouvert: f32,
    rapport: f32,
    a: f32,
    b: f32,
    soleil: Vec3,
    cote: f32,
) -> Mat4 {
    let f = (o.ta - o.ro).normalize();
    let (th, tl) = ((ouvert / 2.).tan(), (ouvert / 2.).tan() * rapport);
    let k = 1. + th * th + tl * tl;
    // La plus petite boule qui contient la tranche.
    let z = ((a + b) / 2. * k).min(b);
    let r = ((b - z).powi(2) + (k - 1.) * b * b).sqrt().max(1.);
    let r = (r * 4.).ceil() / 4.;
    let c = o.ro + f * z;
    let v = Mat4::look_at_rh(
        Vec3::ZERO,
        -soleil,
        if soleil.y.abs() > 0.98 {
            Vec3::Z
        } else {
            Vec3::Y
        },
    );
    let pas = 2. * r / cote;
    let q = v.transform_point3(c);
    let q = vec3((q.x / pas).round() * pas, (q.y / pas).round() * pas, q.z);
    let recul = 160.;
    Mat4::orthographic_rh(
        q.x - r,
        q.x + r,
        q.y - r,
        q.y + r,
        -q.z - r - recul,
        -q.z + r + 20.,
    ) * v
}
pub(super) fn plans_de(m: Mat4) -> [Vec4; 5] {
    let l = [m.row(0), m.row(1), m.row(2), m.row(3)];
    [l[3] + l[0], l[3] - l[0], l[3] + l[1], l[3] - l[1], l[2]]
        .map(|p| p / p.truncate().length().max(1e-6))
}
