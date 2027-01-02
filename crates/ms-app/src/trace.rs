//! Draws the conversation: each group of steps on its rail, the thought behind it, the answer, and what waits for the person.

use crate::discussion::{tool_group_summary, Bloc, Discussion, Tour};
use crate::memoire;
use crate::mouvement::{arrivee, est_calme, eveil};
use crate::style::{
    self, bouton, dessin, espace, etiquette, icone, l, machine, miroite, phrase, riche, texte,
    titre, touche, Teintes,
};
use eframe::egui::{
    self, collapsing_header::CollapsingState, epaint::QuadraticBezierShape, pos2, vec2, Color32,
    CornerRadius, Frame, Id, Margin, Pos2, Rect, ScrollArea, Sense, Stroke, Ui,
};
use ms_agents::{Choix, Etat, Genre, Ordre};
use ms_core::dis;
use serde_json::Value;
use std::path::PathBuf;

/// What the person asked from the conversation.
pub enum Voulu {
    Ordre(Ordre),
    SeConnecte(String),
    Recommence,
    Modeles,
    /// The film stays, the conversation starts again. This one is kept.
    Neuf,
    /// Another conversation of the same film.
    Ouvre(PathBuf),
    /// This one leaves the disk.
    Efface,
}
const RANG: f32 = 30.0;
/// The rail, then the drawings.
const RAIL: f32 = 9.0;
const PLACE: f32 = 32.0;
/// A thought or a result never takes more height than this.
const HAUT: f32 = 184.0;

fn dessin_de(g: Genre) -> &'static str {
    match g {
        Genre::Lire => icone::PAPIER,
        Genre::Ecrire => icone::ECRIRE,
        Genre::Chercher => icone::CHERCHER,
        Genre::Lancer => icone::TERMINAL,
        Genre::Agent => icone::EQUIPE,
        Genre::Autre => icone::OUTIL,
    }
}

/// An arc that turns: this step is being done now.
fn tourne(ui: &Ui, centre: Pos2, t: &Teintes) {
    let a = if est_calme(ui.ctx()) {
        0.0
    } else {
        ui.input(|i| i.time) as f32 * 5.0
    };
    let points = (0..=18)
        .map(|i| centre + 6.5 * egui::Vec2::angled(a + i as f32 * 0.24))
        .collect();
    ui.painter().line(points, (1.8, t.vif));
    ui.ctx().request_repaint();
}

/// The rail comes down and turns into the step.
fn coude(ui: &Ui, x: f32, haut: f32, y: f32, t: &Teintes) {
    let trait_ = Stroke::new(1.0, t.filet_fort);
    ui.painter().vline(x, haut..=y - 6.0, trait_);
    ui.painter().add(QuadraticBezierShape::from_points_stroke(
        [pos2(x, y - 6.0), pos2(x, y), pos2(x + 6.0, y)],
        false,
        Color32::TRANSPARENT,
        trait_,
    ));
    ui.painter().hline(x + 6.0..=x + 12.0, y, trait_);
}

/// The result of a step: differentiated for diffs (`+`/`-` tinted rows), terminal output, or plain code.
fn rendu(ui: &mut Ui, mots: &str, id: Id, genre: Genre, t: &Teintes) {
    let est_diff = mots
        .lines()
        .take(40)
        .any(|l| l.starts_with("+ ") || l.starts_with("- ") || l.starts_with("@@ "));
    let fond = if genre == Genre::Lancer {
        t.page
    } else {
        t.creux
    };
    Frame::new()
        .fill(fond)
        .stroke((1.0, t.filet))
        .corner_radius(espace::RAYON_SM)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical()
                .id_salt(id)
                .max_height(HAUT)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = if est_diff { 1.0 } else { 0.0 };
                    for line in mots.lines().take(400) {
                        if est_diff && (line.starts_with("+ ") || line.starts_with("- ")) {
                            let bg = if line.starts_with("+ ") {
                                t.page.lerp_to_gamma(t.bien, 0.14)
                            } else {
                                t.page.lerp_to_gamma(t.mal, 0.14)
                            };
                            let fg = if line.starts_with("+ ") {
                                t.bien
                            } else {
                                t.mal
                            };
                            Frame::new()
                                .fill(bg)
                                .inner_margin(Margin::symmetric(4, 1))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(machine(line, 11.5, fg));
                                });
                        } else {
                            let teinte = if genre == Genre::Lancer {
                                t.encre
                            } else {
                                t.doux
                            };
                            ui.label(machine(line, 11.5, teinte));
                        }
                    }
                });
        });
}

struct Rang<'a> {
    quoi: &'a str,
    nom: &'a str,
    sujet: &'a str,
    genre: Genre,
    etat: Etat,
    dessous: &'a str,
    /// With what it was called, and for how many seconds.
    avec: &'a str,
    duree: f64,
    /// Done by a specialist, under the task he was given.
    sous: bool,
    pensee: bool,
}

fn rang(ui: &mut Ui, r: &Rang, id: Id, dernier: bool, t: &Teintes) {
    let la = arrivee(ui.ctx(), id.with("venu"), 0.0);
    ui.scope(|ui| {
        ui.multiply_opacity(la);
        let ouvrable = !(r.dessous.trim().is_empty() && r.avec.is_empty());
        let (b, rep) = ui.allocate_exact_size(
            vec2(ui.available_width(), RANG),
            if ouvrable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let (rail, y) = (b.left() + RAIL, b.center().y);
        coude(ui, rail, b.top(), y, t);
        let x = b.left() + PLACE + if r.sous { 22.0 } else { 0.0 } - (1.0 - la) * 6.0;
        if r.sous {
            coude(ui, b.left() + PLACE, b.top(), y, t);
        }
        let mut etat = CollapsingState::load_with_default_open(
            ui.ctx(),
            id.with("ouvert"),
            r.pensee && r.etat == Etat::EnCours,
        );
        if r.pensee
            && r.etat != Etat::EnCours
            && !ui.data(|d| d.get_temp::<bool>(id.with("fini")).unwrap_or(false))
        {
            // A thought folds by itself once it is over; the person can open it again.
            ui.data_mut(|d| d.insert_temp(id.with("fini"), true));
            etat.set_open(false);
        }
        let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered() && ouvrable);
        if vu > 0.01 {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    pos2(x - 12.0, b.top() + 1.0),
                    pos2(b.right(), b.bottom() - 1.0),
                ),
                espace::RAYON_SM,
                t.panneau.lerp_to_gamma(t.survol, vu),
            );
        }
        let place = pos2(x, y);
        match r.etat {
            Etat::EnCours => tourne(ui, place, t),
            Etat::Rate => dessin(ui.painter(), place, icone::ALERTE, 15.0, t.mal),
            Etat::Fait => dessin(ui.painter(), place, r.quoi, 15.0, t.doux),
        }
        let mut bord = b.right() - 28.0;
        let show_time = (r.pensee && r.etat == Etat::EnCours) || r.duree >= 2.0;
        if show_time {
            let mots = if r.pensee && r.etat == Etat::EnCours {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
                format!("{:.1} s", r.duree.max(0.0))
            } else {
                duree(r.duree)
            };
            let g = etiquette(ui.painter(), &mots, 11.5, 440.0, t.discret, 80.0);
            bord -= g.size().x + 6.0;
            ui.painter()
                .galley(pos2(bord + 6.0, y - g.size().y / 2.0), g, t.discret);
        }
        let encre = if r.etat == Etat::Rate { t.mal } else { t.encre };
        let g = etiquette(ui.painter(), r.nom, 13.0, 550.0, encre, bord - x - 2.0);
        let mut fin = x + 15.0 + g.size().x;
        ui.painter()
            .galley(pos2(x + 15.0, y - g.size().y / 2.0), g, encre);
        let reste = bord - fin;
        let sujet = if r.sujet.is_empty() { r.avec } else { r.sujet };
        if !sujet.is_empty() && reste > 24.0 {
            let g = etiquette(
                ui.painter(),
                sujet.lines().next().unwrap_or_default(),
                12.5,
                430.0,
                t.doux,
                reste - 14.0,
            );
            let gw = g.size().x;
            ui.painter()
                .galley(pos2(fin + 8.0, y - g.size().y / 2.0), g, t.doux);
            fin += 8.0 + gw;
        }
        if ouvrable {
            touche(
                ui,
                &rep,
                &format!("{} {}", r.nom, r.sujet),
                etat.is_open(),
                t,
            );
            let o = etat.openness(ui.ctx());
            fleche(
                ui,
                pos2((fin + 12.0).min(b.right() - 12.0), y),
                o,
                t.doux.lerp_to_gamma(t.encre, vu * 0.6),
            );
            if rep.clicked() {
                etat.toggle(ui);
            }
        }
        let bas = ui.cursor().top();
        etat.show_body_unindented(ui, |ui| {
            Frame::new()
                .inner_margin(Margin {
                    left: x as i8 - b.left() as i8 + 14,
                    right: 4,
                    top: 2,
                    bottom: 8,
                })
                .show(ui, |ui| {
                    if r.pensee {
                        ScrollArea::vertical()
                            .id_salt(id)
                            .max_height(HAUT)
                            .stick_to_bottom(true)
                            .show(ui, |ui| ui.label(phrase(r.dessous.trim(), 12.5, t.doux)));
                    } else {
                        if !r.avec.is_empty() {
                            ui.add(egui::Label::new(machine(r.avec, 11.5, t.doux)).wrap());
                            ui.add_space(6.0);
                        }
                        if !r.dessous.trim().is_empty() {
                            rendu(ui, r.dessous, id, r.genre, t);
                        }
                    }
                });
        });
        if !dernier {
            ui.painter().vline(
                rail,
                y - 6.0..=ui.cursor().top().max(bas),
                (1.0, t.filet_fort),
            );
        }
    });
}

/// Points right when closed, down when open.
fn fleche(ui: &Ui, c: Pos2, ouvert: f32, teinte: Color32) {
    let tour = egui::emath::Rot2::from_angle(ouvert * std::f32::consts::FRAC_PI_2);
    let p = [vec2(-2.0, -4.0), vec2(2.0, 0.0), vec2(-2.0, 4.0)].map(|v| c + tour * v);
    ui.painter().line(p.to_vec(), (1.5, teinte));
}

/// Several steps under one 26px collapsible line that sums them up. It folds by itself when the work is over.
fn groupe(ui: &mut Ui, blocs: &[Bloc], id: Id, vivant: bool, t: &Teintes) {
    let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    let mut etat = CollapsingState::load_with_default_open(ui.ctx(), id, vivant);
    let etait: bool = ui.data(|d| d.get_temp(id.with("vivait"))).unwrap_or(vivant);
    if etait && !vivant {
        etat.set_open(false);
    }
    ui.data_mut(|d| d.insert_temp(id.with("vivait"), vivant));
    let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered());
    let mots = tool_group_summary(blocs);
    let job = if vivant && !est_calme(ui.ctx()) {
        ui.ctx().request_repaint();
        miroite(&mots, 12.5, ui.input(|i| i.time), t)
    } else {
        texte(
            mots.as_str(),
            12.5,
            560.0,
            t.doux.lerp_to_gamma(t.encre, vu),
        )
    };
    let r = style::ecris(ui.painter(), pos2(b.left() + 1.0, b.center().y), job);
    fleche(
        ui,
        pos2(r.right() + 10.0, b.center().y),
        etat.openness(ui.ctx()),
        t.doux.lerp_to_gamma(t.encre, vu * 0.6),
    );
    touche(ui, &rep, &mots, etat.is_open(), t);
    if rep.clicked() {
        etat.toggle(ui);
    }
    let maintenant = ui.input(|i| i.time);
    etat.show_body_unindented(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, bloc) in blocs.iter().enumerate() {
            let r = match bloc {
                Bloc::Pensee { mots, de, a } => Rang {
                    quoi: icone::PENSEE,
                    nom: l("Réflexion", "Thought"),
                    sujet: "",
                    avec: "",
                    genre: Genre::Autre,
                    duree: a.unwrap_or(maintenant) - de,
                    etat: if a.is_some() {
                        Etat::Fait
                    } else {
                        Etat::EnCours
                    },
                    dessous: mots,
                    sous: false,
                    pensee: true,
                },
                Bloc::Pas {
                    nom,
                    genre,
                    etat,
                    sujet,
                    rendu,
                    avec,
                    de,
                    a,
                    par,
                    ..
                } => Rang {
                    quoi: dessin_de(*genre),
                    nom,
                    sujet,
                    genre: *genre,
                    etat: *etat,
                    dessous: rendu,
                    avec,
                    duree: if *etat == Etat::EnCours {
                        maintenant - de
                    } else {
                        a.map_or(0.0, |a| a - de)
                    },
                    sous: par.is_some(),
                    pensee: false,
                },
                Bloc::Note(m) => Rang {
                    quoi: icone::PAPIER,
                    nom: l("À savoir", "Note"),
                    sujet: m,
                    genre: Genre::Autre,
                    etat: Etat::Fait,
                    dessous: m,
                    avec: "",
                    duree: 0.0,
                    sous: false,
                    pensee: true,
                },
                _ => continue,
            };
            rang(ui, &r, id.with(i), i + 1 == blocs.len(), t);
        }
    });
}

/// An answer, line by line: titles, lists, code.
fn prose(ui: &mut Ui, s: &str, id: Id, t: &Teintes) {
    ui.spacing_mut().item_spacing.y = 7.0;
    for (k, part) in s.split("```").enumerate() {
        if k % 2 == 1 {
            // The first line names the language.
            rendu(
                ui,
                part.split_once('\n').map_or(part, |p| p.1),
                id.with(k),
                Genre::Autre,
                t,
            );
            continue;
        }
        for l in part.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
            let nu = l.trim_start();
            if let Some(h) = nu.strip_prefix('#') {
                ui.label(titre(h.trim_start_matches('#').trim(), 15.5, t.encre));
            } else if let Some(p) = nu.strip_prefix("- ").or(nu.strip_prefix("* ")) {
                ui.horizontal_top(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(10.0, 21.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 2.0, t.doux);
                    ui.add(egui::Label::new(riche(p, 14.0, t)).wrap());
                });
            } else {
                ui.label(riche(nu, 14.0, t));
            }
        }
    }
}

fn carte(ui: &mut Ui, t: &Teintes, dedans: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(t.creux)
        .corner_radius(12.0)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            dedans(ui);
        });
}

fn attend(ui: &mut Ui, b: &mut Bloc, nom_ia: &str, t: &Teintes) -> Option<Voulu> {
    let mut voulu = None;
    match b {
        Bloc::Permission {
            id,
            quoi,
            choix,
            dit,
        } => carte(ui, t, |ui| {
            ui.label(texte(l("Je peux ?", "May I?"), 14.0, 640.0, t.encre));
            ui.label(phrase(quoi.as_str(), 13.5, t.doux));
            if let Some(d) = dit {
                ui.label(texte(
                    dis!("Ta réponse : {d}", "Your answer: {d}"),
                    13.0,
                    560.0,
                    t.encre,
                ));
                return;
            }
            let mut pris = None;
            ui.horizontal_wrapped(|ui| {
                for c in choix.iter() {
                    if bouton(ui, &c.nom, c.oui, t).clicked() {
                        pris = Some(c.clone());
                    }
                }
            });
            if let Some(Choix { id: c, nom, .. }) = pris {
                *dit = Some(nom);
                voulu = Some(Voulu::Ordre(Ordre::Permet {
                    id: std::mem::replace(id, Value::Null),
                    choix: Some(c),
                }));
            }
        }),
        Bloc::Connexion(moyens) => carte(ui, t, |ui| {
            ui.label(texte(
                dis!(
                    "{nom_ia} attend ta connexion.",
                    "{nom_ia} is waiting for you to sign in."
                ),
                14.0,
                640.0,
                t.encre,
            ));
            ui.label(phrase(l("Elle se fait dans ton navigateur. Motion Studio ne voit ni ton mot de passe, ni ton compte.", "It happens in your browser. Motion Studio sees neither your password nor your account."), 13.5, t.doux));
            ui.horizontal_wrapped(|ui| {
                // Keys have their own place, in Modèles.
                for (i, m) in moyens
                    .iter()
                    .filter(|m| ms_agents::par_navigateur(m))
                    .enumerate()
                {
                    if bouton(
                        ui,
                        &m.nom
                            .replace("Log in with", l("Se connecter avec", "Sign in with")),
                        i == 0,
                        t,
                    )
                    .clicked()
                    {
                        voulu = Some(Voulu::SeConnecte(m.id.clone()));
                    }
                }
                if bouton(ui, l("C’est fait, reprends", "Done, carry on"), false, t).clicked() {
                    voulu = Some(Voulu::Recommence);
                }
            });
        }),
        Bloc::Faute(m) => carte(ui, t, |ui| {
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                dessin(ui.painter(), r.center(), icone::ALERTE, 16.0, t.mal);
                ui.add(egui::Label::new(phrase(m.as_str(), 13.5, t.encre)).wrap());
            });
            ui.horizontal(|ui| {
                if bouton(ui, l("Réessayer", "Try again"), true, t).clicked() {
                    voulu = Some(Voulu::Recommence);
                }
                if bouton(ui, l("Voir les modèles", "See the models"), false, t).clicked() {
                    voulu = Some(Voulu::Modeles);
                }
            });
        }),
        _ => {}
    }
    voulu
}

/// A line about what goes on now, that shines while it lasts.
fn brille(ui: &mut Ui, mot: &str, t: &Teintes) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let job = if est_calme(ui.ctx()) {
        texte(mot, 13.5, 560.0, t.doux)
    } else {
        ui.ctx().request_repaint();
        miroite(mot, 13.5, ui.input(|i| i.time), t)
    };
    style::ecris(ui.painter(), pos2(r.left() + 1.0, r.center().y), job);
}

fn tour(
    ui: &mut Ui,
    tour: &mut Tour,
    id: Id,
    nom_ia: &str,
    attente: Option<&str>,
    t: &Teintes,
) -> Option<Voulu> {
    let mut voulu = None;
    ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
        let r = CornerRadius {
            nw: 16,
            ne: 16,
            sw: 16,
            se: 5,
        };
        Frame::new()
            .fill(t.creux)
            .corner_radius(r)
            .inner_margin(Margin::symmetric(14, 9))
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() * 0.86);
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.add(egui::Label::new(phrase(tour.demande.as_str(), 14.0, t.encre)).wrap());
                    for nom in &tour.jointes {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(15.0, 18.0), Sense::hover());
                            style::dessin(ui.painter(), r.center(), icone::JOINDRE, 13.0, t.doux);
                            ui.add(egui::Label::new(phrase(nom.as_str(), 12.5, t.doux)).truncate());
                        });
                    }
                });
            });
    });
    ui.add_space(8.0);
    let vivant = tour.a.is_none();
    if vivant && tour.blocs.is_empty() {
        let mot = attente.map_or_else(|| dis!("{nom_ia} arrive", "{nom_ia} is coming"), Into::into);
        brille(ui, &mot, t);
    }
    let travail = |b: &Bloc| matches!(b, Bloc::Pas { .. } | Bloc::Pensee { .. } | Bloc::Note(_));
    let (n, mut i) = (tour.blocs.len(), 0);
    while i < n {
        let fin = (i..n).find(|k| !travail(&tour.blocs[*k])).unwrap_or(n);
        if fin > i {
            groupe(
                ui,
                &tour.blocs[i..fin],
                id.with(("groupe", i)),
                vivant && fin == n,
                t,
            );
            i = fin;
        } else {
            match &mut tour.blocs[i] {
                Bloc::Texte(s) => prose(ui, s, id.with(("prose", i)), t),
                b => voulu = attend(ui, b, nom_ia, t).or(voulu.take()),
            }
            i += 1;
        }
        ui.add_space(6.0);
    }
    if let (Some(c), false) = (&tour.conso, vivant) {
        let prix = c.cout.map_or(String::new(), |c| format!(", {c:.2} $"));
        let temps = duree(tour.a.map_or(0.0, |a| a - tour.de));
        ui.label(texte(
            dis!(
                "{temps}, {} jetons lus, {} écrits{prix}",
                "{temps}, {} tokens read, {} written{prix}",
                nombre(c.entree + c.cache),
                nombre(c.sortie)
            ),
            12.0,
            450.0,
            t.doux,
        ));
    }
    voulu
}

/// A French number has a comma.
pub fn virgule(n: String) -> String {
    if style::anglais() {
        n
    } else {
        n.replace('.', ",")
    }
}
/// 1240 is « 1,2 k »: a size is felt, not counted.
pub fn nombre(n: u64) -> String {
    let court = |v: f64, u: &str| {
        format!(
            "{} {u}",
            if v < 10.0 {
                virgule(format!("{v:.1}"))
            } else {
                format!("{v:.0}")
            }
        )
    };
    match n {
        0..=999 => n.to_string(),
        1000..=999_499 => court(n as f64 / 1e3, "k"),
        _ => court(n as f64 / 1e6, "M"),
    }
}

/// « 8 s », then « 2 min 05 ».
fn duree(s: f64) -> String {
    match s.max(0.0).round() as u64 {
        s @ 0..=59 => format!("{s} s"),
        s => format!("{} min {:02}", s / 60, s % 60),
    }
}

/// How long ago, in one word or two.
fn quand(ms: u64) -> String {
    let min = ms_agents::conso::maintenant().saturating_sub(ms) / 60_000;
    match min {
        0 => l("à l’instant", "just now").into(),
        1..=59 => dis!("il y a {min} min", "{min} min ago"),
        60..=1439 => dis!("il y a {} h", "{} h ago", min / 60),
        1440..=2879 => l("hier", "yesterday").into(),
        _ => dis!("il y a {} jours", "{} days ago", min / 1440),
    }
}

/// The panel at the left: Chat | Sessions tabs, context ring, and conversation body.
pub fn volet(
    ui: &mut Ui,
    d: &mut Discussion,
    nom_ia: Option<&str>,
    auto: Option<&str>,
    t: &Teintes,
) -> (Option<Voulu>, bool) {
    let (attente, cle) = (d.attente, d.cle);
    let mut voulu = None;
    let mut ferme = false;
    let tab_id = Id::unique("trace-tab-sessions");
    let query_id = Id::unique("trace-sessions-query");
    let mut show_sessions = ui.data(|x| x.get_temp::<bool>(tab_id).unwrap_or(false));
    let mut vue = CollapsingState::load_with_default_open(ui.ctx(), Id::unique("memoire"), false);

    // Header bar: Chat | Sessions tabs on left; +, context ring, close on right.
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.bottom(), (1.0, t.filet));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(r.shrink2(vec2(10.0, 4.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = espace::U4;
            for (is_sessions, label) in [
                (false, l("Discussion", "Chat")),
                (true, l("Sessions", "Sessions")),
            ] {
                let active = show_sessions == is_sessions;
                let g = ui.painter().layout_job(texte(
                    label,
                    13.0,
                    if active { 640.0 } else { 500.0 },
                    if active { t.encre } else { t.doux },
                ));
                let (tb, trep) =
                    ui.allocate_exact_size(vec2(g.size().x + 16.0, 32.0), Sense::click());
                let vu = eveil(ui.ctx(), trep.id.with("vu"), trep.hovered());
                if vu > 0.01 && !active {
                    ui.painter().rect_filled(
                        tb,
                        espace::RAYON_SM,
                        t.panneau.lerp_to_gamma(t.survol, vu),
                    );
                }
                ui.painter().galley(
                    tb.center() - g.size() / 2.0,
                    g,
                    if active { t.encre } else { t.doux },
                );
                if active {
                    ui.painter().hline(
                        tb.left() + 6.0..=tb.right() - 6.0,
                        r.bottom() - 1.0,
                        (2.0, t.vif),
                    );
                }
                touche(ui, &trep, label, active, t);
                if trep.clicked() {
                    show_sessions = is_sessions;
                    ui.data_mut(|x| x.insert_temp(tab_id, show_sessions));
                }
            }
            if let Some(m) = &d.modele {
                if !show_sessions {
                    ui.add_space(4.0);
                    let avail = (ui.available_width() - 120.0).max(0.0);
                    if avail > 36.0 {
                        let g = etiquette(ui.painter(), m, 11.5, 450.0, t.discret, avail);
                        let (mr, _) =
                            ui.allocate_exact_size(vec2(g.size().x, 24.0), Sense::hover());
                        ui.painter()
                            .galley(mr.center() - g.size() / 2.0, g, t.discret);
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ferme = style::bouton_icone(
                    ui,
                    icone::FERMER,
                    l("Fermer la discussion", "Close the conversation"),
                    false,
                    t,
                )
                .clicked();
                if style::bouton_icone(
                    ui,
                    icone::PLUS,
                    l("Nouvelle discussion", "New conversation"),
                    false,
                    t,
                )
                .clicked()
                {
                    voulu = Some(Voulu::Neuf);
                    show_sessions = false;
                    ui.data_mut(|x| x.insert_temp(tab_id, false));
                }
                if let Some(m) = &d.memoire {
                    if memoire::anneau(ui, m, vue.is_open(), t).clicked() {
                        vue.toggle(ui);
                    }
                }
            });
        },
    );

    if let Some(m) = d.memoire {
        let occupe = d.occupe();
        let corps = vue.show_body_unindented(ui, |ui| memoire::detail(ui, &m, occupe, t));
        if corps.is_some_and(|c| c.inner) {
            voulu = Some(Voulu::Neuf);
        }
    }

    if show_sessions {
        let mut query = ui.data(|x| x.get_temp::<String>(query_id).unwrap_or_default());
        Frame::new()
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                crate::atelier::chercher(
                    ui,
                    &mut query,
                    "sessions-search",
                    l("Filtrer les sessions…", "Filter sessions…"),
                    t,
                );
                ui.data_mut(|x| x.insert_temp(query_id, query.clone()));
            });
        let q = query.trim().to_lowercase();
        let sur = Id::unique("trace-session-erase-confirm");
        let deja = ui.data(|x| x.get_temp::<bool>(sur).unwrap_or(false));
        ScrollArea::vertical()
            .id_salt("sessions-list")
            .auto_shrink(false)
            .show(ui, |ui| {
                Frame::new()
                    .inner_margin(Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = espace::MENU_GAP;
                        let mut any = false;
                        for a in &d.autres {
                            let title = a.mots.lines().next().unwrap_or_default();
                            if !q.is_empty() && !title.to_lowercase().contains(&q) {
                                continue;
                            }
                            any = true;
                            let ici = d.est(a);
                            let (b, rep) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 44.0),
                                Sense::click(),
                            );
                            let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered());
                            let fill = if ici {
                                t.surface
                            } else {
                                t.panneau.lerp_to_gamma(t.survol, vu)
                            };
                            ui.painter().rect_filled(b, espace::RAYON_SM, fill);
                            if ici {
                                ui.painter().rect_stroke(
                                    b,
                                    espace::RAYON_SM,
                                    (1.0, t.filet_fort),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let dot = if ici && d.occupe() {
                                t.vif
                            } else if ici {
                                t.bien
                            } else {
                                t.discret
                            };
                            ui.painter().circle_filled(
                                pos2(b.left() + 12.0, b.center().y),
                                3.5,
                                dot,
                            );
                            let date_str = quand(a.ms);
                            let date_g = ui.painter().layout_job(texte(
                                date_str.as_str(),
                                11.5,
                                440.0,
                                t.discret,
                            ));
                            let title_max = (b.width() - 36.0 - date_g.size().x).max(40.0);
                            let tg = etiquette(
                                ui.painter(),
                                if title.is_empty() {
                                    l("Sans titre", "Untitled")
                                } else {
                                    title
                                },
                                13.0,
                                if ici { 600.0 } else { 500.0 },
                                t.encre,
                                title_max,
                            );
                            ui.painter().galley(
                                pos2(b.left() + 24.0, b.center().y - tg.size().y / 2.0),
                                tg,
                                t.encre,
                            );
                            ui.painter().galley(
                                pos2(
                                    b.right() - 10.0 - date_g.size().x,
                                    b.center().y - date_g.size().y / 2.0,
                                ),
                                date_g,
                                t.discret,
                            );
                            touche(ui, &rep, title, ici, t);
                            if rep.clicked() && !ici {
                                voulu = Some(Voulu::Ouvre(a.fichier.clone()));
                                ui.data_mut(|x| x.insert_temp(tab_id, false));
                            }
                        }
                        if !any {
                            ui.label(phrase(
                                l("Aucune session trouvée.", "No sessions found."),
                                13.0,
                                t.doux,
                            ));
                        }
                        if !d.tours.is_empty() {
                            ui.add_space(espace::U8);
                            let label = if deja {
                                l(
                                    "Oui, effacer la session active",
                                    "Yes, erase active session",
                                )
                            } else {
                                l("Effacer la session active", "Erase active session")
                            };
                            if bouton(ui, label, false, t).clicked() {
                                ui.data_mut(|x| x.insert_temp(sur, !deja));
                                if deja {
                                    voulu = Some(Voulu::Efface);
                                }
                            }
                        }
                    });
            });
        return (voulu, ferme);
    }

    if d.tours.is_empty() {
        Frame::new()
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.label(phrase(
                    l(
                        "Demande un changement ci-dessous. Chaque pas de l’IA s’affiche ici : ce qu’elle lit, ce qu’elle écrit, et à qui elle confie une tâche.",
                        "Ask for a change below. Each step of the AI shows here: what it reads, what it writes, and to whom it hands a task.",
                    ),
                    13.5,
                    t.doux,
                ));
            });
        return (voulu, ferme);
    }
    ScrollArea::vertical()
        .auto_shrink(false)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin {
                    left: 16,
                    right: 14,
                    top: 10,
                    bottom: 16,
                })
                .show(ui, |ui| {
                    for (i, un) in d.tours.iter_mut().enumerate() {
                        if i > 0 {
                            ui.add_space(20.0);
                        }
                        voulu = tour(
                            ui,
                            un,
                            Id::unique(("tour", cle, i)),
                            nom_ia.unwrap_or("L’IA"),
                            attente,
                            t,
                        )
                        .or(voulu.take());
                    }
                    if let Some(mot) = auto {
                        ui.add_space(8.0);
                        brille(ui, mot, t);
                    }
                });
        });
    (voulu, ferme)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_time_is_said_in_minutes_after_one() {
        assert_eq!(
            ["8 s", "2 min 05"],
            [8.2, 125.0]
                .map(super::duree)
                .each_ref()
                .map(String::as_str)
        );
    }
    #[test]
    fn sizes_are_short() {
        assert_eq!(
            ["999", "1,2 k", "45 k", "1,0 M"],
            [999, 1240, 45_100, 1_000_000]
                .map(super::nombre)
                .each_ref()
                .map(String::as_str)
        );
    }
}
