//! The window: its rail, its pages, the bar at the bottom, and the AI that answers.

use crate::accueil::{self, Accueil, Suite, VIDEOS};
use crate::archives::Archive;
use crate::atelier::{self, PageAtelier};
use crate::barre::{self, Barre, Geste, Ou};
use crate::discussion::{Discussion, Poste};
use crate::ecran::Ecran;
use crate::essai::{Essai, Pilote};
use crate::etude::Source;
use crate::harnais::{Cible, Harnais, Vu};
use crate::inspiration::{self, PageInspiration};
use crate::jointes;
use crate::modeles::{Choix, PageModeles};
use crate::moteur::{Moteur, Suivi};
use crate::mouvement::{self, glisse};
use crate::nouvelle::Nouveautes;
use crate::onglets::{self, Espace, Qui};
use crate::outils::PageOutils;
use crate::palette::{Entree, Palette};
use crate::pied;
use crate::raccourcis;
use crate::reglages::{self, Vue};
use crate::reliees::Reliees;
use crate::rendu::pourquoi;
use crate::sessions::PageSessions;
use crate::style::{self, icone, l, Teintes};
use crate::trace::{self, Voulu};
use crate::voix::{self, PageVoix};
use crate::volets::Volet;
use eframe::egui::{self, vec2, Frame, Margin, Panel, Rect, Ui, ViewportCommand};
use ms_agents::capacites::Capacites;
use ms_agents::ias::{nommee, Ia};
use ms_agents::{Greffe, Ordre};
use ms_core::dis;
use ms_films::Places;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type GpuObserver = fn(&str, Option<String>, Option<String>);
static SESSION_GPU: std::sync::OnceLock<GpuObserver> = std::sync::OnceLock::new();
static SESSION_REDRAW: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// Registers optional observability callbacks for GPU adapter reporting and frame redraw counting.
pub fn set_session_observers(on_gpu: GpuObserver, on_redraw: fn()) {
    let _ = SESSION_GPU.set(on_gpu);
    let _ = SESSION_REDRAW.set(on_redraw);
}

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
    /// Where the program listens for the AIs, when it does.
    pub adresse: Option<String>,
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
    Inspiration,
    Voix,
    Modeles,
    Outils,
    Sessions,
    Reglages,
}
/// Films that come back when the window opens. More would make a small PC wait.
const REPRIS: usize = 4;

struct Fenetre {
    page: Page,
    accueil: Accueil,
    /// The open films, and the one on screen.
    espaces: Vec<Espace>,
    ici: usize,
    /// The bar of the first page. Each film has its own.
    barre: Barre,
    modeles: PageModeles,
    outils: PageOutils,
    sessions: PageSessions,
    capacites: Capacites,
    /// What the AI can use has changed while it was working.
    a_relancer: bool,
    moteur: PathBuf,
    programme: Moteur,
    reliees: Reliees,
    /// Who answers in the next film that opens.
    qui: Qui,
    vue: Vue,
    atelier: PageAtelier,
    voix: PageVoix,
    inspiration: PageInspiration,
    suivi: Suivi,
    ffmpeg: PathBuf,
    adresse: Option<String>,
    mcp: Option<(String, Vec<String>)>,
    donnees: PathBuf,
    pilote: Option<Pilote>,
    aide: bool,
    /// The film takes the whole screen.
    plein: bool,
    /// Files on their way to a project: its folder, and what will be asked once they are there.
    copies: Vec<Copie>,
    /// A newer Motion Studio, from its download to the restart.
    nouveautes: Nouveautes,
    /// The side bar shows only its drawings (Ctrl B).
    replie: bool,
    /// Saved sidebar state before entering Montage mode (restored when leaving Montage).
    replie_avant_montage: Option<bool>,
    /// Tracks Montage mode transitions so manual `Ctrl+B` toggles inside Montage are respected.
    montage_actif: bool,
    palette: Palette,
}

/// Applies Montage-mode auto-fold only on transitions, preserving manual toggles inside Montage.
fn sync_montage_sidebar_state(
    en_montage: bool,
    montage_actif: &mut bool,
    replie: &mut bool,
    replie_avant_montage: &mut Option<bool>,
) {
    if en_montage == *montage_actif {
        return;
    }
    *montage_actif = en_montage;
    if en_montage {
        if replie_avant_montage.is_none() {
            *replie_avant_montage = Some(*replie);
        }
        *replie = true;
    } else if let Some(prev) = replie_avant_montage.take() {
        *replie = prev;
    }
}

/// What a line of the palette does.
#[derive(Clone, Copy)]
enum Action {
    Va(Page),
    Film(usize),
    Discute,
    Montage,
    Ecrit,
    Monte,
    Theme,
    Langue,
    Replie,
    Raccourcis,
}
struct Copie {
    fichier: PathBuf,
    mots: String,
    recu: std::sync::mpsc::Receiver<Result<Vec<PathBuf>, String>>,
}

impl Fenetre {
    fn sync_montage_sidebar(&mut self) {
        let en_montage = self.page == Page::Creation
            && self.espaces.get(self.ici).is_some_and(|e| e.ecran.montage);
        sync_montage_sidebar_state(
            en_montage,
            &mut self.montage_actif,
            &mut self.replie,
            &mut self.replie_avant_montage,
        );
    }

    fn reglages(&self) -> PathBuf {
        self.donnees.join("fenetre.json")
    }
    fn retiens(&self) {
        let films: Vec<_> = self.espaces.iter().map(|e| &e.ecran.film.fichier).collect();
        let v = serde_json::json!({"ia": self.qui.ia.map(|i| i.nom), "modele": self.qui.modele.as_ref().map(|m| &m.id), "modele_nom": self.qui.modele.as_ref().map(|m| &m.nom), "effort": self.qui.effort, "sombre": self.vue.sombre, "calme": self.vue.calme, "replie": self.replie, "films": films});
        let _ = std::fs::create_dir_all(&self.donnees)
            .and_then(|_| std::fs::write(self.reglages(), v.to_string()));
    }
    fn espace(&self) -> Option<&Espace> {
        self.espaces.get(self.ici)
    }
    /// Who answers where the person is.
    fn qui(&self) -> &Qui {
        let e = self.espace().filter(|_| self.page != Page::Accueil);
        e.map_or(&self.qui, |e| &e.qui)
    }
    fn poste(&self, i: usize) -> Option<Poste> {
        let e = self.espaces.get(i)?;
        Some(Poste {
            ia: e.qui.ia?,
            modele: e.qui.modele.clone(),
            effort: e.qui.effort.clone(),
            dossier: e.dossier(),
            film: e.film.clone(),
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
            .adresse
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
    /// What Motion Studio does by itself in a film once the AI has worked, or a video has failed.
    fn veille(&mut self, i: usize, ctx: &egui::Context) {
        let poste = self.poste(i);
        let Some(e) = self.espaces.get_mut(i) else {
            return;
        };
        let (rendu, rate, faite) = {
            let etat = self.suivi.etat();
            let mal = |r: &ms_films::Render| {
                let dit = pourquoi(r.error.as_deref().unwrap_or_default());
                (r.id.clone(), dit)
            };
            (
                etat.rendu(&e.film).map(|r| r.id.clone()),
                etat.rate(&e.film).map(mal),
                etat.faite(&e.film)
                    .map(|r| (r.id.clone(), r.output_name.clone())),
            )
        };
        let vu = Vu {
            film: &e.ecran.film.fichier,
            occupe: e.discussion.occupe(),
            bloque: e.discussion.bloquee(),
            rendu: rendu.as_deref(),
            rate: rate.as_ref().map(|r| (r.0.as_str(), r.1.as_str())),
            faite: faite.as_ref().map(|f| f.0.as_str()),
        };
        let node = self.mcp.as_ref().map(|m| PathBuf::from(&m.0));
        let outils = node.as_deref().map(|n| (n, self.moteur.as_path()));
        let montre = |c: Cible| {
            let film = &e.ecran.film.fichier;
            let video = faite.as_ref().filter(|_| c == Cible::Video);
            let video = video.map(|f| film.with_file_name("sorties").join(&f.1));
            self.suivi.planche(film, e.ecran.film.plans.len(), video)
        };
        let Some(suite) = e
            .harnais
            .suit(self.capacites.auto, &vu, outils, ctx, &montre)
        else {
            return;
        };
        if let Some((id, _)) = rate {
            e.ecran.echec_vu = id;
        }
        if let Some(p) = poste {
            e.discussion
                .demande(&p, &suite.mots, Some(&suite.detail), suite.images, ctx);
            e.discute = true;
        }
    }
    /// Changes who answers: in the film on screen, and in those that will open.
    fn change_qui(&mut self, change: impl Fn(&mut Qui)) {
        change(&mut self.qui);
        let la = self.page != Page::Accueil;
        if let Some(e) = self.espaces.get_mut(self.ici).filter(|_| la) {
            change(&mut e.qui);
            e.discussion.lache();
        }
        self.retiens();
    }
    fn prend(&mut self, ia: &'static Ia) {
        if self.qui().ia.is_none_or(|a| a.nom != ia.nom) {
            self.change_qui(|q| {
                *q = Qui {
                    ia: Some(ia),
                    ..Qui::default()
                }
            });
            // The next one says its own ways to think.
            if let Some(e) = self.espaces.get_mut(self.ici) {
                e.discussion.efforts = Default::default();
            }
        }
    }
    /// Leaves an AI everywhere: its work stops before its account goes.
    fn quitte(&mut self, ctx: &egui::Context, ia: &'static Ia) {
        for e in &mut self.espaces {
            if e.qui.ia.is_some_and(|i| i.nom == ia.nom) {
                e.harnais.arrete();
                e.discussion.renouvelle();
            }
        }
        self.reliees.sors(ctx, ia);
    }
    fn oublie(&mut self, ia: &'static Ia) {
        let siens = self.espaces.iter_mut().map(|e| &mut e.qui);
        for q in siens.chain([&mut self.qui]) {
            if q.ia.is_some_and(|i| i.nom == ia.nom) {
                *q = Qui::default();
            }
        }
        self.retiens();
        self.va(Page::Modeles);
    }
    /// Puts an open film on screen. The one that leaves keeps its AI at work, and gives back the rest.
    fn montre(&mut self, i: usize) {
        if i != self.ici {
            if let Some(e) = self.espaces.get_mut(self.ici) {
                e.repose();
            }
            self.ici = i;
        }
        if let Some(e) = self.espaces.get(i) {
            self.suivi.regarde(&e.dossier());
        }
    }
    fn ferme(&mut self, i: usize) {
        let mut e = self.espaces.remove(i);
        e.discussion.vide();
        let vers = if i < self.ici || self.ici == self.espaces.len() {
            self.ici.saturating_sub(1)
        } else {
            self.ici
        };
        self.ici = vers;
        self.montre(vers);
        if self.espaces.is_empty() {
            self.va(Page::Accueil);
        }
        self.retiens();
    }
    fn ouvre(&mut self, ctx: &egui::Context, fichier: &Path, titre: &str, images: Vec<PathBuf>) {
        if let Some(i) = self
            .espaces
            .iter()
            .position(|e| e.ecran.film.fichier == fichier)
        {
            self.montre(i);
            self.va(Page::Creation);
            return;
        }
        match Ecran::new(ctx, fichier, titre, images, self.ffmpeg.clone()) {
            Ok(ecran) => {
                let film = ms_films::library::id_of(fichier.parent().unwrap_or(fichier));
                let (discussion, garde) = Discussion::retrouve(&self.donnees, &film);
                self.espaces.push(Espace {
                    discute: !discussion.tours.is_empty(),
                    qui: self.comme(&garde),
                    film,
                    ecran,
                    discussion,
                    harnais: Harnais::default(),
                    barre: Barre::haute(self.barre.hauteur),
                });
                self.montre(self.espaces.len() - 1);
                self.page = Page::Creation;
                self.accueil.faute = None;
                self.retiens();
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
    /// Who answered in a conversation that was kept. The usual one, when nothing says it.
    fn comme(&self, a: &Archive) -> Qui {
        nommee(&a.ia).map_or_else(
            || self.qui.clone(),
            |ia| Qui {
                ia: Some(ia),
                modele: a.modele.clone(),
                effort: a.effort.clone(),
            },
        )
    }
    fn demande(&mut self, ctx: &egui::Context, mots: &str) {
        let poste = self.poste(self.ici);
        let Some(e) = self.espaces.get_mut(self.ici) else {
            return;
        };
        if poste.is_none() {
            // The words are not lost while an AI is chosen.
            e.barre.saisie = mots.to_owned();
            self.va(Page::Modeles);
            return;
        }
        if e.barre.jointes.is_empty() {
            self.envoie(ctx, self.ici, mots, &[]);
            return;
        }
        // A video can weigh a lot: the window goes on while it is copied.
        e.barre.copie = true;
        let (envoi, recu) = std::sync::mpsc::channel();
        let (dossier, ctx) = (e.dossier(), ctx.clone());
        let siens: Vec<_> = e.barre.jointes.iter().map(|j| j.fichier.clone()).collect();
        std::thread::spawn(move || {
            let un = |f: &PathBuf| {
                ms_films::library::bring(&dossier, f)
                    .map_err(|e| format!("{} : {e}", jointes::nom(f)))
            };
            let _ = envoi.send(siens.iter().map(un).collect());
            ctx.request_repaint();
        });
        self.copies.push(Copie {
            fichier: e.ecran.film.fichier.clone(),
            mots: mots.to_owned(),
            recu,
        });
    }
    /// The files of a request have reached their project: it leaves.
    fn copies(&mut self, ctx: &egui::Context) {
        for c in std::mem::take(&mut self.copies) {
            let Ok(r) = c.recu.try_recv() else {
                self.copies.push(c);
                continue;
            };
            let la = |e: &Espace| e.ecran.film.fichier == c.fichier;
            let Some(i) = self.espaces.iter().position(la) else {
                continue;
            };
            let b = &mut self.espaces[i].barre;
            b.copie = false;
            match r {
                Ok(f) => {
                    b.jointes.clear();
                    self.envoie(ctx, i, &c.mots, &f);
                }
                Err(e) => {
                    b.saisie = c.mots;
                    b.faute = Some(dis!(
                        "Un fichier n’a pas pu être copié. {e}",
                        "A file could not be copied. {e}"
                    ));
                }
            }
        }
    }
    fn envoie(&mut self, ctx: &egui::Context, i: usize, mots: &str, fichiers: &[PathBuf]) {
        let poste = self.poste(i);
        let (Some(p), Some(e)) = (poste, self.espaces.get_mut(i)) else {
            return;
        };
        let film = &e.ecran.film;
        let ou = film.plans.get(e.ecran.choisi).map(|plan| {
            let n = e.ecran.choisi + 1;
            if e.barre.ce_plan {
                format!(
                    "La demande porte seulement sur le plan « {} », le {n}e du film.",
                    plan.cle
                )
            } else {
                format!(
                    "À l'écran : le plan « {} », le {n}e sur {}. La demande porte sur tout le film.",
                    plan.cle,
                    film.plans.len()
                )
            }
        });
        e.discute = true;
        e.harnais.demande();
        let avec = (!fichiers.is_empty()).then(|| jointes::consigne(&p.dossier, fichiers));
        let ou: Vec<String> = ou.into_iter().chain(avec).collect();
        let ou = (!ou.is_empty()).then(|| ou.join(" "));
        let vues = fichiers
            .iter()
            .filter(|f| jointes::sorte(f) == jointes::Sorte::Image);
        let vues = vues.cloned().collect();
        e.discussion.demande(&p, mots, ou.as_deref(), vues, ctx);
        let noms = fichiers.iter().map(|f| jointes::nom(f)).collect();
        e.discussion.joint(noms);
    }
    fn va(&mut self, p: Page) {
        if self.page != p {
            match p {
                Page::Modeles => self.modeles.entre(),
                Page::Outils => self.capacites.relis(),
                Page::Sessions => self.sessions.refresh(&self.donnees.join("logs")),
                Page::Atelier => self.atelier.entre(),
                Page::Voix => self.voix.entre(),
                Page::Inspiration => self.inspiration.entre(),
                Page::Reglages => self.suivi.lis_systeme(),
                Page::Accueil => self.accueil.relis(),
                Page::Creation => {}
            }
            if self.page == Page::Atelier {
                self.atelier.sors();
            }
            if self.page == Page::Voix {
                self.voix.sors();
            }
        }
        if let Some(e) = self
            .espaces
            .get_mut(self.ici)
            .filter(|_| p != Page::Creation)
        {
            e.ecran.lecture = false;
        }
        self.page = p;
    }

    /// The keys that work on every page. Those of the film are in its screen.
    fn clavier(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers as M};
        let appuie = |m, k| ctx.input_mut(|i| i.consume_key(m, k));
        let ecrit = ctx.egui_wants_keyboard_input();
        let demande = |e: &egui::Event| matches!(e, egui::Event::Text(t) if t == "?");
        if appuie(M::NONE, Key::F1) || (!ecrit && ctx.input(|i| i.events.iter().any(demande))) {
            self.aide = !self.aide;
        }
        let pages = [
            (Key::Num1, Page::Accueil),
            (Key::Num2, Page::Creation),
            (Key::Num3, Page::Atelier),
            (Key::Num4, Page::Inspiration),
            (Key::Num5, Page::Voix),
            (Key::Num6, Page::Modeles),
            (Key::Num7, Page::Outils),
            (Key::Num8, Page::Reglages),
            (Key::Num9, Page::Sessions),
        ];
        for (k, p) in pages {
            if appuie(M::COMMAND, k) && (p != Page::Creation || !self.espaces.is_empty()) {
                self.va(p);
            }
        }
        if appuie(M::COMMAND, Key::K) {
            if !matches!(self.page, Page::Accueil | Page::Creation) {
                self.va(if self.espaces.is_empty() {
                    Page::Accueil
                } else {
                    Page::Creation
                });
            }
            barre::vise(ctx);
        }
        if appuie(M::COMMAND, Key::P) {
            self.palette.ouvre();
        }
        if appuie(M::COMMAND, Key::B) {
            self.replie = !self.replie;
            self.retiens();
        }
        if appuie(M::COMMAND, Key::M) && matches!(self.page, Page::Accueil | Page::Creation) {
            let m = self.programme.clone();
            self.barre_ici().dicte(&m, ctx);
        }
        if appuie(M::COMMAND, Key::F) {
            let champ = if self.page == Page::Atelier {
                "atelier-cherche"
            } else {
                self.va(Page::Accueil);
                accueil::CHERCHE
            };
            ctx.memory_mut(|m| m.request_focus(egui::Id::unique(champ)));
        }
    }

    /// The side bar: every place named, in three groups, as in the editors people already know.
    /// Ctrl B folds it to its drawings.
    fn rail(&mut self, ui: &mut Ui, t: &Teintes) {
        let etroit = ui.available_width() < 60.0;
        ui.spacing_mut().item_spacing.y = 2.0;
        // The name of the program, so that one always knows where one is.
        let (haut, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 44.0), egui::Sense::hover());
        let marque = egui::pos2(
            if etroit {
                haut.center().x
            } else {
                haut.left() + 22.0
            },
            haut.center().y,
        );
        ui.painter().rect_filled(
            Rect::from_center_size(marque, vec2(26.0, 26.0)),
            7.0,
            t.encre,
        );
        style::dessin(ui.painter(), marque, icone::PELLICULE, 15.0, t.page);
        if !etroit {
            style::ecris(
                ui.painter(),
                egui::pos2(haut.left() + 44.0, haut.center().y),
                style::titre("Motion Studio", 15.0, t.encre),
            );
        }
        ui.add_space(6.0);
        let film = !self.espaces.is_empty();
        let discute = self.espace().is_some_and(|e| e.discute);
        let occupe = self.espaces.iter().any(|e| e.discussion.occupe());
        let titre_film = self.espace().map(|e| e.ecran.film.titre.clone());
        let mut va = None;
        let groupe = |ui: &mut Ui, nom: &str| {
            if etroit {
                ui.add_space(10.0);
            } else {
                style::section(ui, nom, t);
            }
        };
        groupe(ui, l("Créer", "Create"));
        if style::rangee(
            ui,
            icone::ACCUEIL,
            l("Tes films", "Your films"),
            "Ctrl 1",
            self.page == Page::Accueil,
            t,
        )
        .clicked()
        {
            va = Some(Page::Accueil);
        }
        ui.add_enabled_ui(film, |ui| {
            let nom = titre_film
                .clone()
                .unwrap_or_else(|| l("Aucun film ouvert", "No film open").into());
            if style::rangee(
                ui,
                icone::CREATION,
                &nom,
                "Ctrl 2",
                self.page == Page::Creation && !discute,
                t,
            )
            .on_disabled_hover_text(l("Ouvre d’abord un film.", "Open a film first."))
            .clicked()
            {
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.discute = false;
                }
                va = Some(Page::Creation);
            }
            let la = self.page == Page::Creation && discute;
            let rep = style::rangee(
                ui,
                icone::IA,
                l("Discuter avec l’IA", "Talk with the AI"),
                "",
                la,
                t,
            )
            .on_disabled_hover_text(l("Ouvre d’abord un film.", "Open a film first."));
            if occupe {
                let x = if etroit {
                    rep.rect.right() - 12.0
                } else {
                    rep.rect.right() - 14.0
                };
                ui.painter()
                    .circle_filled(egui::pos2(x, rep.rect.center().y), 3.5, t.vif);
            }
            if rep.clicked() {
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.discute = !la;
                }
                va = Some(Page::Creation);
            }
        });
        groupe(ui, l("Bibliothèque", "Library"));
        for (quoi, nom, cle, p) in [
            (
                icone::ATELIER,
                l("Atelier", "Atelier"),
                "Ctrl 3",
                Page::Atelier,
            ),
            (
                icone::INSPIRATION,
                "Inspiration",
                "Ctrl 4",
                Page::Inspiration,
            ),
            (icone::ONDE, l("Voix", "Voices"), "Ctrl 5", Page::Voix),
        ] {
            if style::rangee(ui, quoi, nom, cle, self.page == p, t).clicked() {
                va = Some(p);
            }
        }
        groupe(
            ui,
            l("Intelligence artificielle", "Artificial intelligence"),
        );
        for (quoi, nom, cle, p) in [
            (
                icone::MODELES,
                l("Modèles et consommation", "Models and use"),
                "Ctrl 6",
                Page::Modeles,
            ),
            (
                icone::OUTIL,
                l("Outils de l’IA", "Tools of the AI"),
                "Ctrl 7",
                Page::Outils,
            ),
            (
                icone::CODE,
                l("Sessions et profiling", "Sessions & Profiling"),
                "Ctrl 9",
                Page::Sessions,
            ),
        ] {
            if style::rangee(ui, quoi, nom, cle, self.page == p, t).clicked() {
                va = Some(p);
            }
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let (quoi, nom) = if self.replie {
                (icone::DROITE, l("Déplier le menu", "Unfold the menu"))
            } else {
                (icone::GAUCHE, l("Replier le menu", "Fold the menu"))
            };
            if style::rangee(ui, quoi, nom, "Ctrl B", false, t).clicked() {
                self.replie = !self.replie;
                self.retiens();
            }
            let (d, nom) = if self.vue.sombre {
                (icone::SOLEIL, l("Thème clair", "Light theme"))
            } else {
                (icone::LUNE, l("Thème sombre", "Dark theme"))
            };
            if style::rangee(ui, d, nom, "", false, t).clicked() {
                self.vue.sombre = !self.vue.sombre;
                self.retiens();
            }
            if style::rangee(
                ui,
                icone::CLAVIER,
                l("Raccourcis du clavier", "Keyboard shortcuts"),
                "F1",
                self.aide,
                t,
            )
            .clicked()
            {
                self.aide = true;
            }
            if style::rangee(
                ui,
                icone::REGLAGES,
                l("Réglages", "Settings"),
                "Ctrl 8",
                self.page == Page::Reglages,
                t,
            )
            .clicked()
            {
                va = Some(Page::Reglages);
            }
        });
        if let Some(p) = va {
            self.va(p);
        }
    }

    /// Every place and every action, found by typing (Ctrl P).
    fn palette_ici(&mut self, ctx: &egui::Context, t: &Teintes) {
        if !self.palette.ouverte {
            return;
        }
        let aller = l("Aller à", "Go to");
        let films = l("Films ouverts", "Open films");
        let faire = l("Actions", "Actions");
        let mut liste: Vec<(Entree, Action)> = Vec::new();
        let mut met = |quoi, nom: String, groupe, cle, a| {
            liste.push((
                Entree {
                    quoi,
                    nom,
                    groupe,
                    cle,
                },
                a,
            ));
        };
        for (quoi, nom, cle, p) in [
            (
                icone::ACCUEIL,
                l("Tes films", "Your films"),
                "Ctrl 1",
                Page::Accueil,
            ),
            (
                icone::ATELIER,
                l("Atelier", "Atelier"),
                "Ctrl 3",
                Page::Atelier,
            ),
            (
                icone::INSPIRATION,
                "Inspiration",
                "Ctrl 4",
                Page::Inspiration,
            ),
            (icone::ONDE, l("Voix", "Voices"), "Ctrl 5", Page::Voix),
            (
                icone::MODELES,
                l("Modèles et consommation", "Models and use"),
                "Ctrl 6",
                Page::Modeles,
            ),
            (
                icone::OUTIL,
                l(
                    "Outils de l’IA : skills, MCP, plugins",
                    "Tools of the AI: skills, MCP, plugins",
                ),
                "Ctrl 7",
                Page::Outils,
            ),
            (
                icone::REGLAGES,
                l("Réglages", "Settings"),
                "Ctrl 8",
                Page::Reglages,
            ),
        ] {
            met(quoi, nom.to_owned(), aller, cle, Action::Va(p));
        }
        for (i, e) in self.espaces.iter().enumerate() {
            met(
                icone::CREATION,
                e.ecran.film.titre.clone(),
                films,
                "",
                Action::Film(i),
            );
        }
        met(
            icone::ECRIRE,
            l("Nouveau film : écrire mon idée", "New film: write my idea").into(),
            faire,
            "Ctrl K",
            Action::Ecrit,
        );
        met(
            icone::VIDEO,
            l("Monter une vidéo de moi", "Edit a video of me").into(),
            faire,
            "",
            Action::Monte,
        );
        if !self.espaces.is_empty() {
            met(
                icone::IA,
                l(
                    "Discuter avec l’IA de ce film",
                    "Talk with the AI about this film",
                )
                .into(),
                faire,
                "",
                Action::Discute,
            );
            met(
                icone::MONTAGE,
                l(
                    "Passer en montage ou en revenir",
                    "Switch to editing or back",
                )
                .into(),
                faire,
                "M",
                Action::Montage,
            );
        }
        let theme = if self.vue.sombre {
            l("Passer au thème clair", "Switch to the light theme")
        } else {
            l("Passer au thème sombre", "Switch to the dark theme")
        };
        met(
            if self.vue.sombre {
                icone::SOLEIL
            } else {
                icone::LUNE
            },
            theme.into(),
            faire,
            "",
            Action::Theme,
        );
        met(
            icone::LIEN,
            l("Switch to English", "Passer en français").into(),
            faire,
            "",
            Action::Langue,
        );
        let menu = if self.replie {
            l("Déplier le menu", "Unfold the menu")
        } else {
            l("Replier le menu", "Fold the menu")
        };
        met(icone::GAUCHE, menu.into(), faire, "Ctrl B", Action::Replie);
        met(
            icone::CLAVIER,
            l("Voir tous les raccourcis", "See all shortcuts").into(),
            faire,
            "F1",
            Action::Raccourcis,
        );
        let entrees: Vec<Entree> = liste
            .iter()
            .map(|(e, _)| Entree {
                quoi: e.quoi,
                nom: e.nom.clone(),
                groupe: e.groupe,
                cle: e.cle,
            })
            .collect();
        let Some(k) = self.palette.montre(ctx, &entrees, t) else {
            return;
        };
        match liste[k].1 {
            Action::Va(p) => self.va(p),
            Action::Film(i) => {
                self.montre(i);
                self.va(Page::Creation);
            }
            Action::Discute => {
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.discute = true;
                }
                self.va(Page::Creation);
            }
            Action::Montage => {
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.ecran.montage = !e.ecran.montage;
                }
                self.va(Page::Creation);
            }
            Action::Ecrit => {
                self.va(Page::Accueil);
                barre::vise(ctx);
            }
            Action::Monte => {
                self.va(Page::Accueil);
                if let Some(v) = rfd::FileDialog::new()
                    .add_filter(l("Vidéos", "Videos"), &VIDEOS)
                    .pick_file()
                {
                    self.accueil.monte(v, ctx);
                }
            }
            Action::Theme => {
                self.vue.sombre = !self.vue.sombre;
                self.retiens();
            }
            Action::Langue => {
                let langue = if style::anglais() { "fr" } else { "en" };
                self.suivi.change(ms_films::ChangePreferences {
                    language: Some(langue.into()),
                    ..reglages::change()
                });
            }
            Action::Replie => {
                self.replie = !self.replie;
                self.retiens();
            }
            Action::Raccourcis => self.aide = true,
        }
    }

    fn barre_ici(&mut self) -> &mut Barre {
        match self.espaces.get_mut(self.ici) {
            Some(e) if self.page == Page::Creation => &mut e.barre,
            _ => &mut self.barre,
        }
    }

    fn conversation(&mut self, ui: &mut Ui, t: &Teintes) {
        let ctx = ui.ctx().clone();
        let poste = self.poste(self.ici);
        let Some(e) = self.espaces.get_mut(self.ici) else {
            return;
        };
        // The video goes on after the answer: its progress belongs to the conversation too.
        let video = self.suivi.etat().rendu(&e.film).map(|r| {
            let etape = crate::moteur::etape(r);
            if r.progress == 0 {
                etape
            } else {
                format!("{etape}, {} %", r.progress)
            }
        });
        let auto = e.harnais.fait().map(str::to_owned).or(video);
        let nom = e.qui.ia.map(|i| i.nom);
        let (voulu, ferme) = trace::volet(ui, &mut e.discussion, nom, auto.as_deref(), t);
        if ferme {
            e.discute = false;
        }
        match voulu {
            Some(Voulu::Ordre(o)) => e.discussion.ordonne(o),
            Some(Voulu::SeConnecte(m)) => {
                e.discussion.reprend();
                e.discussion.ordonne(Ordre::SeConnecte(m));
            }
            Some(Voulu::Recommence) => {
                if let Some(p) = poste {
                    e.discussion.recommence(&p, &ctx);
                }
            }
            Some(Voulu::Modeles) => self.va(Page::Modeles),
            Some(Voulu::Neuf) => e.discussion.vide(),
            Some(Voulu::Efface) => e.discussion.efface(),
            Some(Voulu::Ouvre(f)) => {
                if let Some(a) = e.discussion.ouvre(&f) {
                    let qui = self.comme(&a);
                    self.espaces[self.ici].qui = qui;
                }
            }
            None => {}
        }
    }

    fn bas(&mut self, ctx: &egui::Context, place: Rect, t: &Teintes) {
        let creation = self.page == Page::Creation;
        let e = self.espace().filter(|_| creation);
        let film = e.map(|e| &e.ecran);
        let plan = film
            .and_then(|e| e.film.plans.get(e.choisi))
            .map(|p| p.cle.clone());
        let montage = film.filter(|e| !e.film.plans.is_empty()).map(|e| e.montage);
        let qui = self.qui();
        let mut efforts = e.map_or(vec![], |e| e.discussion.efforts.0.clone());
        if efforts.is_empty() {
            let dits = qui.ia.map_or(&[][..], |i| i.efforts());
            efforts = dits
                .iter()
                .map(|e| ms_agents::Modele {
                    id: (*e).into(),
                    nom: (*e).into(),
                })
                .collect();
        }
        let effort = qui.effort.clone();
        let effort = effort.or(e.and_then(|e| e.discussion.efforts.1.clone()));
        let programme = self.programme.clone();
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
            mince: montage == Some(true),
            efforts: &efforts,
            effort: effort.as_deref(),
            moteur: &programme,
        };
        let occupe = e.is_some_and(|e| e.discussion.occupe());
        // What answers, as it says it, before what was asked for.
        let modele = e.and_then(|e| e.discussion.modele.clone());
        let modele = modele.or(self.qui().modele.as_ref().map(|m| m.nom.clone()));
        let ia = self.qui().ia.map(|i| (i, modele.as_deref()));
        let barre = match self.espaces.get_mut(self.ici) {
            Some(e) if creation => &mut e.barre,
            _ => &mut self.barre,
        };
        let geste = barre.montre(ctx, &ou, ia, occupe, &self.reliees, t);
        match geste {
            Some(Geste::Envoie(mots)) if creation => self.demande(ctx, &mots),
            Some(Geste::Envoie(mots)) => self.accueil.commence(&mots),
            Some(Geste::Choisit(i)) => self.prend(i),
            Some(Geste::Modeles) => self.va(Page::Modeles),
            Some(Geste::Effort(n)) => {
                self.change_qui(|q| q.effort = n.clone());
                if let Some(e) = self.espaces.get_mut(self.ici).filter(|_| creation) {
                    e.discussion.efforts.1 = n;
                }
            }
            Some(Geste::Arrete) => {
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.harnais.arrete();
                    e.discussion.ordonne(Ordre::Arrete);
                }
            }
            None => {}
        }
    }

    fn bas_dans(&mut self, ui: &mut Ui, t: &Teintes) {
        let ctx = ui.ctx().clone();
        let e = self.espace();
        let film = e.map(|e| &e.ecran);
        let plan = film
            .and_then(|e| e.film.plans.get(e.choisi))
            .map(|p| p.cle.clone());
        let qui = self.qui();
        let mut efforts = e.map_or(vec![], |e| e.discussion.efforts.0.clone());
        if efforts.is_empty() {
            let dits = qui.ia.map_or(&[][..], |i| i.efforts());
            efforts = dits
                .iter()
                .map(|e| ms_agents::Modele {
                    id: (*e).into(),
                    nom: (*e).into(),
                })
                .collect();
        }
        let effort = qui
            .effort
            .clone()
            .or(e.and_then(|e| e.discussion.efforts.1.clone()));
        let programme = self.programme.clone();
        let ou = Ou {
            place: ui.max_rect(),
            aide: l(
                "Que veux-tu changer dans ce film ?",
                "What do you want to change in this film?",
            ),
            plan: plan.as_deref(),
            mince: false,
            efforts: &efforts,
            effort: effort.as_deref(),
            moteur: &programme,
        };
        let occupe = e.is_some_and(|e| e.discussion.occupe());
        let modele = e.and_then(|e| e.discussion.modele.clone()).or(self
            .qui()
            .modele
            .as_ref()
            .map(|m| m.nom.clone()));
        let ia = self.qui().ia.map(|i| (i, modele.as_deref()));
        let Some(barre) = self.espaces.get_mut(self.ici).map(|e| &mut e.barre) else {
            return;
        };
        let geste = barre.montre_dans(ui, &ou, ia, occupe, &self.reliees, t);
        match geste {
            Some(Geste::Envoie(mots)) => self.demande(&ctx, &mots),
            Some(Geste::Choisit(i)) => self.prend(i),
            Some(Geste::Modeles) => self.va(Page::Modeles),
            Some(Geste::Effort(n)) => {
                self.change_qui(|q| q.effort = n.clone());
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.discussion.efforts.1 = n;
                }
            }
            Some(Geste::Arrete) => {
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.harnais.arrete();
                    e.discussion.ordonne(Ordre::Arrete);
                }
            }
            None => {}
        }
    }

    /// What the AIs, their programs and the rest of Motion Studio have said since the last picture.
    fn nouvelles(&mut self, ctx: &egui::Context) {
        let maintenant = ctx.input(|i| i.time);
        self.reliees.recois();
        for (ia, fin) in std::mem::take(&mut self.reliees.finies) {
            let attendent: Vec<usize> = (0..self.espaces.len())
                .filter(|i| {
                    let e = &self.espaces[*i];
                    e.discussion.attend_la_porte() && e.qui.ia.is_some_and(|a| a.nom == ia.nom)
                })
                .collect();
            if fin.is_ok() && attendent.is_empty() {
                if !self.espace().is_some_and(|e| e.discussion.occupe()) {
                    self.prend(ia);
                }
                continue;
            }
            for i in attendent {
                let poste = self.poste(i);
                let d = &mut self.espaces[i].discussion;
                match (&fin, poste) {
                    (Ok(()), Some(p)) => d.recommence(&p, ctx),
                    (Ok(()), None) => {}
                    (Err(e), _) if e.is_empty() => {
                        let mots = l("Connexion annulée.", "Sign-in cancelled.");
                        d.echoue(mots.into(), maintenant);
                    }
                    (Err(e), _) => d.echoue(e.clone(), maintenant),
                }
            }
            if let Some(e) = fin.err().filter(|e| !e.is_empty()) {
                self.modeles.echoue(ia.nom, e);
            }
        }
        for (ia, fin) in std::mem::take(&mut self.reliees.sorties) {
            match fin {
                Ok(true) => self.oublie(ia),
                Ok(false) => self.modeles.echoue(ia.nom, dis!(
                    "{} ne laisse pas un autre logiciel te déconnecter. Fais-le dans son propre programme ; ici, tu peux choisir une autre IA.",
                    "{} does not let another program sign you out. Do it in its own program; here, you can choose another AI.",
                    ia.nom
                )),
                Err(e) => self.modeles.echoue(ia.nom, e),
            }
        }
        if self.qui.ia.is_none() {
            let r = &self.reliees;
            self.qui.ia = r.pretes().find(|i| !r.a_connecter(i));
        }
        for i in 0..self.espaces.len() {
            if self.espaces[i].qui.ia.is_none() {
                self.espaces[i].qui = self.qui.clone();
            }
            let poste = self.poste(i);
            let e = &mut self.espaces[i];
            let occupait = e.discussion.occupe();
            e.discussion.recois(poste.as_ref(), maintenant);
            if let (Some(c), Some(ia)) = (e.discussion.connectee.take(), e.qui.ia) {
                if ia.porte() == ms_agents::ias::Porte::Compte {
                    self.reliees.sait(ia.nom, c);
                }
            }
            let occupe = e.discussion.occupe();
            if self.a_relancer && !occupe {
                // The next question starts with the new tools.
                e.discussion.renouvelle();
            }
            self.veille(i, ctx);
            let e = &mut self.espaces[i];
            if occupait && !e.discussion.occupe() && !e.harnais.controle() && i != self.ici {
                e.repose();
            }
        }
        self.a_relancer &= self.espaces.iter().any(|e| e.discussion.occupe());
        // The person starts to write: the AI gets ready meanwhile.
        if self.page == Page::Creation {
            let poste = self.poste(self.ici);
            let e = self.espaces.get_mut(self.ici);
            if let (Some(p), Some(e)) = (poste, e.filter(|e| !e.barre.saisie.is_empty())) {
                e.discussion.prepare(&p, ctx);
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
        let _span = tracing::info_span!(target: "ms_app", "frame_ui").entered();
        if let Some(cb) = SESSION_REDRAW.get() {
            cb();
        }
        let ctx = ui.ctx().clone();
        let (anglais, finie, a_ouvrir) = {
            let mut e = self.suivi.etat();
            let anglais = e.reglages.as_ref().map(|r| r.language == "en");
            (anglais, e.finie.take(), e.a_ouvrir.take())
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
        self.nouvelles(&ctx);
        self.copies(&ctx);
        self.nouveautes.recois(&ctx, self.pilote.is_some());
        if !self.aide && !self.palette.ouverte {
            self.clavier(&ctx);
        }
        self.inspiration.suit(&self.qui, &ctx);
        if let Some((fichier, titre)) = a_ouvrir {
            self.ouvre(&ctx, &fichier, &titre, vec![]);
        }
        match self.accueil.recois(&ctx) {
            Some(Suite::Commence(f, idee)) => {
                self.ouvre(&ctx, &f.fichier, &f.titre, vec![]);
                let jointes = std::mem::take(&mut self.barre.jointes);
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.barre.jointes = jointes;
                }
                self.demande(&ctx, &idee);
            }
            Some(Suite::Ouvre(f)) => self.ouvre(&ctx, &f.fichier, &f.titre, vec![]),
            Some(Suite::Montee(f)) => {
                self.ouvre(&ctx, &f.fichier, &f.titre, vec![]);
                // The silences are out. What to draw around the person is said to the AI, and stays theirs to change.
                if let Some(e) = self.espaces.get_mut(self.ici) {
                    e.barre.saisie = l(
                        "Écoute ce que je dis et ajoute autour de moi du motion design qui l’explique. Garde ma voix et mon image telles quelles.",
                        "Listen to what I say and add motion design around me that explains it. Keep my voice and my picture as they are.",
                    )
                    .into();
                }
            }
            Some(Suite::Modeles | Suite::Ecrire | Suite::Inspiration) | None => {}
        }
        // A video dropped alone out of a film is one to edit. Anything else goes with the next request.
        let depose: Vec<PathBuf> = ctx.input(|i| {
            let l = i.raw.dropped_files.iter();
            l.map(|f| f.path().to_owned()).collect()
        });
        match &depose[..] {
            [] => {}
            [v] if est_video(v) && self.page == Page::Inspiration => {
                self.inspiration.importe(Source::Fichier(v.clone()), &ctx);
            }
            [v] if est_video(v) && self.page != Page::Creation => {
                self.va(Page::Accueil);
                self.accueil.monte(v.clone(), &ctx);
            }
            _ => {
                if !matches!(self.page, Page::Accueil | Page::Creation) {
                    self.va(Page::Accueil);
                }
                let b = self.barre_ici();
                jointes::ajoute(&mut b.jointes, depose, &ctx);
                barre::vise(&ctx);
            }
        }
        let plein = self.page == Page::Creation && self.espace().is_some_and(|e| e.ecran.plein);
        if plein != self.plein {
            self.plein = plein;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(plein));
        }
        let plat = |fond, marge| Frame::new().fill(fond).inner_margin(marge);
        if !plein {
            let geste = Panel::bottom("pied")
                .exact_size(pied::HAUT)
                .resizable(false)
                .show_separator_line(false)
                .frame(plat(t.surface, Margin::same(0)))
                .show(ui, |ui| {
                    let ia = self.qui().ia.map(|i| i.nom);
                    let modele = self.qui().modele.as_ref().map(|m| m.nom.clone());
                    let occupe = self.espaces.iter().any(|e| e.discussion.occupe());
                    let videos = pied::videos(self.suivi.etat().file.as_ref());
                    let maj = self.nouveautes.resume_pied();
                    pied::montre(
                        ui,
                        ia.map(|i| (i, modele.as_deref())),
                        occupe,
                        videos,
                        maj,
                        &t,
                    )
                })
                .inner;
            match geste {
                Some(pied::Geste::Modeles) => self.va(Page::Modeles),
                Some(pied::Geste::Palette) => self.palette.ouvre(),
                Some(pied::Geste::Maj) => {
                    if !self.nouveautes.ouvre_attente() {
                        self.va(Page::Reglages);
                    }
                }
                Some(pied::Geste::Film(id)) => {
                    if let Some(i) = self.espaces.iter().position(|e| e.film == id) {
                        self.montre(i);
                        self.va(Page::Creation);
                    }
                }
                None => {}
            }
            self.sync_montage_sidebar();
            let large = 56.0
                + 176.0
                    * glisse(
                        &ctx,
                        egui::Id::unique("menu-large"),
                        if self.replie { 0.0 } else { 1.0 },
                        0.3,
                    );
            Panel::left("menu")
                .exact_size(large)
                .resizable(false)
                .show_separator_line(false)
                .frame(plat(t.surface, Margin::symmetric(8, 10)))
                .show(ui, |ui| {
                    ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                    self.rail(ui, &t)
                });
        }
        if self.page == Page::Creation && self.espaces.len() > 1 && !plein {
            let geste = Panel::top("onglets")
                .exact_size(onglets::HAUT)
                .resizable(false)
                .show_separator_line(false)
                .frame(plat(t.surface, Margin::same(0)))
                .show(ui, |ui| onglets::montre(ui, &self.espaces, self.ici, &t))
                .inner;
            match geste {
                Some(onglets::Geste::Va(i)) => self.montre(i),
                Some(onglets::Geste::Ferme(i)) => self.ferme(i),
                None => {}
            }
        }
        let sidebar_open =
            self.page == Page::Creation && !plein && self.espace().is_some_and(|e| e.discute);
        if sidebar_open {
            Panel::left("conversation")
                .resizable(true)
                .default_size(380.0)
                .size_range(320.0..=560.0)
                .show_separator_line(false)
                .frame(
                    Frame::new()
                        .fill(t.panneau)
                        .stroke((1.0, t.filet))
                        .inner_margin(Margin::same(0)),
                )
                .show(ui, |ui| {
                    let r = ui.max_rect();
                    ui.set_clip_rect(r.intersect(ui.clip_rect()));
                    Panel::bottom("conversation-composer")
                        .resizable(false)
                        .show_separator_line(false)
                        .frame(
                            Frame::new()
                                .fill(t.panneau)
                                .inner_margin(Margin::symmetric(10, 10)),
                        )
                        .show(ui, |ui| {
                            self.bas_dans(ui, &t);
                        });
                    self.conversation(ui, &t);
                });
        }
        let mut place = ui.available_rect_before_wrap();
        match self.page {
            Page::Creation => {
                let docked = sidebar_open;
                if let Some(x) = self.espaces.get_mut(self.ici) {
                    let e = &mut x.ecran;
                    e.sombre = self.vue.sombre;
                    if !self.aide && !self.palette.ouverte {
                        e.clavier(&ctx);
                    }
                    e.suit(&ctx, x.discussion.occupe());
                    let reserve = if docked { 0.0 } else { x.barre.hauteur };
                    place = e.montre(ui, reserve, &self.suivi, &t);
                    if let Some(mots) = e.a_dire.take() {
                        x.barre.saisie = mots;
                        e.plein = false;
                        barre::vise(&ctx);
                    }
                }
                if !plein && !docked {
                    self.bas(&ctx, place, &t);
                }
            }
            Page::Accueil => {
                let pied = self.barre.hauteur + 60.0;
                let rendus = self
                    .suivi
                    .etat()
                    .file
                    .as_ref()
                    .map_or(vec![], |f| f.renders.clone());
                let occupe = rendus.iter().any(en_cours);
                let ia = self.qui.ia.is_some();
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
                    .show(ui, |ui| {
                        self.nouveautes.bandeau(ui, occupe, &t);
                        self.accueil.page(ui, pied, &rendus, ia, &t)
                    })
                    .inner;
                match suite {
                    Some(Suite::Ouvre(f)) => self.ouvre(&ctx, &f.fichier, &f.titre, vec![]),
                    Some(Suite::Modeles) => self.va(Page::Modeles),
                    Some(Suite::Inspiration) => self.va(Page::Inspiration),
                    Some(Suite::Ecrire) => barre::vise(&ctx),
                    _ => {}
                }
                self.bas(&ctx, place, &t);
            }
            Page::Atelier => {
                let active_details = self.espace().map(|e| {
                    let mut card = crate::projet_pages::ProjectDetailsCard::new(
                        e.film.clone(),
                        e.ecran.film.titre.clone(),
                        e.ecran.film.fichier.to_string_lossy().into_owned(),
                    );
                    card.shot_count = e.ecran.film.plans.len();
                    card.duration_sec = e.ecran.film.duree();
                    let etat = self.suivi.etat();
                    if let Some(r) = etat.rendu(&e.film) {
                        card.render_status = crate::projet_pages::ProjectRenderStatus::Running {
                            progress_pct: r.progress,
                        };
                    } else if let Some(r) = etat.faite(&e.film) {
                        card.render_status = crate::projet_pages::ProjectRenderStatus::Done {
                            output_name: r.output_name.clone(),
                        };
                    }
                    card
                });
                self.atelier.set_project_details(active_details);
                let suite = self.atelier.page(ui, !self.espaces.is_empty(), &t);
                match suite {
                    Some(atelier::Suite::Utilise(mots)) => {
                        if let Some(e) = self.espaces.get_mut(self.ici) {
                            e.barre.saisie = mots;
                        }
                        self.va(Page::Creation);
                    }
                    Some(atelier::Suite::OuvreProjet(path)) => {
                        let p = PathBuf::from(path);
                        let title = p
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Film")
                            .to_owned();
                        self.ouvre(&ctx, &p, &title, vec![]);
                    }
                    Some(atelier::Suite::EtudieProjet(path)) => {
                        self.inspiration
                            .importe(Source::Fichier(PathBuf::from(path)), &ctx);
                        self.va(Page::Inspiration);
                    }
                    None => {}
                }
            }
            Page::Voix => {
                let film = self
                    .espace()
                    .and_then(|e| Some(e.ecran.film.fichier.parent()?.to_owned()));
                if let Some(voix::Suite::Utilise(mots)) = self.voix.page(ui, film.as_deref(), &t) {
                    if let Some(e) = self.espaces.get_mut(self.ici) {
                        e.barre.saisie = mots;
                    }
                    self.va(Page::Creation);
                }
            }
            Page::Inspiration => {
                let suite = egui::CentralPanel::default()
                    .frame(plat(
                        t.page,
                        Margin {
                            left: 44,
                            right: 24,
                            top: 14,
                            bottom: 0,
                        },
                    ))
                    .show(ui, |ui| self.inspiration.page(ui, &self.qui, &t))
                    .inner;
                match suite {
                    Some(inspiration::Suite::Utilise(mots)) => {
                        if let Some(e) = self.espaces.get_mut(self.ici) {
                            e.barre.saisie = mots;
                            self.va(Page::Creation);
                        } else {
                            self.barre.saisie = mots;
                            self.va(Page::Accueil);
                        }
                    }
                    Some(inspiration::Suite::Atelier(id)) => {
                        self.va(Page::Atelier);
                        self.atelier.ouvre(id);
                    }
                    Some(inspiration::Suite::Modeles) => self.va(Page::Modeles),
                    None => {}
                }
            }
            Page::Reglages => {
                let mut vue = self.vue;
                let occupe = {
                    let e = self.suivi.etat();
                    e.file
                        .as_ref()
                        .is_some_and(|f| f.renders.iter().any(en_cours))
                };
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
                            self.adresse.as_deref(),
                            self.mcp.as_ref(),
                            (&mut self.nouveautes, occupe),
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
            Page::Sessions => {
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
                    .show(ui, |ui| self.sessions.page(ui, &self.donnees, &t));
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
                let Qui { ia, modele, .. } = self.qui().clone();
                let modele = modele.map(|m| m.id);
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
                            ia,
                            modele.as_deref(),
                            &|film| self.accueil.titre_de(film),
                            &t,
                        )
                    })
                    .inner;
                match choix {
                    Some(Choix::Prend(i)) => self.prend(i),
                    Some(Choix::Modele(m)) => self.change_qui(|q| q.modele = m.clone()),
                    Some(Choix::Sors(i)) => self.quitte(&ctx, i),
                    Some(Choix::Retire(i)) => {
                        if let Err(e) = ms_agents::ias::retire(&self.donnees, i.nom) {
                            self.modeles.echoue(i.nom, e);
                        } else {
                            self.oublie(i);
                            self.reliees.regarde(&ctx);
                        }
                    }
                    None => {}
                }
            }
        }
        raccourcis::aide(&ctx, &mut self.aide, &t);
        self.palette_ici(&ctx, &t);
        let occupe_maj = self
            .suivi
            .etat()
            .file
            .as_ref()
            .is_some_and(|f| f.renders.iter().any(en_cours));
        self.nouveautes.ecran_attente(&ctx, occupe_maj, &t);
        let vues = self.espace().is_none_or(|e| e.ecran.vues.pretes());
        if let Some(p) = &mut self.pilote {
            let pret = !self.reliees.regarde
                && match self.page {
                    Page::Accueil => self.accueil.pret(),
                    Page::Creation => vues,
                    Page::Atelier => self.atelier.pret(),
                    Page::Voix => self.voix.pret(),
                    Page::Inspiration => self.inspiration.pret(),
                    Page::Reglages => self.suivi.etat().systeme.is_some(),
                    Page::Modeles | Page::Outils | Page::Sessions => true,
                };
            p.image(&ctx, pret);
        }
    }
}

/// A video being made, or waiting for its turn: a restart now would stop it.
fn en_cours(r: &ms_films::Render) -> bool {
    matches!(
        r.status,
        ms_films::RenderStatus::Queued | ms_films::RenderStatus::Running
    )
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
            if let (Some(cb), Some(rs)) = (SESSION_GPU.get(), cc.wgpu_render_state.as_ref()) {
                let info = rs.adapter.get_info();
                cb(
                    &format!("{:?}", info.backend),
                    Some(info.name),
                    Some(format!("{:?}", info.device_type)),
                );
            }
            let ctx = &cc.egui_ctx;
            style::prepare(ctx);
            *o.poignee.0.lock().unwrap() = Some(ctx.clone());
            let places = o.moteur.places().clone();
            let donnees = places.data.clone();
            ms_agents::range_dans(donnees.join("ia"));
            ms_agents::ias::charge(&donnees);
            let garde: serde_json::Value = std::fs::read(donnees.join("fenetre.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            let vue = Vue {
                sombre: !o.clair && garde["sombre"].as_bool().unwrap_or(true),
                calme: garde["calme"].as_bool(),
            };
            mouvement::calme(ctx, vue.calme.unwrap_or_else(mouvement::moins_de_mouvement));
            let nouveautes = Nouveautes::new(&places, &donnees);
            let mut f = Fenetre {
                nouveautes,
                page: Page::Accueil,
                mcp: mcp(&places),
                accueil: Accueil::new(ctx, o.moteur.clone()),
                atelier: PageAtelier::new(ctx, o.moteur.clone()),
                voix: PageVoix::new(o.moteur.clone()),
                inspiration: PageInspiration::new(o.moteur.clone()),
                programme: o.moteur.clone(),
                suivi: Suivi::new(o.moteur, ctx),
                ffmpeg: places.tool("ffmpeg"),
                adresse: o.adresse,
                vue,
                espaces: Vec::new(),
                ici: 0,
                barre: Barre::haute(104.0),
                modeles: PageModeles::default(),
                outils: PageOutils::default(),
                sessions: PageSessions::default(),
                capacites: Capacites::lis(&donnees, &places.engine),
                a_relancer: false,
                moteur: places.engine.clone(),
                reliees: Reliees::new(ctx),
                qui: Qui {
                    ia: garde["ia"].as_str().and_then(nommee),
                    modele: garde["modele"].as_str().map(|id| ms_agents::Modele {
                        id: id.into(),
                        nom: garde["modele_nom"].as_str().unwrap_or(id).into(),
                    }),
                    effort: garde["effort"].as_str().map(str::to_owned),
                },
                donnees,
                pilote: o.essai.map(Pilote::new),
                aide: false,
                plein: false,
                copies: Vec::new(),
                replie: garde["replie"].as_bool().unwrap_or(false),
                replie_avant_montage: None,
                montage_actif: false,
                palette: Palette::default(),
            };
            // A trial driven by a test never asks GitHub.
            if f.pilote.is_none() {
                f.nouveautes.demarre(ctx);
            }
            // The films that were open come back, with their conversations. The first page stays in front.
            let films = garde["films"].as_array().into_iter().flatten();
            for film in films.filter_map(|f| f.as_str()).take(REPRIS) {
                let film = Path::new(film);
                if film.is_file() && o.film.is_none() {
                    f.ouvre(ctx, film, "Film", vec![]);
                    f.page = Page::Accueil;
                }
            }
            // An AI works from another folder: only a whole path means the same thing to it.
            if let Some(film) = o.film.and_then(|f| std::path::absolute(f).ok()) {
                if est_video(&film) && o.montre.as_deref() == Some("inspiration") {
                    f.inspiration.importe(Source::Fichier(film), ctx);
                } else if est_video(&film) {
                    f.accueil.monte(film, ctx);
                } else {
                    f.ouvre(ctx, &film, "Film", o.images);
                }
            }
            match (o.montre.as_deref(), f.espaces.last_mut()) {
                (Some("modeles"), _) => f.page = Page::Modeles,
                (Some(v @ ("atelier" | "reseau" | "mises")), _) => {
                    f.va(Page::Atelier);
                    f.atelier.nomme(v);
                }
                (Some("voix"), _) => f.va(Page::Voix),
                (Some("inspiration"), _) => f.va(Page::Inspiration),
                (Some("reglages"), _) => f.va(Page::Reglages),
                (Some(o @ ("skills" | "mcp" | "plugins" | "auto")), _) => {
                    f.va(Page::Outils);
                    f.outils.nomme(o);
                }
                (Some(v), Some(e)) => {
                    (e.ecran.montage, e.ecran.volet) = (true, Volet::nomme(Some(v)));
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

#[cfg(test)]
mod montage_sidebar_tests {
    use super::sync_montage_sidebar_state;

    #[test]
    fn entering_montage_folds_sidebar_and_leaving_restores_it() {
        let mut montage_actif = false;
        let mut replie = false;
        let mut saved = None;

        sync_montage_sidebar_state(true, &mut montage_actif, &mut replie, &mut saved);
        assert!(montage_actif);
        assert!(replie);
        assert_eq!(saved, Some(false));

        // Manual unfold inside Montage must survive subsequent frames.
        replie = false;
        sync_montage_sidebar_state(true, &mut montage_actif, &mut replie, &mut saved);
        assert!(!replie);

        // Leaving Montage restores the state saved before entering Montage.
        sync_montage_sidebar_state(false, &mut montage_actif, &mut replie, &mut saved);
        assert!(!montage_actif);
        assert!(!replie);
        assert_eq!(saved, None);
    }

    #[test]
    fn already_folded_sidebar_stays_folded_after_montage() {
        let mut montage_actif = false;
        let mut replie = true;
        let mut saved = None;

        sync_montage_sidebar_state(true, &mut montage_actif, &mut replie, &mut saved);
        assert!(replie);
        assert_eq!(saved, Some(true));

        replie = false;
        sync_montage_sidebar_state(false, &mut montage_actif, &mut replie, &mut saved);
        assert!(replie);
        assert_eq!(saved, None);
    }
}
