//! The atelier: what was learnt here, and what the program lends. Each thing shows what it is made of.

use crate::mises::Mises;
use crate::moteur::Moteur;
use crate::mouvement::{eveil, glisse};
use crate::projet_pages::{LivePreviewSync, ProjectDetailsAction, ProjectDetailsCard};
use crate::reseau::Reseau;
use crate::son::{forme, Son};
use crate::style::{
    self, bouton, dessin, ecris, espace, etiquette, icone, l, machine, phrase, puce, texte, titre,
    touche, Teintes,
};
use eframe::egui::{
    self, epaint::RectShape, pos2, vec2, Color32, ColorImage, Context, Frame, Margin, Painter,
    Pos2, Rect, ScrollArea, Sense, Stroke, TextEdit, TextureHandle, TextureOptions, Ui,
};
use ms_films::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};

const GENRES: [AtelierKind; 8] = [
    AtelierKind::Composant,
    AtelierKind::Style,
    AtelierKind::Son,
    AtelierKind::Modele,
    AtelierKind::Image,
    AtelierKind::Lecon,
    AtelierKind::Script,
    AtelierKind::Skill,
];
fn genre(k: AtelierKind) -> (&'static str, &'static str) {
    match k {
        AtelierKind::Composant => (icone::COMPOSANT, l("Composants", "Components")),
        AtelierKind::Script => (icone::CODE, l("Scripts", "Scripts")),
        AtelierKind::Skill => (icone::SKILL, l("Méthodes", "Methods")),
        AtelierKind::Son => (icone::SON, l("Sons", "Sounds")),
        AtelierKind::Image => (icone::IMAGE, l("Images", "Pictures")),
        AtelierKind::Style => (icone::STYLE, l("Styles", "Styles")),
        AtelierKind::Lecon => (icone::LECON, l("Leçons", "Lessons")),
        AtelierKind::Modele => (icone::MODELE, l("Modèles de film", "Film models")),
    }
}
fn etat(e: AtelierState) -> &'static str {
    match e {
        AtelierState::Candidat => l("Vu dans un projet", "Seen in a project"),
        AtelierState::Essai => l("À l’essai", "On trial"),
        AtelierState::Valide => l("Sûr", "Trusted"),
        AtelierState::Archive => l("Rangé", "Put away"),
    }
}
/// A part of its note, in the language of the window when the note has it.
fn dit_en<'a>(fr: &'a Option<String>, en: &'a Option<String>) -> Option<&'a str> {
    en.as_deref().filter(|_| style::anglais()).or(fr.as_deref())
}
/// Its name and what it does, in the language of the window.
fn nomme(c: &AtelierCard) -> (&str, &str) {
    let en = style::anglais();
    (
        c.name_en.as_deref().filter(|_| en).unwrap_or(&c.name),
        c.summary_en.as_deref().filter(|_| en).unwrap_or(&c.summary),
    )
}

/// One act of a model of film: from when, until when, and what happens.
#[derive(Debug, PartialEq)]
struct Acte {
    de: f32,
    a: Option<f32>,
    dit: String,
}
/// Read in its note: `1. **0 à 6 s.** An image…`. The last one may only say where it ends.
fn actes(note: &str) -> Vec<Acte> {
    let mut tous: Vec<Acte> = Vec::new();
    for ligne in note.lines() {
        let Some((n, reste)) = ligne.trim_start().split_once(". **") else {
            continue;
        };
        let (true, Some((temps, dit))) = (
            !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()),
            reste.split_once("**"),
        ) else {
            continue;
        };
        let nombres: Vec<f32> = temps
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|m| m.parse().ok())
            .collect();
        let mut dit = dit
            .split(['.', ':'])
            .next()
            .unwrap_or_default()
            .trim()
            .to_owned();
        while let (Some(a), Some(b)) = (dit.find("[["), dit.find("]]")) {
            let mot = dit[a + 2..b.max(a + 2)].replace('-', " ");
            dit.replace_range(a..b + 2, &mot);
        }
        tous.push(match nombres[..] {
            [de, a, ..] => Acte {
                de,
                a: Some(a),
                dit,
            },
            _ => Acte {
                de: tous.last().and_then(|x| x.a).unwrap_or(0.0),
                a: None,
                dit,
            },
        });
    }
    tous
}
/// The part of a file worth showing: what it offers, with the remark just above, not what it imports.
fn coeur(code: &str, lignes: usize) -> String {
    let tout: Vec<&str> = code.lines().collect();
    let offre = tout
        .iter()
        .position(|l| l.starts_with("export "))
        .unwrap_or(0);
    let dit = |l: &str| l.trim_end().ends_with("*/") || l.starts_with("//");
    let debut = if offre > 0 && dit(tout[offre - 1]) {
        tout[..offre]
            .iter()
            .rposition(|l| l.starts_with("/**") || l.starts_with("//"))
            .unwrap_or(offre)
    } else {
        offre
    };
    let fin = (debut + lignes).min(tout.len());
    tout[debut..fin].join("\n")
}
fn couleur(c: Option<&String>) -> Option<Color32> {
    Color32::from_hex(c?).ok()
}

enum Contenu {
    Image(TextureHandle),
    Code(String),
    Onde(Vec<f32>),
    Actes(Vec<Acte>),
    Rien,
}
enum Lu {
    /// The picture, and a small one for the network.
    Image(ColorImage, ColorImage),
    Pret(Contenu),
}
enum Demande {
    Vue(String),
    Contenu(Box<AtelierCard>),
    /// The picture of a film, for the network.
    Affiche(String),
    Detail(String),
}
enum Recu {
    Vue(
        Vec<AtelierCard>,
        HashMap<String, String>,
        Vec<AtelierBond>,
        Option<Vec<String>>,
    ),
    Contenu(String, Lu),
    Detail(Box<AtelierItem>),
}
pub enum Suite {
    /// To say to the AI, for the film on screen.
    Utilise(String),
    /// Opens a project from the details card.
    OuvreProjet(String),
    /// Sends a project to Inspiration/Study from the details card.
    EtudieProjet(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Vue {
    Objets,
    Reseau,
    Mises,
}
pub struct PageAtelier {
    vue: Vue,
    reseau: Reseau,
    mises: Mises,
    bonds: Vec<AtelierBond>,
    demande: Sender<Demande>,
    recu: Receiver<Recu>,
    ffmpeg: PathBuf,
    moteur: Moteur,
    cartes: Option<Vec<AtelierCard>>,
    films: HashMap<String, String>,
    /// What the search found, the closest first.
    trouves: Option<Vec<String>>,
    contenus: HashMap<String, Option<Contenu>>,
    petites: HashMap<String, TextureHandle>,
    genre: Option<AtelierKind>,
    cherche: String,
    choisi: Option<String>,
    detail: Option<Box<AtelierItem>>,
    son: Option<(String, Son)>,
    /// The film pointed at in the network: what it holds stays lit.
    film: Option<String>,
    page_du_haut: bool,
    studio_state: StudioViewState,
    preview_sync: LivePreviewSync,
    project_details: Option<ProjectDetailsCard>,
    show_details: bool,
    active_style_id: Option<String>,
}

fn lis(m: &Moteur, ffmpeg: &std::path::Path, c: &AtelierCard) -> Lu {
    let rien = Lu::Pret(Contenu::Rien);
    if c.kind == AtelierKind::Modele {
        let a = m.atelier.detail(&c.id).map(|d| actes(&d.body));
        return Lu::Pret(match a {
            Ok(a) if a.len() > 1 => Contenu::Actes(a),
            _ => Contenu::Rien,
        });
    }
    let Some(f) = c.show.as_ref().and_then(|s| m.atelier.file(&c.id, s).ok()) else {
        // A component without its picture shows the last film it served in.
        let film = c.films.last().filter(|_| c.kind == AtelierKind::Composant);
        let vue = film.and_then(|f| m.rt.block_on(m.queue.library().picture(f, false)).ok());
        return vue.and_then(|p| lis_deux(&p)).unwrap_or(rien);
    };
    if c.kind == AtelierKind::Son {
        return forme(ffmpeg, &f, 96).map_or(rien, |o| Lu::Pret(Contenu::Onde(o)));
    }
    lis_deux(&f).unwrap_or_else(|| {
        std::fs::read_to_string(&f).map_or(Lu::Pret(Contenu::Rien), |t| {
            Lu::Pret(Contenu::Code(coeur(&t, 16)))
        })
    })
}
fn couleurs_de(i: &image::RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i)
}
fn lis_deux(p: &std::path::Path) -> Option<Lu> {
    let i = image::open(p).ok()?.thumbnail(760, 760);
    let petite = i.thumbnail(150, 150).to_rgba8();
    Some(Lu::Image(couleurs_de(&i.to_rgba8()), couleurs_de(&petite)))
}
pub fn lis_image(p: &std::path::Path) -> Option<ColorImage> {
    let i = image::open(p).ok()?.thumbnail(760, 760).to_rgba8();
    Some(couleurs_de(&i))
}
fn travaille(m: Moteur, demandes: Receiver<Demande>, envoi: Sender<Recu>, ctx: Context) {
    let ffmpeg = m.places().tool("ffmpeg");
    while let Ok(d) = demandes.recv() {
        let r = match d {
            Demande::Vue(cherche) => {
                m.rt.block_on(m.atelier.look());
                let v = m.atelier.view();
                let trouves = (!cherche.is_empty()).then(|| {
                    let t = m.atelier.search(&cherche, None, 40);
                    t.into_iter().map(|f| f.card.id).collect()
                });
                let films = v.films.into_iter().map(|f| (f.id, f.title)).collect();
                Recu::Vue(v.cards, films, v.bonds, trouves)
            }
            Demande::Contenu(c) => {
                let lu = lis(&m, &ffmpeg, &c);
                Recu::Contenu(c.id, lu)
            }
            Demande::Affiche(id) => {
                let vue = m.rt.block_on(m.queue.library().picture(&id, false)).ok();
                let lu = vue.and_then(|p| lis_deux(&p));
                Recu::Contenu(format!("film:{id}"), lu.unwrap_or(Lu::Pret(Contenu::Rien)))
            }
            Demande::Detail(id) => match m.atelier.detail(&id) {
                Ok(d) => Recu::Detail(Box::new(d)),
                Err(_) => continue,
            },
        };
        if envoi.send(r).is_err() {
            return;
        }
        ctx.request_repaint();
    }
}

impl PageAtelier {
    pub fn new(ctx: &Context, moteur: Moteur) -> Self {
        let (demande, demandes) = channel();
        let (envoi, recu) = channel();
        let (m, c) = (moteur.clone(), ctx.clone());
        std::thread::spawn(move || travaille(m, demandes, envoi, c));
        let ffmpeg = moteur.places().tool("ffmpeg");
        let studio_state = moteur.atelier.load_studio_state();
        let vue = match studio_state.active_tab.as_str() {
            "reseau" => Vue::Reseau,
            "mises" => Vue::Mises,
            _ => Vue::Objets,
        };
        let preview_sync = LivePreviewSync::from_studio_state(ffmpeg.clone(), &studio_state);
        let choisi = studio_state.selected_item_id.clone();
        let show_details = studio_state.show_details;
        let active_style_id = studio_state.active_style_id.clone();
        Self {
            vue,
            reseau: Reseau::default(),
            mises: Mises::new(&moteur.places().engine),
            bonds: Vec::new(),
            demande,
            recu,
            ffmpeg,
            moteur,
            cartes: None,
            films: HashMap::new(),
            trouves: None,
            contenus: HashMap::new(),
            petites: HashMap::new(),
            genre: None,
            cherche: String::new(),
            choisi,
            detail: None,
            son: None,
            film: None,
            page_du_haut: false,
            studio_state,
            preview_sync,
            project_details: None,
            show_details,
            active_style_id,
        }
    }
    fn persist_state(&mut self) {
        self.studio_state.active_tab = match self.vue {
            Vue::Objets => "objets",
            Vue::Reseau => "reseau",
            Vue::Mises => "mises",
        }
        .into();
        self.studio_state.selected_item_id = self.choisi.clone();
        self.studio_state.active_style_id = self.active_style_id.clone();
        self.studio_state.preview_mode = self.preview_sync.mode_key().into();
        self.studio_state.show_details = self.show_details;
        if let Some(card) = &self.project_details {
            self.studio_state.selected_project_id = Some(card.id.clone());
        }
        self.studio_state.updated_at_ms = 0;
        let _ = self.moteur.atelier.save_studio_state(&self.studio_state);
    }
    pub fn set_project_details(&mut self, card: Option<ProjectDetailsCard>) {
        self.studio_state.selected_project_id = card.as_ref().map(|c| c.id.clone());
        self.project_details = card;
    }
    pub fn entre(&mut self) {
        let _ = self.demande.send(Demande::Vue(self.cherche.clone()));
    }
    /// `reseau` or `mises`: what a trial asks to see first.
    pub fn nomme(&mut self, vue: &str) {
        self.vue = match vue {
            "reseau" => Vue::Reseau,
            "mises" => Vue::Mises,
            _ => Vue::Objets,
        };
        self.persist_state();
    }
    /// Shows one item, whatever was looked for before.
    pub fn ouvre(&mut self, id: String) {
        (self.vue, self.genre, self.film) = (Vue::Objets, None, None);
        self.cherche.clear();
        self.entre();
        self.choisis(&id);
    }
    pub fn sors(&mut self) {
        self.son = None;
    }
    pub fn pret(&self) -> bool {
        self.cartes.is_some() && self.mises.pret() && self.contenus.values().all(Option::is_some)
    }
    fn recois(&mut self, ctx: &Context) {
        while let Ok(r) = self.recu.try_recv() {
            match r {
                Recu::Vue(c, f, b, t) => {
                    // An item that changed is read again.
                    for n in &c {
                        let ancien = self.cartes.iter().flatten().find(|a| a.id == n.id);
                        if ancien.is_some_and(|a| a.version != n.version || a.show != n.show) {
                            self.contenus.remove(&n.id);
                        }
                    }
                    (self.cartes, self.films, self.bonds, self.trouves) = (Some(c), f, b, t);
                }
                Recu::Contenu(id, lu) => {
                    let c = match lu {
                        Lu::Pret(c) => c,
                        Lu::Image(i, petite) => {
                            let lisse = TextureOptions {
                                mipmap_mode: Some(egui::TextureFilter::Linear),
                                ..TextureOptions::LINEAR
                            };
                            let nom = format!("atelier-petite-{id}");
                            let petite = ctx.load_texture(nom, petite, lisse);
                            self.petites.insert(id.clone(), petite);
                            Contenu::Image(ctx.load_texture(format!("atelier-{id}"), i, lisse))
                        }
                    };
                    self.contenus.insert(id, Some(c));
                }
                Recu::Detail(d) => self.detail = Some(d),
            }
        }
        if self.son.as_ref().is_some_and(|s| s.1.fini()) {
            self.son = None;
        }
    }
    fn choisis(&mut self, id: &str) {
        self.detail = None;
        self.choisi = Some(id.to_owned());
        self.show_details = true;
        self.persist_state();
        let _ = self.demande.send(Demande::Detail(id.to_owned()));
    }
    fn ecoute(&mut self, c: &AtelierCard, ctx: &Context) {
        let joue = self.son.take().is_some_and(|s| s.0 == c.id);
        let fichier = c
            .show
            .as_ref()
            .and_then(|s| self.moteur.atelier.file(&c.id, s).ok());
        if let (false, Some(f)) = (joue, fichier) {
            self.son = Some((c.id.clone(), Son::joue(self.ffmpeg.clone(), f, 0.0, ctx)));
        }
    }

    /// What the thing is made of, in the place given.
    fn montre(&mut self, ui: &mut Ui, r: Rect, c: &AtelierCard, grand: bool, t: &Teintes) {
        let coin = 14.0;
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        if !self.contenus.contains_key(&c.id) {
            self.contenus.insert(c.id.clone(), None);
            let _ = self.demande.send(Demande::Contenu(Box::new(c.clone())));
        }
        let fond = t.surface;
        match self.contenus.get(&c.id).and_then(Option::as_ref) {
            Some(Contenu::Image(v)) => {
                let [l, h] = v.resolution().map(|n| n as f32);
                let (vu, place) = (l / h, r.width() / r.height());
                // It fills its place: what is cut is cut on both sides.
                let part = if vu > place {
                    vec2(place / vu, 1.0)
                } else {
                    vec2(1.0, vu / place)
                };
                let uv = Rect::from_center_size(pos2(0.5, 0.5), part);
                p.add(RectShape::filled(r, coin, Color32::WHITE).with_texture(v.id(), uv));
            }
            _ if c.kind == AtelierKind::Style && couleur(c.colours.get("fond")).is_some() => {
                palette(&p, r, c, grand);
            }
            Some(Contenu::Onde(o)) => {
                p.rect_filled(r, coin, fond);
                let joue = self
                    .son
                    .as_ref()
                    .filter(|s| s.0 == c.id)
                    .map(|s| s.1.entendu());
                let long = if grand { 58.0 } else { 46.0 };
                let b = Rect::from_min_max(
                    pos2(r.left() + long + 18.0, r.top()),
                    pos2(r.right() - 18.0, r.bottom()),
                );
                onde(&p, b, o, joue.is_some(), t);
                let centre = pos2(r.left() + 16.0 + long / 2.0, r.center().y);
                let rond = Rect::from_center_size(centre, vec2(long, long));
                let rep = ui.interact(
                    rond,
                    ui.scope_id().with(("ecoute", &c.id, grand)),
                    Sense::click(),
                );
                let vu = eveil(
                    ui.ctx(),
                    rep.id.with("vu"),
                    rep.hovered() || rep.has_focus(),
                );
                p.circle_filled(centre, long / 2.0 + vu, t.encre);
                let quoi = if joue.is_some() {
                    icone::PAUSE
                } else {
                    icone::LIRE
                };
                dessin(&p, centre, quoi, long * 0.4, t.surface);
                let nom = format!("{} {}", l("Écouter", "Listen to"), nomme(c).0);
                touche(ui, &rep, &nom, joue.is_some(), t);
                if rep.clicked() {
                    let ctx = ui.ctx().clone();
                    self.ecoute(c, &ctx);
                }
                if joue.is_some() {
                    ui.ctx().request_repaint();
                }
            }
            Some(Contenu::Code(code)) => {
                p.rect_filled(r, coin, fond);
                let mut j = machine(code.as_str(), if grand { 11.5 } else { 10.5 }, t.doux);
                j.wrap.max_width = f32::INFINITY;
                let g = p.layout_job(j);
                p.with_clip_rect(r.shrink(6.0).intersect(p.clip_rect()))
                    .galley(r.min + vec2(16.0, 14.0), g, t.doux);
            }
            Some(Contenu::Actes(a)) => {
                p.rect_filled(r, coin, fond);
                temps(&p, r.shrink(16.0), a, grand, t);
            }
            None => {
                p.rect_filled(r, coin, fond);
            }
            Some(Contenu::Rien) => {
                p.rect_filled(r, coin, fond);
                dessin(&p, r.min + vec2(24.0, 26.0), genre(c.kind).0, 18.0, t.doux);
                let taille = if grand { 19.0 } else { 15.0 };
                let mut j = titre(nomme(c).1, taille, t.encre);
                j.wrap.max_width = r.width() - 32.0;
                j.wrap.max_rows = if grand { 6 } else { 4 };
                let g = p.layout_job(j);
                p.galley(
                    pos2(r.left() + 16.0, r.bottom() - 14.0 - g.size().y),
                    g,
                    t.encre,
                );
            }
        }
    }

    fn tuile(&mut self, ui: &mut Ui, c: &AtelierCard, large: f32, t: &Teintes) {
        let preview_h = (large * 0.56).round();
        let meta_h = 74.0;
        let total_h = preview_h + meta_h;
        let (tout, rep) = ui.allocate_exact_size(vec2(large, total_h), Sense::click());
        if !ui.is_rect_visible(tout) {
            return;
        }
        let ici = self.choisi.as_deref() == Some(&c.id);
        let vu = eveil(
            ui.ctx(),
            rep.id.with("vu"),
            ici || rep.hovered() || rep.has_focus(),
        );
        let card_fill = if ici {
            t.eleve
        } else {
            t.surface.lerp_to_gamma(t.survol, vu * 0.7)
        };
        let border = if ici {
            Stroke::new(1.5, t.vif)
        } else {
            Stroke::new(1.0, t.filet.lerp_to_gamma(t.filet_fort, vu))
        };
        ui.painter().rect_filled(tout, espace::RAYON_MD, card_fill);
        ui.painter()
            .rect_stroke(tout, espace::RAYON_MD, border, egui::StrokeKind::Inside);

        let r = Rect::from_min_size(tout.min + vec2(1.0, 1.0), vec2(large - 2.0, preview_h));
        self.montre(ui, r, c, false, t);

        let x = tout.left() + espace::U12;
        let inner_w = (large - espace::U24).max(40.0);
        let (nom, dit) = nomme(c);
        let g = etiquette(ui.painter(), nom, 13.5, 620.0, t.encre, inner_w);
        ui.painter()
            .galley(pos2(x, tout.top() + preview_h + espace::U8), g, t.encre);

        let mut j = texte(dit, 12.0, 440.0, t.doux);
        j.wrap = egui::text::TextWrapping::truncate_at_width(inner_w);
        let g = ui.painter().layout_job(j);
        ui.painter().galley(
            pos2(x, tout.top() + preview_h + espace::U8 + 19.0),
            g,
            t.doux,
        );

        // Footer row: type pill + state indicator + usage count.
        let fy = tout.bottom() - espace::U16;
        let (_, kind_name) = genre(c.kind);
        let kg = ui
            .painter()
            .layout_job(texte(kind_name, 10.5, 560.0, t.doux));
        let pill = Rect::from_min_size(pos2(x, fy - 9.0), vec2(kg.size().x + 12.0, 18.0));
        ui.painter().rect_filled(pill, espace::RAYON_SM, t.creux);
        ui.painter()
            .galley(pill.center() - kg.size() / 2.0, kg, t.doux);

        let dot_color = match c.state {
            AtelierState::Valide => t.bien,
            AtelierState::Essai => t.avert,
            AtelierState::Candidat => t.vif,
            AtelierState::Archive => t.discret,
        };
        let state_label = etat(c.state);
        let sg = ui
            .painter()
            .layout_job(texte(state_label, 10.5, 500.0, t.discret));
        let sx = pill.right() + espace::U8;
        if sx + sg.size().x + 12.0 < tout.right() - 28.0 {
            ui.painter()
                .circle_filled(pos2(sx + 3.0, fy), 3.0, dot_color);
            ui.painter()
                .galley(pos2(sx + 10.0, fy - sg.size().y / 2.0), sg, t.discret);
        }
        let uses = c.films.len();
        if uses > 0 {
            let ug = ui
                .painter()
                .layout_job(texte(format!("{uses}×"), 10.5, 560.0, t.discret));
            ui.painter().galley(
                pos2(
                    tout.right() - espace::U12 - ug.size().x,
                    fy - ug.size().y / 2.0,
                ),
                ug,
                t.discret,
            );
        }

        touche(ui, &rep, nom, ici, t);
        if rep.clicked() {
            self.choisis(&c.id);
        }
    }

    pub fn page(&mut self, ui: &mut Ui, film: bool, t: &Teintes) -> Option<Suite> {
        let ctx = ui.ctx().clone();
        self.recois(&ctx);
        let mut suite = None;
        let la = glisse(
            &ctx,
            ui.scope_id().with("detail"),
            f32::from(u8::from(if self.vue == Vue::Mises {
                self.mises.choisi.is_some()
            } else {
                self.choisi.is_some()
            })),
            0.36,
        );
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.choisi = None;
            self.mises.choisi = None;
            self.show_details = false;
            self.persist_state();
        }
        if la > 0.005 {
            egui::Panel::right("piece")
                .exact_size(400.0 * la)
                .resizable(false)
                .show_separator_line(false)
                .frame(Frame::new().fill(t.panneau).stroke((1.0, t.filet)))
                .show(ui, |ui| {
                    let r = ui.max_rect();
                    ui.set_clip_rect(r.intersect(ui.clip_rect()));
                    let entier = Rect::from_min_size(r.min, vec2(400.0, r.height()));
                    ui.scope_builder(
                        egui::UiBuilder::new().max_rect(entier.shrink2(vec2(20.0, 0.0))),
                        |ui| {
                            suite = if self.vue == Vue::Mises {
                                self.mises.piece(ui, film, t)
                            } else {
                                self.piece(ui, film, t)
                            }
                        },
                    );
                });
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(t.page).inner_margin(Margin {
                left: 44,
                right: 24,
                top: 14,
                bottom: 0,
            }))
            .show(ui, |ui| {
                self.tete(ui, t);
                match self.vue {
                    Vue::Reseau => self.toile(ui, t),
                    _ => self.galerie(ui, t),
                }
            });
        suite
    }

    /// The title, the three ways to look, and the search.
    fn tete(&mut self, ui: &mut Ui, t: &Teintes) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 80.0), Sense::hover());
        let g = ecris(
            ui.painter(),
            pos2(r.left(), r.top() + 40.0),
            titre(l("Atelier", "Atelier"), 32.0, t.encre),
        );
        let champ = Rect::from_min_max(
            pos2((r.right() - 270.0).max(g.right() + 380.0), r.top() + 21.0),
            pos2(r.right() - 24.0, r.top() + 59.0),
        );
        let vues = Rect::from_min_max(
            pos2(g.right() + 24.0, r.top() + 24.0),
            pos2(champ.left(), r.top() + 58.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(vues), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (v, quoi, nom) in [
                    (Vue::Objets, icone::ATELIER, l("Objets", "Items")),
                    (Vue::Reseau, icone::RESEAU, l("Réseau", "Network")),
                    (Vue::Mises, icone::MISE, l("Mises en page", "Layouts")),
                ] {
                    if puce(ui, quoi, nom, self.vue == v, t).clicked() && self.vue != v {
                        self.vue = v;
                        self.page_du_haut = true;
                        self.persist_state();
                    }
                }
            });
        });
        // Beside the title: it takes no room of its own under it.
        let mut coin = ui.new_child(egui::UiBuilder::new().max_rect(champ));
        let aide = l("Chercher dans l’atelier", "Search the atelier");
        if chercher(&mut coin, &mut self.cherche, "atelier-cherche", aide, t) {
            self.page_du_haut = true;
            self.entre();
        }
    }
    fn toile(&mut self, ui: &mut Ui, t: &Teintes) {
        let Some(cartes) = self.cartes.take() else {
            ui.label(phrase(
                l("Je lis l’atelier.", "Reading the atelier."),
                14.0,
                t.doux,
            ));
            return;
        };
        self.reseau.suit(&cartes, &self.films, &self.bonds, |c| {
            let rang = GENRES.iter().position(|k| *k == c.kind).unwrap_or(0);
            (genre(c.kind).0, nomme(c).0.to_owned(), rang)
        });
        for c in &cartes {
            if !self.contenus.contains_key(&c.id) && c.state != AtelierState::Archive {
                self.contenus.insert(c.id.clone(), None);
                let _ = self.demande.send(Demande::Contenu(Box::new(c.clone())));
            }
        }
        for f in self.films.keys() {
            let id = format!("film:{f}");
            self.contenus.entry(id).or_insert_with(|| {
                let _ = self.demande.send(Demande::Affiche(f.clone()));
                None
            });
        }
        let garde = self
            .trouves
            .as_ref()
            .map(|l| l.iter().cloned().collect::<std::collections::HashSet<_>>());
        let image = |id: &str| self.petites.get(id).cloned();
        let ici = self.film.as_deref().or(self.choisi.as_deref());
        let dit = self.reseau.montre(ui, garde.as_ref(), ici, image, t);
        self.reseau.commandes(ui, t);
        match dit {
            Some(Some(id)) if id.starts_with("film:") => {
                self.film = (self.film.as_ref() != Some(&id)).then_some(id);
                self.choisi = None;
            }
            Some(Some(id)) => {
                self.film = None;
                self.choisis(&id);
            }
            Some(None) => (self.choisi, self.film) = (None, None),
            None => {}
        }
        self.cartes = Some(cartes);
    }

    fn galerie(&mut self, ui: &mut Ui, t: &Teintes) {
        let mut defile = ScrollArea::vertical().auto_shrink(false);
        if std::mem::take(&mut self.page_du_haut) {
            defile = defile.vertical_scroll_offset(0.0);
        }
        defile.show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if self.vue == Vue::Mises {
                self.mises.galerie(ui, &self.cherche, t);
                return;
            }
            let cartes = self.cartes.take().unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                if puce(ui, "", l("Tout", "All"), self.genre.is_none(), t).clicked() {
                    self.genre = None;
                }
                for k in GENRES {
                    if !cartes.iter().any(|c| c.kind == k) {
                        continue;
                    }
                    let (i, nom) = genre(k);
                    if puce(ui, i, nom, self.genre == Some(k), t).clicked() {
                        self.genre = (self.genre != Some(k)).then_some(k);
                    }
                }
            });
            ui.add_space(18.0);
            let garde = |c: &&AtelierCard| {
                self.genre.is_none_or(|g| g == c.kind) && c.state != AtelierState::Archive
            };
            let mut groupes: Vec<(String, Option<&str>, Vec<AtelierCard>)> = Vec::new();
            if let Some(ids) = &self.trouves {
                let l1: Vec<AtelierCard> = ids
                    .iter()
                    .filter_map(|i| cartes.iter().find(|c| c.id == *i))
                    .filter(garde)
                    .cloned()
                    .collect();
                let nom = if l1.is_empty() {
                    l("Rien de proche ici.", "Nothing close here.")
                } else {
                    l("Le plus proche d’abord", "The closest first")
                };
                groupes.push((nom.into(), None, l1));
            } else {
                let mut miens: Vec<AtelierCard> =
                    cartes.iter().filter(garde).filter(|c| !c.given).cloned().collect();
                miens.sort_by(|a, b| b.life.total_cmp(&a.life));
                let vide = (miens.is_empty() && self.cartes.is_some()).then(|| {
                    l(
                        "Vide pour l’instant. Chaque film y laisse ce qui a servi : une scène, une leçon, un son.",
                        "Empty for now. Each film leaves here what was useful: a scene, a lesson, a sound.",
                    )
                });
                groupes.push((l("Ta mémoire", "Your memory").into(), vide, miens));
                for k in GENRES {
                    let l1: Vec<AtelierCard> = cartes
                        .iter()
                        .filter(garde)
                        .filter(|c| c.given && c.kind == k)
                        .cloned()
                        .collect();
                    if !l1.is_empty() {
                        let nom = match k {
                            AtelierKind::Composant => l("Prêté par Motion Studio : composants", "Lent by Motion Studio: components").to_owned(),
                            _ => genre(k).1.to_owned(),
                        };
                        groupes.push((nom, None, l1));
                    }
                }
            }
            let vide = 22.0;
            let large = ui.available_width() - 24.0;
            let colonnes = ((large + vide) / (236.0 + vide)).floor().max(1.0);
            let un = (large - vide * (colonnes - 1.0)) / colonnes;
            for (nom, dit, liste) in groupes {
                ui.label(titre(nom, 17.0, t.encre));
                ui.add_space(if dit.is_some() { 4.0 } else { 12.0 });
                if let Some(d) = dit {
                    ui.label(phrase(d, 14.0, t.doux));
                }
                for rang in liste.chunks(colonnes as usize) {
                    ui.horizontal(|ui| {
                        for (i, c) in rang.iter().enumerate() {
                            if i > 0 {
                                ui.add_space(vide);
                            }
                            self.tuile(ui, c, un, t);
                        }
                    });
                    ui.add_space(12.0);
                }
                ui.add_space(24.0);
            }
            if self.contenus.is_empty() && cartes.is_empty() {
                ui.label(phrase(l("Je lis l’atelier.", "Reading the atelier."), 14.0, t.doux));
            } else {
                self.cartes = Some(cartes);
            }
        });
    }

    /// One thing, in large: what it is, when to use it, and what was seen of it.
    fn piece(&mut self, ui: &mut Ui, film: bool, t: &Teintes) -> Option<Suite> {
        let mut suite = None;
        let id = self.choisi.clone()?;
        let c = self.cartes.iter().flatten().find(|c| c.id == id)?.clone();
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let (i, nom) = genre(c.kind);
            let (r, _) = ui.allocate_exact_size(vec2(26.0, 36.0), Sense::hover());
            dessin(ui.painter(), r.center(), i, 17.0, t.doux);
            ui.label(texte(
                format!("{nom}, {}", etat(c.state).to_lowercase()),
                13.0,
                520.0,
                t.doux,
            ));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if style::bouton_icone(
                    ui,
                    icone::FERMER,
                    l("Fermer (Échap)", "Close (Esc)"),
                    false,
                    t,
                )
                .clicked()
                {
                    self.choisi = None;
                }
            });
        });
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let large = ui.available_width() - 6.0;
            let haut = if c.kind == AtelierKind::Son {
                112.0
            } else {
                large * 0.6
            };
            let (r, _) = ui.allocate_exact_size(vec2(large, haut), Sense::hover());
            self.montre(ui, r, &c, true, t);
            ui.add_space(espace::U8);
            if self.preview_sync.show_controls(ui, t) {
                self.persist_state();
            }
            if let Some(card) = &self.project_details {
                ui.add_space(espace::U8);
                match card.show(ui, t) {
                    Some(ProjectDetailsAction::Open { path, .. }) => {
                        suite = Some(Suite::OuvreProjet(path));
                    }
                    Some(ProjectDetailsAction::Study { path, .. }) => {
                        suite = Some(Suite::EtudieProjet(path));
                    }
                    Some(ProjectDetailsAction::OpenFolder { path }) => ouvre_dossier(&path),
                    None => {}
                }
            }
            ui.add_space(14.0);
            let (nom, dit) = nomme(&c);
            ui.label(titre(nom, 22.0, t.encre));
            ui.add_space(espace::U4);
            // Copyable ID pill.
            ui.horizontal(|ui| {
                if puce(ui, icone::COPIER, &c.id, false, t)
                    .on_hover_text(l("Copier l’identifiant", "Copy ID"))
                    .clicked()
                {
                    ui.ctx().copy_text(c.id.clone());
                }
            });
            ui.add_space(espace::U8);
            ui.label(phrase(dit, 13.5, t.doux));
            ui.add_space(espace::U12);
            ui.horizontal(|ui| {
                ui.add_enabled_ui(film, |ui| {
                    let b = bouton(
                        ui,
                        l("L’utiliser dans ce film", "Use it in this film"),
                        true,
                        t,
                    )
                    .on_disabled_hover_text(l("Ouvre d’abord un film.", "Open a film first."));
                    if b.clicked() {
                        suite = Some(Suite::Utilise(if style::anglais() {
                            format!("Use “{nom}” ({}) from the atelier: ", c.id)
                        } else {
                            format!("Utilise « {nom} » ({}) de l’atelier : ", c.id)
                        }));
                    }
                });
                let dossier = self
                    .detail
                    .as_ref()
                    .filter(|d| d.card.id == c.id)
                    .map(|d| d.path.clone());
                if puce(ui, icone::DOSSIER, l("Son dossier", "Its folder"), false, t).clicked() {
                    if let Some(d) = dossier {
                        ouvre_dossier(&d);
                    }
                }
            });
            ui.add_space(espace::U16);
            let (sep, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter()
                .hline(sep.x_range(), sep.center().y, (1.0, t.filet));
            ui.add_space(espace::U12);
            if c.kind == AtelierKind::Style {
                couleurs(ui, &c, t);
            }
            let parties = [
                (
                    l("Quand s’en servir", "When to use it"),
                    dit_en(&c.conditions, &c.conditions_en),
                ),
                (
                    l("Ce qu’il ne sait pas faire", "What it cannot do"),
                    dit_en(&c.limits, &c.limits_en),
                ),
                (
                    l("Ce qui a été vu", "What was seen"),
                    dit_en(&c.proof, &c.proof_en),
                ),
                (l("Licence", "Licence"), c.licence.as_deref()),
            ];
            for (nom, dit) in parties {
                if let Some(d) = dit.filter(|d| !d.is_empty()) {
                    ui.label(texte(nom, 13.0, 640.0, t.encre));
                    ui.label(phrase(d, 13.5, t.doux));
                    ui.add_space(10.0);
                }
            }
            let films: Vec<&str> = c
                .films
                .iter()
                .filter_map(|f| self.films.get(f))
                .map(String::as_str)
                .collect();
            if !films.is_empty() {
                ui.label(texte(l("A servi dans", "Served in"), 13.0, 640.0, t.encre));
                ui.label(phrase(films.join(", "), 13.5, t.doux));
                ui.add_space(10.0);
            }
            let regles = self
                .detail
                .as_ref()
                .filter(|d| d.card.id == c.id)
                .and_then(|d| d.settings.as_ref()?.as_object().cloned());
            if let Some(regles) = regles {
                ui.label(texte(
                    l("Ce qui se règle", "What can be set"),
                    13.0,
                    640.0,
                    t.encre,
                ));
                ui.add_space(4.0);
                for (nom, v) in &regles {
                    let mut j = machine(nom.as_str(), 12.5, t.encre);
                    // Their use is written in French only: in English, their kind is said.
                    let dit = v["role"]
                        .as_str()
                        .filter(|_| !style::anglais())
                        .unwrap_or_else(|| sorte(v["type"].as_str().unwrap_or_default()));
                    let suite = phrase(format!("   {dit}"), 12.5, t.doux);
                    j.append(&suite.text, 0.0, suite.sections[0].format.clone());
                    ui.label(j);
                }
            }
            ui.add_space(30.0);
        });
        suite
    }
}

/// Opens a folder in the program of the computer.
pub fn ouvre_dossier(d: &str) {
    let nom = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(nom).arg(d).spawn();
}

/// True when the words have changed.
pub fn chercher(ui: &mut Ui, mots: &mut String, id: &str, aide: &str, t: &Teintes) -> bool {
    let mut change = false;
    Frame::new()
        .fill(t.surface)
        .corner_radius(19.0)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                dessin(ui.painter(), r.center(), icone::CHERCHER, 15.0, t.doux);
                ui.add_space(6.0);
                let champ = TextEdit::singleline(mots)
                    .id(egui::Id::unique(id))
                    .frame(Frame::new())
                    .background_color(Color32::TRANSPARENT)
                    .margin(Margin::symmetric(6, 1))
                    .hint_text(texte(aide, 13.5, 430.0, t.doux))
                    .desired_width(ui.available_width());
                change = ui.add(champ).changed();
            });
        });
    change
}

fn sorte(nom: &str) -> &str {
    let (fr, en) = match nom {
        "nombre" => (nom, "number"),
        "couleur" => (nom, "colour"),
        "seconde" => (nom, "second"),
        "texte" => (nom, "text"),
        "liste" => (nom, "list"),
        "objet" => ("groupe", "group"),
        "choix" => (nom, "choice"),
        "element" => ("composant", "component"),
        "libre" => (nom, "free"),
        "video" => ("vidéo", "video"),
        "oui-non" => ("oui ou non", "yes or no"),
        _ => (nom, nom),
    };
    l(fr, en)
}

/// The five colours at work, as a film uses them.
fn palette(p: &Painter, r: Rect, c: &AtelierCard, grand: bool) {
    let de = |n: &str| couleur(c.colours.get(n));
    let fond = de("fond").unwrap_or(Color32::WHITE);
    let encre = de("texte").unwrap_or(Color32::BLACK);
    let plan = de("plan").unwrap_or(fond);
    p.rect_filled(r, 14.0, fond);
    let p = &p.with_clip_rect(r.shrink(0.5).intersect(p.clip_rect()));
    let u = r.width();
    // The large round leaves the frame: the corners stay those of the ground.
    p.circle_filled(
        pos2(r.right() - u * 0.16, r.bottom() - u * 0.02),
        u * 0.3,
        plan,
    );
    p.circle_filled(
        pos2(r.right() - u * 0.24, r.bottom() - u * 0.2),
        u * 0.085,
        de("accent").unwrap_or(encre),
    );
    let taille = if grand { 74.0 } else { 50.0 };
    ecris(
        p,
        r.min + vec2(u * 0.075, u * 0.18),
        titre("Aa", taille, encre),
    );
    ecris(
        p,
        pos2(r.left() + u * 0.08, r.bottom() - u * 0.09),
        texte(
            l("Un titre, puis sa phrase", "A title, then its line"),
            if grand { 14.0 } else { 12.0 },
            520.0,
            de("second").unwrap_or(encre),
        ),
    );
}
fn couleurs(ui: &mut Ui, c: &AtelierCard, t: &Teintes) {
    ui.horizontal_wrapped(|ui| {
        for (role, valeur) in &c.colours {
            let Some(teinte) = couleur(Some(valeur)) else {
                continue;
            };
            let (r, rep) = ui.allocate_exact_size(vec2(112.0, 40.0), Sense::click());
            let vu = eveil(
                ui.ctx(),
                rep.id.with("vu"),
                rep.hovered() || rep.has_focus(),
            );
            let centre = pos2(r.left() + 15.0, r.center().y);
            ui.painter().circle_filled(centre, 13.0 + vu, teinte);
            ui.painter()
                .circle_stroke(centre, 13.0 + vu, (1.0, t.filet));
            ecris(
                ui.painter(),
                pos2(r.left() + 36.0, r.center().y - 8.0),
                texte(role.as_str(), 12.5, 600.0, t.encre),
            );
            ecris(
                ui.painter(),
                pos2(r.left() + 36.0, r.center().y + 8.0),
                texte(valeur.as_str(), 12.0, 450.0, t.doux),
            );
            touche(
                ui,
                &rep,
                &format!("{} {valeur}", l("Copier", "Copy")),
                false,
                t,
            );
            if rep.clicked() {
                ui.ctx().copy_text(valeur.clone());
            }
            rep.on_hover_text(l("Copier la couleur", "Copy the colour"));
        }
    });
    ui.add_space(12.0);
}
fn onde(p: &Painter, r: Rect, h: &[f32], joue: bool, t: &Teintes) {
    let n = ((r.width() / 5.0) as usize).clamp(1, h.len());
    let pas = r.width() / n as f32;
    for i in 0..n {
        let v = h[i * h.len() / n];
        let c = pos2(r.left() + (i as f32 + 0.5) * pas, r.center().y);
        let b = Rect::from_center_size(c, vec2(pas * 0.55, (v * r.height() * 0.62).max(3.0)));
        let teinte = if joue {
            t.encre
        } else {
            t.encre.gamma_multiply(0.62)
        };
        p.rect_filled(b, pas * 0.28, teinte);
    }
}
/// A film as a shape in time: each act has its real part of it, and the last ones weigh more.
fn temps(p: &Painter, r: Rect, a: &[Acte], grand: bool, t: &Teintes) {
    let fin = a.iter().filter_map(|x| x.a).fold(1.0, f32::max);
    let poids: Vec<f32> = a
        .iter()
        .map(|x| (x.a.unwrap_or(fin * 1.12) - x.de).max(fin * 0.09))
        .collect();
    let (vide, somme) = (5.0, poids.iter().sum::<f32>());
    let large = r.width() - vide * (a.len() - 1) as f32;
    let mut x = r.left();
    for (i, acte) in a.iter().enumerate() {
        let l1 = large * poids[i] / somme;
        let part = (i as f32 + 0.6) / a.len() as f32;
        let h = (r.height() - 22.0) * (0.34 + 0.6 * (part * std::f32::consts::PI).sin());
        let b = Rect::from_min_max(
            Pos2::new(x, r.bottom() - 20.0 - h),
            pos2(x + l1, r.bottom() - 20.0),
        );
        let force = 0.28 + 0.62 * (i + 1) as f32 / a.len() as f32;
        p.rect_filled(b, 5.0, t.surface.lerp_to_gamma(t.encre, force));
        let place = p.with_clip_rect(b.expand2(vec2(0.0, 24.0)).intersect(p.clip_rect()));
        ecris(
            &place,
            pos2(x, r.bottom() - 8.0),
            texte(format!("{} s", acte.de), 11.0, 480.0, t.doux),
        );
        if grand && l1 > 44.0 {
            let mut j = texte(
                acte.dit.as_str(),
                11.5,
                520.0,
                if force > 0.55 { t.surface } else { t.encre },
            );
            j.wrap.max_width = l1 - 14.0;
            j.wrap.max_rows = ((h - 12.0) / 15.0).max(1.0) as usize;
            let g = place.layout_job(j);
            place.galley(b.min + vec2(7.0, 7.0), g, t.encre);
        }
        x += l1 + vide;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_acts_of_a_model_are_read_in_its_note() {
        let a = actes("1. **0 à 6 s.** Une image étrange. La voix.\n2. **6 to 15 s.** The question: [[mots-portes]].\n4. **Fin.** Le début revient, et change.\n- **Non.** rien");
        assert_eq!(a.len(), 3);
        assert_eq!(
            (a[0].de, a[0].a, a[0].dit.as_str()),
            (0.0, Some(6.0), "Une image étrange")
        );
        assert_eq!((a[1].a, a[1].dit.as_str()), (Some(15.0), "The question"));
        assert_eq!((a[2].de, a[2].a), (15.0, None));
    }
    #[test]
    fn a_file_shows_what_it_offers() {
        let code = "import a from 'a';\n\nconst x = 1;\n/** Goes up. */\nexport const up = 1;\nexport const down = 2;";
        assert_eq!(coeur(code, 2), "/** Goes up. */\nexport const up = 1;");
        assert_eq!(coeur("const x = 1;", 3), "const x = 1;");
        assert_eq!(coeur("", 3), "");
    }
}
