//! The workspace: the film takes all the room. In montage, the timeline and the scene come around it.

use crate::film::{Film, Geste};
use crate::images::Images;
use crate::lecteur::Lecteur;
use crate::menus::{self, choix, Voeu};
use crate::moteur::Suivi;
use crate::mouvement::{eveil, glisse, TRAJET};
use crate::rendu::Faits;
use crate::style::{self, bouton_icone, dessin, ecris, icone, l, puce, Teintes};
use crate::volets::Volet;
use eframe::egui::{
    self, epaint::RectShape, pos2, vec2, Color32, Frame, Margin, Mesh, Panel, Rect, Sense, Ui,
};
use ms_core::dis;
use ms_films::pictures::Reel;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::SystemTime;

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
    /// The layer selected for inspection in the Montage scene panel and timeline.
    pub couche_choisie: Option<usize>,
    /// Atomic Montage editing state (track mute/solo/lock, gain, keyframes, undo/redo).
    pub edition: crate::edition::EditionState,
    /// Detected silence spans `[start_sec, end_sec]` on the voice track.
    pub silences: Vec<[f32; 2]>,
    /// Whether silence regions are actively marked for cutting.
    pub couper_silences: bool,
    /// Color grading & look parameters for Montage.
    pub grade: crate::panneaux::ColorGrade,
    /// Four-bus audio mixer state (`Voice`, `Music`, `SFX`, `Master`).
    pub mixer: crate::panneaux::AudioMixer,
    /// Graph Editor curve selection & value state.
    pub courbe: crate::panneaux::CurveEditorState,
    /// Transform & effect controls for Montage.
    pub transform: crate::panneaux::Transform2D,
    /// Shape / mask controls for Montage.
    pub mask: crate::panneaux::MaskSpec,
    /// Text animator controls for Montage.
    pub text_anim: crate::panneaux::TextAnimatorSpec,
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
    pub mode_apercu: crate::lecteur::ModeApercu,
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
    /// The export the person already knows about.
    pub export_vu: String,
    pub montre_export: bool,
    pub bobine: Option<Receiver<Reel>>,
    /// The film alone, on the whole screen.
    pub plein: bool,
    /// How close the picture is seen, and how far from its middle, in points.
    loupe: f32,
    decale: egui::Vec2,
    zones: bool,
    /// A scene carried by the hand along the timeline.
    pub porte: Option<usize>,
    /// When an AI last wrote in the scenes marked by the film.
    pub touche: f64,
    /// The drawn picture of each scene, and when it was made.
    dessins: Vec<(PathBuf, Option<SystemTime>)>,
    regarde_dessins: f64,
}
/// Seconds a scene stays marked once an AI has written it.
pub(crate) const MARQUE: f64 = 3.0;

pub(crate) fn heure(t: f32) -> String {
    let s = t.max(0.0);
    format!("{}:{:04.1}", (s / 60.0) as u32, s % 60.0)
}
/// Fixed-width monospace timecode (`MM:SS.d`) for the Montage transport bar.
pub(crate) fn timecode_mm_ss_d(t: f32) -> String {
    let s = t.max(0.0);
    format!("{:02}:{:04.1}", (s / 60.0) as u32, s % 60.0)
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

fn dates(images: Vec<PathBuf>) -> Vec<(PathBuf, Option<SystemTime>)> {
    let quand = |p: &PathBuf| p.metadata().ok()?.modified().ok();
    images
        .into_iter()
        .map(|p| (quand(&p), p))
        .map(|(d, p)| (p, d))
        .collect()
}

impl Ecran {
    pub fn new(
        ctx: &egui::Context,
        fichier: &Path,
        titre: &str,
        images: Vec<PathBuf>,
        ffmpeg: PathBuf,
    ) -> Result<Self, String> {
        let dossier = fichier.parent().unwrap_or(Path::new("."));
        let film = if fichier.is_file() {
            Film::ouvre(fichier)?
        } else if dossier.join(ms_films::source::MADE).is_file() {
            // A film written in JSON before film.mdsl: it is said, and it stays as it is.
            return Err(ms_films::source::missing(dossier));
        } else {
            Film::neuf(fichier, titre)
        };
        let dessinees = milieu(fichier.parent().unwrap_or(Path::new(".")), film.plans.len());
        let images = if images.is_empty() {
            dessinees.clone()
        } else {
            images
        };
        Ok(Self {
            vues: Images::new(ctx, images),
            faute: film.faute.clone(),
            film,
            temps: 0.0,
            lecture: false,
            choisi: 0,
            // Chosen by the timeline, once it knows its width.
            zoom: 0.0,
            volet: Volet::Plan,
            brouillon: (usize::MAX, String::new()),
            sombre: true,
            vise: None,
            vise_ici: false,
            couche_choisie: None,
            edition: crate::edition::EditionState::default(),
            silences: Vec::new(),
            couper_silences: false,
            grade: crate::panneaux::ColorGrade::default(),
            mixer: crate::panneaux::AudioMixer::default(),
            courbe: crate::panneaux::CurveEditorState::default(),
            transform: crate::panneaux::Transform2D::default(),
            mask: crate::panneaux::MaskSpec::default(),
            text_anim: crate::panneaux::TextAnimatorSpec::default(),
            montage: false,
            tire: None,
            avant: (0, 0),
            regarde: 0.0,
            voix_a_cote: false,
            ffmpeg,
            video: None,
            voit_video: false,
            lecteur: None,
            mode_apercu: crate::lecteur::ModeApercu::Auto,
            dernier: -1.0,
            lisait: false,
            direct: None,
            qualite: None,
            commente: false,
            note: None,
            a_dire: None,
            echec_vu: String::new(),
            export_vu: String::new(),
            montre_export: false,
            bobine: None,
            plein: false,
            loupe: 1.0,
            decale: egui::Vec2::ZERO,
            zones: false,
            porte: None,
            touche: f64::MIN,
            dessins: dates(dessinees),
            regarde_dessins: 0.0,
        })
    }
    fn dossier(&self) -> &Path {
        self.film.fichier.parent().unwrap_or(Path::new("."))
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
        let next = self.film.plan_a(self.temps);
        if next != self.choisi {
            self.couche_choisie = None;
        }
        self.choisi = next;
    }
    pub fn va_au_plan(&mut self, i: usize) {
        if let Some(p) = self.film.plans.get(i) {
            self.va(p.debut);
        }
    }
    /// The film is no longer the same: the places on the clock have moved.
    fn change(&mut self, ctx: &egui::Context, plan: usize) {
        self.brouillon.0 = usize::MAX;
        let next = plan.min(self.film.plans.len().saturating_sub(1));
        if next != self.choisi {
            self.couche_choisie = None;
        }
        self.choisi = next;
        if let Some(k) = self.couche_choisie {
            let len = self
                .film
                .plans
                .get(self.choisi)
                .map_or(0, |p| p.calques.len());
            if k >= len {
                self.couche_choisie = None;
            }
        }
        if self.film.plans.len() != self.vues.nombre() {
            let images = milieu(self.dossier(), self.film.plans.len());
            self.vues = Images::new(ctx, images.clone());
            self.dessins = dates(images);
        }
        self.va_au_plan(self.choisi);
    }
    pub fn annule(&mut self, ctx: &egui::Context) {
        self.faute = self.film.annule().err();
        self.voix_a_cote &= self.film.peut_annuler();
        self.change(ctx, self.choisi);
    }
    pub fn refais(&mut self, ctx: &egui::Context) {
        self.faute = self.film.refais().err();
        self.change(ctx, self.choisi);
    }
    /// Carries a scene to another place of the film.
    pub fn deplace(&mut self, ctx: &egui::Context, de: usize, vers: usize) {
        if de == vers {
            return;
        }
        match self.film.deplace(de, vers) {
            Ok(()) => {
                for k in 0..de.abs_diff(vers) {
                    if vers > de {
                        self.vues.suit(de + k, Geste::Apres);
                    } else {
                        self.vues.suit(de - k, Geste::Avant);
                    }
                }
                self.faute = None;
                self.voix_a_cote = !self.film.onde.is_empty();
                self.change(ctx, vers);
            }
            Err(e) => self.faute = Some(e),
        }
    }
    /// Does what a menu asked of a scene.
    pub fn exauce(&mut self, ctx: &egui::Context, i: usize, v: Voeu) {
        self.va_au_plan(i);
        match v {
            Voeu::Lire => self.lecture = true,
            Voeu::Demander => {
                let nom = &self.film.plans[i].cle;
                self.a_dire = Some(dis!("Dans le plan « {nom} », ", "In the scene “{nom}”, "));
            }
            Voeu::Doubler => self.monte(ctx, Geste::Double),
            Voeu::Avant => self.monte(ctx, Geste::Avant),
            Voeu::Apres => self.monte(ctx, Geste::Apres),
            Voeu::Retirer => self.monte(ctx, Geste::Retire),
            Voeu::Copier => match self.film.sans_code(i) {
                None => ctx.copy_text(self.film.code(i)),
                dit => self.faute = dit,
            },
        }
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
                // Two ways of working on the same film, as the workspaces of a video editor: always in view, never asked.
                if n > 0 {
                    ui.add_space(10.0);
                    let modes = [
                        (icone::REGARDER, l("Regarder", "Watch"), "M"),
                        (icone::MONTAGE, l("Montage", "Editing"), "M"),
                    ];
                    if let Some(i) = style::segment(ui, &modes, usize::from(self.montage), t) {
                        self.montage = i == 1;
                    }
                    ui.add_space(6.0);
                }
                let (avant, apres) = (self.film.peut_annuler(), self.film.peut_refaire());
                if avant || apres {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let mots = [
                        l("Refaire (Ctrl Maj Z)", "Redo (Ctrl Shift Z)"),
                        l("Annuler le changement (Ctrl Z)", "Undo the change (Ctrl Z)"),
                    ];
                    let fait = |ui: &mut Ui, va: bool, quoi: &str, nom: &str| {
                        ui.add_enabled_ui(va, |ui| bouton_icone(ui, quoi, nom, false, t).clicked())
                            .inner
                    };
                    if fait(ui, apres, icone::REFAIRE, mots[0]) {
                        self.refais(&ctx);
                    }
                    if fait(ui, avant, icone::ANNULER, mots[1]) {
                        self.annule(&ctx);
                    }
                }
            });
        });
    }

    /// Wheel with Ctrl or two fingers: closer, around the pointer. The hand then moves the picture.
    fn approche(&mut self, ui: &Ui, cadre: Rect, rep: &egui::Response) -> Rect {
        let pres = ui.input(|i| i.zoom_delta());
        if let Some(p) = rep.hover_pos().filter(|_| pres != 1.0) {
            self.zoome(pres, p - cadre.center());
        }
        if rep.dragged() && self.loupe > 1.0 {
            self.decale += rep.drag_delta();
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        let jeu = cadre.size() * (self.loupe - 1.0) / 2.0;
        self.decale = self.decale.clamp(-jeu, jeu);
        Rect::from_center_size(cadre.center() + self.decale, cadre.size() * self.loupe)
    }
    /// `autour`: the point that stays in its place, from the middle of the frame.
    fn zoome(&mut self, fois: f32, autour: egui::Vec2) {
        let neuf = (self.loupe * fois).clamp(1.0, 6.0);
        self.decale = autour - (autour - self.decale) * (neuf / self.loupe);
        self.loupe = neuf;
    }
    /// Where a picture stays readable once it is published: apps write over the edges of a vertical video.
    fn marges(&self, p: &egui::Painter, image: Rect) {
        let s = image.size();
        let (haut, droite, bas, gauche) = if self.format() < 0.7 {
            (0.10, 0.15, 0.20, 0.05)
        } else {
            (0.05, 0.05, 0.05, 0.05)
        };
        let sur = Rect::from_min_max(
            image.min + vec2(gauche * s.x, haut * s.y),
            image.max - vec2(droite * s.x, bas * s.y),
        );
        let voile = Color32::from_black_alpha(110);
        for r in [
            Rect::from_min_max(image.min, pos2(image.right(), sur.top())),
            Rect::from_min_max(pos2(image.left(), sur.bottom()), image.max),
            Rect::from_min_max(pos2(image.left(), sur.top()), sur.left_bottom()),
            Rect::from_min_max(sur.right_top(), pos2(image.right(), sur.bottom())),
        ] {
            p.rect_filled(r, 0.0, voile);
        }
        p.rect_stroke(
            sur,
            2.0,
            (1.0, Color32::from_white_alpha(150)),
            egui::StrokeKind::Inside,
        );
    }
    /// The commands that belong to the picture, in its corner. They go away while the film plays.
    fn coin(&mut self, ui: &mut Ui, cadre: Rect, f: &Faits) {
        let dessus = ui.rect_contains_pointer(cadre);
        let bouge = ui.input(|i| i.pointer.time_since_last_movement()) < 1.6;
        let la = eveil(
            ui.ctx(),
            ui.scope_id().with("coin"),
            (!self.lecture && !self.plein) || (dessus && bouge),
        );
        if la < 0.02 {
            return;
        }
        // Any picture can be behind: its inks are lighter than elsewhere.
        let t = Teintes {
            doux: Color32::from_gray(214),
            ..style::SOMBRE
        };
        let mut large = 80.0;
        if self.loupe > 1.0 {
            large += 62.0;
        }
        let nomme = cadre.width() > 520.0;
        if f.video {
            large += if nomme { 236.0 } else { 76.0 };
            large += 110.0;
        }
        let fond = Rect::from_min_size(
            pos2(cadre.right() - large - 10.0, cadre.top() + 10.0),
            vec2(large, 40.0),
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(fond.shrink2(vec2(3.0, 2.0)))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
            |ui| {
                ui.multiply_opacity(la);
                ui.painter()
                    .rect_filled(fond, 12.0, Color32::from_black_alpha(215));
                ui.spacing_mut().item_spacing.x = 2.0;
                if f.video {
                    use crate::lecteur::{ModeApercu, QualiteApercu};
                    let mode_label = match self.mode_apercu {
                        ModeApercu::Auto => "Auto",
                        ModeApercu::Proxy => "Proxy",
                        ModeApercu::Hd => "HD",
                    };
                    let lod = self.lecteur.as_ref().map_or(
                        if self.lecture {
                            QualiteApercu::Proxy
                        } else {
                            QualiteApercu::Hd
                        },
                        Lecteur::qualite,
                    );
                    let badge = match lod {
                        QualiteApercu::Proxy => "PROXY",
                        QualiteApercu::Hd => "HD",
                    };
                    if puce(ui, "", mode_label, self.mode_apercu != ModeApercu::Auto, &t)
                        .on_hover_text(format!(
                            "{} ({badge})",
                            l(
                                "Mode d’aperçu adaptatif : clic pour changer (Auto / Proxy / HD)",
                                "Adaptive preview mode: click to cycle (Auto / Proxy / HD)",
                            )
                        ))
                        .clicked()
                    {
                        self.mode_apercu = match self.mode_apercu {
                            ModeApercu::Auto => ModeApercu::Proxy,
                            ModeApercu::Proxy => ModeApercu::Hd,
                            ModeApercu::Hd => ModeApercu::Auto,
                        };
                    }
                    let bg_g = ui.painter().layout_job(style::texte(
                        badge,
                        10.0,
                        680.0,
                        if lod == QualiteApercu::Hd {
                            style::SOMBRE.bien
                        } else {
                            style::SOMBRE.avert
                        },
                    ));
                    let (br, _) =
                        ui.allocate_exact_size(vec2(bg_g.size().x + 12.0, 20.0), Sense::hover());
                    ui.painter()
                        .rect_filled(br, 6.0, Color32::from_black_alpha(190));
                    ui.painter()
                        .galley(br.center() - bg_g.size() / 2.0, bg_g, Color32::WHITE);
                }
                let (d, nom) = if self.plein {
                    (
                        icone::PETIT,
                        l("Quitter le plein écran (F)", "Leave full screen (F)"),
                    )
                } else {
                    (icone::GRAND, l("Plein écran (F)", "Full screen (F)"))
                };
                if bouton_icone(ui, d, nom, false, &t).clicked() {
                    self.plein = !self.plein;
                }
                if bouton_icone(
                    ui,
                    icone::MISE,
                    l(
                        "Zones sûres : ce qui reste lisible une fois publié (G)",
                        "Safe areas: what stays readable once published (G)",
                    ),
                    self.zones,
                    &t,
                )
                .clicked()
                {
                    self.zones = !self.zones;
                }
                if self.loupe > 1.0
                    && puce(ui, "", &format!("{:.0} %", self.loupe * 100.0), false, &t)
                        .on_hover_text(l("Remettre l’image entière (0)", "Fit the picture (0)"))
                        .clicked()
                {
                    self.loupe = 1.0;
                }
                if !f.video {
                    return;
                }
                let mots = [
                    l("Commenter", "Comment"),
                    l(
                        "Montre sur l’image ce qui ne va pas (C)",
                        "Show on the picture what is wrong (C)",
                    ),
                ];
                let (v, nom, dit) = if self.voit_video {
                    (
                        icone::CREATION,
                        l("Voir les plans", "See the scenes"),
                        l(
                            "Une image par plan, telle qu’écrite maintenant (V)",
                            "One picture for each scene, as written now (V)",
                        ),
                    )
                } else {
                    (
                        icone::VIDEO,
                        l("Voir la vidéo", "Watch the video"),
                        l("La dernière vidéo faite (V)", "The last video made (V)"),
                    )
                };
                let presse = |ui: &mut Ui, quoi, nom: &str, dit: &str, la| {
                    if nomme {
                        puce(ui, quoi, nom, la, &t).on_hover_text(dit).clicked()
                    } else {
                        bouton_icone(ui, quoi, nom, la, &t).clicked()
                    }
                };
                if presse(ui, icone::COMMENTER, mots[0], mots[1], self.commente) {
                    self.commence_note();
                }
                if presse(ui, v, nom, dit, false) {
                    self.change_vue();
                }
            },
        );
    }
    fn commence_note(&mut self) {
        (self.commente, self.lecture, self.note) = (!self.commente, false, None);
        self.voit_video = true;
    }
    fn change_vue(&mut self) {
        self.voit_video = !self.voit_video;
        (self.lecture, self.commente, self.dernier) = (false, false, -1.0);
    }

    fn apercu(&mut self, ui: &mut Ui, place: Rect, faits: &Faits, t: &Teintes) -> Rect {
        let format = self.format();
        let large = place.width().min(place.height() * format).max(40.0);
        let cadre = Rect::from_center_size(place.center(), vec2(large, large / format));
        // A press on the film plays it.
        let rep = ui.interact(cadre, ui.scope_id().with("image"), Sense::click_and_drag());
        let image = self.approche(ui, cadre, &rep);
        let coins = if self.plein || self.loupe > 1.0 {
            0.0
        } else {
            12.0
        };
        let fond = ui.painter().clone();
        let p = &if self.loupe > 1.0 {
            fond.with_clip_rect(cadre.intersect(ui.clip_rect()))
        } else {
            fond.clone()
        };
        fond.add(
            egui::Shadow {
                offset: [0, 16],
                blur: 48,
                spread: 0,
                color: Color32::from_black_alpha(if self.sombre { 130 } else { 60 }),
            }
            .as_shape(cadre, 12.0),
        );
        p.rect_filled(image, coins, Color32::from_rgb(7, 8, 15));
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
                RectShape::filled(image, coins, Color32::WHITE.gamma_multiply(voile))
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
            p.add(RectShape::filled(image, coins, Color32::WHITE).with_texture(v.id(), entier()));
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
        if self.zones {
            self.marges(p, image);
        }
        if !self.plein {
            p.rect_stroke(
                cadre,
                coins,
                (1.0, Color32::from_white_alpha(22)),
                egui::StrokeKind::Inside,
            );
        }
        self.menu(ui.ctx(), &rep, faits, t);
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
        } else if rep.double_clicked() {
            // Its two presses have played, then stopped: only the size changes.
            self.plein = !self.plein;
            self.lecture = !self.lecture;
        } else if rep.clicked() && !self.film.plans.is_empty() {
            self.lecture = !self.lecture;
        }
        let dit = eveil(
            ui.ctx(),
            rep.id.with("dit"),
            (rep.hovered() || rep.has_focus())
                && !rep.dragged()
                && !self.lecture
                && !self.commente
                && !self.film.plans.is_empty(),
        );
        if dit > 0.01 {
            let p = ui.painter();
            p.circle_filled(
                cadre.center(),
                26.0 + 6.0 * dit,
                Color32::from_black_alpha((150.0 * dit) as u8),
            );
            style::dessin_a(
                p,
                cadre.center() + vec2(1.5, 0.0),
                icone::LIRE,
                22.0,
                0.8 + 0.2 * dit,
                Color32::WHITE.gamma_multiply(dit),
            );
        }
        self.coin(ui, cadre, faits);
        image
    }

    fn menu(&mut self, ctx: &egui::Context, rep: &egui::Response, f: &Faits, t: &Teintes) {
        let plans = !self.film.plans.is_empty();
        menus::droit(rep, t, |ui| {
            let (d, nom) = if self.lecture {
                (icone::PAUSE, "Pause")
            } else {
                (icone::LIRE, l("Lire", "Play"))
            };
            if choix(ui, d, nom, l("Espace", "Space"), plans, t) {
                self.lecture = !self.lecture;
            }
            if choix(
                ui,
                icone::GRAND,
                l("Plein écran", "Full screen"),
                "F",
                true,
                t,
            ) {
                self.plein = !self.plein;
            }
            if self.loupe > 1.0
                && choix(
                    ui,
                    icone::PETIT,
                    l("Image entière", "Fit the picture"),
                    "0",
                    true,
                    t,
                )
            {
                self.loupe = 1.0;
            }
            if choix(
                ui,
                icone::MISE,
                l("Zones sûres", "Safe areas"),
                "G",
                true,
                t,
            ) {
                self.zones = !self.zones;
            }
            if f.video {
                if choix(
                    ui,
                    icone::COMMENTER,
                    l("Commenter ici", "Comment here"),
                    "C",
                    true,
                    t,
                ) {
                    self.commence_note();
                }
                let nom = if self.voit_video {
                    l("Voir les plans", "See the scenes")
                } else {
                    l("Voir la vidéo", "Watch the video")
                };
                if choix(ui, icone::VIDEO, nom, "V", true, t) {
                    self.change_vue();
                }
            }
            if choix(
                ui,
                icone::IA,
                l("Demander un changement à l’IA", "Ask the AI for a change"),
                "",
                plans,
                t,
            ) {
                self.exauce(ctx, self.choisi, Voeu::Demander);
            }
            let ici = l("Montrer dans le dossier", "Show in its folder");
            if choix(ui, icone::DOSSIER, ici, "", true, t) {
                crate::atelier::ouvre_dossier(&self.dossier().to_string_lossy());
            }
        });
    }

    /// The film alone. The commands come back when the pointer moves.
    fn grand(&mut self, ui: &mut Ui, s: &Suivi, f: &Faits, t: &Teintes) -> Rect {
        let mut tout = Rect::NOTHING;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(Color32::BLACK))
            .show(ui, |ui| {
                tout = ui.max_rect();
                let image = self.apercu(ui, tout, f, t);
                self.retours(ui, image, s, f, t);
                let bouge = ui.input(|i| i.pointer.time_since_last_movement()) < 2.0;
                let la = eveil(ui.ctx(), ui.scope_id().with("bas"), bouge || !self.lecture);
                if !bouge && self.lecture {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
                }
                if la < 0.02 || self.film.plans.is_empty() {
                    return;
                }
                let bas = Rect::from_center_size(
                    pos2(tout.center().x, tout.bottom() - 46.0),
                    vec2((tout.width() - 80.0).min(860.0), 52.0),
                );
                ui.scope(|ui| {
                    ui.multiply_opacity(la);
                    ui.painter()
                        .rect_filled(bas, 18.0, Color32::from_black_alpha(215));
                    let montage = std::mem::replace(&mut self.montage, false);
                    self.transport(ui, bas.shrink2(vec2(14.0, 5.0)), &style::SOMBRE);
                    self.montage = montage;
                });
            });
        tout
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
                if self.montage {
                    let tc_g = ui.painter().layout_job(style::chiffres(
                        timecode_mm_ss_d(self.temps),
                        13.0,
                        t.encre,
                    ));
                    let tc_rect = Rect::from_min_size(
                        pos2(r.left(), r.center().y - 12.0),
                        vec2(tc_g.size().x + 16.0, 24.0),
                    );
                    ui.painter().rect(
                        tc_rect,
                        6.0,
                        t.creux,
                        (1.0, t.filet),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter()
                        .galley(tc_rect.center() - tc_g.size() / 2.0, tc_g, t.encre);
                    let mut next_x = tc_rect.right() + 10.0;
                    let total_plans = self.film.plans.len();
                    if total_plans > 0 {
                        let badge = dis!("Plan {}/{}", "Scene {}/{}", self.choisi + 1, total_plans);
                        let bg = ui
                            .painter()
                            .layout_job(style::texte(badge, 12.0, 620.0, t.encre));
                        let br = Rect::from_min_size(
                            pos2(next_x, r.center().y - 11.0),
                            vec2(bg.size().x + 14.0, 22.0),
                        );
                        ui.painter().rect(
                            br,
                            6.0,
                            t.vif.gamma_multiply(0.18),
                            (1.0, t.vif.gamma_multiply(0.45)),
                            egui::StrokeKind::Inside,
                        );
                        ui.painter()
                            .galley(br.center() - bg.size() / 2.0, bg, t.encre);
                        next_x = br.right() + 10.0;
                    }
                    let nom = self.film.plans.get(self.choisi).map_or("", |p| &p.cle);
                    if !nom.is_empty() && next_x + 80.0 < r.right() - 280.0 {
                        ecris(
                            ui.painter(),
                            pos2(next_x, r.center().y),
                            style::texte(nom, 13.0, 550.0, t.doux),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.outils(ui, t)
                    });
                    return;
                }
                ecris(
                    ui.painter(),
                    pos2(r.left(), r.center().y),
                    style::chiffres(heure(self.temps), 13.5, t.encre),
                );
                let nom = self.film.plans.get(self.choisi).map_or("", |p| &p.cle);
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
        use crate::edition::{EditCommand, TrackId};
        let ctx = ui.ctx().clone();
        ui.spacing_mut().item_spacing.x = 2.0;
        let voice_muted = self.edition.flags(TrackId::Voice).mute;
        if bouton_icone(
            ui,
            icone::SON,
            if voice_muted {
                l("Réactiver le son", "Unmute audio")
            } else {
                l("Couper le son", "Mute audio")
            },
            voice_muted,
            t,
        )
        .clicked()
        {
            let _ = self.edition.apply(EditCommand::ToggleMute {
                track: TrackId::Voice,
            });
        }
        ui.add_space(8.0);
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
        if puce(ui, "", l("Ajuster", "Fit"), false, t)
            .on_hover_text(l(
                "Ajuster tout le film à la frise",
                "Fit the whole film to the timeline",
            ))
            .clicked()
        {
            self.zoom = 0.0;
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
        ui.add_space(12.0);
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
        if touche(egui::Key::F) {
            self.plein = !self.plein;
        }
        if touche(egui::Key::Escape) {
            (self.plein, self.commente, self.note) = (false, false, None);
        }
        if touche(egui::Key::G) {
            self.zones = !self.zones;
        }
        if self.video.is_some() {
            if touche(egui::Key::V) {
                self.change_vue();
            }
            if touche(egui::Key::C) {
                self.commence_note();
            }
        }
        if touche(egui::Key::Home) {
            self.va(0.0);
        }
        if touche(egui::Key::End) {
            self.va(self.film.duree());
        }
        // Signs are not on the same keys everywhere: what is written counts, not the key.
        let signe = |s: &str| {
            let ecrit = |e: &egui::Event| matches!(e, egui::Event::Text(t) if t == s);
            ctx.input(|i| i.events.iter().any(ecrit))
        };
        let avec = |m: egui::Modifiers, k| ctx.input_mut(|i| i.consume_key(m, k));
        use egui::{Key, Modifiers as M};
        for (pas, oui) in [
            (-1.0, avec(M::SHIFT, Key::ArrowLeft)),
            (1.0, avec(M::SHIFT, Key::ArrowRight)),
            (-1.0 / 30.0, signe(",")),
            (1.0 / 30.0, signe(".")),
        ] {
            if oui {
                self.lecture = false;
                self.va(self.temps + pas);
            }
        }
        if signe("+") {
            self.zoome(1.25, egui::Vec2::ZERO);
        }
        if signe("-") {
            self.zoome(0.8, egui::Vec2::ZERO);
        }
        if signe("0") {
            self.loupe = 1.0;
        }
        if self.montage && !self.film.plans.is_empty() {
            let (i, n) = (self.choisi, self.film.plans.len());
            if touche(Key::Delete) && n > 1 {
                self.monte(ctx, Geste::Retire);
            }
            if avec(M::COMMAND, Key::D) {
                self.monte(ctx, Geste::Double);
            }
            if avec(M::ALT, Key::ArrowLeft) && i > 0 {
                self.monte(ctx, Geste::Avant);
            }
            if avec(M::ALT, Key::ArrowRight) && i + 1 < n {
                self.monte(ctx, Geste::Apres);
            }
        }
        if avec(M::COMMAND, Key::E) {
            self.montre_export = true;
        }
        // The longer one first: Ctrl Z is inside it.
        if avec(M::COMMAND | M::SHIFT, Key::Z) || avec(M::COMMAND, Key::Y) {
            if self.film.peut_refaire() {
                self.refais(ctx);
            }
        } else if avec(M::COMMAND, Key::Z) && self.film.peut_annuler() {
            self.annule(ctx);
        }
    }

    /// Follows what others write in the film.
    pub fn suit(&mut self, ctx: &egui::Context, actif: bool) {
        let maintenant = ctx.input(|i| i.time);
        if maintenant - self.regarde > 0.1 {
            self.regarde = maintenant;
            if self.film.relis() {
                let mut plan = self.choisi;
                if let Some(i) = self.film.touches.first() {
                    self.touche = maintenant;
                    // The person watches the AI work: the scene it writes comes on screen.
                    if actif && !self.lecture && !self.montage {
                        plan = *i;
                        self.voit_video = false;
                    }
                }
                self.change(ctx, plan);
            }
        }
        // The pictures an AI asks for are those the person sees.
        if actif && maintenant - self.regarde_dessins > 1.0 {
            self.regarde_dessins = maintenant;
            let neuves = dates(milieu(self.dossier(), self.film.plans.len()));
            if neuves.len() == self.dessins.len() {
                for (i, (n, d)) in neuves.iter().zip(&self.dessins).enumerate() {
                    if n != d && n.1.is_some() {
                        self.vues.redessine(i, n.0.clone());
                    }
                }
            }
            self.dessins = neuves;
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
        self.joue_video(&ctx, s);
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
        if self.plein {
            return self.grand(ui, s, &faits, t);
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
                .exact_size(352.0 * la)
                .resizable(false)
                .show_separator_line(false)
                .frame(plat(t.surface, Margin::same(0)))
                .show(ui, |ui| {
                    let r = ui.max_rect();
                    let entier = Rect::from_min_size(r.min, vec2(352.0, r.height()));
                    ui.set_clip_rect(r.intersect(ui.clip_rect()));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(entier), |ui| {
                        self.volets(ui, s, t)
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
                let bas = centre.bottom() - if pied > 0.0 { pied + 28.0 } else { 14.0 };
                let barre = Rect::from_min_max(
                    pos2(centre.left() + 24.0, bas - 42.0),
                    pos2(centre.right() - 24.0, bas),
                );
                let place = Rect::from_min_max(
                    pos2(centre.left() + 24.0, tete.bottom() + 4.0),
                    pos2(centre.right() - 24.0, barre.top() - 10.0),
                );
                let image = self.apercu(ui, place, &faits, t);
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
