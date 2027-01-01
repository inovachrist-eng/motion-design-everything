//! A newer Motion Studio on GitHub: said once, discreetly, on the first page. Fetched when the person wants it,
//! only the files that changed, and put in place when Motion Studio starts again. The work: `ms_maj`.

use crate::style::{self, bouton, interrupteur, l, phrase, puce, riche, texte, Teintes};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, Frame, Id, Layout, Margin, Order, Sense, Stroke, Ui,
};
use ms_core::dis;
use ms_films::Places;
use ms_maj::offre::{self, Maniere, Nouvelle, Offre, Pourquoi};
use ms_maj::reglage::{maintenant, Reglage};
use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

enum Etat {
    Rien,
    Cherche,
    /// Said only after the person asked.
    AJour,
    Dispo(Box<Nouvelle>),
    Telecharge {
        n: Box<Nouvelle>,
        fait: u64,
        total: u64,
    },
    /// Waits in `.nouveau` for the restart.
    Prete(String),
    /// Motion Studio closes, and comes back in the new version.
    Repart,
    Faute(String),
}
/// What a button asked, done once the drawing is over.
enum Geste {
    Telecharge(Box<Nouvelle>),
    Notes,
    PlusTard(String),
    Redemarre,
    Reessaie,
    Ferme,
}
enum Message {
    Trouve(Result<Offre, String>),
    Avance(u64, u64),
    Fini(Result<String, String>),
}

pub struct Nouveautes {
    etat: Etat,
    reglage: Reglage,
    donnees: PathBuf,
    /// The folder of the program, when it was downloaded. Nothing inside the repository.
    dossier: Option<PathBuf>,
    /// The version that runs.
    ici: String,
    recu: Option<Receiver<Message>>,
    stop: Arc<AtomicBool>,
    notes: bool,
    /// "Later" for this time: the band goes, the settings still say it.
    cache: bool,
    /// The person asked: the answer is said, even "up to date" or "no network".
    manuel: bool,
    /// Dedicated waiting overlay shown during download/restart.
    plein_ecran: bool,
    /// Why the last automatic check failed: said quietly in the status bar, never in a window.
    faute_auto: Option<String>,
}

fn mo(o: u64) -> String {
    let v = o as f64 / 1e6;
    let v = if v < 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.0}")
    };
    if style::anglais() {
        format!("{v} MB")
    } else {
        format!("{} Mo", v.replace('.', ","))
    }
}

fn pourquoi(p: Pourquoi) -> &'static str {
    match p {
        Pourquoi::Developpement => l(
            "Ce Motion Studio a été construit à la main : il ne se remplace pas tout seul.",
            "This Motion Studio was built by hand: it does not replace itself.",
        ),
        Pourquoi::SansListe | Pourquoi::SansCle | Pourquoi::ListeRefusee => l(
            "Cette version ne s’installe pas d’ici : télécharge-la depuis sa page.",
            "This version does not install from here: download it from its page.",
        ),
        Pourquoi::SignatureFausse => l(
            "Les fichiers publiés ne sont pas signés par la clé de Motion Studio : je ne les installe pas.",
            "The published files are not signed by the key of Motion Studio: they are not installed.",
        ),
        Pourquoi::DossierFerme => l(
            "Le dossier de Motion Studio ne peut pas être modifié par ce compte : télécharge la version depuis sa page.",
            "The folder of Motion Studio cannot be changed by this account: download the version from its page.",
        ),
        Pourquoi::SansDossier => l(
            "Ce Motion Studio tourne depuis le code : il ne se met pas à jour lui-même.",
            "This Motion Studio runs from the code: it does not update itself.",
        ),
    }
}

impl Nouveautes {
    pub fn new(places: &Places, donnees: &Path) -> Self {
        let dossier = places
            .tools
            .as_ref()
            .and_then(|t| t.parent())
            .map(Path::to_path_buf);
        let etat = match dossier.as_deref().and_then(offre::prete) {
            Some(v) if !v.is_empty() => Etat::Prete(v),
            _ => {
                // Confirm the booted updated version is healthy and clear `.essai-demarrage` + `.ancien`.
                if let Some(d) = dossier.as_deref() {
                    if let Err(e) = ms_maj::place::valide_demarrage(d) {
                        tracing::warn!(error = %e, "updates: could not finalize startup validation");
                    }
                }
                Etat::Rien
            }
        };
        Self {
            etat,
            reglage: Reglage::lis(donnees),
            donnees: donnees.to_owned(),
            dossier,
            ici: places.version(),
            recu: None,
            stop: Arc::new(AtomicBool::new(false)),
            notes: false,
            cache: false,
            manuel: false,
            plein_ecran: false,
            faute_auto: None,
        }
    }

    /// When the window opens: asks GitHub if it is time, and if this program is one that can be updated.
    pub fn demarre(&mut self, ctx: &egui::Context) {
        let version = ms_maj::version::lis(&self.ici).is_some();
        if version && self.reglage.a_demander(maintenant()) && matches!(self.etat, Etat::Rien) {
            self.cherche(ctx, false);
        }
    }

    pub fn cherche(&mut self, ctx: &egui::Context, manuel: bool) {
        if matches!(
            self.etat,
            Etat::Cherche | Etat::Telecharge { .. } | Etat::Repart
        ) {
            return;
        }
        self.etat = Etat::Cherche;
        (self.cache, self.manuel) = (false, manuel);
        let (envoi, recu) = channel();
        let (ici, dossier, canal, miroir, ctx) = (
            self.ici.clone(),
            self.dossier.clone(),
            self.reglage.canal,
            self.reglage.miroir(),
            ctx.clone(),
        );
        std::thread::spawn(move || {
            let _ = envoi.send(Message::Trouve(offre::cherche_avec_source(
                &ici,
                dossier.as_deref(),
                canal,
                miroir.as_deref(),
            )));
            ctx.request_repaint();
        });
        self.recu = Some(recu);
    }

    fn telecharge(&mut self, n: Box<Nouvelle>, ctx: &egui::Context) {
        let Some(dossier) = self.dossier.clone() else {
            return;
        };
        self.stop.store(false, Ordering::Relaxed);
        let (envoi, recu) = channel();
        let (stop, ctx, m) = (self.stop.clone(), ctx.clone(), n.clone());
        std::thread::spawn(move || {
            let dit = |fait, total| {
                let _ = envoi.send(Message::Avance(fait, total));
                ctx.request_repaint();
            };
            let fin = offre::telecharge(&m, &dossier, &stop, &dit).map(|_| m.version.clone());
            let _ = envoi.send(Message::Fini(fin));
            ctx.request_repaint();
        });
        self.recu = Some(recu);
        self.etat = Etat::Telecharge {
            n,
            fait: 0,
            total: 0,
        };
        self.plein_ecran = true;
    }

    /// The answers of the thread at work, and periodic 10-minute checks while open.
    pub fn recois(&mut self, ctx: &egui::Context, pilote: bool) {
        if let Some(recu) = &self.recu {
            while let Ok(m) = recu.try_recv() {
                match m {
                    Message::Trouve(r) => {
                        self.reglage.vu = maintenant();
                        let _ = self.reglage.ecris(&self.donnees);
                        self.faute_auto = match &r {
                            Err(e) => {
                                let genre = ms_maj::github::genre_erreur(e);
                                tracing::warn!(
                                    etape = "verification",
                                    manuel = self.manuel,
                                    genre,
                                    erreur = %e,
                                    "updates: check failed"
                                );
                                (!self.manuel).then(|| e.clone())
                            }
                            Ok(_) => None,
                        };
                        self.etat = match r {
                            Ok(Offre::AJour) if self.manuel => Etat::AJour,
                            Ok(Offre::AJour) => Etat::Rien,
                            Ok(Offre::Nouvelle(n)) => Etat::Dispo(Box::new(n)),
                            Err(e) if self.manuel => Etat::Faute(dis!(
                                "GitHub n’a pas pu être lu ({e}). Réessaie plus tard.",
                                "GitHub could not be read ({e}). Try again later."
                            )),
                            // Said quietly in the status bar (`faute_auto`), asked again later.
                            Err(_) => Etat::Rien,
                        };
                    }
                    Message::Avance(f, t) => {
                        if let Etat::Telecharge { fait, total, .. } = &mut self.etat {
                            (*fait, *total) = (f, t);
                        }
                    }
                    Message::Fini(Ok(v)) => {
                        self.etat = Etat::Prete(v);
                    }
                    Message::Fini(Err(e)) if e == ms_maj::prepare::ARRETE => {
                        self.plein_ecran = false;
                        let n = match std::mem::replace(&mut self.etat, Etat::Rien) {
                            Etat::Telecharge { n, .. } => Etat::Dispo(n),
                            autre => autre,
                        };
                        self.etat = n;
                    }
                    Message::Fini(Err(e)) => {
                        self.plein_ecran = false;
                        self.etat = Etat::Faute(dis!(
                            "La mise à jour n’a pas abouti ({e}). Motion Studio reste en {}, tel qu’il était.",
                            "The update did not finish ({e}). Motion Studio stays at {}, as it was.",
                            self.ici
                        ));
                    }
                }
            }
        }
        // Keep checking automatically every 10 minutes while the window remains open.
        if !pilote
            && ms_maj::version::lis(&self.ici).is_some()
            && matches!(self.etat, Etat::Rien | Etat::AJour)
        {
            if self.reglage.a_demander(maintenant()) {
                self.cherche(ctx, false);
            } else if self.reglage.auto && std::env::var_os("MDE_SANS_MISE_A_JOUR").is_none() {
                ctx.request_repaint_after(Duration::from_secs(60));
            }
        }
    }

    fn redemarre(&mut self, ctx: &egui::Context) {
        let Some(d) = self.dossier.clone() else {
            return;
        };
        #[cfg(windows)]
        let fait = ms_maj::bascule::lance_aide(&d).map(|_| ());
        #[cfg(unix)]
        let fait = {
            let mut args: Vec<String> = std::env::args().skip(1).collect();
            if !args.iter().any(|a| a == "--open") {
                args.push("--open".into());
            }
            ms_maj::bascule::echange_et_relance(&d, &args).map(|_| ())
        };
        match fait {
            Ok(()) => {
                self.etat = Etat::Repart;
                self.plein_ecran = true;
                // Linux: the program stops with its window. Windows: the helper asks it to leave.
                #[cfg(unix)]
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                let _ = ctx;
            }
            Err(e) => {
                self.etat = Etat::Faute(dis!(
                    "Motion Studio n’a pas pu redémarrer dans la nouvelle version ({e}). Il reste en {}.",
                    "Motion Studio could not restart in the new version ({e}). It stays at {}.",
                    self.ici
                ))
            }
        }
    }

    /// True when there is something to say on the first page.
    fn a_montrer(&self) -> bool {
        if self.cache {
            return false;
        }
        match &self.etat {
            Etat::Dispo(n) => self.reglage.ignoree != n.version,
            Etat::Telecharge { .. } | Etat::Prete(_) | Etat::Repart | Etat::Faute(_) => true,
            Etat::Rien | Etat::Cherche | Etat::AJour => false,
        }
    }

    /// The band at the top of the first page. `occupe`: a video is being made.
    pub fn bandeau(&mut self, ui: &mut Ui, occupe: bool, t: &Teintes) {
        if !self.a_montrer() {
            return;
        }
        let ctx = ui.ctx().clone();
        let fond = t.surface.lerp_to_gamma(t.vif, 0.07);
        Frame::new()
            .fill(fond)
            .corner_radius(10.0)
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                self.contenu(ui, &ctx, occupe, true, t);
            });
        ui.add_space(14.0);
    }

    /// What the band and the settings both say, with their buttons.
    fn contenu(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        occupe: bool,
        bande: bool,
        t: &Teintes,
    ) {
        let mut suite = None;
        match &self.etat {
            Etat::Rien => {}
            Etat::Cherche => {
                ui.label(phrase(
                    l("Je regarde sur GitHub…", "Looking on GitHub…"),
                    13.5,
                    t.doux,
                ));
            }
            Etat::AJour => {
                ui.label(phrase(
                    dis!(
                        "Motion Studio {} est la dernière version.",
                        "Motion Studio {} is the latest version.",
                        self.ici
                    ),
                    13.5,
                    t.bien,
                ));
            }
            Etat::Dispo(n) => {
                ui.label(texte(
                    dis!(
                        "Motion Studio {} est disponible",
                        "Motion Studio {} is available",
                        n.version
                    ),
                    14.5,
                    640.0,
                    t.encre,
                ));
                match &n.maniere {
                    Maniere::Fichiers { octets, .. } => {
                        ui.label(phrase(
                            dis!(
                                "{} à télécharger. Tes films, tes projets et tes réglages ne bougent pas.",
                                "{} to download. Your films, projects and settings stay as they are.",
                                mo(*octets)
                            ),
                            13.0,
                            t.doux,
                        ));
                    }
                    Maniere::Page(p) => {
                        let teinte = if *p == Pourquoi::SignatureFausse {
                            t.mal
                        } else {
                            t.doux
                        };
                        ui.label(phrase(pourquoi(*p), 13.0, teinte));
                    }
                }
                if self.notes && !n.notes.is_empty() {
                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .id_salt("notes")
                        .show(ui, |ui| ui.label(riche(&n.notes, 13.0, t)));
                }
                ui.horizontal_wrapped(|ui| {
                    if let Maniere::Fichiers { .. } = n.maniere {
                        if bouton(ui, l("Mettre à jour", "Update"), true, t).clicked() {
                            suite = Some(Geste::Telecharge(n.clone()));
                        }
                    } else if bouton(ui, l("Ouvrir sa page", "Open its page"), true, t).clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(&n.page));
                    }
                    if !n.notes.is_empty() {
                        let nom = if self.notes {
                            l("Cacher les nouveautés", "Hide what is new")
                        } else {
                            l("Voir les nouveautés", "See what is new")
                        };
                        if puce(ui, "", nom, self.notes, t).clicked() {
                            suite = Some(Geste::Notes);
                        }
                    }
                    if bande && puce(ui, "", l("Plus tard", "Later"), false, t).clicked() {
                        suite = Some(Geste::PlusTard(n.version.clone()));
                    }
                });
            }
            Etat::Telecharge { n, fait, total } => {
                ui.label(texte(
                    dis!(
                        "Je télécharge Motion Studio {}",
                        "Downloading Motion Studio {}",
                        n.version
                    ),
                    14.5,
                    640.0,
                    t.encre,
                ));
                let part = if *total > 0 {
                    *fait as f32 / *total as f32
                } else {
                    0.0
                };
                let (r, _) = ui.allocate_exact_size(
                    vec2(ui.available_width().min(420.0), 6.0),
                    Sense::hover(),
                );
                ui.painter().rect_filled(r, 3.0, t.creux);
                let mut plein = r;
                plein.set_width(r.width() * part.clamp(0.0, 1.0));
                ui.painter().rect_filled(plein, 3.0, t.vif);
                ui.horizontal_wrapped(|ui| {
                    ui.label(phrase(
                        format!("{} / {}", mo(*fait), mo(*total)),
                        13.0,
                        t.doux,
                    ));
                    if puce(ui, "", l("Arrêter", "Stop"), false, t).clicked() {
                        self.stop.store(true, Ordering::Relaxed);
                    }
                });
            }
            Etat::Prete(v) => {
                ui.label(texte(
                    dis!("Motion Studio {} est prêt", "Motion Studio {} is ready", v),
                    14.5,
                    640.0,
                    t.encre,
                ));
                let dit = if occupe {
                    l(
                        "Une vidéo est en cours : redémarre quand elle est finie.",
                        "A video is being made: restart once it is done.",
                    )
                } else {
                    l(
                        "Il redémarre pour finir, en quelques secondes. Tes films restent ouverts.",
                        "It restarts to finish, in a few seconds. Your films stay open.",
                    )
                };
                ui.label(phrase(dit, 13.0, t.doux));
                ui.add_enabled_ui(!occupe, |ui| {
                    if bouton(ui, l("Redémarrer maintenant", "Restart now"), true, t).clicked() {
                        suite = Some(Geste::Redemarre);
                    }
                });
            }
            Etat::Repart => {
                ui.label(phrase(
                    l(
                        "Motion Studio se ferme et revient dans la nouvelle version…",
                        "Motion Studio closes and comes back in the new version…",
                    ),
                    13.5,
                    t.doux,
                ));
            }
            Etat::Faute(e) => {
                ui.label(phrase(e.as_str(), 13.0, t.mal));
                ui.horizontal_wrapped(|ui| {
                    if puce(ui, "", l("Réessayer", "Try again"), false, t).clicked() {
                        suite = Some(Geste::Reessaie);
                    }
                    if bande && puce(ui, "", l("Fermer", "Close"), false, t).clicked() {
                        suite = Some(Geste::Ferme);
                    }
                });
            }
        }
        match suite {
            Some(Geste::Telecharge(n)) => self.telecharge(n, ctx),
            Some(Geste::Notes) => self.notes = !self.notes,
            Some(Geste::PlusTard(v)) => {
                self.reglage.ignoree = v;
                let _ = self.reglage.ecris(&self.donnees);
            }
            Some(Geste::Redemarre) => self.redemarre(ctx),
            Some(Geste::Reessaie) => {
                self.etat = Etat::Rien;
                self.cherche(ctx, true);
            }
            Some(Geste::Ferme) => self.cache = true,
            None => {}
        }
    }

    /// The row of the settings: the version that runs, looking by itself or not, and looking now.
    pub fn reglage(&mut self, ui: &mut Ui, occupe: bool, t: &Teintes) {
        let ctx = ui.ctx().clone();
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            ui.horizontal_wrapped(|ui| {
                let oui = self.reglage.auto;
                let libelle = l(
                    "Vérifier automatiquement (toutes les 10 min)",
                    "Check automatically (every 10 min)",
                );
                if interrupteur(ui, libelle, oui, t).clicked() {
                    self.reglage.auto = !oui;
                    let _ = self.reglage.ecris(&self.donnees);
                }
                ui.label(phrase(libelle, 13.5, t.encre));
                ui.add_space(10.0);
                let libre = !matches!(
                    self.etat,
                    Etat::Cherche | Etat::Telecharge { .. } | Etat::Repart
                );
                ui.add_enabled_ui(libre, |ui| {
                    if puce(ui, "", l("Chercher maintenant", "Look now"), false, t).clicked() {
                        self.etat = Etat::Rien;
                        self.cherche(&ctx, true);
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(phrase(l("Canal", "Channel"), 13.0, t.doux));
                for (c, nom) in [
                    (ms_maj::reglage::Canal::Stable, "Stable"),
                    (ms_maj::reglage::Canal::Beta, "Beta"),
                ] {
                    if puce(ui, "", nom, self.reglage.canal == c, t).clicked()
                        && self.reglage.canal != c
                    {
                        self.reglage.canal = c;
                        let _ = self.reglage.ecris(&self.donnees);
                    }
                }
                ui.add_space(10.0);
                let mut mirror = self.reglage.source_url.clone().unwrap_or_default();
                ui.label(phrase(l("Miroir HTTPS", "HTTPS mirror"), 12.5, t.doux));
                let edit = egui::TextEdit::singleline(&mut mirror)
                    .hint_text("https://…")
                    .desired_width(220.0);
                if ui.add(edit).changed() {
                    let trimmed = mirror.trim();
                    self.reglage.source_url = (!trimmed.is_empty()).then(|| trimmed.to_owned());
                    let _ = self.reglage.ecris(&self.donnees);
                }
            });
            if let (Etat::Rien, Some(e)) = (&self.etat, &self.faute_auto) {
                ui.label(phrase(
                    &dis!(
                        "Dernière vérification automatique : {e}",
                        "Last automatic check: {e}"
                    ),
                    12.5,
                    t.doux,
                ));
            }
            self.contenu(ui, &ctx, occupe, false, t);
        });
    }

    /// Short status for the bottom status bar: `(label, accent_active)`.
    pub fn resume_pied(&self) -> Option<(String, bool)> {
        match &self.etat {
            Etat::Dispo(n) if self.reglage.ignoree != n.version => Some((
                dis!("Mise à jour {} dispo", "Update {} available", n.version),
                true,
            )),
            Etat::Telecharge { fait, total, .. } => {
                let pct = if *total > 0 {
                    ((*fait as f64 / *total as f64) * 100.0).round() as u32
                } else {
                    0
                };
                Some((dis!("Mise à jour… {} %", "Updating… {}%", pct), true))
            }
            Etat::Prete(v) => Some((
                dis!("Prêt à redémarrer ({})", "Ready to restart ({})", v),
                true,
            )),
            Etat::Repart => Some((l("Redémarrage…", "Restarting…").to_owned(), true)),
            // A check that failed by itself: a quiet word, a click opens the settings where "Chercher maintenant"
            // says why in full. Until 0.7.6 this failure went to the log alone.
            Etat::Rien => self.faute_auto.as_ref().map(|e| {
                let court = match ms_maj::github::genre_erreur(e) {
                    "cert_refused" => l(
                        "Mises à jour : certificat refusé",
                        "Updates: certificate refused",
                    ),
                    "rate_limited" => l(
                        "Mises à jour : GitHub limite, plus tard",
                        "Updates: GitHub limit, later",
                    ),
                    _ => l(
                        "Mises à jour : vérification impossible",
                        "Updates: check failed",
                    ),
                };
                (court.to_owned(), false)
            }),
            _ => None,
        }
    }

    /// Re-opens the waiting screen when downloading or ready in the background.
    pub fn ouvre_attente(&mut self) -> bool {
        if matches!(
            self.etat,
            Etat::Telecharge { .. } | Etat::Prete(_) | Etat::Repart
        ) {
            self.plein_ecran = true;
            true
        } else {
            false
        }
    }

    /// Dedicated calm waiting page displayed during download, ready state, and restart.
    pub fn ecran_attente(&mut self, ctx: &egui::Context, occupe: bool, t: &Teintes) {
        let show = matches!(self.etat, Etat::Repart)
            || (self.plein_ecran && matches!(self.etat, Etat::Telecharge { .. } | Etat::Prete(_)));
        if !show {
            return;
        }
        let calme = ms_style::mouvement::est_calme(ctx);
        let screen = ctx.content_rect();
        let shade = if t.page.r() < 128 {
            Color32::from_black_alpha(150)
        } else {
            Color32::from_black_alpha(85)
        };
        let mut hide = false;
        let mut stop_dl = false;
        let mut restart = false;

        egui::Area::new(Id::unique("maj_attente"))
            .order(Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (_, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(screen, 0.0, shade);

                let card_pos = pos2(
                    screen.center().x - 230.0,
                    (screen.center().y - 190.0).max(screen.top() + 24.0),
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(egui::Rect::from_min_size(card_pos, vec2(460.0, 420.0))),
                );
                Frame::new()
                    .fill(t.surface)
                    .stroke(Stroke::new(1.0, t.filet))
                    .corner_radius(16.0)
                    .inner_margin(Margin::same(28))
                    .show(&mut child, |ui| {
                        ui.set_width(404.0);
                        ui.vertical_centered(|ui| {
                            // Animated orbital emblem (calm static ring if reduced motion).
                            let (r, _) = ui.allocate_exact_size(vec2(58.0, 58.0), Sense::hover());
                            let c = r.center();
                            let p = ui.painter();
                            p.circle_filled(c, 28.0, t.vif.gamma_multiply(0.10));
                            p.circle_stroke(c, 22.0, Stroke::new(3.0, t.creux));
                            let time = ctx.input(|i| i.time) as f32;
                            match &self.etat {
                                Etat::Prete(_) => {
                                    p.circle_stroke(c, 22.0, Stroke::new(3.0, t.bien));
                                    p.line_segment(
                                        [pos2(c.x - 8.0, c.y + 1.0), pos2(c.x - 2.0, c.y + 7.0)],
                                        Stroke::new(2.8, t.bien),
                                    );
                                    p.line_segment(
                                        [pos2(c.x - 2.0, c.y + 7.0), pos2(c.x + 9.0, c.y - 6.0)],
                                        Stroke::new(2.8, t.bien),
                                    );
                                }
                                _ => {
                                    let start = if calme { -0.5 } else { time * 2.6 };
                                    let arc_len = TAU * 0.28;
                                    let steps = 18;
                                    let pts: Vec<_> = (0..=steps)
                                        .map(|k| {
                                            let a = start + arc_len * (k as f32 / steps as f32);
                                            pos2(c.x + 22.0 * a.cos(), c.y + 22.0 * a.sin())
                                        })
                                        .collect();
                                    p.add(egui::Shape::line(pts, Stroke::new(3.2, t.vif)));
                                    if !calme {
                                        ctx.request_repaint();
                                    }
                                }
                            }

                            ui.add_space(12.0);
                            let target_v = match &self.etat {
                                Etat::Telecharge { n, .. } => n.version.as_str(),
                                Etat::Prete(v) => v.as_str(),
                                _ => "",
                            };
                            if !target_v.is_empty() {
                                let badge = format!("v{}  →  v{}", self.ici, target_v);
                                Frame::new()
                                    .fill(t.creux)
                                    .corner_radius(10.0)
                                    .inner_margin(Margin::symmetric(10, 4))
                                    .show(ui, |ui| {
                                        ui.label(phrase(badge, 12.0, t.doux));
                                    });
                                ui.add_space(10.0);
                            }

                            let heading = match &self.etat {
                                Etat::Telecharge { n, .. } => dis!(
                                    "Mise à jour vers Motion Studio {}",
                                    "Updating to Motion Studio {}",
                                    n.version
                                ),
                                Etat::Prete(v) => {
                                    dis!(
                                        "Motion Studio {} est prêt",
                                        "Motion Studio {} is ready",
                                        v
                                    )
                                }
                                _ => l("Redémarrage en cours…", "Restarting…").to_owned(),
                            };
                            ui.label(texte(heading, 17.5, 680.0, t.encre));
                            ui.add_space(6.0);
                            ui.label(phrase(
                                l(
                                    "Tes films, tes projets et tes réglages restent intacts.",
                                    "Your films, projects and settings stay untouched.",
                                ),
                                13.0,
                                t.doux,
                            ));
                        });

                        ui.add_space(18.0);
                        // 3-step live checklist
                        let (step2_done, step3_active) = match &self.etat {
                            Etat::Telecharge { .. } => (false, false),
                            Etat::Prete(_) => (true, false),
                            Etat::Repart => (true, true),
                            _ => (false, false),
                        };
                        let row = |ui: &mut Ui, mark: &str, col: Color32, text: &str| {
                            ui.horizontal(|ui| {
                                ui.label(phrase(mark, 13.5, col));
                                ui.label(phrase(text, 13.0, t.encre));
                            });
                        };
                        row(
                            ui,
                            "✓",
                            t.bien,
                            l("Signature Ed25519 vérifiée", "Ed25519 signature verified"),
                        );
                        row(
                            ui,
                            if step2_done { "✓" } else { "●" },
                            if step2_done { t.bien } else { t.vif },
                            l(
                                "Téléchargement des fichiers modifiés",
                                "Downloading changed files",
                            ),
                        );
                        row(
                            ui,
                            if step3_active { "●" } else { "○" },
                            if step3_active { t.vif } else { t.doux },
                            l(
                                "Installation et relance automatique",
                                "Install and automatic restart",
                            ),
                        );

                        if let Etat::Telecharge { fait, total, .. } = &self.etat {
                            ui.add_space(14.0);
                            let part = if *total > 0 {
                                (*fait as f32 / *total as f32).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            let (bar, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 8.0),
                                Sense::hover(),
                            );
                            ui.painter().rect_filled(bar, 4.0, t.creux);
                            let mut filled = bar;
                            filled.set_width((bar.width() * part).max(if *total > 0 {
                                6.0
                            } else {
                                0.0
                            }));
                            ui.painter().rect_filled(filled, 4.0, t.vif);
                            ui.add_space(6.0);
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.label(phrase(
                                    format!("{} / {}", mo(*fait), mo(*total)),
                                    12.5,
                                    t.doux,
                                ));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let pct = (part * 100.0).round() as u32;
                                    ui.label(phrase(format!("{pct} %"), 12.5, t.encre));
                                });
                            });
                        }

                        if matches!(self.etat, Etat::Prete(_)) && occupe {
                            ui.add_space(10.0);
                            ui.label(phrase(
                                l(
                                    "Une vidéo est en cours : redémarre quand elle est finie.",
                                    "A video is being made: restart once it is done.",
                                ),
                                12.5,
                                t.doux,
                            ));
                        }

                        ui.add_space(18.0);
                        match &self.etat {
                            Etat::Telecharge { .. } => {
                                ui.horizontal(|ui| {
                                    if bouton(
                                        ui,
                                        l("Continuer en arrière-plan", "Continue in background"),
                                        false,
                                        t,
                                    )
                                    .clicked()
                                    {
                                        hide = true;
                                    }
                                    if puce(ui, "", l("Arrêter", "Stop"), false, t).clicked() {
                                        stop_dl = true;
                                    }
                                });
                            }
                            Etat::Prete(_) => {
                                ui.horizontal(|ui| {
                                    ui.add_enabled_ui(!occupe, |ui| {
                                        if bouton(
                                            ui,
                                            l("Redémarrer maintenant", "Restart now"),
                                            true,
                                            t,
                                        )
                                        .clicked()
                                        {
                                            restart = true;
                                        }
                                    });
                                    if puce(ui, "", l("Plus tard", "Later"), false, t).clicked() {
                                        hide = true;
                                    }
                                });
                            }
                            Etat::Repart => {
                                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                                    ui.label(phrase(
                                        l(
                                            "Patiente quelques secondes…",
                                            "Please wait a few seconds…",
                                        ),
                                        12.5,
                                        t.doux,
                                    ));
                                });
                            }
                            _ => {}
                        }
                    });
                let _ = Align2::CENTER_CENTER;
            });

        if hide {
            self.plein_ecran = false;
        }
        if stop_dl {
            self.stop.store(true, Ordering::Relaxed);
        }
        if restart {
            self.redemarre(ctx);
        }
    }

    pub fn version(&self) -> &str {
        &self.ici
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window that runs version 0.7.5, with its settings in a folder of its own, and a hand on the messages
    /// the thread at work would send.
    fn fenetre(nom: &str) -> (Nouveautes, PathBuf) {
        let donnees =
            std::env::temp_dir().join(format!("ms-nouvelle-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&donnees);
        let (_envoi, recu) = channel::<Message>();
        let n = Nouveautes {
            etat: Etat::Rien,
            reglage: Reglage::default(),
            donnees: donnees.clone(),
            dossier: Some(donnees.join("programme")),
            ici: "0.7.5".into(),
            recu: Some(recu),
            stop: Arc::new(AtomicBool::new(false)),
            notes: false,
            cache: false,
            manuel: false,
            plein_ecran: false,
            faute_auto: None,
        };
        (n, donnees)
    }
    fn nouvelle(v: &str) -> Nouvelle {
        Nouvelle {
            version: v.into(),
            notes: "notes".into(),
            page: "https://example.invalid/release".into(),
            maniere: Maniere::Page(Pourquoi::SansListe),
            source_miroir: None,
        }
    }
    /// Gives the messages to the window, as the drawing of a frame does. `pilote`: no check by itself.
    fn recois(n: &mut Nouveautes, m: Message) {
        let (e, r) = channel();
        e.send(m).unwrap();
        n.recu = Some(r);
        n.recois(&egui::Context::default(), true);
    }

    #[test]
    fn up_to_date_is_said_only_when_the_person_asked_and_the_time_is_kept() {
        let (mut n, d) = fenetre("a-jour");
        recois(&mut n, Message::Trouve(Ok(Offre::AJour)));
        assert!(matches!(n.etat, Etat::Rien));
        assert!(
            Reglage::lis(&d).vu > 0,
            "the time of the question is written"
        );
        n.manuel = true;
        recois(&mut n, Message::Trouve(Ok(Offre::AJour)));
        assert!(matches!(n.etat, Etat::AJour));
        assert!(!n.a_montrer());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn without_the_network_nothing_is_said_unless_asked() {
        let (mut n, d) = fenetre("reseau");
        recois(&mut n, Message::Trouve(Err("pas de réseau".into())));
        assert!(matches!(n.etat, Etat::Rien));
        n.manuel = true;
        recois(&mut n, Message::Trouve(Err("pas de réseau".into())));
        assert!(matches!(&n.etat, Etat::Faute(m) if m.contains("pas de réseau")));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_new_version_is_shown_unless_the_person_said_not_now_to_it() {
        let (mut n, d) = fenetre("ignoree");
        recois(
            &mut n,
            Message::Trouve(Ok(Offre::Nouvelle(nouvelle("0.7.6")))),
        );
        assert!(matches!(&n.etat, Etat::Dispo(v) if v.version == "0.7.6"));
        assert!(n.a_montrer());
        assert!(n.resume_pied().is_some_and(|(m, _)| m.contains("0.7.6")));
        n.reglage.ignoree = "0.7.6".into();
        assert!(!n.a_montrer());
        assert!(n.resume_pied().is_none());
        // A newer one than the ignored one is shown again.
        recois(
            &mut n,
            Message::Trouve(Ok(Offre::Nouvelle(nouvelle("0.7.7")))),
        );
        assert!(n.a_montrer());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_download_moves_forward_then_waits_for_the_restart() {
        let (mut n, d) = fenetre("telecharge");
        n.etat = Etat::Telecharge {
            n: Box::new(nouvelle("0.7.6")),
            fait: 0,
            total: 0,
        };
        n.plein_ecran = true;
        recois(&mut n, Message::Avance(25, 100));
        assert!(n.resume_pied().is_some_and(|(m, _)| m.contains("25")));
        // A search asked in the middle changes nothing: no second thread.
        n.cherche(&egui::Context::default(), true);
        assert!(matches!(
            n.etat,
            Etat::Telecharge {
                fait: 25,
                total: 100,
                ..
            }
        ));
        recois(&mut n, Message::Fini(Ok("0.7.6".into())));
        assert!(matches!(&n.etat, Etat::Prete(v) if v == "0.7.6"));
        assert!(n.ouvre_attente() && n.a_montrer());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_stopped_download_offers_the_version_again_and_a_failed_one_says_why() {
        let (mut n, d) = fenetre("echec");
        n.etat = Etat::Telecharge {
            n: Box::new(nouvelle("0.7.6")),
            fait: 10,
            total: 100,
        };
        n.plein_ecran = true;
        recois(&mut n, Message::Fini(Err(ms_maj::prepare::ARRETE.into())));
        assert!(matches!(&n.etat, Etat::Dispo(v) if v.version == "0.7.6"));
        assert!(!n.plein_ecran);

        n.etat = Etat::Telecharge {
            n: Box::new(nouvelle("0.7.6")),
            fait: 10,
            total: 100,
        };
        n.plein_ecran = true;
        recois(&mut n, Message::Fini(Err("empreinte fausse".into())));
        assert!(
            matches!(&n.etat, Etat::Faute(m) if m.contains("empreinte fausse") && m.contains("0.7.5"))
        );
        assert!(!n.plein_ecran && !n.ouvre_attente());
        let _ = std::fs::remove_dir_all(d);
    }
}
