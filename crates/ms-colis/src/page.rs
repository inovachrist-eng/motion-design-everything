//! The page of the installer. One thing to do at a time, said in one button.

use crate::colis::{Colis, ARRETE};
use crate::mots::{self, Mot};
use crate::place;
use crate::scene::{But, Scene, HAUT, LARGE};
use crate::systeme::{self, Traces};
use crate::travail::{self, Etape};
use eframe::egui::{
    self, pos2, vec2, Align, Color32, Key, Layout, Rect, Sense, Ui, UiBuilder, ViewportCommand,
};
use ms_style::essai::{Essai, Pilote};
use ms_style::mouvement::{self, arrivee, eveil};
use ms_style::style::{
    self, bouton, dessin, etiquette, icone, phrase, texte, titre, touche, Teintes,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const BAS: f32 = 220.0;
const BORD: f32 = 40.0;
/// Where the column of the buttons starts.
const COLONNE: f32 = 690.0;

pub struct Ouverture {
    pub installeur: PathBuf,
    pub colis: Option<Colis>,
    pub traces: Traces,
    /// Asked by the command line or by the removal tool.
    pub dossier: Option<PathBuf>,
    pub retirer: bool,
    pub essai: Option<Essai>,
    /// Only for a trial: the theme does not follow Windows.
    pub clair: Option<bool>,
    /// Only for a trial: moves even when Windows asks for less movement.
    pub anime: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Ici {
    Rien,
    PlusVieux,
    Pareil,
    PlusRecent,
}
#[derive(Clone, PartialEq)]
enum Etat {
    Debut,
    Pose,
    Pret { gardes: usize },
    Arrete,
    Rate(String),
    Retirer,
    Retrait,
    Retire { reste: usize },
    RateRetrait(String),
}
enum Fin {
    Pose(std::io::Result<usize>),
    Retire(std::io::Result<usize>),
}
/// What runs from the folder, looked at from time to time while the person decides.
#[derive(Clone, Copy, Default, PartialEq)]
struct Dehors {
    ouvert: bool,
    rendu: bool,
    outils: bool,
}

struct Page {
    o: Ouverture,
    etat: Etat,
    scene: Scene,
    dossier: PathBuf,
    ici: Ici,
    version_ici: String,
    bureau: bool,
    tout: bool,
    dehors: Arc<Mutex<Dehors>>,
    guette: Arc<Mutex<Option<PathBuf>>>,
    avance: Arc<Mutex<(Etape, f32)>>,
    stop: Arc<AtomicBool>,
    fin: Option<Receiver<Fin>>,
    /// The work is over; the ball still has to land.
    fini: Option<Etat>,
    choix: Option<Receiver<Option<PathBuf>>>,
    fenetre: isize,
    /// The one button of the page takes the keyboard when a page opens.
    a_saisir: bool,
    pilote: Option<Pilote>,
}

impl Page {
    fn new(cc: &eframe::CreationContext, mut o: Ouverture) -> Self {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let ctx = &cc.egui_ctx;
        let fenetre = match cc.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
            _ => 0,
        };
        systeme::arrondis(fenetre);
        let la = o.dossier.clone().or_else(|| travail::deja_la(&o.traces));
        let dossier = la.unwrap_or_else(|| travail::dossier_usuel(&o.traces));
        let retirer = o.retirer || o.colis.is_none();
        let etat = match (retirer, place::installe_par_nous(&dossier)) {
            (true, true) => Etat::Retirer,
            (true, false) if o.colis.is_none() => Etat::Rate(mots::SANS_COLIS.dit().into()),
            _ => Etat::Debut,
        };
        let pilote = o.essai.take().map(Pilote::new);
        let mut p = Self {
            scene: Scene::new(ctx, etat == Etat::Retirer),
            etat,
            ici: Ici::Rien,
            version_ici: String::new(),
            // A first time gives the shortcut; later, the choice already made is kept.
            bureau: o.traces.dossier().is_none() || o.traces.sur_le_bureau(),
            dossier,
            tout: false,
            dehors: Arc::default(),
            guette: Arc::default(),
            avance: Arc::new(Mutex::new((Etape::Copie, 0.0))),
            stop: Arc::default(),
            fin: None,
            fini: None,
            choix: None,
            fenetre,
            a_saisir: !retirer,
            pilote,
            o,
        };
        p.regarde();
        p.guette(ctx);
        p
    }
    /// What the chosen folder already holds.
    fn regarde(&mut self) {
        let neuve = self.o.colis.as_ref().map_or("", |c| c.version.as_str());
        let la = place::version_de(&self.dossier);
        self.ici = match &la {
            None => Ici::Rien,
            Some(v) if v == neuve => Ici::Pareil,
            Some(v) if place::plus_recente(v, neuve) == Some(true) => Ici::PlusRecent,
            Some(_) => Ici::PlusVieux,
        };
        self.version_ici = la.unwrap_or_default();
        *self.guette.lock().unwrap() = Some(self.dossier.clone());
    }
    fn guette(&self, ctx: &egui::Context) {
        let (ou, dehors, ctx) = (self.guette.clone(), self.dehors.clone(), ctx.clone());
        std::thread::spawn(move || loop {
            let Some(d) = ou.lock().unwrap().clone() else {
                return;
            };
            let m = systeme::en_marche(&d);
            let ouvert = m.iter().any(systeme::est_le_programme);
            let vu = Dehors {
                ouvert,
                rendu: ouvert && systeme::rendu_en_cours(),
                outils: !ouvert && !m.is_empty(),
            };
            if std::mem::replace(&mut *dehors.lock().unwrap(), vu) != vu {
                ctx.request_repaint();
            }
            std::thread::sleep(Duration::from_secs(2));
        });
    }
    fn va(&mut self, etat: Etat) {
        // Enter never uninstalls by surprise: the person goes to that button first.
        self.a_saisir = etat != Etat::Retirer;
        self.etat = etat;
    }

    fn pose(&mut self, ctx: &egui::Context) {
        let Some(colis) = self.o.colis.clone() else {
            return;
        };
        self.stop = Arc::default();
        *self.avance.lock().unwrap() = (Etape::Copie, 0.0);
        self.scene.recommence();
        let (dit, fin) = channel();
        self.fin = Some(fin);
        let (stop, avance, ctx) = (self.stop.clone(), self.avance.clone(), ctx.clone());
        let (exe, dossier, bureau) = (self.o.installeur.clone(), self.dossier.clone(), self.bureau);
        let traces = self.o.traces.clone();
        std::thread::spawn(move || {
            let d = travail::Demande {
                installeur: &exe,
                colis: &colis,
                dossier: &dossier,
                bureau,
                traces: &traces,
            };
            let r = travail::pose(&d, &stop, &|e, p| *avance.lock().unwrap() = (e, p));
            let _ = dit.send(Fin::Pose(r));
            ctx.request_repaint();
        });
        self.va(Etat::Pose);
    }
    fn retire(&mut self, ctx: &egui::Context) {
        *self.avance.lock().unwrap() = (Etape::Retrait, 0.0);
        let (dit, fin) = channel();
        self.fin = Some(fin);
        let (avance, ctx, dossier) = (self.avance.clone(), ctx.clone(), self.dossier.clone());
        let (traces, tout) = (
            self.o.traces.clone(),
            travail::donnees(&self.o.traces).filter(|_| self.tout),
        );
        std::thread::spawn(move || {
            let r = travail::retire(&dossier, &traces, tout.as_deref(), &|e, p| {
                *avance.lock().unwrap() = (e, p)
            });
            let _ = dit.send(Fin::Retire(r));
            ctx.request_repaint();
        });
        self.va(Etat::Retrait);
    }
    fn nouvelles(&mut self) {
        if let Some(f) = self.fin.as_ref().and_then(|f| f.try_recv().ok()) {
            self.fin = None;
            match f {
                Fin::Pose(Ok(gardes)) => self.fini = Some(Etat::Pret { gardes }),
                Fin::Pose(Err(e)) if e.to_string() == ARRETE => self.va(Etat::Arrete),
                Fin::Pose(Err(e)) => self.va(Etat::Rate(travail::en_clair(&e))),
                Fin::Retire(Ok(reste)) => self.va(Etat::Retire { reste }),
                Fin::Retire(Err(e)) => self.va(Etat::RateRetrait(travail::en_clair(&e))),
            }
        }
        if let Some(p) = self.choix.as_ref().and_then(|c| c.try_recv().ok()) {
            self.choix = None;
            if let Some(p) = p {
                self.dossier = place::cible(&p);
                self.regarde();
            }
        }
    }
    fn choisis(&mut self, ctx: &egui::Context) {
        let (dit, choix) = channel();
        self.choix = Some(choix);
        let (fenetre, depart, ctx) = (self.fenetre, self.dossier.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = dit.send(systeme::choisis_dossier(fenetre, &depart));
            ctx.request_repaint();
        });
    }
    /// Can the work still be stopped without leaving anything half done?
    fn se_retient(&self) -> bool {
        self.etat == Etat::Pose && self.avance.lock().unwrap().0 == Etape::Copie
    }
    fn ferme(&mut self, ctx: &egui::Context) {
        match self.etat {
            Etat::Pose | Etat::Retrait if self.fini.is_none() => {
                if self.se_retient() {
                    self.stop.store(true, Ordering::Relaxed);
                }
            }
            _ => ctx.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    fn but(&self) -> But {
        match (&self.etat, &self.fini) {
            (_, Some(_)) => But::Pose,
            (Etat::Pose, _) => {
                let (e, p) = *self.avance.lock().unwrap();
                But::Avance(if e == Etape::Copie { p } else { 1.0 })
            }
            (Etat::Pret { .. } | Etat::Retirer | Etat::Retrait | Etat::RateRetrait(_), _) => {
                But::Pose
            }
            (Etat::Retire { .. }, _) => But::Retire,
            _ => But::Attend,
        }
    }

    fn haut(&mut self, ui: &mut Ui, r: Rect) {
        let ctx = ui.ctx().clone();
        let tire = ui.interact(r, ui.scope_id().with("tire"), Sense::drag());
        if tire.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if self.scene.dessine(&ctx, ui.painter(), r, self.but()) {
            if let Some(e) = self.fini.take() {
                self.va(e);
            }
        }
        let croix = [vec2(4.6, 4.6), vec2(4.6, -4.6)];
        let calme = mouvement::est_calme(&ctx);
        let anime = if calme { mots::ANIMER } else { mots::POSER };
        let quoi = if calme { icone::LIRE } else { icone::PAUSE };
        for (i, (traits, dessine, nom)) in [
            (&croix[..], "", mots::FERMER),
            (&[vec2(5.5, 0.0)][..], "", mots::REDUIRE),
            (&[][..], quoi, anime),
        ]
        .into_iter()
        .enumerate()
        {
            let c = pos2(r.right() - 28.0 - 44.0 * i as f32, r.top() + 28.0);
            let b = Rect::from_center_size(c, vec2(36.0, 36.0));
            let rep = ui.interact(b, ui.scope_id().with(("fenetre", i)), Sense::click());
            let vu = eveil(&ctx, rep.id.with("vu"), rep.hovered() || rep.has_focus());
            let fond = Color32::from_black_alpha((110.0 + 70.0 * vu) as u8);
            ui.painter().circle_filled(c, 16.0, fond);
            for d in traits {
                ui.painter()
                    .line_segment([c - *d, c + *d], (1.6, Color32::WHITE));
            }
            dessin(ui.painter(), c, dessine, 14.0, Color32::WHITE);
            touche(ui, &rep, nom.dit(), false, &style::SOMBRE);
            if rep.clicked() {
                match i {
                    0 => self.ferme(&ctx),
                    1 => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                    _ => mouvement::calme(&ctx, !calme),
                }
            }
            rep.on_hover_text(nom.dit());
        }
    }

    /// The one thing to do. Larger than the others, and ready for the Enter key.
    fn grand(&mut self, ui: &mut Ui, nom: &str, t: &Teintes) -> bool {
        let (r, rep) = ui.allocate_exact_size(vec2(LARGE - BORD - COLONNE, 50.0), Sense::click());
        if std::mem::take(&mut self.a_saisir) {
            rep.request_focus();
        }
        let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered());
        let tenu = eveil(
            ui.ctx(),
            rep.id.with("tenu"),
            rep.is_pointer_button_down_on(),
        );
        let fond = t.encre.lerp_to_gamma(t.doux, vu * 0.3);
        ui.painter().rect_filled(r.shrink(tenu * 1.5), 10.0, fond);
        let g = etiquette(ui.painter(), nom, 15.5, 620.0, t.page, r.width() - 28.0);
        ui.painter().galley(r.center() - g.size() / 2.0, g, t.page);
        touche(ui, &rep, nom, false, t);
        rep.clicked()
    }
    fn case(ui: &mut Ui, oui: &mut bool, nom: &str, t: &Teintes) {
        let g = ui.painter().layout_job(texte(nom, 13.5, 480.0, t.encre));
        let (r, rep) = ui.allocate_exact_size(vec2(g.size().x + 30.0, 28.0), Sense::click());
        if rep.clicked() {
            *oui = !*oui;
        }
        let la = eveil(ui.ctx(), rep.id.with("la"), *oui);
        let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered());
        let c = Rect::from_center_size(pos2(r.left() + 9.0, r.center().y), vec2(18.0, 18.0));
        let vide = t.creux.lerp_to_gamma(t.filet, vu);
        ui.painter().rect(
            c,
            5.0,
            vide.lerp_to_gamma(t.encre, la),
            (1.0, t.doux.gamma_multiply(1.0 - la)),
            egui::StrokeKind::Inside,
        );
        if la > 0.0 {
            dessin(
                ui.painter(),
                c.center(),
                icone::FAIT,
                13.0,
                t.page.gamma_multiply(la),
            );
        }
        ui.painter().galley(
            pos2(r.left() + 30.0, r.center().y - g.size().y / 2.0),
            g,
            t.encre,
        );
        rep.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, *oui, nom));
        if rep.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if rep.has_focus() {
            ui.painter()
                .rect_stroke(r.expand(2.0), 7.0, (2.0, t.vif), egui::StrokeKind::Outside);
        }
    }

    fn mots(&self) -> (String, String) {
        let version = self.o.colis.as_ref().map_or("", |c| c.version.as_str());
        let deux = |a: Mot, b: Mot| (a.dit().to_owned(), b.dit().to_owned());
        match &self.etat {
            Etat::Debut => match self.ici {
                Ici::Rien => (mots::NEUF.dit().into(), mots::NEUF_DIT.avec(version)),
                Ici::PlusVieux => (
                    mots::MAJ.dit().into(),
                    mots::MAJ_DIT.avec(&self.version_ici),
                ),
                Ici::Pareil => (mots::PAREIL.dit().into(), mots::PAREIL_DIT.avec(version)),
                Ici::PlusRecent => (
                    mots::RECUL.avec(version),
                    mots::RECUL_DIT.avec(&self.version_ici),
                ),
            },
            Etat::Pose | Etat::Retrait => {
                let (e, p) = *self.avance.lock().unwrap();
                let quoi = match e {
                    Etape::Copie => mots::COPIE,
                    Etape::Fermeture => mots::FERMETURE,
                    Etape::Echange => mots::ECHANGE,
                    Etape::Retrait => mots::EFFACE,
                };
                let p = if matches!(e, Etape::Copie | Etape::Retrait) {
                    p
                } else {
                    1.0
                };
                (
                    mots::POURCENT.avec((p * 100.0) as u32),
                    quoi.dit().to_owned(),
                )
            }
            Etat::Pret { .. } if self.ici == Ici::Rien => deux(mots::PRET, mots::PRET_DIT),
            Etat::Pret { .. } => (mots::PRET.dit().into(), mots::PRET_MAJ.avec(version)),
            Etat::Arrete => deux(mots::ARRETE, mots::ARRETE_DIT),
            Etat::Rate(e) => (mots::RATE.dit().into(), e.clone()),
            Etat::Retirer => deux(mots::RETIRER, mots::RETIRER_DIT),
            Etat::Retire { .. } => deux(mots::RETIRE, mots::RETIRE_DIT),
            Etat::RateRetrait(e) => (mots::RATE_RETRAIT.dit().into(), e.clone()),
        }
    }

    fn bas(&mut self, ui: &mut Ui, r: Rect, t: &Teintes) {
        let ctx = ui.ctx().clone();
        let gauche = Rect::from_min_max(
            r.min + vec2(BORD, 30.0),
            pos2(r.left() + COLONNE - 40.0, r.bottom() - 22.0),
        );
        let droite = Rect::from_min_max(
            pos2(r.left() + COLONNE, r.top() + 34.0),
            r.max - vec2(BORD, 22.0),
        );
        let (grand, petit) = self.mots();
        ui.scope_builder(UiBuilder::new().max_rect(gauche), |ui| {
            // What is said comes from the left when it changes, not when a number moves.
            let page = std::mem::discriminant(&self.etat);
            let vient = arrivee(&ctx, egui::Id::unique(("mots", format!("{page:?}"))), 0.0);
            ui.multiply_opacity(vient);
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.label(titre(grand, 28.0, t.encre));
            let mut p = phrase(petit, 14.5, t.doux);
            p.wrap.max_width = 540.0;
            ui.label(p);
            ui.add_space(8.0);
            self.reglages(ui, t);
        });
        ui.scope_builder(UiBuilder::new().max_rect(droite), |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;
            self.boutons(ui, t);
        });
    }
    fn alerte(ui: &mut Ui, mots: &str, t: &Teintes) {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
            dessin(ui.painter(), r.center(), icone::ALERTE, 15.0, t.encre);
            let mut p = phrase(mots, 13.5, t.encre);
            p.wrap.max_width = 510.0;
            ui.label(p);
        });
    }
    fn reglages(&mut self, ui: &mut Ui, t: &Teintes) {
        let ctx = ui.ctx().clone();
        match self.etat.clone() {
            Etat::Debut => {
                ui.horizontal(|ui| {
                    let place = vec2(400.0, 36.0);
                    let (r, rep) = ui.allocate_exact_size(place, Sense::hover());
                    ui.painter().rect_filled(r, 7.0, t.surface);
                    let chemin = self.dossier.display().to_string();
                    let tient = |s: String| {
                        let g = ui.painter().layout_job(texte(s, 13.5, 460.0, t.encre));
                        Some(g).filter(|g| g.size().x <= r.width() - 24.0)
                    };
                    let long = chemin.chars().count();
                    let g = (20..=long).rev().find_map(|n| tient(raccourci(&chemin, n)));
                    if let Some(g) = g {
                        let a = pos2(r.left() + 12.0, r.center().y - g.size().y / 2.0);
                        ui.painter().galley(a, g, t.encre);
                    }
                    rep.on_hover_text(chemin);
                    ui.add_enabled_ui(self.choix.is_none(), |ui| {
                        if bouton(ui, mots::CHANGER.dit(), false, t).clicked() {
                            self.choisis(&ctx);
                        }
                    });
                });
                let d = *self.dehors.lock().unwrap();
                if d.rendu {
                    Self::alerte(ui, mots::RENDU.dit(), t);
                } else if d.ouvert {
                    Self::alerte(ui, mots::OUVERT.dit(), t);
                } else if d.outils {
                    Self::alerte(ui, mots::OUTILS.dit(), t);
                } else {
                    ui.horizontal(|ui| {
                        Self::case(ui, &mut self.bureau, mots::BUREAU.dit(), t);
                        if let Some(c) = &self.o.colis {
                            ui.add_space(14.0);
                            let p = mots::TAILLE.avec(mots::poids(c.poids));
                            ui.label(texte(p, 13.0, 440.0, t.doux));
                        }
                    });
                }
            }
            Etat::Pret { gardes } if gardes > 0 => {
                Self::alerte(ui, &mots::GARDES.avec(gardes), t);
            }
            Etat::Retirer => {
                let mut tout = self.tout;
                Self::case(ui, &mut tout, mots::TOUT.dit(), t);
                self.tout = tout;
                let d = *self.dehors.lock().unwrap();
                if d.rendu {
                    Self::alerte(ui, mots::RENDU.dit(), t);
                } else if tout {
                    Self::alerte(ui, mots::TOUT_DIT.dit(), t);
                }
            }
            Etat::Retire { reste } if reste > 0 => {
                Self::alerte(ui, &mots::RESTE.avec(reste), t);
            }
            _ => {}
        }
    }
    fn boutons(&mut self, ui: &mut Ui, t: &Teintes) {
        let ctx = ui.ctx().clone();
        let petit = |ui: &mut Ui, m: Mot| {
            let l = ui.available_width();
            ui.allocate_ui_with_layout(vec2(l, 36.0), Layout::top_down(Align::Center), |ui| {
                style::puce(ui, "", m.dit(), false, t).clicked()
            })
            .inner
        };
        match self.etat.clone() {
            Etat::Debut => {
                let version = self.o.colis.as_ref().map_or("", |c| c.version.as_str());
                let nom = match self.ici {
                    Ici::Rien => mots::INSTALLER.dit().to_owned(),
                    Ici::PlusVieux => mots::MAJ_VERS.avec(version),
                    Ici::Pareil => mots::REPARER.dit().to_owned(),
                    Ici::PlusRecent => mots::REVENIR.dit().to_owned(),
                };
                if self.grand(ui, &nom, t) {
                    self.pose(&ctx);
                }
                if place::installe_par_nous(&self.dossier) && petit(ui, mots::DESINSTALLER) {
                    self.scene = Scene::new(&ctx, true);
                    self.va(Etat::Retirer);
                }
            }
            Etat::Pose | Etat::Retrait => {
                if self.se_retient() {
                    let arrete = self.stop.load(Ordering::Relaxed);
                    ui.add_enabled_ui(!arrete, |ui| {
                        if petit(ui, mots::ANNULER) {
                            self.stop.store(true, Ordering::Relaxed);
                        }
                    });
                }
            }
            Etat::Pret { .. } => {
                if self.grand(ui, mots::OUVRIR.dit(), t) {
                    let p = self.dossier.join(place::PROGRAMME);
                    match systeme::lance(&p, &["--open"]) {
                        Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
                        Err(e) => self.va(Etat::Rate(travail::en_clair(&e))),
                    }
                }
                if petit(ui, mots::FERMER) {
                    self.ferme(&ctx);
                }
            }
            Etat::Arrete | Etat::Rate(_) => {
                if self.o.colis.is_some() && self.grand(ui, mots::REESSAYER.dit(), t) {
                    self.regarde();
                    self.va(Etat::Debut);
                }
                if petit(ui, mots::FERMER) {
                    self.ferme(&ctx);
                }
            }
            Etat::Retirer | Etat::RateRetrait(_) => {
                let nom = match self.etat {
                    Etat::Retirer => mots::DESINSTALLER,
                    _ => mots::REESSAYER,
                };
                if self.grand(ui, nom.dit(), t) {
                    self.retire(&ctx);
                }
                if self.o.colis.is_some() {
                    if petit(ui, mots::RETOUR) {
                        self.regarde();
                        self.va(Etat::Debut);
                    }
                } else if petit(ui, mots::ANNULER) {
                    self.ferme(&ctx);
                }
            }
            Etat::Retire { .. } => {
                if self.grand(ui, mots::FERMER.dit(), t) {
                    self.ferme(&ctx);
                }
            }
        }
    }
}

/// A path cut in its middle: its start says the disk, its end says the folder.
fn raccourci(p: &str, plus: usize) -> String {
    let c: Vec<char> = p.chars().collect();
    if c.len() <= plus {
        return p.to_owned();
    }
    let debut: String = c[..14].iter().collect();
    let fin: String = c[c.len() - (plus - 17)..].iter().collect();
    format!("{debut} … {fin}")
}

impl eframe::App for Page {
    fn raw_input_hook(&mut self, _: &egui::Context, brut: &mut egui::RawInput) {
        if let Some(p) = &mut self.pilote {
            p.entree(brut);
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.nouvelles();
        let sombre = match self.o.clair {
            Some(c) => !c,
            None => ctx.system_theme() != Some(egui::Theme::Light),
        };
        let t = if sombre { style::SOMBRE } else { style::CLAIR };
        style::habille(&ctx, &t, sombre);
        let r = ui.max_rect();
        ui.painter().rect_filled(r, 0.0, t.page);
        // The buttons first: the keyboard starts with what there is to do, and ends with the window.
        let haut = Rect::from_min_size(r.min, vec2(LARGE, HAUT));
        self.bas(ui, Rect::from_min_max(haut.left_bottom(), r.max), &t);
        self.haut(ui, haut);
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.ferme(&ctx);
        }
        if self.fin.is_some() {
            // Without movement on screen, the number still has to follow.
            ctx.request_repaint_after(Duration::from_millis(120));
        }
        if let Some(mut p) = self.pilote.take() {
            p.image(&ctx, true);
            self.pilote = Some(p);
        }
    }
    fn on_exit(&mut self) {
        *self.guette.lock().unwrap() = None;
        self.stop.store(true, Ordering::Relaxed);
        // A copy that is stopping cleans behind itself.
        if let Some(f) = self.fin.take() {
            let _ = f.recv_timeout(Duration::from_secs(20));
        }
    }
}

pub fn ouvre(o: Ouverture) -> Result<(), String> {
    let icone =
        eframe::icon_data::from_png_bytes(include_bytes!("../../ms-style/images/icone-256.png"));
    let mut vues = egui::ViewportBuilder::default()
        .with_inner_size([LARGE, HAUT + BAS])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_decorations(false)
        .with_title(mots::TITRE.dit());
    if let Ok(i) = icone {
        vues = vues.with_icon(i);
    }
    let mut reglages = ms_style::reglages(vues);
    reglages.centered = true;
    eframe::run_native(
        "motion-studio-installation",
        reglages,
        Box::new(move |cc| {
            style::prepare(&cc.egui_ctx);
            mouvement::calme(&cc.egui_ctx, !o.anime && mouvement::moins_de_mouvement());
            Ok(Box::new(Page::new(cc, o)))
        }),
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_path_keeps_its_disk_and_its_folder() {
        let p =
            r"C:\Users\quelqu'un\AppData\Local\Programs\un autre dossier\encore un\MotionStudio";
        let c = raccourci(p, 52);
        assert!(
            c.starts_with(r"C:\Users") && c.ends_with(r"\MotionStudio") && c.chars().count() <= 52
        );
        assert_eq!(raccourci("D:\\a", 52), "D:\\a");
    }
}
