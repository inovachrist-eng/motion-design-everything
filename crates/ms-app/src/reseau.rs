//! The memory as something that holds together: films in the middle, what each one used around it.
//! Things that served together pull on each other. Take one, the others follow.

use crate::mouvement::{est_calme, eveil};
use crate::style::{dessin, ecris_au_centre, icone, l, texte, touche, Teintes};
use eframe::egui::{
    self, epaint::RectShape, pos2, vec2, Color32, Pos2, Rect, Sense, Stroke, TextureHandle, Ui,
    Vec2,
};
use ms_films::{AtelierBond, AtelierCard, AtelierState};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Sorte {
    Film,
    Chose,
}
struct Point {
    id: String,
    nom: String,
    sorte: Sorte,
    /// Drawing of its kind, for a thing without a picture.
    signe: &'static str,
    ou: Vec2,
    elan: Vec2,
    rayon: f32,
    ancre: Vec2,
    given: bool,
}
#[derive(Default)]
pub struct Reseau {
    points: Vec<Point>,
    liens: Vec<(usize, usize, f32)>,
    /// How much the whole still moves. At 0 nothing is computed.
    chaleur: f32,
    tenu: Option<usize>,
    vue: Vec2,
    pres: f32,
    recadre: bool,
    /// What it was made from.
    cle: u64,
}

fn cle(cartes: &[AtelierCard], films: &HashMap<String, String>, liens: &[AtelierBond]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    for c in cartes {
        (&c.id, c.films.len(), c.links.len(), c.state as u8).hash(&mut h);
    }
    (films.len(), liens.len()).hash(&mut h);
    h.finish()
}

impl Reseau {
    pub fn suit(
        &mut self,
        cartes: &[AtelierCard],
        films: &HashMap<String, String>,
        liens: &[AtelierBond],
        signe: impl Fn(&AtelierCard) -> (&'static str, String, usize),
    ) {
        let neuve = cle(cartes, films, liens);
        if neuve == self.cle {
            return;
        }
        self.cle = neuve;
        let mut avant: HashMap<String, Vec2> =
            self.points.drain(..).map(|p| (p.id, p.ou)).collect();
        // The golden angle: neighbours never start one on the other.
        let tour =
            |i: usize, r: f32| Vec2::angled(i as f32 * 2.399_963) * r * (i as f32 + 0.6).sqrt();
        let mut rangs: Vec<_> = films.iter().collect();
        rangs.sort();
        for (i, (id, nom)) in rangs.into_iter().enumerate() {
            let id = format!("film:{id}");
            self.points.push(Point {
                ou: avant.remove(&id).unwrap_or_else(|| tour(i, 120.0)),
                id,
                nom: nom.clone(),
                sorte: Sorte::Film,
                signe: icone::CREATION,
                elan: Vec2::ZERO,
                rayon: 44.0,
                ancre: Vec2::ZERO,
                given: false,
            });
        }
        for (i, c) in cartes
            .iter()
            .filter(|c| c.state != AtelierState::Archive)
            .enumerate()
        {
            let (signe, nom, rang) = signe(c);
            let seul = c.films.is_empty() && c.links.is_empty() && c.linked_by.is_empty();
            // What never served stays near its own kind, around the rest.
            let ancre = Vec2::angled(rang as f32 * std::f32::consts::TAU / 8.0 + 0.4)
                * if seul { 620.0 } else { 380.0 };
            self.points.push(Point {
                ou: avant.remove(&c.id).unwrap_or_else(|| ancre + tour(i, 14.0)),
                id: c.id.clone(),
                nom,
                sorte: Sorte::Chose,
                signe,
                elan: Vec2::ZERO,
                rayon: 20.0 + (c.uses as f32).min(12.0).sqrt() * 4.0,
                ancre,
                given: c.given,
            });
        }
        let ou: HashMap<&str, usize> = self
            .points
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id.as_str(), i))
            .collect();
        let mut liens_: HashMap<(usize, usize), f32> = HashMap::new();
        let mut lie = |a: &str, b: &str, force: f32| {
            if let (Some(a), Some(b)) = (ou.get(a), ou.get(b)) {
                if a != b {
                    let f = liens_.entry((*a.min(b), *a.max(b))).or_default();
                    *f = f.max(force);
                }
            }
        };
        for c in cartes {
            for f in &c.films {
                lie(&format!("film:{f}"), &c.id, 0.8);
            }
            for autre in &c.links {
                lie(&c.id, autre, 0.5);
            }
        }
        for b in liens {
            lie(&b.a, &b.b, (b.force as f32).clamp(0.15, 1.0) * 0.6);
        }
        self.liens = liens_.into_iter().map(|((a, b), f)| (a, b, f)).collect();
        self.liens.sort_by_key(|l| (l.0, l.1));
        self.chaleur = 1.0;
        for _ in 0..260 {
            self.pas();
        }
        self.recadre = true;
    }
    /// One moment of the forces.
    fn pas(&mut self) {
        let n = self.points.len();
        let mut f = vec![Vec2::ZERO; n];
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = (&self.points[i], &self.points[j]);
                let d = a.ou - b.ou;
                let long = d.length().max(1.0);
                let place = a.rayon + b.rayon + 26.0;
                let mut force = 9000.0 / (long * long);
                if long < place {
                    force += (place - long) * 0.35;
                }
                let v = d / long * force;
                f[i] += v;
                f[j] -= v;
            }
            f[i] += (self.points[i].ancre - self.points[i].ou) * 0.006;
        }
        for &(a, b, force) in &self.liens {
            let d = self.points[b].ou - self.points[a].ou;
            let long = d.length().max(1.0);
            let v = d / long * (long - 130.0) * 0.045 * force;
            f[a] += v;
            f[b] -= v;
        }
        for (i, p) in self.points.iter_mut().enumerate() {
            if self.tenu == Some(i) {
                p.elan = Vec2::ZERO;
                continue;
            }
            p.elan = (p.elan + f[i] * self.chaleur) * 0.72;
            let long = p.elan.length();
            if long > 40.0 {
                p.elan *= 40.0 / long;
            }
            p.ou += p.elan;
        }
        self.chaleur *= 0.985;
        if self.chaleur < 0.02 {
            self.chaleur = 0.0;
        }
    }
    fn cadre(&mut self, r: Rect) {
        let mut b = Rect::NOTHING;
        for p in &self.points {
            b.extend_with(pos2(p.ou.x - p.rayon - 40.0, p.ou.y - p.rayon - 20.0));
            b.extend_with(pos2(p.ou.x + p.rayon + 40.0, p.ou.y + p.rayon + 40.0));
        }
        if b.is_positive() {
            self.pres = (r.width() / b.width())
                .min(r.height() / b.height())
                .clamp(0.2, 1.3);
            self.vue = b.center().to_vec2();
        } else {
            (self.pres, self.vue) = (1.0, Vec2::ZERO);
        }
        self.recadre = false;
    }

    /// Draws it, and says what was chosen: a thing, or nothing when the ground was pressed.
    pub fn montre(
        &mut self,
        ui: &mut Ui,
        garde: Option<&HashSet<String>>,
        choisi: Option<&str>,
        image: impl Fn(&str) -> Option<TextureHandle>,
        t: &Teintes,
    ) -> Option<Option<String>> {
        let r = ui.available_rect_before_wrap();
        let fond = ui.interact(r, ui.scope_id().with("reseau"), Sense::click_and_drag());
        if self.recadre {
            self.cadre(r);
        }
        let mut dit = fond.clicked().then_some(None);
        if fond.dragged() {
            self.vue -= fond.drag_delta() / self.pres;
        }
        if fond.contains_pointer() {
            let (roue, pince, ici) = ui.input(|i| {
                (
                    i.smooth_scroll_delta.y,
                    i.zoom_delta(),
                    i.pointer.hover_pos(),
                )
            });
            let k = pince * (roue * 0.0025).exp();
            if (k - 1.0).abs() > 1e-4 {
                let ici = ici.unwrap_or(r.center()) - r.center();
                let neuf = (self.pres * k).clamp(0.2, 3.0);
                // What is under the pointer stays there.
                self.vue += ici / self.pres - ici / neuf;
                self.pres = neuf;
            }
        }
        if self.chaleur > 0.0 {
            if est_calme(ui.ctx()) && self.tenu.is_none() {
                while self.chaleur > 0.0 {
                    self.pas();
                }
            } else {
                self.pas();
            }
            ui.ctx().request_repaint();
        }
        let (vue, pres) = (self.vue, self.pres);
        let la = |v: Vec2| r.center() + (v - vue) * pres;
        let p = ui.painter().with_clip_rect(r);
        // What the chosen one touches.
        let ici = choisi.and_then(|c| self.points.iter().position(|p| p.id == c));
        let proche = |i: usize| {
            ici.is_none_or(|c| {
                c == i
                    || self
                        .liens
                        .iter()
                        .any(|&(a, b, _)| (a, b) == (c, i) || (a, b) == (i, c))
            })
        };
        let tient = |i: usize| garde.is_none_or(|g| g.contains(&self.points[i].id)) && proche(i);
        for &(a, b, force) in &self.liens {
            let vif = tient(a) && tient(b) && ici.is_none_or(|c| c == a || c == b);
            let (x, y) = (la(self.points[a].ou), la(self.points[b].ou));
            let teinte = t
                .doux
                .gamma_multiply(if vif { 0.25 + 0.4 * force } else { 0.07 });
            // A thread that hangs a little: a straight line would read as a chart.
            let creux = vec2(0.0, (y - x).length() * 0.07);
            let c = egui::epaint::CubicBezierShape::from_points_stroke(
                [x, x + (y - x) * 0.33 + creux, x + (y - x) * 0.67 + creux, y],
                false,
                Color32::TRANSPARENT,
                Stroke::new((0.8 + 1.4 * force) * pres.clamp(0.7, 1.4), teinte),
            );
            p.add(c);
        }
        let mut pris = None;
        let mut noms = Vec::new();
        for i in 0..self.points.len() {
            let (pt, c) = (&self.points[i], la(self.points[i].ou));
            let ray = pt.rayon * pres;
            if !r.expand(ray).contains(c) {
                continue;
            }
            let taille = if pt.sorte == Sorte::Film {
                vec2(ray * 2.1, ray * 1.2)
            } else {
                vec2(ray * 1.8, ray * 1.8)
            };
            let b = Rect::from_center_size(c, taille);
            let rep = ui.interact(
                b.intersect(r),
                ui.scope_id().with(("point", &pt.id)),
                Sense::click_and_drag(),
            );
            let choix = ici == Some(i);
            let vu = eveil(
                ui.ctx(),
                rep.id.with("vu"),
                choix || rep.hovered() || rep.has_focus(),
            );
            let clair = if tient(i) { 1.0 } else { 0.16 };
            let b = b.expand(4.0 * vu * pres);
            let coin = if pt.sorte == Sorte::Film {
                9.0
            } else {
                b.height() * 0.3
            } * pres.clamp(0.6, 1.2);
            match image(&pt.id) {
                Some(v) => {
                    let [vl, vh] = v.resolution().map(|n| n as f32);
                    let (img, place) = (vl / vh, b.width() / b.height());
                    let part = if img > place {
                        vec2(place / img, 1.0)
                    } else {
                        vec2(1.0, img / place)
                    };
                    let uv = Rect::from_center_size(pos2(0.5, 0.5), part);
                    p.add(
                        RectShape::filled(b, coin, Color32::WHITE.gamma_multiply(clair))
                            .with_texture(v.id(), uv),
                    );
                }
                None => {
                    p.rect_filled(
                        b,
                        coin,
                        t.surface.lerp_to_gamma(t.creux, vu).gamma_multiply(clair),
                    );
                    dessin(
                        &p,
                        c,
                        pt.signe,
                        (ray * 0.72).clamp(8.0, 30.0),
                        t.encre
                            .gamma_multiply(clair * if pt.given { 0.7 } else { 1.0 }),
                    );
                }
            }
            if choix {
                p.rect_stroke(
                    b.expand(2.0),
                    coin + 2.0,
                    Stroke::new(2.0, t.encre),
                    egui::StrokeKind::Outside,
                );
            }
            // Few names from afar, more from near: the ones pointed at always speak.
            let compte =
                pt.sorte == Sorte::Film || !pt.given || pres > 0.95 || (ici.is_some() && proche(i));
            if vu > 0.3 || (compte && clair == 1.0 && pres > 0.42) {
                noms.push((i, pos2(c.x, b.bottom() + 11.0), vu));
            }
            touche(ui, &rep, &pt.nom, choix, t);
            if rep.clicked() {
                dit = Some(Some(pt.id.clone()));
            }
            if rep.dragged() {
                pris = Some((i, rep.drag_delta() / pres));
            }
        }
        let mut places: Vec<Rect> = Vec::new();
        noms.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        for (i, a, vu) in noms {
            let pt = &self.points[i];
            let gras = if pt.sorte == Sorte::Film {
                640.0
            } else {
                520.0
            };
            let mut j = texte(
                pt.nom.as_str(),
                12.0,
                gras,
                t.doux
                    .lerp_to_gamma(t.encre, vu.max(if pt.given { 0.0 } else { 0.7 })),
            );
            j.wrap = egui::text::TextWrapping::truncate_at_width(150.0);
            let g = p.layout_job(j.clone());
            let place = Rect::from_center_size(a, g.size()).expand(3.0);
            // Two names never cover each other: the second one waits to be pointed at.
            if vu < 0.3 && places.iter().any(|q| q.intersects(place)) {
                continue;
            }
            places.push(place);
            if vu > 0.3 {
                p.rect_filled(
                    place.expand2(vec2(4.0, 1.0)),
                    6.0,
                    t.page.gamma_multiply(0.85),
                );
            }
            ecris_au_centre(&p, a, j);
        }
        self.tenu = pris.map(|(i, d)| {
            self.points[i].ou += d;
            self.chaleur = self.chaleur.max(0.35);
            i
        });
        dit
    }
    pub fn commandes(&mut self, ui: &mut Ui, t: &Teintes) {
        let r = ui.max_rect();
        let place = Rect::from_min_size(
            Pos2::new(r.right() - 132.0, r.bottom() - 56.0),
            vec2(120.0, 40.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (quoi, nom, k) in [
                    (
                        icone::PLUS_LOIN,
                        l("Voir de plus loin", "See from further"),
                        0.8,
                    ),
                    (icone::GRAND, l("Tout voir", "See it all"), 0.0),
                    (
                        icone::PLUS_PRES,
                        l("Voir de plus près", "See from closer"),
                        1.25,
                    ),
                ] {
                    if crate::style::bouton_icone(ui, quoi, nom, false, t).clicked() {
                        if k == 0.0 {
                            self.recadre = true;
                        } else {
                            self.pres = (self.pres * k).clamp(0.2, 3.0);
                        }
                    }
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_served_in_a_film_stays_near_it_and_nothing_overlaps() {
        let films: HashMap<String, String> = (0..3)
            .map(|i| (format!("f{i}"), format!("Film {i}")))
            .collect();
        let carte = |i: usize| -> AtelierCard {
            serde_json::from_value(serde_json::json!({
                "id": format!("c{i}"), "kind": "composant", "name": "x", "summary": "", "words": [], "state": "valide",
                "version": 1, "needs": [], "links": [], "linkedBy": [], "uses": 1, "good": 0, "bad": 0, "lastMs": 0, "life": 1.0,
                "adjustable": true, "given": false, "films": [format!("f{}", i % 3)], "colours": {}
            }))
            .unwrap()
        };
        let cartes: Vec<_> = (0..24).map(carte).collect();
        let mut r = Reseau::default();
        r.suit(&cartes, &films, &[], |_| ("", "x".into(), 0));
        assert_eq!((r.points.len(), r.liens.len()), (27, 24));
        for (i, a) in r.points.iter().enumerate() {
            assert!(a.ou.length().is_finite());
            for b in &r.points[i + 1..] {
                assert!((a.ou - b.ou).length() > 24.0, "{} {}", a.id, b.id);
            }
        }
    }
}
