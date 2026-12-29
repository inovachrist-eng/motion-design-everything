//! The workspace: the film takes all the room. In montage, the timeline and the scene come around it.

use crate::film::{Film, Geste};
use crate::images::Images;
use crate::lecteur::Lecteur;
use crate::moteur::Suivi;
use crate::mouvement::{eveil, glisse, TRAJET};
use crate::rendu::Faits;
use crate::style::{self, bouton_icone, dessin, ecris, icone, l, puce, Teintes};
use crate::volets::Volet;
use eframe::egui::{
    self, epaint::RectShape, pos2, vec2, Color32, Frame, Margin, Mesh, Panel, Rect, Sense, Ui,
};
use std::path::{Path, PathBuf};

pub(crate) struct Ecran {
    pub film: Film,
    pub vues: Images,
    pub temps: f32,
    pub lecture: bool,
    pub choisi: usize,
    /// Points of the screen for one second.
    pub zoom: f32,
    pub volet: Volet,
    /// The scene as the person is writing it, and the scene it belongs to.
    pub brouillon: (usize, String),
    pub faute: Option<String>,
    pub sombre: bool,
    /// The layer of the chosen scene under the pointer, in the timeline or beside: both show it.
    pub vise: Option<usize>,
    pub vise_ici: bool,
    pub montage: bool,
    /// The scene whose end is being pulled, and the length it would have.
    pub tire: Option<(usize, f32)>,
    /// The scene shown before this one, that goes away.
    avant: (usize, usize),
    regarde: f64,
    /// The scenes no longer fall where the recorded voice says them.
    voix_a_cote: bool,
    pub ffmpeg: PathBuf,
    /// The newest video, and when it was made.
    pub video: Option<(PathBuf, std::time::SystemTime)>,
    pub voit_video: bool,
    pub lecteur: Option<Lecteur>,
    /// The last moment the player gave, and whether it was playing.
    pub dernier: f32,
    pub lisait: bool,
    /// The picture that is being drawn for the video.
    pub direct: Option<egui::TextureHandle>,
    pub qualite: Option<String>,
    pub commente: bool,
    /// A place of the picture, from 0 to 1, and what is said of it.
    pub note: Option<([f32; 2], String)>,
    /// Words ready for the AI.
    pub a_dire: Option<String>,
    /// The failed video the person already knows about.
    pub echec_vu: String,
}

pub(crate) fn heure(t: f32) -> String {
    let s = t.max(0.0);
    format!("{}:{:04.1}", (s / 60.0) as u32, s % 60.0)
}
fn entier() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}

/// One picture for each scene: the one drawn in its middle.
fn milieu(dossier: &Path, plans: usize) -> Vec<PathBuf> {
    let faits = ms_films::pictures::drawn(dossier);
    let de = |i: usize| {
        let siens: Vec<&PathBuf> = faits.iter().filter(|f| f.0 == i).map(|f| &f.1).collect();
        siens
            .get(siens.len() / 2)
            .map_or_else(PathBuf::new, |p| (*p).clone())
    };
    (0..plans).map(de).collect()
}

impl Ecran {
    pub fn new(
        ctx: &egui::Context,
        fichier: &Path,
        titre: &str,
        images: Vec<PathBuf>,
        ffmpeg: PathBuf,
    ) -> Result<Self, String> {
        let film = if fichier.is_file() {
            Film::ouvre(fichier)?
        } else {
            Film::neuf(fichier, titre)
        };
        let images = if images.is_empty() {
            milieu(fichier.parent().unwrap_or(Path::new(".")), film.plans.len())
        } else {
            images
        };
        Ok(Self {
            vues: Images::new(ctx, images),
            film,
            temps: 0.0,
            lecture: false,
            choisi: 0,
            // Chosen by the timeline, once it knows its width.
            zoom: 0.0,
            volet: Volet::Plan,
            brouillon: (usize::MAX, String::new()),
            faute: None,
            sombre: true,
            vise: None,
            vise_ici: false,
            montage: false,
            tire: None,
            avant: (0, 0),
            regarde: 0.0,
            voix_a_cote: false,
            ffmpeg,
            video: None,
            voit_video: false,
            lecteur: None,
            dernier: -1.0,
            lisait: false,
            direct: None,
            qualite: None,
            commente: false,
            note: None,
            a_dire: None,
            echec_vu: String::new(),
        })
    }
    /// Width over height.
    pub fn format(&self) -> f32 {
        match self.film.format.as_str() {
            "9:16" => 9.0 / 16.0,
            "1:1" => 1.0,
            "4:5" => 0.8,
            _ => 16.0 / 9.0,
        }
    }
    /// Goes to a moment; the scene that plays then is the one being worked on.
    pub fn va(&mut self, t: f32) {
        self.temps = t.clamp(0.0, (self.film.duree() - 0.01).max(0.0));
        self.choisi = self.film.plan_a(self.temps);
    }
    pub fn va_au_plan(&mut self, i: usize) {
        if let Some(p) = self.film.plans.get(i) {
            self.va(p.debut);
        }
    }
    /// The film is no longer the same: the places on the clock have moved.
    fn change(&mut self, ctx: &egui::Context, plan: usize) {
        self.brouillon.0 = usize::MAX;
        self.choisi = plan.min(self.film.plans.len().saturating_sub(1));
        let dossier = self
            .film
            .fichier
            .parent()
            .unwrap_or(Path::new("."))
            .to_owned();
        if self.film.plans.len() != self.vues.nombre() {
            self.vues = Images::new(ctx, milieu(&dossier, self.film.plans.len()));
        }
        self.va_au_plan(self.choisi);
    }
    pub fn annule(&mut self, ctx: &egui::Context) {
        self.faute = self.film.annule().err();
        self.voix_a_cote &= self.film.peut_annuler();
        self.change(ctx, self.choisi);
    }
    pub fn monte(&mut self, ctx: &egui::Context, g: Geste) {
        match self.film.monte(self.choisi, g) {
            Ok(i) => {
                // The pictures follow their scene.
                self.vues.suit(self.choisi, g);
                self.faute = None;
                self.voix_a_cote = !self.film.onde.is_empty();
                self.change(ctx, i);
            }
            Err(e) => self.faute = Some(e),
        }
    }
    pub fn dure(&mut self, ctx: &egui::Context, i: usize, s: f32) {
        let t = self.temps;
        self.faute = self.film.dure(i, s).err();
        self.voix_a_cote |= self.faute.is_none() && !self.film.onde.is_empty();
        self.change(ctx, i);
        if self.film.plan_a(t) == i {
            self.va(t);
        }
    }

    fn tete(&mut self, ui: &mut Ui, s: &Suivi, f: &Faits, t: &Teintes) {
        let ctx = ui.ctx().clone();
        ui.horizontal_centered(|ui| {
            let r = ui.available_rect_before_wrap();
            let fin = ecris(
                ui.painter(),
                pos2(r.left(), r.center().y),
                style::titre(&self.film.titre, 19.0, t.encre),
            );
            let n = self.film.plans.len();
            if n > 0 {
                let voix = if self.voix_a_cote {
                    l(
                        "   La voix n’a pas bougé avec les plans : elle sera à refaire.",
                        "   The voice did not move with the scenes: it will have to be made again.",
                    )
                } else {
                    ""
                };
                let faits = format!(
                    "{}   {}   {n} {}{voix}",
                    heure(self.film.duree()),
                    self.film.format,
                    if n > 1 {
                        l("plans", "scenes")
                    } else {
                        l("plan", "scene")
                    }
                );
                ecris(
                    ui.painter(),
                    pos2(fin.right() + 18.0, r.center().y + 1.0),
                    style::texte(faits, 13.0, 450.0, t.doux),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.commandes(ui, s, f, t);
                if self.film.peut_annuler()
                    && puce(
                        ui,
                        icone::ANNULER,
                        l("Annuler le changement", "Undo the change"),
                        false,
                        t,
                    )
                    .clicked()
                {
                    self.annule(&ctx);
                }
            });
        });
    }

    fn apercu(&mut self, ui: &mut Ui, place: Rect) -> Rect {
        let format = self.format();
        let large = place.width().min(place.height() * format).max(40.0);
        let image = Rect::from_center_size(place.center(), vec2(large, large / format));
        let p = ui.painter();
        p.add(
            egui::Shadow {
                offset: [0, 16],
                blur: 48,
                spread: 0,
                color: Color32::from_black_alpha(if self.sombre { 130 } else { 60 }),
            }
            .as_shape(image, 12.0),
        );
        p.rect_filled(image, 12.0, Color32::from_rgb(7, 8, 15));
        if self.avant.1 != self.choisi {
            self.avant = (self.avant.1, self.choisi);
        }
        let venu = glisse(
            ui.ctx(),
            ui.scope_id().with("venu"),
            self.choisi as f32,
            TRAJET,
        );
        // The way from one scene number to the next, told as 0 to 1.
        let (de, vers) = (self.avant.0 as f32, self.choisi as f32);
        let part = if de == vers {
            1.0
        } else {
            ((venu - de) / (vers - de)).clamp(0.0, 1.0)
        };
        let montre = |i: usize, voile: f32| {
            let v = self.vues.grande(i)?;
            p.add(
                RectShape::filled(image, 12.0, Color32::WHITE.gamma_multiply(voile))
                    .with_texture(v.id(), entier()),
            );
            Some(())
        };
        if part < 1.0 && !self.lecture {
            montre(self.avant.0, 1.0);
        }
        let film = self.lecteur.as_ref().filter(|_| self.voit_video);
        let vue = self.direct.as_ref().or(film.and_then(Lecteur::image));
        if let Some(v) = vue {
            p.add(RectShape::filled(image, 12.0, Color32::WHITE).with_texture(v.id(), entier()));
        } else if montre(self.choisi, if self.lecture { 1.0 } else { part }).is_none() {
            let (haut, bas) = if self.film.plans.is_empty() {
                (
                    l("Ton film apparaîtra ici.", "Your film will appear here."),
                    l("Dis ce que tu veux dans la barre du bas : l’IA écrit les plans, un par un.", "Say what you want in the bar below: the AI writes the scenes, one by one."),
                )
            } else {
                (
                    l(
                        "Ce plan n’est pas encore dessiné.",
                        "This scene is not drawn yet.",
                    ),
                    l(
                        "Demande une image à l’IA, ou clique sur « Faire la vidéo ».",
                        "Ask the AI for a picture, or press “Make the video”.",
                    ),
                )
            };
            style::ecris_au_centre(
                p,
                image.center() - vec2(0.0, 13.0),
                style::titre(haut, 18.0, style::SOMBRE.encre),
            );
            style::ecris_au_centre(
                p,
                image.center() + vec2(0.0, 13.0),
                style::texte(bas, 13.5, 450.0, style::SOMBRE.doux),
            );
        }
        p.rect_stroke(
            image,
            12.0,
            (1.0, Color32::from_white_alpha(22)),
            egui::StrokeKind::Inside,
        );
        // A press on the film plays it.
        let rep = ui.interact(image, ui.scope_id().with("image"), Sense::click());
        rep.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                true,
                if self.lecture {
                    "Pause"
                } else {
                    l("Lire", "Play")
                },
            )
        });
        if self.commente {
            if rep.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            }
            if let (true, Some(a)) = (rep.clicked(), rep.interact_pointer_pos()) {
                let part = (a - image.min) / image.size();
                self.note = Some(([part.x, part.y], String::new()));
            }
        } else if rep.clicked() && !self.film.plans.is_empty() {
            self.lecture = !self.lecture;
        }
        let dit = eveil(
            ui.ctx(),
            rep.id.with("dit"),
            (rep.hovered() || rep.has_focus())
                && !self.lecture
                && !self.commente
                && !self.film.plans.is_empty(),
        );
        if dit > 0.01 {
            let p = ui.painter();
            p.circle_filled(
                image.center(),
                26.0 + 6.0 * dit,
                Color32::from_black_alpha((150.0 * dit) as u8),
            );
            style::dessin_a(
                p,
                image.center() + vec2(1.5, 0.0),
                icone::LIRE,
                22.0,
                0.8 + 0.2 * dit,
                Color32::WHITE.gamma_multiply(dit),
            );
        }
        image
    }

    /// Under the film: play, the time, and the whole film as its voice. What has played is in ink.
    fn transport(&mut self, ui: &mut Ui, bas: Rect, t: &Teintes) {
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(bas)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            |ui| {
                if bouton_icone(
                    ui,
                    icone::AVANT,
                    l("Plan précédent", "Previous scene"),
                    false,
                    t,
                )
                .clicked()
                {
                    self.va_au_plan(self.choisi.saturating_sub(1));
                }
                let (d, nom) = if self.lecture {
                    (icone::PAUSE, "Pause")
                } else {
                    (icone::LIRE, l("Lire", "Play"))
                };
                if bouton_icone(ui, d, nom, true, t).clicked() {
                    self.lecture = !self.lecture;
                }
                if bouton_icone(ui, icone::APRES, l("Plan suivant", "Next scene"), false, t)
                    .clicked()
                {
                    self.va_au_plan(self.choisi + 1);
                }
                ui.add_space(4.0);
                let r = ui.available_rect_before_wrap();
                let fin = ecris(
                    ui.painter(),
                    pos2(r.left(), r.center().y),
                    style::chiffres(heure(self.temps), 13.5, t.encre),
                );
                let nom = self.film.plans.get(self.choisi).map_or("", |p| &p.cle);
                if self.montage {
                    ecris(
                        ui.painter(),
                        pos2(fin.right() + 14.0, r.center().y),
                        style::texte(nom, 13.5, 600.0, t.doux),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.outils(ui, t)
                    });
                    return;
                }
                let g = style::etiquette(ui.painter(), nom, 13.0, 560.0, t.doux, 130.0);
                ui.painter().galley(
                    pos2(r.right() - g.size().x, r.center().y - g.size().y / 2.0),
                    g.clone(),
                    t.doux,
                );
                let onde = Rect::from_min_max(
                    pos2(r.left() + 66.0, r.top()),
                    pos2(r.right() - g.size().x - 16.0, r.bottom()),
                );
                self.onde(ui, onde, t);
            },
        );
    }

    fn onde(&mut self, ui: &mut Ui, r: Rect, t: &Teintes) {
        let duree = self.film.duree();
        if r.width() < 60.0 || duree <= 0.0 {
            return;
        }
        let rep = ui.interact(r, ui.scope_id().with("onde"), Sense::click_and_drag());
        rep.widget_info(|| {
            egui::WidgetInfo::slider(
                true,
                self.temps as f64,
                l("Moment du film", "Moment of the film"),
            )
        });
        if let Some(p) = rep.interact_pointer_pos() {
            self.lecture = false;
            self.va((p.x - r.left()) / r.width() * duree);
        }
        let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered() || rep.dragged());
        let (pas, n) = (4.0, (r.width() / 4.0) as usize);
        let son = &self.film.onde;
        let moyen = |i: usize| {
            let place = |i: usize| {
                ((i as f32 / n as f32 * duree * crate::film::ONDE as f32) as usize).min(son.len())
            };
            let s = &son[place(i)..place(i + 1)];
            s.iter().sum::<f32>() / s.len().max(1) as f32
        };
        // Against the loudest: a phrase and a silence must not look the same.
        let fort = (0..n).map(moyen).fold(0.001, f32::max);
        let vise = rep.hover_pos().map(|p| p.x);
        for i in 0..n {
            let a = i as f32 / n as f32 * duree;
            let h = if son.is_empty() {
                // No voice yet: each scene is a wave of its own.
                let p = &self.film.plans[self.film.plan_a(a)];
                0.2 + 0.5
                    * (((a - p.debut) / p.duree.max(0.1)) * std::f32::consts::PI)
                        .sin()
                        .max(0.0)
            } else {
                (moyen(i) / fort).powf(1.5)
            };
            let x = r.left() + i as f32 * pas;
            let pres = vise.map_or(0.0, |v| (1.0 - (x - v).abs() / 46.0).max(0.0)) * vu;
            let h = (h * 28.0 * (1.0 + 0.35 * pres)).max(2.5);
            let passe = a <= self.temps && self.temps > 0.0;
            let encre = if passe {
                t.encre
            } else {
                t.doux.gamma_multiply(0.42 + 0.4 * pres)
            };
            ui.painter().rect_filled(
                Rect::from_center_size(pos2(x + 1.25, r.center().y), vec2(2.5, h)),
                1.25,
                encre,
            );
        }
        if let Some(x) = vise.filter(|_| vu > 0.05) {
            let s = ((x - r.left()) / r.width() * duree).clamp(0.0, duree);
            let i = self.film.plan_a(s);
            let mut p = ui
                .ctx()
                .layer_painter(egui::LayerId::new(egui::Order::Tooltip, rep.id));
            p.set_opacity(vu);
            let g = p.layout_job(style::texte(
                format!("{}  {}", heure(s), self.film.plans[i].cle),
                12.0,
                560.0,
                t.surface,
            ));
            let l = g.size().x + 20.0;
            let b = Rect::from_min_size(
                pos2(
                    (x - l / 2.0).clamp(r.left(), (r.right() - l).max(r.left())),
                    r.top() - 24.0,
                ),
                vec2(l, 25.0),
            );
            p.rect_filled(b, 12.5, t.encre);
            p.galley(b.center() - g.size() / 2.0, g, t.surface);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    /// The gestures of montage on the chosen scene.
    fn outils(&mut self, ui: &mut Ui, t: &Teintes) {
        let ctx = ui.ctx().clone();
        ui.spacing_mut().item_spacing.x = 2.0;
        if bouton_icone(
            ui,
            icone::PLUS_PRES,
            l("Agrandir la frise", "Zoom in on the timeline"),
            false,
            t,
        )
        .clicked()
        {
            self.zoom = (self.zoom * 1.4).min(120.0);
        }
        if bouton_icone(
            ui,
            icone::PLUS_LOIN,
            l("Réduire la frise", "Zoom out of the timeline"),
            false,
            t,
        )
        .clicked()
        {
            self.zoom = (self.zoom / 1.4).max(1.5);
        }
        ui.add_space(14.0);
        let (i, n) = (self.choisi, self.film.plans.len());
        let Some((debut, duree)) = self.film.plans.get(i).map(|p| (p.debut, p.duree)) else {
            return;
        };
        let fait = |ui: &mut Ui, quoi: &str, nom: &str, va: bool| {
            ui.add_enabled_ui(va, |ui| bouton_icone(ui, quoi, nom, false, t).clicked())
                .inner
        };
        if fait(
            ui,
            icone::RETIRER,
            l("Retirer ce plan (Suppr)", "Remove this scene (Del)"),
            n > 1,
        ) {
            self.monte(&ctx, Geste::Retire);
        }
        if fait(
            ui,
            icone::DOUBLER,
            l("Doubler ce plan", "Duplicate this scene"),
            true,
        ) {
            self.monte(&ctx, Geste::Double);
        }
        let ici = self.temps - debut;
        if fait(
            ui,
            icone::MONTAGE,
            l(
                "Finir ce plan à la tête de lecture",
                "End this scene at the playhead",
            ),
            ici > crate::film::COURT && ici < duree - 0.02,
        ) {
            self.dure(&ctx, i, ici);
        }
        if fait(
            ui,
            icone::VERS_APRES,
            l(
                "Passer ce plan après le suivant",
                "Move this scene after the next one",
            ),
            i + 1 < n,
        ) {
            self.monte(&ctx, Geste::Apres);
        }
        if fait(
            ui,
            icone::VERS_AVANT,
            l(
                "Passer ce plan avant le précédent",
                "Move this scene before the previous one",
            ),
            i > 0,
        ) {
            self.monte(&ctx, Geste::Avant);
        }
    }

    pub fn clavier(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || ctx.memory(|m| m.focused().is_some()) {
            return;
        }
        let touche = |k| ctx.input(|i| i.key_pressed(k) && !i.modifiers.any());
        if touche(egui::Key::Space) && !self.film.plans.is_empty() {
            self.lecture = !self.lecture;
        }
        if touche(egui::Key::ArrowLeft) {
            self.va_au_plan(self.choisi.saturating_sub(1));
        }
        if touche(egui::Key::ArrowRight) {
            self.va_au_plan(self.choisi + 1);
        }
        if touche(egui::Key::M) {
            self.montage = !self.montage;
        }
        if self.montage && touche(egui::Key::Delete) && self.film.plans.len() > 1 {
            self.monte(ctx, Geste::Retire);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z))
            && self.film.peut_annuler()
        {
            self.annule(ctx);
        }
    }

    /// Follows what others write in the film.
    pub fn suit(&mut self, ctx: &egui::Context, actif: bool) {
        let maintenant = ctx.input(|i| i.time);
        if maintenant - self.regarde > 0.5 {
            self.regarde = maintenant;
            if self.film.relis() {
                self.change(ctx, self.choisi);
            }
        }
        if actif {
            ctx.request_repaint_after(std::time::Duration::from_millis(600));
        }
    }

    /// The light of the scene, behind everything.
    fn lueur(&self, ui: &Ui, r: Rect, t: &Teintes) {
        let id = ui.scope_id().with("lueur");
        let p = ui.painter().with_clip_rect(r);
        let force = if self.sombre { 0.42 } else { 0.34 };
        for i in [self.avant.0, self.choisi] {
            let la = eveil(ui.ctx(), id.with(i), i == self.choisi);
            if let Some(v) = self.vues.lueur(i) {
                p.add(
                    RectShape::filled(r, 0.0, Color32::WHITE.gamma_multiply(force * la))
                        .with_texture(v.id(), Rect::from_min_max(pos2(0.2, 0.22), pos2(0.8, 0.78))),
                );
            }
        }
        // It dies toward the edges, where the words are.
        let mut m = Mesh::default();
        for (y, voile) in [(0.0, 0.94), (0.16, 0.55), (0.6, 0.35), (1.0, 0.96)] {
            for x in [r.left(), r.right()] {
                m.colored_vertex(
                    pos2(x, r.top() + y * r.height()),
                    t.page.gamma_multiply(voile),
                );
            }
        }
        for k in [0, 2, 4] {
            m.add_triangle(k, k + 1, k + 2);
            m.add_triangle(k + 1, k + 2, k + 3);
        }
        p.add(m);
    }

    /// Everything but the rail, the conversation and the bar. `pied`: height the bar takes. Gives where the film is.
    pub fn montre(&mut self, ui: &mut Ui, pied: f32, s: &Suivi, t: &Teintes) -> Rect {
        let ctx = ui.ctx().clone();
        let faits = self.faits(&ctx, s);
        let faute = s.etat().faute.take();
        if faute.is_some() {
            self.faute = faute;
        }
        self.joue_video(&ctx);
        self.vues.recois(&ctx);
        if !self.film.plans.is_empty() {
            self.vues.regarde(self.choisi);
        }
        if self.lecture && !(self.voit_video && self.video.is_some()) {
            let fin = self.film.duree() - 0.02;
            let suite = self.temps + ctx.input(|i| i.stable_dt).min(0.1);
            self.va(suite);
            self.lecture = suite < fin;
            ctx.request_repaint();
        }
        if !std::mem::take(&mut self.vise_ici) {
            self.vise = None;
        }
        let plat = |fond, marge| Frame::new().fill(fond).inner_margin(marge);
        // The tools of montage slide in from their side; the film makes room for them.
        let la = glisse(
            &ctx,
            ui.scope_id().with("montage"),
            f32::from(u8::from(self.montage && !self.film.plans.is_empty())),
            0.42,
        );
        if la > 0.005 {
            Panel::right("volets")
                .exact_size(330.0 * la)
                .resizable(false)
                .show_separator_line(false)
                .frame(plat(t.surface, Margin::same(0)))
                .show(ui, |ui| {
                    let r = ui.max_rect();
                    let entier = Rect::from_min_size(r.min, vec2(330.0, r.height()));
                    ui.set_clip_rect(r.intersect(ui.clip_rect()));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(entier), |ui| {
                        self.volets(ui, t)
                    });
                });
            Panel::bottom("frise")
                .exact_size(246.0 * la)
                .resizable(false)
                .show_separator_line(false)
                .frame(plat(t.surface.lerp_to_gamma(t.page, 0.5), Margin::same(0)))
                .show(ui, |ui| {
                    let r = ui.max_rect();
                    ui.set_clip_rect(r.intersect(ui.clip_rect()));
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(Rect::from_min_size(r.min, vec2(r.width(), 246.0))),
                        |ui| self.frise(ui, t),
                    );
                });
        }
        let mut centre = Rect::NOTHING;
        egui::CentralPanel::default()
            .frame(plat(t.page, Margin::same(0)))
            .show(ui, |ui| {
                centre = ui.max_rect();
                self.lueur(ui, centre, t);
                let tete = Rect::from_min_max(
                    pos2(centre.left() + 24.0, centre.top() + 8.0),
                    pos2(centre.right() - 14.0, centre.top() + 50.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(tete), |ui| {
                    self.tete(ui, s, &faits, t)
                });
                let bas = centre.bottom() - pied - 28.0;
                let barre = Rect::from_min_max(
                    pos2(centre.left() + 24.0, bas - 42.0),
                    pos2(centre.right() - 24.0, bas),
                );
                let place = Rect::from_min_max(
                    pos2(centre.left() + 24.0, tete.bottom() + 4.0),
                    pos2(centre.right() - 24.0, barre.top() - 10.0),
                );
                let image = self.apercu(ui, place);
                self.retours(ui, image, s, &faits, t);
                if !self.film.plans.is_empty() {
                    let l = image.width().max(560.0).min(barre.width());
                    self.transport(
                        ui,
                        Rect::from_center_size(barre.center(), vec2(l, barre.height())),
                        t,
                    );
                }
                if let (Some(f), false) = (self.faute.clone(), self.montage) {
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(Rect::from_min_size(place.min, vec2(place.width(), 60.0))),
                        |ui| alerte(ui, &f, t),
                    );
                }
            });
        centre
    }
}

pub(crate) fn alerte(ui: &mut Ui, mots: &str, t: &Teintes) {
    let g = ui.painter().layout(
        mots.to_owned(),
        egui::FontId::proportional(13.0),
        t.mal,
        ui.available_width() - 40.0,
    );
    let (r, rep) = ui.allocate_exact_size(
        vec2(ui.available_width(), g.size().y + 20.0),
        Sense::hover(),
    );
    ui.painter()
        .rect_filled(r, 8.0, t.surface.lerp_to_gamma(t.mal, 0.12));
    dessin(
        ui.painter(),
        pos2(r.left() + 18.0, r.top() + 19.0),
        icone::ALERTE,
        16.0,
        t.mal,
    );
    ui.painter()
        .galley(pos2(r.left() + 34.0, r.top() + 10.0), g, t.mal);
    rep.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, mots));
}
