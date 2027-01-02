//! Inspiration: bring a video, see how it is made, and keep what it teaches as skills in the atelier.

use crate::accueil::VIDEOS;
use crate::atelier::lis_image;
use crate::etude::{self, Etude, Lecture, Savoir, Source};
use crate::moteur::Moteur;
use crate::mouvement::{est_calme, eveil};
use crate::onglets::Qui;
use crate::style::{
    self, bouton, dessin, ecris, icone, l, miroite, phrase, texte, titre, touche, Teintes,
};
use eframe::egui::{
    self, pos2, vec2, Color32, ColorImage, Context, Frame, Margin, Rect, ScrollArea, Sense,
    TextEdit, TextureHandle, TextureOptions, Ui,
};
use ms_core::dis;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

pub enum Suite {
    /// To say to the AI: in the film on screen, or for a new one.
    Utilise(String),
    /// A skill to open in the atelier.
    Atelier(String),
    /// No AI is chosen yet.
    Modeles,
}
type Vue = (PathBuf, Option<ColorImage>);

pub struct PageInspiration {
    moteur: Moteur,
    etudes: Option<Vec<Etude>>,
    adresse: String,
    gout: String,
    cours: Option<Receiver<Result<Etude, String>>>,
    lecture: Option<Lecture>,
    faute: Option<String>,
    /// The study whose removal was asked once.
    retire: Option<PathBuf>,
    images: HashMap<PathBuf, Option<TextureHandle>>,
    vues: (Sender<Vue>, Receiver<Vue>),
}

fn teinte(hex: &str) -> Color32 {
    Color32::from_hex(hex).unwrap_or(Color32::GRAY)
}

impl PageInspiration {
    pub fn new(moteur: Moteur) -> Self {
        Self {
            moteur,
            etudes: None,
            adresse: String::new(),
            gout: String::new(),
            cours: None,
            lecture: None,
            faute: None,
            retire: None,
            images: HashMap::new(),
            vues: channel(),
        }
    }
    pub fn entre(&mut self) {
        let racine = etude::racine(&self.moteur);
        self.etudes.get_or_insert_with(|| Etude::toutes(&racine));
    }
    pub fn pret(&self) -> bool {
        self.cours.is_none() && self.lecture.is_none() && self.images.values().all(Option::is_some)
    }
    pub fn importe(&mut self, s: Source, ctx: &Context) {
        if self.cours.is_none() {
            let gout = std::mem::take(&mut self.gout);
            self.cours = Some(etude::mesure(&self.moteur, s, gout, ctx));
            (self.faute, self.adresse) = (None, String::new());
        }
    }
    fn fais_lire(&mut self, i: usize, qui: &Qui, ctx: &Context) {
        let e = self.etudes.as_ref().and_then(|l| l.get(i));
        self.lecture = e.and_then(|e| Lecture::lance(e, qui, ctx));
        self.faute = None;
    }
    /// Goes on while another page is on screen: the person does not have to wait here.
    pub fn suit(&mut self, qui: &Qui, ctx: &Context) {
        while let Ok((f, image)) = self.vues.1.try_recv() {
            let nom = f.to_string_lossy().into_owned();
            let image = image.unwrap_or_else(|| ColorImage::filled([1, 1], Color32::TRANSPARENT));
            let t = ctx.load_texture(nom, image, TextureOptions::LINEAR);
            self.images.insert(f, Some(t));
        }
        if let Some(r) = self.cours.as_ref().and_then(|c| c.try_recv().ok()) {
            self.cours = None;
            match r {
                Ok(e) => {
                    self.etudes.get_or_insert_default().insert(0, e);
                    // Bringing a video is asking for its skills.
                    if self.lecture.is_none() {
                        self.fais_lire(0, qui, ctx);
                    }
                }
                Err(e) => self.faute = Some(e),
            }
        }
        if let Some(r) = self.lecture.as_mut().and_then(Lecture::suit) {
            let Some(lu) = self.lecture.take() else {
                return;
            };
            let etudes = self.etudes.iter_mut().flatten();
            let e = etudes.into_iter().find(|e| e.dossier == lu.dossier);
            if let (Some(e), r) = (e, r) {
                self.faute = r.and_then(|l| etude::range(&self.moteur, e, l)).err();
            }
        }
    }
    fn image(&mut self, f: &Path, ctx: &Context) -> Option<TextureHandle> {
        if let Some(t) = self.images.get(f) {
            return t.clone();
        }
        self.images.insert(f.into(), None);
        let (envoi, f, ctx) = (self.vues.0.clone(), f.to_owned(), ctx.clone());
        self.moteur.rt.spawn_blocking(move || {
            let i = lis_image(&f);
            let _ = envoi.send((f, i));
            ctx.request_repaint();
        });
        None
    }

    pub fn page(&mut self, ui: &mut Ui, qui: &Qui, t: &Teintes) -> Option<Suite> {
        let mut suite = None;
        let ctx = ui.ctx().clone();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(1120.0));
            ui.spacing_mut().item_spacing.y = 0.0;
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 86.0), Sense::hover());
            ecris(
                ui.painter(),
                pos2(r.left(), r.top() + 40.0),
                titre("Inspiration", 32.0, t.encre),
            );
            self.apport(ui, t);
            if let Some(f) = &self.faute {
                ui.add_space(14.0);
                crate::ecran::alerte(ui, f, t);
            }
            ui.add_space(38.0);
            let etudes = self.etudes.clone().unwrap_or_default();
            for (i, e) in etudes.iter().enumerate() {
                if let Some(s) = ui
                    .push_id(&e.dossier, |ui| self.etude(ui, i, e, qui, &ctx, t))
                    .inner
                {
                    suite = Some(s);
                }
                ui.add_space(46.0);
            }
        });
        suite
    }

    /// Where a video comes in.
    fn apport(&mut self, ui: &mut Ui, t: &Teintes) {
        let ctx = ui.ctx().clone();
        let dessus = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let vif = eveil(&ctx, egui::Id::unique("inspiration-depot"), dessus);
        let mut o = crate::barre::ombre(34);
        o.offset = [0, 8];
        let mut voulu = None;
        Frame::new()
            .fill(t.surface.lerp_to_gamma(t.creux, vif))
            .corner_radius(18.0)
            .shadow(o)
            .inner_margin(Margin::same(22))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(titre(
                    l("Montre une vidéo que tu aimes. L’IA en tire des skills pour tes films.", "Show a video you like. The AI draws skills from it for your films."),
                    18.0,
                    t.encre,
                ));
                ui.add_space(6.0);
                ui.label(phrase(
                    l("Elle regarde le rythme, les coupes, les couleurs, le texte et les mouvements. Les skills se rangent dans ton atelier. Rien n’est copié de la vidéo.", "It looks at the pace, the cuts, the colours, the text and the movements. The skills go to your atelier. Nothing is copied from the video."),
                    14.0,
                    t.doux,
                ));
                ui.add_space(16.0);
                if self.cours.is_some() {
                    attends(ui, l("Mesure les coupes, le rythme et les couleurs", "Measures the cuts, the pace and the colours"), t);
                    return;
                }
                champ(ui, "inspiration-gout", &mut self.gout, l("Ce qui te plaît dedans, si tu veux le dire", "What you like in it, if you want to say"), t);
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if bouton(ui, l("Choisir une vidéo", "Choose a video"), true, t)
                        .on_hover_text(l("Ou dépose-la ici. Dix minutes sont lues au plus.", "Or drop it here. Ten minutes are read at most."))
                        .clicked()
                    {
                        let f = rfd::FileDialog::new().add_filter(l("Vidéos", "Videos"), &VIDEOS).pick_file();
                        voulu = f.map(Source::Fichier);
                    }
                    let large = (ui.available_width() - 130.0).max(160.0);
                    let rep = ui.allocate_ui(vec2(large, 40.0), |ui| {
                        champ(ui, "inspiration-lien", &mut self.adresse, l("ou colle l’adresse d’un fichier vidéo", "or paste the address of a video file"), t)
                    });
                    let entre = rep.inner && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let plein = !self.adresse.trim().is_empty();
                    ui.add_enabled_ui(plein, |ui| {
                        if bouton(ui, l("Étudier", "Study"), false, t).clicked() || (entre && plein) {
                            voulu = Some(Source::Lien(self.adresse.trim().to_owned()));
                        }
                    });
                });
            });
        if let Some(s) = voulu {
            self.importe(s, &ctx);
        }
    }

    fn etude(
        &mut self,
        ui: &mut Ui,
        i: usize,
        e: &Etude,
        qui: &Qui,
        ctx: &Context,
        t: &Teintes,
    ) -> Option<Suite> {
        let mut suite = None;
        let large = ui.available_width();
        let cote = large > 860.0;
        let image = if cote { large * 0.46 } else { large };
        let vue = e.planches.first().and_then(|p| self.image(p, ctx));
        let gauche = |ui: &mut Ui| {
            ui.set_width(image);
            let ratio = vue.as_ref().map_or(0.56, |v| {
                v.resolution_vec2().y / v.resolution_vec2().x.max(1.0)
            });
            let (r, _) = ui.allocate_exact_size(
                vec2(image, (image * ratio.clamp(0.1, 1.2)).max(60.0)),
                Sense::hover(),
            );
            ui.painter().rect_filled(r, 14.0, t.creux);
            if let Some(v) = &vue {
                egui::Image::new(v).corner_radius(14.0).paint_at(ui, r);
            }
            ui.add_space(14.0);
            rythme(ui, e, t);
            ui.add_space(12.0);
            nuancier(ui, e, t);
        };
        let lit = self
            .lecture
            .as_ref()
            .is_some_and(|l| l.dossier == e.dossier);
        let occupe = self.lecture.is_some();
        let mut droite = |ui: &mut Ui, moi: &mut Self| {
            ui.set_width(ui.available_width());
            ui.label(titre(e.nom.as_str(), 21.0, t.encre));
            ui.add_space(4.0);
            ui.label(texte(resume(e), 13.0, 460.0, t.doux));
            if !e.idee.is_empty() {
                ui.add_space(12.0);
                ui.label(phrase(e.idee.as_str(), 15.0, t.encre));
            }
            ui.add_space(14.0);
            if lit {
                attends(
                    ui,
                    l(
                        "L’IA regarde les images et écrit les skills",
                        "The AI looks at the pictures and writes the skills",
                    ),
                    t,
                );
            } else if e.skills.is_empty() {
                ui.label(phrase(
                    l(
                        "Mesurée, pas encore regardée par une IA.",
                        "Measured, not yet seen by an AI.",
                    ),
                    14.0,
                    t.doux,
                ));
            }
            for s in &e.skills {
                if savoir(ui, s, t) {
                    suite = Some(Suite::Atelier(s.id.clone()));
                }
            }
            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                if !e.skills.is_empty()
                    && bouton(
                        ui,
                        l("M’en servir pour un film", "Use it for a film"),
                        true,
                        t,
                    )
                    .clicked()
                {
                    let noms: Vec<&str> = e.skills.iter().map(|s| s.id.as_str()).collect();
                    suite = Some(Suite::Utilise(dis!(
                        "Travaille avec ces skills de l’atelier : {}. Mon sujet : ",
                        "Work with these skills of the atelier: {}. My subject: ",
                        noms.join(", ")
                    )));
                }
                ui.add_enabled_ui(!occupe, |ui| {
                    let mot = if e.skills.is_empty() {
                        l("Créer les skills", "Make the skills")
                    } else {
                        l("Regarder encore", "Look again")
                    };
                    if bouton(ui, mot, e.skills.is_empty(), t).clicked() {
                        if qui.ia.is_none() {
                            suite = Some(Suite::Modeles);
                        } else {
                            moi.fais_lire(i, qui, ctx);
                        }
                    }
                });
                let sur = moi.retire.as_ref() == Some(&e.dossier);
                let mot = if sur {
                    l(
                        "Oui, retirer. Les skills restent",
                        "Yes, remove. The skills stay",
                    )
                } else {
                    l("Retirer", "Remove")
                };
                ui.add_enabled_ui(!lit, |ui| {
                    if bouton(ui, mot, false, t).clicked() {
                        if sur {
                            moi.retire = None;
                            let _ = std::fs::remove_dir_all(&e.dossier);
                            moi.etudes
                                .iter_mut()
                                .for_each(|l| l.retain(|x| x.dossier != e.dossier));
                        } else {
                            moi.retire = Some(e.dossier.clone());
                        }
                    }
                });
            });
        };
        if cote {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 34.0;
                ui.vertical(gauche);
                ui.vertical(|ui| droite(ui, self));
            });
        } else {
            ui.vertical(gauche);
            ui.add_space(18.0);
            ui.vertical(|ui| droite(ui, self));
        }
        suite
    }
}

fn attends(ui: &mut Ui, mot: &str, t: &Teintes) {
    if est_calme(ui.ctx()) {
        ui.label(texte(mot, 14.0, 560.0, t.doux));
    } else {
        ui.label(miroite(mot, 14.0, ui.input(|i| i.time), t));
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(40));
    }
}
/// True when the person has just left it.
fn champ(ui: &mut Ui, id: &'static str, mots: &mut String, aide: &str, t: &Teintes) -> bool {
    let f = Frame::new()
        .fill(t.creux)
        .corner_radius(10.0)
        .inner_margin(Margin::symmetric(12, 9));
    f.show(ui, |ui| {
        let c = TextEdit::singleline(mots)
            .id(egui::Id::unique(id))
            .frame(Frame::new())
            .background_color(Color32::TRANSPARENT)
            .hint_text(texte(aide, 14.0, 430.0, t.doux))
            .desired_width(f32::INFINITY);
        ui.add(c).lost_focus()
    })
    .inner
}
/// « 14 plans en 23 s, un changement toutes les 1,6 s ».
fn resume(e: &Etude) -> String {
    let p = e.plans();
    let total: f32 = p.iter().sum();
    let virgule = crate::trace::virgule;
    if p.len() < 2 {
        return dis!(
            "Un seul plan de {} s",
            "A single shot of {} s",
            virgule(format!("{total:.1}"))
        );
    }
    // The list of shots stops at forty; the count does not.
    let n = e.mesure["rythme"]["plans"]
        .as_u64()
        .unwrap_or(p.len() as u64);
    let m = e.mesure["rythme"]["planMedian"]
        .as_f64()
        .unwrap_or_default();
    dis!(
        "{n} plans, la moitié durent moins de {} s",
        "{n} shots, half of them under {} s",
        virgule(format!("{m:.1}"))
    )
}
/// Each shot as wide as it lasts: a fast passage is seen at once.
fn rythme(ui: &mut Ui, e: &Etude, t: &Teintes) {
    let p = e.plans();
    let total: f32 = p.iter().sum();
    let (r, rep) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let vide = if p.len() > 1 { 2.0 } else { 0.0 };
    let place = (r.width() - vide * p.len().saturating_sub(1) as f32).max(1.0);
    let mut x = r.left();
    for d in &p {
        let l = d / total.max(0.01) * place;
        let un = Rect::from_min_size(pos2(x, r.top()), vec2(l.max(1.0), r.height()));
        ui.painter()
            .rect_filled(un, 4.0, t.encre.gamma_multiply(0.62));
        x += l + vide;
    }
    rep.on_hover_text(l(
        "Chaque bloc est un plan, large comme sa durée",
        "Each block is a shot, as wide as it lasts",
    ));
}
fn nuancier(ui: &mut Ui, e: &Etude, t: &Teintes) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 8.0);
        for (hex, _) in e.palette().iter().take(6) {
            let (r, rep) = ui.allocate_exact_size(vec2(92.0, 26.0), Sense::click());
            let vu = eveil(
                ui.ctx(),
                rep.id.with("vu"),
                rep.hovered() || rep.has_focus(),
            );
            let c = pos2(r.left() + 12.0, r.center().y);
            ui.painter().circle_filled(c, 12.0, t.creux);
            ui.painter().circle_filled(c, 10.0 + vu, teinte(hex));
            ecris(
                ui.painter(),
                pos2(r.left() + 30.0, r.center().y),
                style::machine(hex.as_str(), 12.0, t.doux),
            );
            touche(ui, &rep, &dis!("Copier {hex}", "Copy {hex}"), false, t);
            if rep.on_hover_text(l("Copier", "Copy")).clicked() {
                ui.ctx().copy_text(hex.clone());
            }
        }
    });
}
/// True when the person wants to read it.
fn savoir(ui: &mut Ui, s: &Savoir, t: &Teintes) -> bool {
    let large = ui.available_width();
    let mut job = phrase(s.dit.as_str(), 13.5, t.doux);
    job.wrap.max_width = large - 62.0;
    let dit = ui.painter().layout_job(job);
    let (r, rep) = ui.allocate_exact_size(vec2(large, dit.size().y + 46.0), Sense::click());
    let vu = eveil(
        ui.ctx(),
        rep.id.with("vu"),
        rep.hovered() || rep.has_focus(),
    );
    let fond = Rect::from_min_max(r.min + vec2(-12.0, 0.0), r.max);
    ui.painter()
        .rect_filled(fond, 12.0, t.creux.gamma_multiply(vu));
    dessin(
        ui.painter(),
        pos2(r.left() + 10.0, r.top() + 21.0),
        icone::INSPIRATION,
        17.0,
        t.encre,
    );
    ecris(
        ui.painter(),
        pos2(r.left() + 34.0, r.top() + 21.0),
        texte(s.nom.as_str(), 14.5, 640.0, t.encre),
    );
    ui.painter()
        .galley(pos2(r.left() + 34.0, r.top() + 34.0), dit, t.doux);
    touche(
        ui,
        &rep,
        &dis!(
            "Lire « {} » dans l’atelier",
            "Read “{}” in the atelier",
            s.nom
        ),
        false,
        t,
    );
    rep.clicked()
}
