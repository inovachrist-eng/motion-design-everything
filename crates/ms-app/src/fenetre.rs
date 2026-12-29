//! The window: its rail, its pages, the bar at the bottom, and the AI that answers.

use crate::accueil::{Accueil, Suite};
use crate::barre::{self, Barre, Geste, Ou};
use crate::discussion::{Discussion, Poste};
use crate::ecran::Ecran;
use crate::essai::{Essai, Pilote};
use crate::modeles::{Choix, PageModeles};
use crate::mouvement::{self, glisse};
use crate::reliees::Reliees;
use crate::style::{self, bouton_icone, icone, Teintes};
use crate::trace::{self, Voulu};
use crate::volets::Volet;
use eframe::egui::{self, vec2, Frame, Margin, Panel, Rect, Ui};
use ms_agents::ias::{nommee, Ia};
use ms_agents::Ordre;
use ms_films::Places;
use std::path::PathBuf;

pub struct Ouverture {
    /// Where things are on this computer.
    pub places: Places,
    /// A film to open at once, and one picture for each of its scenes.
    pub film: Option<PathBuf>,
    pub images: Vec<PathBuf>,
    pub essai: Option<Essai>,
    pub clair: bool,
    /// `modeles`, `plan` or `code`: what to show first.
    pub montre: Option<String>,
    pub taille: [f32; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Accueil,
    Creation,
    Modeles,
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
    reliees: Reliees,
    ia: Option<&'static Ia>,
    modele: Option<String>,
    demande: Montage,
    sombre: bool,
    mcp: Option<(String, Vec<String>)>,
    donnees: PathBuf,
    pilote: Option<Pilote>,
}

impl Fenetre {
    fn reglages(&self) -> PathBuf {
        self.donnees.join("fenetre.json")
    }
    fn retiens(&self) {
        let v = serde_json::json!({"ia": self.ia.map(|i| i.nom), "modele": self.modele, "sombre": self.sombre});
        let _ = std::fs::create_dir_all(&self.donnees)
            .and_then(|_| std::fs::write(self.reglages(), v.to_string()));
    }
    fn poste(&self) -> Option<Poste> {
        let dossier = self.ecran.as_ref()?.film.fichier.parent()?.to_owned();
        Some(Poste {
            ia: self.ia?,
            modele: self.modele.clone(),
            dossier,
            mcp: self.mcp.clone(),
            donnees: self.donnees.clone(),
        })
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
        match Ecran::new(ctx, fichier, titre, images) {
            Ok(e) => {
                self.demande = if e.film.plans.is_empty() {
                    Montage::Repondu
                } else {
                    Montage::Demande
                };
                self.ecran = Some(e);
                self.discussion.vide();
                self.discute = false;
                self.page = Page::Creation;
                self.accueil.faute = None;
            }
            Err(e) => self.accueil.faute = Some(format!("« {titre} » ne s’ouvre pas : {e}")),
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
        self.discussion.demande(&p, mots, ou.as_deref(), ctx);
    }
    fn va(&mut self, p: Page) {
        if p == Page::Modeles && self.page != p {
            self.modeles.entre();
        }
        self.page = p;
    }

    fn rail(&mut self, ui: &mut Ui, t: &Teintes) {
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            if bouton_icone(
                ui,
                icone::ACCUEIL,
                "Tes films",
                self.page == Page::Accueil,
                t,
            )
            .clicked()
            {
                self.accueil.relis();
                self.va(Page::Accueil);
            }
            let film = self.ecran.is_some();
            ui.add_enabled_ui(film, |ui| {
                if bouton_icone(
                    ui,
                    icone::CREATION,
                    "Le film ouvert",
                    self.page == Page::Creation,
                    t,
                )
                .on_disabled_hover_text("Ouvre d’abord un film.")
                .clicked()
                {
                    self.va(Page::Creation);
                }
                let la = self.page == Page::Creation && self.discute;
                let rep = bouton_icone(ui, icone::IA, "Discuter avec l’IA", la, t)
                    .on_disabled_hover_text("Ouvre d’abord un film.");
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
                icone::MODELES,
                "Modèles et consommation",
                self.page == Page::Modeles,
                t,
            )
            .clicked()
            {
                self.va(Page::Modeles);
            }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                let (d, nom) = if self.sombre {
                    (icone::SOLEIL, "Passer au thème clair")
                } else {
                    (icone::LUNE, "Passer au thème sombre")
                };
                if bouton_icone(ui, d, nom, false, t).clicked() {
                    self.sombre = !self.sombre;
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
                match self.ia {
                    // Claude signs in apart, then the question is asked again; the others do it in the conversation.
                    Some(i) if matches!(i.parle, ms_agents::ias::Parle::Claude) => {
                        self.reliees.entre(&ctx, i)
                    }
                    _ => self.discussion.ordonne(Ordre::SeConnecte(m)),
                }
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
                "Que veux-tu changer dans ce film ?"
            } else {
                "Quel film veux-tu faire ?"
            },
            plan: plan.as_deref(),
            montage,
            mince: montage == Some(true),
        };
        let occupe = creation && self.discussion.occupe();
        match self
            .barre
            .montre(ctx, &ou, self.ia, occupe, &self.reliees, t)
        {
            Some(Geste::Envoie(mots)) if creation => self.demande(ctx, &mots),
            Some(Geste::Envoie(mots)) => self.accueil.commence(&mots),
            Some(Geste::Arrete) => self.discussion.ordonne(Ordre::Arrete),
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
        let t = if self.sombre {
            style::SOMBRE
        } else {
            style::CLAIR
        };
        style::habille(&ctx, &t, self.sombre);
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
                            "Connexion annulée.".into()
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
            None => {}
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
                    e.sombre = self.sombre;
                    let montait = e.montage;
                    e.clavier(&ctx);
                    if e.montage != montait {
                        self.demande = Montage::Repondu;
                    }
                    e.suit(&ctx, self.discussion.occupe());
                    place = e.montre(ui, self.barre.hauteur, &t);
                }
                self.bas(&ctx, place, &t);
            }
            Page::Accueil => {
                let pied = self.barre.hauteur + 60.0;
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
                    .show(ui, |ui| self.accueil.page(ui, pied, &t))
                    .inner;
                if let Some(Suite::Ouvre(f)) = suite {
                    self.ouvre(&ctx, &f.fichier, &f.titre, vec![]);
                }
                self.bas(&ctx, place, &t);
            }
            Page::Modeles => {
                let modele = self.modele.clone();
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
                    Page::Modeles => true,
                };
            p.image(&ctx, pret);
        }
    }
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
        .with_title("Motion Studio");
    let options = ms_style::reglages(vues);
    eframe::run_native(
        "motion-studio",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            style::prepare(ctx);
            mouvement::calme(ctx, mouvement::moins_de_mouvement());
            let donnees = o.places.data.clone();
            ms_agents::range_dans(donnees.join("ia"));
            let garde: serde_json::Value = std::fs::read(donnees.join("fenetre.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            let mut f = Fenetre {
                page: Page::Accueil,
                mcp: mcp(&o.places),
                accueil: Accueil::new(ctx, o.places),
                ecran: None,
                discussion: Discussion::default(),
                discute: false,
                barre: Barre {
                    hauteur: 104.0,
                    ..Default::default()
                },
                modeles: PageModeles::default(),
                reliees: Reliees::new(ctx),
                ia: garde["ia"].as_str().and_then(nommee),
                modele: garde["modele"].as_str().map(str::to_owned),
                demande: Montage::Repondu,
                sombre: !o.clair && garde["sombre"].as_bool().unwrap_or(true),
                donnees,
                pilote: o.essai.map(Pilote::new),
            };
            // An AI works from another folder: only a whole path means the same thing to it.
            if let Some(film) = o.film.and_then(|f| std::path::absolute(f).ok()) {
                f.ouvre(ctx, &film, "Film", o.images);
            }
            match (o.montre.as_deref(), &mut f.ecran) {
                (Some("modeles"), _) => f.page = Page::Modeles,
                (Some(v), Some(e)) => {
                    (e.montage, e.volet) = (true, Volet::nomme(Some(v)));
                    f.demande = Montage::Repondu;
                }
                _ => {}
            }
            Ok(Box::new(f))
        }),
    )
    .map_err(|e| e.to_string())
}
