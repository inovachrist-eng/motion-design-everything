//! Beside the timeline: the chosen scene, and its code.

use crate::ecran::{alerte, heure, Ecran};
use crate::edition::{EditCommand, TrackId};
use crate::moteur::Suivi;
use crate::mouvement::{eveil, glisse, TRAJET};
use crate::panneaux;
use crate::style::{bouton, code, dessin, ecris, icone, l, phrase, texte, titre, touche, Teintes};
use eframe::egui::{self, pos2, vec2, Color32, Rect, ScrollArea, Sense, TextEdit, Ui};
use ms_core::dis;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Volet {
    Plan,
    Courbes,
    Code,
}
impl Volet {
    pub fn nomme(nom: Option<&str>) -> Self {
        match nom {
            Some("courbes") | Some("curves") | Some("graph") => Volet::Courbes,
            Some("code") => Volet::Code,
            _ => Volet::Plan,
        }
    }
}
const BORD: f32 = 20.0;

fn intertitre(ui: &mut Ui, mots: &str, t: &Teintes) {
    ui.add_space(18.0);
    ui.label(texte(mots, 13.0, 650.0, t.encre));
    ui.add_space(2.0);
}

impl Ecran {
    pub(crate) fn volets(&mut self, ui: &mut Ui, s: &Suivi, t: &Teintes) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
        let large = (r.width() - 2.0 * BORD) / 3.0;
        // The ground under the chosen name travels to it: the three are one place.
        let ici = glisse(
            ui.ctx(),
            ui.scope_id().with("volet"),
            self.volet as u8 as f32,
            TRAJET,
        );
        let sol = Rect::from_min_size(
            pos2(r.left() + BORD + ici * large, r.top() + 10.0),
            vec2(large - 4.0, 34.0),
        );
        ui.painter().rect_filled(sol, 7.0, t.creux);
        for (i, (v, d, nom)) in [
            (Volet::Plan, icone::REGLER, l("Plan", "Scene")),
            (Volet::Courbes, icone::STYLE, l("Courbes", "Curves")),
            (Volet::Code, icone::CODE, "Code"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = Rect::from_min_size(
                pos2(r.left() + BORD + i as f32 * large, r.top() + 10.0),
                vec2(large - 4.0, 34.0),
            );
            let rep = ui.interact(b, ui.scope_id().with(nom), Sense::click());
            let ici = self.volet == v;
            let la = eveil(
                ui.ctx(),
                rep.id.with("la"),
                ici || rep.hovered() || rep.has_focus(),
            );
            let encre = t.doux.lerp_to_gamma(t.encre, la);
            let g = ui.painter().layout_job(texte(nom, 13.5, 600.0, encre));
            let debut = b.center().x - (g.size().x + 24.0) / 2.0;
            dessin(
                ui.painter(),
                pos2(debut + 8.0, b.center().y),
                d,
                16.0,
                encre,
            );
            ui.painter().galley(
                pos2(debut + 24.0, b.center().y - g.size().y / 2.0),
                g,
                encre,
            );
            touche(ui, &rep, nom, ici, t);
            if rep.clicked() {
                self.volet = v;
            }
        }
        egui::Frame::new()
            .inner_margin(egui::Margin {
                left: BORD as i8,
                right: 12,
                top: 0,
                bottom: 14,
            })
            .show(ui, |ui| {
                // What arrives was not there: it comes up from nothing, quickly.
                let (proche, voulu) = (ici, self.volet as u8 as f32);
                ui.multiply_opacity((1.0 - (proche - voulu).abs()).clamp(0.0, 1.0));
                match self.volet {
                    Volet::Plan => self.volet_plan(ui, s, t),
                    Volet::Courbes => self.volet_courbes(ui, s, t),
                    Volet::Code => self.volet_code(ui, t),
                }
            });
    }

    fn volet_courbes(&mut self, ui: &mut Ui, s: &Suivi, t: &Teintes) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            panneaux::graph_editor_panel(
                ui,
                &mut self.courbe,
                &mut self.edition,
                self.choisi,
                self.couche_choisie,
                self.temps,
                t,
            );
            panneaux::color_grading_panel(ui, &mut self.grade, t);
            panneaux::transform_panel(ui, &mut self.transform, t);
            panneaux::mask_panel(ui, &mut self.mask, t);
            panneaux::text_animator_panel(ui, &mut self.text_anim, t);
            panneaux::audio_mixer_panel(ui, &mut self.mixer, t);
            panneaux::queue_summary_panel(ui, s, t);
            ui.add_space(12.0);
        });
    }

    fn volet_plan(&mut self, ui: &mut Ui, s: &Suivi, t: &Teintes) {
        let Some(p) = self.film.plans.get(self.choisi) else {
            ui.label(texte(
                l(
                    "Ce film n’a pas encore de plan.",
                    "This film has no scene yet.",
                ),
                14.0,
                450.0,
                t.doux,
            ));
            return;
        };
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(8.0);
            ui.label(titre(&p.cle, 21.0, t.encre));
            ui.label(texte(
                dis!(
                    "Plan {} sur {}, de {} à {}",
                    "Scene {} of {}, from {} to {}",
                    self.choisi + 1,
                    self.film.plans.len(),
                    heure(p.debut),
                    heure(p.debut + p.duree)
                ),
                13.0,
                450.0,
                t.doux,
            ));
            intertitre(ui, l("Ce que dit la voix", "What the voice says"), t);
            let dit = self.film.dit(p);
            let (mots, encre) = match (dit.is_empty(), self.film.onde.is_empty()) {
                (false, _) => (dit.as_str(), t.encre),
                (_, true) => (l("Ce plan est muet.", "This scene is silent."), t.doux),
                _ => (
                    l(
                        "On entend l’enregistrement. Ses mots ne sont pas écrits.",
                        "The recording is heard. Its words are not written.",
                    ),
                    t.doux,
                ),
            };
            ui.label(phrase(mots, 14.0, encre));
            intertitre(
                ui,
                l(
                    "Calques, du fond vers l’avant",
                    "Layers, from back to front",
                ),
                t,
            );
            if self.couche_choisie.is_some_and(|k| k >= p.calques.len()) {
                self.couche_choisie = None;
            }
            for (k, c) in p.calques.iter().enumerate() {
                let (r, rep) =
                    ui.allocate_exact_size(vec2(ui.available_width() - 8.0, 30.0), Sense::click());
                if rep.hovered() {
                    self.vise = Some(k);
                    self.vise_ici = true;
                }
                let selected = self.couche_choisie == Some(k);
                if rep.clicked() {
                    self.couche_choisie = if selected { None } else { Some(k) };
                    let _ = self.edition.apply(EditCommand::SelectLayer {
                        scene: self.choisi,
                        layer: self.couche_choisie,
                    });
                }
                let selected = self.couche_choisie == Some(k);
                let vif = eveil(
                    ui.ctx(),
                    rep.id.with("vise"),
                    selected || self.vise == Some(k),
                );
                let row = r.expand2(vec2(10.0, -1.0));
                ui.painter().rect_filled(
                    row,
                    6.0,
                    t.vif
                        .gamma_multiply(vif * if selected { 0.28 } else { 0.18 }),
                );
                if selected {
                    ui.painter().rect_stroke(
                        row,
                        6.0,
                        (1.0, t.vif.gamma_multiply(0.85)),
                        egui::StrokeKind::Inside,
                    );
                }
                ecris(
                    ui.painter(),
                    pos2(r.left(), r.center().y),
                    texte(&c.nom, 14.0, if selected { 650.0 } else { 550.0 }, t.encre),
                );
                let g = ui.painter().layout_job(texte(
                    if c.maison {
                        l("Fait pour ce film", "Made for this film")
                    } else {
                        l("Bibliothèque", "Library")
                    },
                    12.5,
                    450.0,
                    t.doux,
                ));
                ui.painter().galley(
                    pos2(r.right() - g.size().x, r.center().y - g.size().y / 2.0),
                    g,
                    t.doux,
                );
                touche(ui, &rep, &c.nom, selected, t);
            }
            if let Some((k, calque)) = self
                .couche_choisie
                .and_then(|k| p.calques.get(k).map(|c| (k, c)))
            {
                let layer_id = TrackId::Layer {
                    scene: self.choisi,
                    layer: k,
                };
                let flags = self.edition.flags(layer_id);
                let locked = self.edition.is_locked(layer_id);
                let kf_count = self.edition.layer_keyframe_count(self.choisi, k);
                let (debut, duree) = (p.debut, p.duree);
                let (nom_calque, maison) = (calque.nom.clone(), calque.maison);
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(t.creux)
                    .stroke((1.0, t.filet))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width() - 8.0);
                        ui.label(texte(
                            dis!("Calque #{} · {}", "Layer #{} · {}", k + 1, nom_calque),
                            13.5,
                            650.0,
                            t.encre,
                        ));
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            let badge = |ui: &mut Ui, label: &str, color: Color32| {
                                let g = ui.painter().layout_job(texte(label, 11.0, 620.0, color));
                                let (br, _) = ui.allocate_exact_size(
                                    vec2(g.size().x + 10.0, 18.0),
                                    Sense::hover(),
                                );
                                ui.painter().rect(
                                    br,
                                    4.0,
                                    color.gamma_multiply(0.14),
                                    (1.0, color.gamma_multiply(0.4)),
                                    egui::StrokeKind::Inside,
                                );
                                ui.painter().galley(br.center() - g.size() / 2.0, g, color);
                            };
                            badge(ui, &format!("KF: {kf_count}"), t.doux);
                            if locked {
                                badge(ui, l("Verrouillé", "Locked"), t.vif);
                            }
                            if flags.mute {
                                badge(ui, l("Muet", "Muted"), t.mal);
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(texte(
                            if maison {
                                l("Origine : fait pour ce film", "Origin: made for this film")
                            } else {
                                l("Origine : bibliothèque", "Origin: library")
                            },
                            12.5,
                            450.0,
                            t.doux,
                        ));
                        ui.label(texte(
                            dis!(
                                "Plage : {} → {}",
                                "Range: {} → {}",
                                heure(debut),
                                heure(debut + duree)
                            ),
                            12.5,
                            450.0,
                            t.doux,
                        ));
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if bouton(
                                ui,
                                if flags.lock {
                                    l("Déverrouiller", "Unlock")
                                } else {
                                    l("Verrouiller", "Lock")
                                },
                                flags.lock,
                                t,
                            )
                            .clicked()
                            {
                                let _ = self
                                    .edition
                                    .apply(EditCommand::ToggleLock { track: layer_id });
                            }
                            ui.add_enabled_ui(!locked, |ui| {
                                if bouton(
                                    ui,
                                    if flags.mute {
                                        l("Réactiver", "Unmute")
                                    } else {
                                        l("Muet", "Mute")
                                    },
                                    flags.mute,
                                    t,
                                )
                                .clicked()
                                {
                                    let _ = self
                                        .edition
                                        .apply(EditCommand::ToggleMute { track: layer_id });
                                }
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add_enabled_ui(!locked, |ui| {
                                if bouton(ui, l("Modifier le code", "Edit code"), true, t).clicked()
                                {
                                    self.volet = Volet::Code;
                                }
                            });
                            if bouton(ui, l("Fermer", "Clear"), false, t).clicked() {
                                self.couche_choisie = None;
                                let _ = self.edition.apply(EditCommand::SelectLayer {
                                    scene: self.choisi,
                                    layer: None,
                                });
                            }
                        });
                    });
            }
            panneaux::queue_summary_panel(ui, s, t);
        });
    }

    fn volet_code(&mut self, ui: &mut Ui, t: &Teintes) {
        if self.film.plans.is_empty() {
            ui.label(texte(
                l(
                    "Ce film n’a pas encore de plan.",
                    "This film has no scene yet.",
                ),
                14.0,
                450.0,
                t.doux,
            ));
            return;
        }
        let ecrit = self.film.code(self.brouillon.0);
        let en_cours = self.brouillon.0 != usize::MAX && self.brouillon.1 != ecrit;
        // The code follows the chosen scene, but never throws away what is being written.
        if self.brouillon.0 != self.choisi && !en_cours {
            self.brouillon = (self.choisi, self.film.code(self.choisi));
            self.faute = None;
        }
        let de = self.brouillon.0;
        let nom = self.film.plans.get(de).map_or("", |p| &p.cle);
        let fichier = self
            .film
            .fichier
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        ui.add_space(4.0);
        ui.label(texte(
            dis!("{fichier}, plan « {nom} »", "{fichier}, scene “{nom}”"),
            13.0,
            550.0,
            t.doux,
        ));
        if let Some(dit) = self.film.sans_code(de) {
            ui.add_space(8.0);
            ui.label(phrase(&dit, 13.5, t.doux));
            return;
        }
        let change = self.brouillon.1 != self.film.code(de);
        let bas = if change { 52.0 } else { 0.0 } + if self.faute.is_some() { 66.0 } else { 0.0 };
        let teintes = *t;
        ScrollArea::vertical()
            .auto_shrink(false)
            .max_height((ui.available_height() - bas).max(80.0))
            .show(ui, |ui| {
                let mut habit = |ui: &Ui, b: &dyn egui::TextBuffer, large: f32| {
                    ui.painter().layout_job(code(b.as_str(), &teintes, large))
                };
                let ecrite = ui.add(
                    TextEdit::multiline(&mut self.brouillon.1)
                        .code_editor()
                        .frame(egui::Frame::new())
                        .background_color(Color32::TRANSPARENT)
                        .desired_width(f32::INFINITY)
                        .layouter(&mut habit),
                );
                if ecrite.changed() {
                    self.faute = self.film.essaie(de, &self.brouillon.1);
                }
            });
        if let Some(f) = self.faute.clone() {
            alerte(ui, &f, t);
        }
        if change {
            ui.horizontal(|ui| {
                ui.add_enabled_ui(self.faute.is_none(), |ui| {
                    if bouton(ui, l("Appliquer au film", "Apply to the film"), true, t).clicked() {
                        self.faute = self.film.change(de, &self.brouillon.1).err();
                    }
                });
                if bouton(ui, l("Revenir au film", "Go back to the film"), false, t).clicked() {
                    self.brouillon.1 = self.film.code(de);
                    self.faute = None;
                }
            });
        }
    }
}
