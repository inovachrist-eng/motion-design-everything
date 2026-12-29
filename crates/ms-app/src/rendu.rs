//! From the scenes to the video: asking for it, following it, looking at it, and pointing at what is wrong.

use crate::barre::ombre;
use crate::ecran::{heure, Ecran};
use crate::lecteur::{Lecteur, Tour};
use crate::moteur::{etape, qualite, Suivi, QUALITES};
use crate::mouvement::eveil;
use crate::style::{
    self, bouton, bouton_icone, dessin, ecris, icone, l, phrase, puce, texte, touche, Teintes,
};
use eframe::egui::{
    self, pos2, vec2, Area, Color32, Frame, Id, Key, Margin, Popup, PopupCloseBehavior, Pos2, Rect,
    Sense, TextEdit, TextureOptions, Ui,
};
use ms_films::{AddRemark, Remark, Render, RenderStatus};

/// What the rest of the program says of this film, for one picture of the window.
#[derive(Default)]
pub(crate) struct Faits {
    pub id: String,
    pub peut: bool,
    pub video: bool,
    pub rendu: Option<Render>,
    /// The last one asked for, when it could not be made.
    pub rate: Option<Render>,
    pub retours: Vec<Remark>,
    pub qualite: String,
}

/// The words of the engine that name the fault, out of a report written for programs.
pub(crate) fn pourquoi(rapport: &str) -> String {
    let nommee = rapport.split("\"error\"").nth(1).unwrap_or(rapport);
    let dit = nommee
        .split_once("\"message\": \"")
        .and_then(|(_, m)| m.split_once("\",\n"))
        .map(|(m, _)| m.replace("\\\"", "\""));
    let dit = dit.or_else(|| {
        let mut l = rapport.lines().map(str::trim);
        l.rfind(|l| l.chars().any(char::is_alphabetic))
            .map(str::to_owned)
    });
    dit.map_or_else(|| "?".into(), |m| m.chars().take(400).collect())
}

/// A line of a menu: what is chosen, and what it is for.
fn ligne(ui: &mut Ui, nom: &str, dit: &str, ici: bool, t: &Teintes) -> bool {
    let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let vu = eveil(
        ui.ctx(),
        rep.id.with("vu"),
        rep.hovered() || rep.has_focus(),
    );
    ui.painter().rect_filled(b, 9.0, t.creux.gamma_multiply(vu));
    if ici {
        dessin(
            ui.painter(),
            pos2(b.left() + 17.0, b.center().y),
            icone::FAIT,
            15.0,
            t.encre,
        );
    }
    ecris(
        ui.painter(),
        pos2(b.left() + 34.0, b.center().y - 9.0),
        texte(nom, 13.5, 600.0, t.encre),
    );
    ecris(
        ui.painter(),
        pos2(b.left() + 34.0, b.center().y + 9.0),
        texte(dit, 12.0, 440.0, t.doux),
    );
    touche(ui, &rep, nom, ici, t);
    rep.clicked()
}

impl Ecran {
    /// Takes what changed outside, and keeps the player on the moment the person looks at.
    pub(crate) fn faits(&mut self, ctx: &egui::Context, s: &Suivi) -> Faits {
        let mut e = s.etat();
        let direct = e.direct.take();
        let Some(o) = e
            .ouvert
            .clone()
            .filter(|o| Some(o.dossier.as_path()) == self.film.fichier.parent())
        else {
            return Faits::default();
        };
        let f = Faits {
            rendu: e.rendu(&o.id).cloned(),
            rate: e.rate(&o.id).filter(|r| r.id != self.echec_vu).cloned(),
            peut: o.peut,
            video: o.video.is_some(),
            retours: o.retours.into_iter().filter(|r| !r.done).collect(),
            qualite: self
                .qualite
                .clone()
                .or(e.reglages.as_ref().map(|r| r.profile.clone()))
                .unwrap_or_else(|| "preview".into()),
            id: o.id,
        };
        drop(e);
        if let Some(i) = direct {
            self.direct = Some(ctx.load_texture("direct", i, TextureOptions::LINEAR));
        }
        if f.rendu.is_none() {
            self.direct = None;
        }
        if o.video != self.video {
            let ecrit = self.film.fichier.metadata().and_then(|m| m.modified()).ok();
            // Opened: a video older than the text of the film would tell another one.
            self.voit_video = o
                .video
                .as_ref()
                .is_some_and(|v| self.video.is_some() || ecrit.is_none_or(|e| v.1 >= e));
            (self.video, self.lecteur, self.dernier) = (o.video, None, -1.0);
        }
        f
    }

    pub(crate) fn joue_video(&mut self, ctx: &egui::Context) {
        let Some((fichier, _)) = self.video.clone().filter(|_| self.voit_video) else {
            return;
        };
        let (format, ffmpeg) = (self.format(), self.ffmpeg.clone());
        let v = self
            .lecteur
            .get_or_insert_with(|| Lecteur::new(ffmpeg, fichier, format));
        let ailleurs = (self.temps - self.dernier).abs() > 0.001;
        // While the hand moves on the film, one picture at a time is enough.
        if self.lecture != self.lisait || (ailleurs && (self.lecture || !v.occupe())) {
            v.va(ctx, self.temps, self.lecture);
            (self.lisait, self.dernier) = (self.lecture, self.temps);
        }
        match v.avance(ctx) {
            Tour::A(t) if self.lecture => {
                self.va(t);
                self.dernier = self.temps;
            }
            Tour::Fini => (self.lecture, self.lisait) = (false, false),
            _ => {}
        }
    }

    /// At the top right: the video being made, or how to ask for it.
    pub(crate) fn commandes(&mut self, ui: &mut Ui, s: &Suivi, f: &Faits, t: &Teintes) {
        if let Some(r) = &f.rendu {
            if bouton_icone(
                ui,
                icone::FERMER,
                l("Arrêter la vidéo", "Stop the video"),
                false,
                t,
            )
            .clicked()
            {
                s.arrete(&r.id);
            }
            let part = f32::from(r.progress) / 100.0;
            let mots = if r.status == RenderStatus::Running {
                format!("{}   {} %", etape(r), r.progress)
            } else {
                etape(r)
            };
            let g = style::etiquette(ui.painter(), &mots, 13.5, 560.0, t.encre, 320.0);
            let (b, rep) = ui.allocate_exact_size(vec2(g.size().x + 34.0, 36.0), Sense::hover());
            rep.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, &mots)
            });
            let c = pos2(b.left() + 14.0, b.center().y);
            ui.painter().circle_stroke(c, 8.0, (2.5, t.filet));
            let arc: Vec<Pos2> = (0..=40)
                .map(|i| {
                    (i as f32 / 40.0 * part) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2
                })
                .map(|a| c + vec2(a.cos(), a.sin()) * 8.0)
                .collect();
            ui.painter().add(egui::Shape::line(arc, (2.5, t.vif)));
            ui.painter().galley(
                pos2(b.left() + 32.0, b.center().y - g.size().y / 2.0),
                g,
                t.encre,
            );
            return;
        }
        if f.peut && !self.film.plans.is_empty() {
            let menu = bouton_icone(
                ui,
                icone::BAS,
                l("Choisir la qualité", "Choose the quality"),
                false,
                t,
            );
            Popup::menu(&menu)
                .gap(6.0)
                .frame(
                    Frame::new()
                        .fill(t.surface)
                        .corner_radius(14.0)
                        .inner_margin(Margin::same(8))
                        .stroke((1.0, t.filet))
                        .shadow(ombre(120)),
                )
                .close_behavior(PopupCloseBehavior::CloseOnClick)
                .show(|ui| {
                    ui.set_width(270.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for q in QUALITES {
                        let (nom, dit) = qualite(q);
                        if ligne(ui, nom, dit, q == f.qualite, t) {
                            self.qualite = Some(q.into());
                        }
                    }
                });
            if bouton(ui, l("Faire la vidéo", "Make the video"), true, t)
                .on_hover_text(format!(
                    "{} : {}",
                    l("Qualité", "Quality"),
                    qualite(&f.qualite).0
                ))
                .clicked()
            {
                s.rends(&f.id, &f.qualite);
            }
            if let Some(r) = &f.rate {
                self.echec(ui, r, t);
            }
        }
        if f.video {
            ui.add_space(6.0);
            if puce(
                ui,
                icone::COMMENTER,
                l("Commenter", "Comment"),
                self.commente,
                t,
            )
            .on_hover_text(l(
                "Montre sur l’image ce qui ne va pas",
                "Show on the picture what is wrong",
            ))
            .clicked()
            {
                (self.commente, self.lecture, self.note) = (!self.commente, false, None);
                self.voit_video = true;
            }
            let (d, nom, dit) = if self.voit_video {
                (
                    icone::CREATION,
                    l("Voir les plans", "See the scenes"),
                    l(
                        "Une image par plan, telle qu’écrite maintenant",
                        "One picture for each scene, as written now",
                    ),
                )
            } else {
                (
                    icone::VIDEO,
                    l("Voir la vidéo", "Watch the video"),
                    l("La dernière vidéo faite", "The last video made"),
                )
            };
            if puce(ui, d, nom, false, t).on_hover_text(dit).clicked() {
                self.voit_video = !self.voit_video;
                (self.lecture, self.commente, self.dernier) = (false, false, -1.0);
            }
        }
    }

    /// A video that could not be made says why, and offers to hand it to the AI.
    fn echec(&mut self, ui: &mut Ui, r: &Render, t: &Teintes) {
        let mots = pourquoi(r.error.as_deref().unwrap_or_default());
        ui.add_space(6.0);
        let rep = puce(
            ui,
            icone::ALERTE,
            l(
                "La vidéo n’a pas pu être faite",
                "The video could not be made",
            ),
            true,
            t,
        );
        Popup::menu(&rep)
            .gap(6.0)
            .frame(
                Frame::new()
                    .fill(t.surface)
                    .corner_radius(14.0)
                    .inner_margin(Margin::same(16))
                    .stroke((1.0, t.filet))
                    .shadow(ombre(120)),
            )
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(320.0);
                ui.label(texte(
                    l("Ce que dit le moteur", "What the engine says"),
                    13.0,
                    640.0,
                    t.encre,
                ));
                ui.vertical(|ui| ui.label(phrase(mots.as_str(), 13.5, t.doux)));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if bouton(ui, l("Demander à l’IA", "Ask the AI"), true, t).clicked() {
                        self.a_dire = Some(format!(
                            "{} {mots}",
                            l(
                                "La vidéo n’a pas pu être faite. Corrige le film. Le moteur dit :",
                                "The video could not be made. Fix the film. The engine says:"
                            )
                        ));
                        self.echec_vu.clone_from(&r.id);
                        ui.close();
                    }
                    if puce(ui, "", l("Masquer", "Hide"), false, t).clicked() {
                        self.echec_vu.clone_from(&r.id);
                        ui.close();
                    }
                });
            });
    }

    /// The places the person pointed at, and the one being written.
    pub(crate) fn retours(&mut self, ui: &mut Ui, image: Rect, s: &Suivi, f: &Faits, t: &Teintes) {
        if !self.voit_video {
            return;
        }
        let ici =
            |x: f64, y: f64| image.min + vec2(x as f32 * image.width(), y as f32 * image.height());
        for (i, r) in f.retours.iter().enumerate() {
            let (Some(x), Some(y), Some(quand)) = (r.x, r.y, r.at_sec) else {
                continue;
            };
            if self.lecture || (quand as f32 - self.temps).abs() > 1.0 {
                continue;
            }
            let c = ici(x, y);
            let rep = ui.interact(
                Rect::from_center_size(c, vec2(30.0, 30.0)),
                ui.scope_id().with(("retour", &r.id)),
                Sense::click(),
            );
            let vu = eveil(
                ui.ctx(),
                rep.id.with("vu"),
                rep.hovered() || rep.has_focus(),
            );
            ui.painter().circle(
                c,
                12.0 + 2.0 * vu,
                Color32::WHITE,
                (2.0, Color32::from_black_alpha(90)),
            );
            style::ecris_au_centre(
                ui.painter(),
                c,
                texte(format!("{}", i + 1), 12.5, 680.0, Color32::BLACK),
            );
            touche(ui, &rep, &r.text, false, t);
            Popup::menu(&rep)
                .gap(8.0)
                .frame(
                    Frame::new()
                        .fill(t.surface)
                        .corner_radius(14.0)
                        .inner_margin(Margin::same(14))
                        .shadow(ombre(120)),
                )
                .show(|ui| {
                    ui.set_width(270.0);
                    // In a menu, a line is stretched to both sides: words are not.
                    ui.vertical(|ui| ui.label(phrase(r.text.as_str(), 14.0, t.encre)));
                    if let Some(a) = &r.answer {
                        let dit = format!("{} {a}", l("L’IA :", "The AI:"));
                        ui.vertical(|ui| ui.label(phrase(dit, 13.0, t.doux)));
                    }
                    if bouton(ui, l("C’est réglé", "It is fixed"), false, t).clicked() {
                        s.regle(&f.id, &r.id);
                        ui.close();
                    }
                });
        }
        let Some((place, mots)) = &mut self.note else {
            return;
        };
        let c = ici(place[0].into(), place[1].into());
        ui.painter().circle(
            c,
            12.0,
            Color32::WHITE,
            (2.0, Color32::from_black_alpha(90)),
        );
        let mut fin = None;
        let gauche = c.x > image.center().x;
        Area::new(Id::unique("note"))
            .fixed_pos(c + vec2(if gauche { -20.0 } else { 20.0 }, -20.0))
            .pivot(if gauche {
                egui::Align2::RIGHT_TOP
            } else {
                egui::Align2::LEFT_TOP
            })
            .show(ui.ctx(), |ui| {
                Frame::new()
                    .fill(t.surface)
                    .corner_radius(16.0)
                    .inner_margin(Margin::same(12))
                    .shadow(ombre(120))
                    .show(ui, |ui| {
                        ui.set_width(290.0);
                        let champ = TextEdit::multiline(mots)
                            .id(Id::unique("note-mots"))
                            .frame(Frame::new())
                            .background_color(Color32::TRANSPARENT)
                            .hint_text(texte(
                                l("Que faut-il changer ici ?", "What must change here?"),
                                14.0,
                                430.0,
                                t.doux,
                            ))
                            .font(egui::FontId::proportional(14.0))
                            .desired_rows(2)
                            .return_key(egui::KeyboardShortcut::new(
                                egui::Modifiers::SHIFT,
                                Key::Enter,
                            ))
                            .desired_width(f32::INFINITY);
                        ui.add(champ).request_focus();
                        let vide = mots.trim().is_empty();
                        ui.horizontal(|ui| {
                            ui.add_enabled_ui(!vide, |ui| {
                                let entree =
                                    ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift);
                                if bouton(ui, l("Noter", "Note it"), true, t).clicked()
                                    || (entree && !vide)
                                {
                                    fin = Some(true);
                                }
                            });
                            if bouton(ui, l("Annuler", "Cancel"), false, t).clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                fin = Some(false);
                            }
                        });
                    });
            });
        if let Some(garde) = fin {
            let (place, mots) = self.note.take().expect("just written");
            if garde {
                let nom = self
                    .video
                    .as_ref()
                    .and_then(|v| v.0.file_name())
                    .map(|n| n.to_string_lossy().into_owned());
                s.commente(
                    &f.id,
                    AddRemark {
                        at_sec: Some(self.temps.into()),
                        x: Some(place[0].into()),
                        y: Some(place[1].into()),
                        scene: self.film.plans.get(self.choisi).map(|p| p.cle.clone()),
                        video: nom,
                        text: mots.trim().to_owned(),
                    },
                );
                self.a_dire = Some(if style::anglais() {
                    format!(
                        "Read my remarks on the video (the last one is at {}) and correct them.",
                        heure(self.temps)
                    )
                } else {
                    format!(
                        "Lis mes retours sur la vidéo (le dernier est à {}) et corrige.",
                        heure(self.temps)
                    )
                });
            }
            self.commente = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::pourquoi;

    #[test]
    fn a_failure_is_said_in_one_sentence() {
        let r = "\"actual\": \"mde/v5\"\n },\n {\n \"severity\": \"error\",\n \"code\": \"X\",\n \"message\": \"Import \\\"a\\\" is never used.\",\n \"suggestion\": \"Use it.\"\n }";
        assert_eq!(pourquoi(r), "Import \"a\" is never used.");
        assert_eq!(pourquoi("  at x\npolice absente\n}\n"), "police absente");
        assert_eq!(pourquoi(""), "?");
    }
}
