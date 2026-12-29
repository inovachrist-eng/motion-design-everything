//! The window: its rail, its pages, the bar at the bottom, and the AI that answers.

use crate::accueil::{Accueil, Suite, VIDEOS};
use crate::atelier::{self, PageAtelier};
use crate::barre::{self, Barre, Geste, Ou};
use crate::discussion::{Discussion, Poste};
use crate::ecran::Ecran;
use crate::essai::{Essai, Pilote};
use crate::harnais::{Harnais, Vu};
use crate::modeles::{Choix, PageModeles};
use crate::moteur::{Moteur, Suivi};
use crate::mouvement::{self, glisse};
use crate::outils::PageOutils;
use crate::reglages::{self, Vue};
use crate::reliees::Reliees;
use crate::rendu::pourquoi;
use crate::style::{self, bouton_icone, icone, l, Teintes};
use crate::trace::{self, Voulu};
use crate::volets::Volet;
use eframe::egui::{self, vec2, Frame, Margin, Panel, Rect, Ui, ViewportCommand};
use ms_agents::capacites::Capacites;
use ms_agents::ias::{nommee, Ia};
use ms_agents::{Greffe, Ordre};
use ms_films::Places;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Holds the window from the rest of the program, whether it is open or not.
#[derive(Clone, Default)]
pub struct Poignee(Arc<Mutex<Option<egui::Context>>>);
impl Poignee {
    fn dis(&self, c: impl IntoIterator<Item = ViewportCommand>) -> bool {
        // Taken out first: the window may ask for this same lock while it answers.
        let Some(ctx) = self.0.lock().unwrap().clone() else {
            return false;
        };
        for c in c {
            ctx.send_viewport_cmd(c);
        }
        ctx.request_repaint();
        true
    }
    /// Brings the window forward. False when there is none.
    pub fn montre(&self) -> bool {
        self.dis([ViewportCommand::Minimized(false), ViewportCommand::Focus])
    }
    /// The window is gone without having said so.
    pub fn oublie(&self) {
        *self.0.lock().unwrap() = None;
    }
    pub fn ferme(&self) -> bool {
        self.dis([ViewportCommand::Close])
    }
}

pub struct Ouverture {
    pub moteur: Moteur,
    pub poignee: Poignee,
    /// The address of the former portal, when it is served.
    pub portail: Option<String>,
    /// A film to open at once, and one picture for each of its scenes.
    pub film: Option<PathBuf>,
    pub images: Vec<PathBuf>,
    pub essai: Option<Essai>,
    pub clair: bool,
    /// `modeles`, `skills`, `mcp`, `plugins`, `auto`, `atelier`, `reglages`, `plan` or `code`: what to show first.
    pub montre: Option<String>,
    pub taille: [f32; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Accueil,
    Creation,
    Atelier,
    Modeles,
    Outils,
    Reglages,
}
/// The question « montage? » is asked once a film, and again when an AI has changed it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Montage {
    Demande,
    Repondu,
}

struct Fenetre {
    page: Page,
    accueil: Accueil,
    ecran: Option<Ecran>,
    discussion: Discussion,
    discute: bool,
    barre: Barre,
    modeles: PageModeles,
    outils: PageOutils,
    capacites: Capacites,
    harnais: Harnais,
    /// What the AI can use has changed while it was working.
    a_relancer: bool,
    moteur: PathBuf,
    programme: Moteur,
    reliees: Reliees,
    ia: Option<&'static Ia>,
    modele: Option<ms_agents::Modele>,
    demande: Montage,
    vue: Vue,
    atelier: PageAtelier,
    suivi: Suivi,
    ffmpeg: PathBuf,
    portail: Option<String>,
    mcp: Option<(String, Vec<String>)>,
    donnees: PathBuf,
    pilote: Option<Pilote>,
}

impl Fenetre {
    fn reglages(&self) -> PathBuf {
        self.donnees.join("fenetre.json")
    }
    fn retiens(&self) {
        let v = serde_json::json!({"ia": self.ia.map(|i| i.nom), "modele": self.modele.as_ref().map(|m| &m.id), "modele_nom": self.modele.as_ref().map(|m| &m.nom), "sombre": self.vue.sombre, "calme": self.vue.calme});
        let _ = std::fs::create_dir_all(&self.donnees)
            .and_then(|_| std::fs::write(self.reglages(), v.to_string()));
    }
    fn poste(&self) -> Option<Poste> {
        let dossier = self.ecran.as_ref()?.film.fichier.parent()?.to_owned();
        Some(Poste {
            ia: self.ia?,
            modele: self.modele.as_ref().map(|m| m.id.clone()),
            dossier,
            mcp: self
                .maison()
                .into_iter()
                .chain(self.capacites.greffes.iter().cloned())
                .collect(),
            skills: self.capacites.a_dire(),
            donnees: self.donnees.clone(),
            moteur: self.programme.clone(),
        })
    }
    /// The tools of Motion Studio itself, and where the program listens now.
    fn maison(&self) -> Option<Greffe> {
        let (commande, args) = self.mcp.clone()?;
        let url = self
            .portail
            .clone()
            .map(|u| ("MOTION_STUDIO_API_URL".into(), u));
        // Its light mode: the tools of a film first, the others one call away. Every tool shown is paid at each question.
        let leger = ("MDE_OUTILS".into(), "film".into());
        Some(Greffe {
            nom: "motion-studio".into(),
            commande,
            args,
            env: url.into_iter().chain([leger]).collect(),
        })
    }
    /// What Motion Studio does by itself once the AI has worked, or a video has failed.
    fn veille(&mut self, ctx: &egui::Context) {
        let Some(e) = &mut self.ecran else { return };
        let film = e.film.fichier.clone();
        let (rendu, rate) = {
            let etat = self.suivi.etat();
            let id = etat
                .ouvert
                .as_ref()
                .map(|o| o.id.clone())
                .unwrap_or_default();
            let rate = etat.rate(&id);
            (
                etat.rendu(&id).map(|r| r.id.clone()),
                rate.map(|r| {
                    (
                        r.id.clone(),
                        pourquoi(r.error.as_deref().unwrap_or_default()),
                    )
                }),
            )
        };
        let vu = Vu {
            film: &film,
            occupe: self.discussion.occupe(),
            bloque: self.discussion.bloquee(),
            rendu: rendu.as_deref(),
            rate: rate.as_ref().map(|r| (r.0.as_str(), r.1.as_str())),
        };
        let node = self.mcp.as_ref().map(|m| PathBuf::from(&m.0));
        let outils = node.as_deref().map(|n| (n, self.moteur.as_path()));
        let Some((mots, detail)) = self.harnais.suit(self.capacites.auto, &vu, outils, ctx) else {
            return;
        };
        if let Some((id, _)) = rate {
            e.echec_vu = id;
        }
        if let Some(p) = self.poste() {
            self.discussion.demande(&p, &mots, Some(&detail), ctx);
            self.discute = true;
        }
    }
    fn prend(&mut self, ia: &'static Ia) {
        if self.ia.is_none_or(|a| a.nom != ia.nom) {
            self.ia = Some(ia);
            self.modele = None;
            self.discussion.lache();
            self.retiens();
        }
    }
    fn ouvre(
        &mut self,
        ctx: &egui::Context,
        fichier: &std::path::Path,
        titre: &str,
        images: Vec<PathBuf>,
    ) {
        match Ecran::new(ctx, fichier, titre, images, self.ffmpeg.clone()) {
            Ok(e) => {
                self.demande = if e.film.plans.is_empty() {
                    Montage::Repondu
                } else {
                    Montage::Demande
                };
                self.ecran = Some(e);
                self.suivi.regarde(fichier.parent().unwrap_or(fichier));
                self.discussion.vide();
                self.harnais.autre_film();
                self.discute = false;
                self.page = Page::Creation;
                self.accueil.faute = None;
            }
            Err(e) => {
                self.accueil.faute = Some(if style::anglais() {
                    format!("“{titre}” does not open: {e}")
                } else {
                    format!("« {titre} » ne s’ouvre pas : {e}")
                });
            }
        }
    }
    fn demande(&mut self, ctx: &egui::Context, mots: &str) {
        let Some(p) = self.poste() else {
            // The words are not lost while an AI is chosen.
            self.barre.saisie = mots.to_owned();
            self.va(Page::Modeles);
            return;
        };
        let ou = self.ecran.as_ref().and_then(|e| {
            let plan = e.film.plans.get(e.choisi)?;
            Some(if self.barre.ce_plan {
                format!(
                    "La demande porte seulement sur le plan « {} », le {}e du film.",
                    plan.cle,
                    e.choisi + 1
                )
            } else {
                format!(
                    "À l'écran : le plan « {} », le {}e sur {}. La demande porte sur tout le film.",
                    plan.cle,
                    e.choisi + 1,
                    e.film.plans.len()
                )
            })
        });
        self.discute = true;
        self.harnais.demande();
        self.discussion.demande(&p, mots, ou.as_deref(), ctx);
    }
    fn va(&mut self, p: Page) {
        if self.page != p {
            match p {
                Page::Modeles => self.modeles.entre(),
                Page::Outils => self.capacites.relis(),
                Page::Atelier => self.atelier.entre(),
                Page::Reglages => self.suivi.lis_systeme(),
                Page::Accueil => self.accueil.relis(),
                Page::Creation => {}
            }
            if self.page == Page::Atelier {
                self.atelier.sors();
            }
        }
        if let Some(e) = self.ecran.as_mut().filter(|_| p != Page::Creation) {
            e.lecture = false;
        }
        self.page = p;
    }

    fn rail(&mut self, ui: &mut Ui, t: &Teintes) {
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            if bouton_icone(
                ui,
                icone::ACCUEIL,
                l("Tes films", "Your films"),
                self.page == Page::Accueil,
                t,
            )
            .clicked()
            {
                self.va(Page::Accueil);
            }
            let film = self.ecran.is_some();
            ui.add_enabled_ui(film, |ui| {
                if bouton_icone(
                    ui,
                    icone::CREATION,
                    l("Le film ouvert", "The open film"),
                    self.page == Page::Creation,
                    t,
                )
                .on_disabled_hover_text(l("Ouvre d’abord un film.", "Open a film first."))
                .clicked()
                {
                    self.va(Page::Creation);
                }
                let la = self.page == Page::Creation && self.discute;
                let rep = bouton_icone(
                    ui,
                    icone::IA,
                    l("Discuter avec l’IA", "Talk with the AI"),
                    la,
                    t,
                )
                .on_disabled_hover_text(l("Ouvre d’abord un film.", "Open a film first."));
                if self.discussion.occupe() {
                    ui.painter()
                        .circle_filled(rep.rect.right_top() + vec2(-7.0, 8.0), 3.5, t.vif);
                }
                if rep.clicked() {
                    self.discute = !la;
                    self.va(Page::Creation);
                }
            });
            if bouton_icone(
                ui,
                icone::ATELIER,
                l("Atelier", "Atelier"),
                self.page == Page::Atelier,
                t,
            )
            .clicked()
            {
                self.va(Page::Atelier);
            }
            if bouton_icone(
                ui,
                icone::MODELES,
                l("Modèles et consommation", "Models and use"),
                self.page == Page::Modeles,
                t,
            )
            .clicked()
            {
                self.va(Page::Modeles);
            }
            if bouton_icone(
                ui,
                icone::OUTIL,
                l(
                    "Outils de l’IA : skills, MCP, plugins",
                    "Tools of the AI: skills, MCP, plugins",
                ),
                self.page == Page::Outils,
                t,
            )
            .clicked()
            {
                self.va(Page::Outils);
            }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                if bouton_icone(
                    ui,
                    icone::REGLAGES,
                    l("Réglages", "Settings"),
                    self.page == Page::Reglages,
                    t,
                )
                .clicked()
                {
                    self.va(Page::Reglages);
                }
                let (d, nom) = if self.vue.sombre {
                    (
                        icone::SOLEIL,
                        l("Passer au thème clair", "Switch to the light theme"),
                    )
                } else {
                    (
                        icone::LUNE,
                        l("Passer au thème sombre", "Switch to the dark theme"),
                    )
                };
                if bouton_icone(ui, d, nom, false, t).clicked() {
                    self.vue.sombre = !self.vue.sombre;
                    self.retiens();
                }
            });
        });
    }

    fn conversation(&mut self, ui: &mut Ui, t: &Teintes) {
        let ctx = ui.ctx().clone();
        let (voulu, ferme) = trace::volet(ui, &mut self.discussion, self.ia.map(|i| i.nom), t);
        if ferme {
            self.discute = false;
        }
        match voulu {
            Some(Voulu::Ordre(o)) => self.discussion.ordonne(o),
            Some(Voulu::SeConnecte(m)) => {
                self.discussion.reprend();
                self.discussion.ordonne(Ordre::SeConnecte(m));
            }
            Some(Voulu::Recommence) => {
                if let Some(p) = self.poste() {
                    self.discussion.recommence(&p, &ctx);
                }
            }
            Some(Voulu::Modeles) => self.va(Page::Modeles),
            Some(Voulu::Neuf) => self.discussion.vide(),
            None => {}
        }
    }

    fn bas(&mut self, ctx: &egui::Context, place: Rect, t: &Teintes) {
        let creation = self.page == Page::Creation;
        let e = self.ecran.as_ref().filter(|_| creation);
        let plan = e
            .and_then(|e| e.film.plans.get(e.choisi))
            .map(|p| p.cle.clone());
        let montage = e.filter(|e| !e.film.plans.is_empty()).map(|e| e.montage);
        let ou = Ou {
            place,
            aide: if creation {
                l(
                    "Que veux-tu changer dans ce film ?",
                    "What do you want to change in this film?",
                )
            } else {
                l(
                    "Quel film veux-tu faire ?",
                    "What film do you want to make?",
                )
            },
            plan: plan.as_deref(),
            montage,
            mince: montage == Some(true),
        };
        let occupe = creation && self.discussion.occupe();
        // What answers, as it says it, before what was asked for.
        let modele = self.discussion.modele.clone();
        let modele = modele.or(self.modele.as_ref().map(|m| m.nom.clone()));
        let ia = self.ia.map(|i| (i, modele.as_deref()));
        match self.barre.montre(ctx, &ou, ia, occupe, &self.reliees, t) {
            Some(Geste::Envoie(mots)) if creation => self.demande(ctx, &mots),
            Some(Geste::Envoie(mots)) => self.accueil.commence(&mots),
            Some(Geste::Arrete) => {
                self.harnais.arrete();
                self.discussion.ordonne(Ordre::Arrete);
            }
            Some(Geste::Choisit(i)) => self.prend(i),
            Some(Geste::Modeles) => self.va(Page::Modeles),
            Some(Geste::Montage(m)) => {
                self.demande = Montage::Repondu;
                if let Some(e) = &mut self.ecran {
                    e.montage = m;
                }
            }
            None => {}
        }
        // An AI has just changed the film: the person may want to take it from there.
        if creation
            && !occupe
            && std::mem::take(&mut self.discussion.a_ecrit)
            && montage == Some(false)
        {
            self.demande = Montage::Demande;
        }
        if montage == Some(false) && self.demande == Montage::Demande && !occupe {
            if let Some(oui) = barre::propose_montage(ctx, place, self.barre.hauteur, t) {
                self.demande = Montage::Repondu;
                if let Some(e) = &mut self.ecran {
                    e.montage = oui;
                }
            }
        }
    }
}

impl eframe::App for Fenetre {
    fn raw_input_hook(&mut self, _: &egui::Context, brut: &mut egui::RawInput) {
        if let Some(p) = &mut self.pilote {
            p.entree(brut);
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (anglais, finie) = {
            let mut e = self.suivi.etat();
            let anglais = e.reglages.as_ref().map(|r| r.language == "en");
            (anglais, e.finie.take())
        };
        if let Some(a) = anglais.filter(|a| *a != style::anglais()) {
            style::parle_anglais(a);
            // Their dates and lengths were written in the other language.
            self.accueil.relis();
        }
        if finie.is_some() {
            self.accueil.relis();
        }
        let t = if self.vue.sombre {
            style::SOMBRE
        } else {
            style::CLAIR
        };
        style::habille(&ctx, &t, self.vue.sombre);
        self.reliees.recois();
        for (ia, fin) in std::mem::take(&mut self.reliees.finies) {
            let attend =
                self.discussion.attend_la_porte() && self.ia.is_some_and(|i| i.nom == ia.nom);
            match fin {
                Ok(()) if attend => {
                    if let Some(p) = self.poste() {
                        self.discussion.recommence(&p, &ctx);
                    }
                }
                Ok(()) if !self.discussion.occupe() => self.prend(ia),
                Ok(()) => {}
                Err(e) => {
                    if attend {
                        let mots = if e.is_empty() {
                            l("Connexion annulée.", "Sign-in cancelled.").into()
                        } else {
                            e.clone()
                        };
                        self.discussion.echoue(mots, ctx.input(|i| i.time));
                    }
                    if !e.is_empty() {
                        self.modeles.echoue(ia.nom, e);
                    }
                }
            }
        }
        if self.ia.is_none() {
            self.ia = self.reliees.pretes().next();
        }
        let poste = self.poste();
        self.discussion
            .recois(poste.as_ref(), ctx.input(|i| i.time));
        if let (Some(c), Some(ia)) = (self.discussion.connectee.take(), self.ia) {
            if ia.porte() == ms_agents::ias::Porte::Compte {
                self.reliees.sait(ia.nom, c);
            }
        }
        if self.a_relancer && !self.discussion.occupe() {
            // The next question starts with the new tools.
            self.a_relancer = false;
            self.discussion.lache();
        }
        self.veille(&ctx);
        // The person starts to write: the AI gets ready meanwhile.
        if let (Page::Creation, false, Some(p)) = (self.page, self.barre.saisie.is_empty(), &poste)
        {
            self.discussion.prepare(p, &ctx);
        }
        match self.accueil.recois(&ctx) {
            Some(Suite::Commence(f, idee)) => {
                self.ouvre(&ctx, &f.fichier, &f.titre, vec![]);
                self.demande(&ctx, &idee);
            }
            Some(Suite::Ouvre(f)) => self.ouvre(&ctx, &f.fichier, &f.titre, vec![]),
            Some(Suite::Montee(f)) => {
                self.ouvre(&ctx, &f.fichier, &f.titre, vec![]);
                // The silences are out. What to draw around the person is said to the AI, and stays theirs to change.
                self.demande = Montage::Repondu;
                self.barre.saisie = l(
                    "Écoute ce que je dis et ajoute autour de moi du motion design qui l’explique. Garde ma voix et mon image telles quelles.",
                    "Listen to what I say and add motion design around me that explains it. Keep my voice and my picture as they are.",
                )
                .into();
            }
            None => {}
        }
        // A video dropped anywhere on the window is one to edit.
        let depose = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned()));
        if let Some(v) = depose {
            if est_video(&v) {
                self.va(Page::Accueil);
                self.accueil.monte(v, &ctx);
            }
        }
        let plat = |fond, marge| Frame::new().fill(fond).inner_margin(marge);
        Panel::left("menu")
            .exact_size(56.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(plat(t.surface, Margin::symmetric(8, 12)))
            .show(ui, |ui| self.rail(ui, &t));
        let large = 384.0;
        let la = glisse(
            &ctx,
            egui::Id::unique("conversation"),
            f32::from(u8::from(self.page == Page::Creation && self.discute)),
            0.36,
        );
        if la > 0.005 && self.page == Page::Creation {
            Panel::left("conversation")
                .exact_size(large * la)
                .resizable(false)
                .show_separator_line(false)
                .frame(plat(t.surface, Margin::same(0)))
                .show(ui, |ui| {
                    let r = ui.max_rect();
                    ui.set_clip_rect(r.intersect(ui.clip_rect()));
                    // It comes out from behind the rail, whole.
                    let entier = Rect::from_min_size(
                        egui::pos2(r.right() - large, r.top()),
                        vec2(large, r.height()),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(entier), |ui| {
                        self.conversation(ui, &t)
                    });
                });
        }
        let mut place = ui.available_rect_before_wrap();
        match self.page {
            Page::Creation => {
                if let Some(e) = &mut self.ecran {
                    e.sombre = self.vue.sombre;
                    let montait = e.montage;
                    e.clavier(&ctx);
                    if e.montage != montait {
                        self.demande = Montage::Repondu;
                    }
                    e.suit(&ctx, self.discussion.occupe());
                    place = e.montre(ui, self.barre.hauteur, &self.suivi, &t);
                    if let Some(mots) = e.a_dire.take() {
                        self.barre.saisie = mots;
                    }
                }
                self.bas(&ctx, place, &t);
            }
            Page::Accueil => {
                let pied = self.barre.hauteur + 60.0;
                let rendus = self
                    .suivi
                    .etat()
                    .file
                    .as_ref()
                    .map_or(vec![], |f| f.renders.clone());
                let suite = egui::CentralPanel::default()
                    .frame(plat(
                        t.page,
                        Margin {
                            left: 44,
                            right: 30,
                            top: 14,
                            bottom: 0,
                        },
                    ))
                    .show(ui, |ui| self.accueil.page(ui, pied, &rendus, &t))
                    .inner;
                if let Some(Suite::Ouvre(f)) = suite {
                    self.ouvre(&ctx, &f.fichier, &f.titre, vec![]);
                }
                self.bas(&ctx, place, &t);
            }
            Page::Atelier => {
                let suite = self.atelier.page(ui, self.ecran.is_some(), &t);
                if let Some(atelier::Suite::Utilise(mots)) = suite {
                    self.barre.saisie = mots;
                    self.va(Page::Creation);
                }
            }
            Page::Reglages => {
                let mut vue = self.vue;
                egui::CentralPanel::default()
                    .frame(plat(
                        t.page,
                        Margin {
                            left: 44,
                            right: 24,
                            top: 14,
                            bottom: 0,
                        },
                    ))
                    .show(ui, |ui| {
                        reglages::page(
                            ui,
                            &self.suivi,
                            &mut vue,
                            self.portail.as_deref(),
                            self.mcp.as_ref(),
                            &t,
                        )
                    });
                if vue != self.vue {
                    self.vue = vue;
                    mouvement::calme(
                        &ctx,
                        vue.calme.unwrap_or_else(mouvement::moins_de_mouvement),
                    );
                    self.retiens();
                }
            }
            Page::Outils => {
                let maison = self.maison();
                let neuf = egui::CentralPanel::default()
                    .frame(plat(
                        t.page,
                        Margin {
                            left: 44,
                            right: 24,
                            top: 14,
                            bottom: 0,
                        },
                    ))
                    .show(ui, |ui| {
                        self.outils
                            .page(ui, &mut self.capacites, maison.as_ref(), &t)
                    })
                    .inner;
                self.a_relancer |= neuf;
            }
            Page::Modeles => {
                let modele = self.modele.as_ref().map(|m| m.id.clone());
                let choix = egui::CentralPanel::default()
                    .frame(plat(
                        t.page,
                        Margin {
                            left: 44,
                            right: 24,
                            top: 14,
                            bottom: 0,
                        },
                    ))
                    .show(ui, |ui| {
                        self.modeles.page(
                            ui,
                            &self.donnees,
                            &mut self.reliees,
                            self.ia,
                            modele.as_deref(),
                            &t,
                        )
                    })
                    .inner;
                match choix {
                    Some(Choix::Prend(i)) => self.prend(i),
                    Some(Choix::Modele(m)) => {
                        self.modele = m;
                        self.discussion.lache();
                        self.retiens();
                    }
                    None => {}
                }
            }
        }
        if let Some(p) = &mut self.pilote {
            let pret = !self.reliees.regarde
                && match self.page {
                    Page::Accueil => self.accueil.pret(),
                    Page::Creation => self.ecran.as_ref().is_none_or(|e| e.vues.pretes()),
                    Page::Atelier => self.atelier.pret(),
                    Page::Reglages => self.suivi.etat().systeme.is_some(),
                    Page::Modeles | Page::Outils => true,
                };
            p.image(&ctx, pret);
        }
    }
}

fn est_video(f: &Path) -> bool {
    let ext = f.extension().unwrap_or_default().to_string_lossy();
    VIDEOS.contains(&ext.to_lowercase().as_str())
}

/// How an AI program reaches the tools of Motion Studio.
fn mcp(p: &Places) -> Option<(String, Vec<String>)> {
    let serveur = p.engine.join("apps/mcp-server/src/index.ts");
    let args = [
        "--experimental-strip-types".into(),
        "--no-warnings".into(),
        serveur.to_string_lossy().into_owned(),
    ];
    serveur
        .is_file()
        .then(|| (p.tool("node").to_string_lossy().into_owned(), args.to_vec()))
}

/// Opens the window. Comes back when it is closed.
pub fn ouvre(o: Ouverture) -> Result<(), String> {
    let vues = egui::ViewportBuilder::default()
        .with_inner_size(o.taille)
        .with_min_inner_size([960.0, 600.0])
        .with_title("Motion Studio")
        .with_app_id("motion-studio");
    // The dialogs of Linux speak through the program's own reactor.
    let _la = o.moteur.rt.clone();
    let _la = _la.enter();
    let poignee = o.poignee.clone();
    let options = ms_style::reglages(vues);
    let fin = eframe::run_native(
        "motion-studio",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            style::prepare(ctx);
            *o.poignee.0.lock().unwrap() = Some(ctx.clone());
            let places = o.moteur.places().clone();
            let donnees = places.data.clone();
            ms_agents::range_dans(donnees.join("ia"));
            let garde: serde_json::Value = std::fs::read(donnees.join("fenetre.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            let vue = Vue {
                sombre: !o.clair && garde["sombre"].as_bool().unwrap_or(true),
                calme: garde["calme"].as_bool(),
            };
            mouvement::calme(ctx, vue.calme.unwrap_or_else(mouvement::moins_de_mouvement));
            let mut f = Fenetre {
                page: Page::Accueil,
                mcp: mcp(&places),
                accueil: Accueil::new(ctx, o.moteur.clone()),
                atelier: PageAtelier::new(ctx, o.moteur.clone()),
                programme: o.moteur.clone(),
                suivi: Suivi::new(o.moteur, ctx),
                ffmpeg: places.tool("ffmpeg"),
                portail: o.portail,
                vue,
                ecran: None,
                discussion: Discussion::default(),
                discute: false,
                barre: Barre {
                    hauteur: 104.0,
                    ..Default::default()
                },
                modeles: PageModeles::default(),
                outils: PageOutils::default(),
                capacites: Capacites::lis(&donnees, &places.engine),
                harnais: Harnais::default(),
                a_relancer: false,
                moteur: places.engine.clone(),
                reliees: Reliees::new(ctx),
                ia: garde["ia"].as_str().and_then(nommee),
                modele: garde["modele"].as_str().map(|id| ms_agents::Modele {
                    id: id.into(),
                    nom: garde["modele_nom"].as_str().unwrap_or(id).into(),
                }),
                demande: Montage::Repondu,
                donnees,
                pilote: o.essai.map(Pilote::new),
            };
            // An AI works from another folder: only a whole path means the same thing to it.
            if let Some(film) = o.film.and_then(|f| std::path::absolute(f).ok()) {
                if est_video(&film) {
                    f.accueil.monte(film, ctx);
                } else {
                    f.ouvre(ctx, &film, "Film", o.images);
                }
            }
            match (o.montre.as_deref(), &mut f.ecran) {
                (Some("modeles"), _) => f.page = Page::Modeles,
                (Some("atelier"), _) => f.va(Page::Atelier),
                (Some("reglages"), _) => f.va(Page::Reglages),
                (Some(o @ ("skills" | "mcp" | "plugins" | "auto")), _) => {
                    f.va(Page::Outils);
                    f.outils.nomme(o);
                }
                (Some(v), Some(e)) => {
                    (e.montage, e.volet) = (true, Volet::nomme(Some(v)));
                    f.demande = Montage::Repondu;
                }
                _ => {}
            }
            Ok(Box::new(f))
        }),
    )
    .map_err(|e| e.to_string());
    // Closed: nothing may hold its memory any longer.
    *poignee.0.lock().unwrap() = None;
    fin
}
