//! The first page: the films of the person, each one a glass folder.

use crate::moteur::Moteur;
use crate::mouvement::est_calme;
use crate::style::{self, bouton, ecris, l, miroite, phrase, texte, titre, Teintes};
use crate::verre::{self, Dossier, Vue, VueLue};
use eframe::egui::{self, pos2, vec2, Context, Mesh, Rect, ScrollArea, Sense, Ui};
use ms_core::dis;
use ms_films::source::{Script, FILM};
use ms_films::{pictures::drawn, CreateFilm, RenderStatus};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

/// The ground of the folder, and what stands in it.
const VUES: usize = 4;
/// The field Ctrl F goes to.
pub const CHERCHE: &str = "films-cherche";
pub const VIDEOS: [&str; 6] = ["mp4", "mov", "mkv", "webm", "m4v", "avi"];

#[derive(Clone)]
pub struct Fiche {
    id: String,
    pub titre: String,
    pub fichier: PathBuf,
    dessous: String,
}
enum Demande {
    Liste,
    Vues(String),
    Cree(CreateFilm),
}
enum Recu {
    Liste(Result<Vec<Fiche>, String>),
    Vues(String, Vec<VueLue>),
    Cree(Result<Fiche, String>),
    Prete(Result<Fiche, String>),
}
pub enum Suite {
    Ouvre(Fiche),
    /// The project was just made for this idea.
    Commence(Fiche, String),
    /// A video of the person, cut and ready for its drawings.
    Montee(Fiche),
    /// Steps of the guide: choose an AI, write the idea, learn from a video.
    Modeles,
    Ecrire,
    Inspiration,
}

/// One step of the guide, as the first screen of an editor: a number, what to do, and the button that does it.
fn etape(
    ui: &mut Ui,
    n: usize,
    fait: bool,
    nom: &str,
    dit: &str,
    bouton_nom: &str,
    t: &Teintes,
) -> bool {
    let large = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(large, 64.0), Sense::hover());
    let rond = pos2(r.left() + 22.0, r.center().y);
    if fait {
        ui.painter()
            .circle_filled(rond, 13.0, t.bien.gamma_multiply(0.2));
        style::dessin(ui.painter(), rond, style::icone::FAIT, 15.0, t.bien);
    } else {
        ui.painter().circle_stroke(rond, 13.0, (1.5, t.filet));
        style::ecris_au_centre(
            ui.painter(),
            rond,
            texte(n.to_string(), 13.0, 620.0, t.encre),
        );
    }
    let encre = if fait { t.doux } else { t.encre };
    ecris(
        ui.painter(),
        pos2(r.left() + 50.0, r.center().y - 10.0),
        texte(nom, 15.0, 620.0, encre),
    );
    ecris(
        ui.painter(),
        pos2(r.left() + 50.0, r.center().y + 11.0),
        texte(dit, 13.0, 450.0, t.doux),
    );
    if bouton_nom.is_empty() || fait {
        return false;
    }
    let place = Rect::from_min_max(
        pos2(r.right() - 240.0, r.top()),
        pos2(r.right() - 14.0, r.bottom()),
    );
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(place)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
        |ui| bouton(ui, bouton_nom, n == 1 || !fait, t).clicked(),
    )
    .inner
}

/// A way to start, drawn as a large tile: the first screen of a video editor offers the same three.
fn depart(ui: &mut Ui, large: f32, quoi: &str, nom: &str, dit: &str, t: &Teintes) -> bool {
    let (r, rep) = ui.allocate_exact_size(vec2(large, 112.0), Sense::click());
    let vu = crate::mouvement::eveil(
        ui.ctx(),
        rep.id.with("vu"),
        rep.hovered() || rep.has_focus(),
    );
    ui.painter()
        .rect_filled(r, 16.0, t.surface.lerp_to_gamma(t.creux, vu));
    ui.painter()
        .rect_stroke(r, 16.0, (1.0, t.filet), egui::StrokeKind::Inside);
    let coin = pos2(r.left() + 34.0, r.top() + 34.0);
    ui.painter().rect_filled(
        Rect::from_center_size(coin, vec2(36.0, 36.0)),
        10.0,
        t.creux.lerp_to_gamma(t.filet, vu),
    );
    style::dessin(ui.painter(), coin, quoi, 18.0, t.encre);
    ecris(
        ui.painter(),
        pos2(r.left() + 18.0, r.top() + 72.0),
        texte(nom, 15.0, 620.0, t.encre),
    );
    let g = ui.painter().layout_job({
        let mut j = phrase(dit, 12.5, t.doux);
        j.wrap.max_width = large - 36.0;
        j.wrap.max_rows = 1;
        j
    });
    ui.painter()
        .galley(pos2(r.left() + 18.0, r.top() + 84.0), g, t.doux);
    style::touche(ui, &rep, nom, false, t);
    rep.clicked()
}
pub struct Accueil {
    demande: Sender<Demande>,
    recu: Receiver<Recu>,
    fiches: Option<Result<Vec<Fiche>, String>>,
    vues: HashMap<String, Option<Vec<Vue>>>,
    /// The folder that opens, and since when.
    ouvre: Option<(usize, f64)>,
    idee: Option<String>,
    /// The video being prepared, and since when.
    prepare: Option<(String, f64)>,
    moteur: Moteur,
    envoi: Sender<Recu>,
    pub faute: Option<String>,
    cherche: String,
    pub capture: crate::capture_ui::CaptureUi,
}

/// Some of them, far apart: the start of a film alone does not tell it.
fn etale<T: Clone>(tous: &[T], n: usize) -> Vec<T> {
    let n = n.min(tous.len());
    (0..n)
        .map(|i| tous[(i * 2 + 1) * tous.len() / (2 * n)].clone())
        .collect()
}
/// Those that show the most, the richest first. A nearly black picture makes a light file: nothing is read to know it.
fn parlantes(tous: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut l: Vec<(u64, PathBuf)> = tous
        .into_iter()
        .map(|p| (p.metadata().map_or(0, |m| m.len()), p))
        .collect();
    l.sort_by_key(|p| std::cmp::Reverse(p.0));
    l.into_iter().take(VUES).map(|p| p.1).collect()
}
fn duree(s: f64) -> String {
    let s = s.round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn fiche(e: &ms_films::library::Entry) -> Fiche {
    let fichier = e.dir.join(FILM);
    let v = Script::open(&fichier).map(|s| s.film).unwrap_or_default();
    let plans = v["scenes"]
        .as_array()
        .map_or(0, Vec::len)
        .max(e.film.scene_count);
    let dit: f64 = v["scenes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s["durationSec"].as_f64())
        .sum();
    let mut mots = Vec::new();
    if let Some(s) = e.film.duration_sec.or((dit > 0.0).then_some(dit)) {
        mots.push(duree(s));
    }
    mots.push(match plans {
        0 => l("pas encore de plan", "no scene yet").into(),
        1 => l("1 plan", "1 scene").into(),
        n => dis!("{n} plans", "{n} scenes"),
    });
    Fiche {
        id: e.film.id.clone(),
        titre: e.film.title.clone(),
        fichier,
        dessous: mots.join(", "),
    }
}

fn travaille(m: Moteur, demandes: Receiver<Demande>, envoi: Sender<Recu>, ctx: Context) {
    let (rt, films) = (&m.rt, m.queue.library());
    let liste = || -> Result<Vec<ms_films::library::Entry>, String> {
        rt.block_on(async {
            let mut l = Vec::new();
            for f in films.list().await.map_err(|e| e.to_string())? {
                l.push(films.entry(&f.id).await.map_err(|e| e.to_string())?);
            }
            Ok(l)
        })
    };
    while let Ok(d) = demandes.recv() {
        let r = match d {
            Demande::Liste => Recu::Liste(liste().map(|l| l.iter().map(fiche).collect())),
            Demande::Vues(id) => {
                let dossier = rt
                    .block_on(films.entry(&id))
                    .map(|e| e.dir)
                    .unwrap_or_default();
                let mut choix = parlantes(
                    etale(&drawn(&dossier), 3 * VUES)
                        .into_iter()
                        .map(|d| d.1)
                        .collect(),
                );
                if choix.is_empty() {
                    choix.extend(rt.block_on(films.picture(&id, false)).ok());
                }
                Recu::Vues(id, choix.iter().filter_map(|p| verre::lis(p)).collect())
            }
            Demande::Cree(quoi) => {
                let fait = films.create(&quoi).map_err(|e| e.to_string());
                Recu::Cree(fait.map(|c| Fiche {
                    id: c.id,
                    titre: quoi.title,
                    fichier: Path::new(&c.path).join(FILM),
                    dessous: String::new(),
                }))
            }
        };
        if envoi.send(r).is_err() {
            return;
        }
        ctx.request_repaint();
    }
}

fn prepare(m: &Moteur, video: &Path) -> Result<Fiche, String> {
    let dit = |e: ms_core::CoreError| e.to_string();
    let titre = video
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let idee = l("Une vidéo de moi, à monter.", "A video of me, to edit.");
    let cree = m
        .queue
        .library()
        .create(&CreateFilm {
            title: titre.clone(),
            idea: Some(idee.into()),
        })
        .map_err(dit)?;
    for id in ["presenter", "subtitles"] {
        m.rt.block_on(m.atelier.take(id, &cree.id)).map_err(dit)?;
    }
    let (places, dossier) = (m.places(), Path::new(&cree.path));
    let mut c = crate::son::outil(&places.tool("node"));
    c.args(["--experimental-strip-types", "--no-warnings"])
        .arg(places.engine.join("scripts/prepare-video.mjs"))
        .arg("--video")
        .arg(video)
        .arg("--project")
        .arg(dossier)
        .args(["--titre", &titre]);
    let parole = places.data.join("parole");
    if parole.join("chemin.json").is_file() {
        c.arg("--parole").arg(parole);
    }
    let fin = c
        .stderr(std::process::Stdio::piped())
        .output()
        .map_err(|e| e.to_string())?;
    if !fin.status.success() {
        let mots = String::from_utf8_lossy(&fin.stderr);
        return Err(mots
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("?")
            .to_owned());
    }
    let dit: serde_json::Value = serde_json::from_slice(&fin.stdout).unwrap_or_default();
    // One picture of each part, where the window looks for the drawn scenes: the person sees themselves at once.
    let vues = dossier.join("tmp/apercu");
    let _ = std::fs::create_dir_all(&vues);
    for (i, p) in dit["passages"].as_array().into_iter().flatten().enumerate() {
        let id = p["id"].as_str().unwrap_or_default();
        let _ = crate::son::outil(&places.tool("ffmpeg"))
            .args(["-v", "quiet", "-y", "-ss", "0.8", "-i"])
            .arg(dossier.join(format!("medias/{id}.mp4")))
            .args(["-frames:v", "1", "-vf", "scale=-2:720"])
            .arg(vues.join(format!("scene-{:02}-{id}.png", i + 1)))
            .status();
    }
    Ok(Fiche {
        id: cree.id,
        titre,
        fichier: dossier.join(FILM),
        dessous: String::new(),
    })
}

/// The first words of an idea name its project; the AI finds a better title later.
fn nom_de(idee: &str) -> String {
    let mots: Vec<&str> = idee.split_whitespace().take(6).collect();
    let nom: String = mots.join(" ").chars().take(48).collect();
    nom.trim_end_matches([',', '.', ':', ';', '!', '?', ' '])
        .to_owned()
}

impl Accueil {
    pub fn new(ctx: &Context, moteur: Moteur) -> Self {
        let (demande, demandes) = channel();
        let (envoi, recu) = channel();
        let (m, e, c) = (moteur.clone(), envoi.clone(), ctx.clone());
        std::thread::spawn(move || travaille(m, demandes, e, c));
        let places = moteur.places();
        let capture = crate::capture_ui::CaptureUi::new(
            places.data.clone(),
            places.workspace.clone(),
            places.tool("ffmpeg"),
        );
        let a = Self {
            demande,
            recu,
            fiches: None,
            vues: HashMap::new(),
            ouvre: None,
            idee: None,
            prepare: None,
            moteur,
            envoi,
            faute: None,
            cherche: String::new(),
            capture,
        };
        a.relis();
        a
    }
    pub fn relis(&self) {
        let _ = self.demande.send(Demande::Liste);
    }
    /// Cuts the silences out of a video of the person, and writes the first film around it. No AI is needed for this.
    pub fn monte(&mut self, video: PathBuf, ctx: &Context) {
        if self.prepare.is_some() {
            return;
        }
        let nom = video.file_stem().unwrap_or_default().to_string_lossy();
        self.prepare = Some((nom.into_owned(), ctx.input(|i| i.time)));
        self.faute = None;
        let (m, envoi, ctx) = (self.moteur.clone(), self.envoi.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = envoi.send(Recu::Prete(prepare(&m, &video)));
            ctx.request_repaint();
        });
    }
    pub fn commence(&mut self, idee: &str) {
        self.idee = Some(idee.to_owned());
        let _ = self.demande.send(Demande::Cree(CreateFilm {
            title: nom_de(idee),
            idea: Some(idee.to_owned()),
        }));
    }
    pub fn titre_de(&self, film: &str) -> Option<String> {
        let f = self.fiches.as_ref()?.as_ref().ok()?;
        f.iter().find(|f| f.id == film).map(|f| f.titre.clone())
    }
    pub fn pret(&self) -> bool {
        self.prepare.is_none() && self.fiches.is_some() && self.vues.values().all(Option::is_some)
    }
    /// Takes what the other thread found.
    pub fn recois(&mut self, ctx: &Context) -> Option<Suite> {
        let mut suite = None;
        while let Ok(r) = self.recu.try_recv() {
            match r {
                Recu::Liste(l) => self.fiches = Some(l),
                Recu::Vues(id, v) => {
                    let posees = v
                        .into_iter()
                        .enumerate()
                        .map(|(i, v)| v.pose(ctx, &format!("{id}-{i}")))
                        .collect();
                    self.vues.insert(id, Some(posees));
                }
                Recu::Prete(r) => {
                    self.prepare = None;
                    match r {
                        Ok(f) => suite = Some(Suite::Montee(f)),
                        Err(e) => {
                            let quoi = l(
                                "Ta vidéo n’a pas pu être préparée :",
                                "Your video could not be prepared:",
                            );
                            self.faute = Some(format!("{quoi} {e}"));
                        }
                    }
                    self.relis();
                }
                Recu::Cree(Ok(f)) => {
                    suite = self.idee.take().map(|i| Suite::Commence(f, i));
                    self.relis();
                }
                Recu::Cree(Err(e)) => {
                    self.faute = Some(dis!(
                        "Le projet n’a pas pu être créé : {e}",
                        "The project could not be created: {e}"
                    ))
                }
            }
        }
        suite
    }

    pub fn page(
        &mut self,
        ui: &mut Ui,
        bas: f32,
        rendus: &[ms_films::Render],
        ia: bool,
        t: &Teintes,
    ) -> Option<Suite> {
        let ctx = ui.ctx().clone();
        let mut suite = None;
        let mut guide = None;
        let mut voulue = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
            ecris(ui.painter(), pos2(r.left(), r.top() + 40.0), titre(l("Tes films", "Your films"), 32.0, t.encre));
            let droite = Rect::from_min_max(pos2(r.center().x, r.top() + 20.0), pos2(r.right() - 14.0, r.top() + 58.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(droite).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
                if let Some((nom, _)) = &self.prepare {
                    let mots = if style::anglais() {
                        format!("I take the silences out of “{nom}”")
                    } else {
                        format!("Je retire les silences de « {nom} »")
                    };
                    ui.label(miroite(&mots, 14.0, ctx.input(|i| i.time), t));
                    ctx.request_repaint_after(std::time::Duration::from_millis(40));
                } else if matches!(&self.fiches, Some(Ok(f)) if !f.is_empty()) {
                    if bouton(ui, l("Capturer écran / caméra", "Capture screen / camera"), false, t)
                        .clicked()
                    {
                        self.capture.open_panel();
                    }
                    ui.add_space(8.0);
                    if bouton(ui, l("Monter une vidéo de moi", "Edit a video of me"), false, t)
                        .on_hover_text(l("Choisis-la, ou dépose-la dans la fenêtre", "Choose it, or drop it in the window"))
                        .clicked()
                    {
                        voulue = rfd::FileDialog::new().add_filter(l("Vidéos", "Videos"), &VIDEOS).pick_file();
                    }
                }
                if matches!(&self.fiches, Some(Ok(f)) if f.len() > 3) {
                    ui.add_space(12.0);
                    ui.scope(|ui| {
                        ui.set_max_width(210.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            let aide = l("Chercher un film", "Search a film");
                            crate::atelier::chercher(ui, &mut self.cherche, CHERCHE, aide, t);
                        });
                    });
                }
            });
            let fiches = match &self.fiches {
                None => return,
                Some(Err(e)) => {
                    ui.label(phrase(dis!("Tes films n’ont pas pu être lus : {e}", "Your films could not be read: {e}"), 14.0, t.mal));
                    return;
                }
                Some(Ok(f)) if f.is_empty() => {
                    // Nothing yet: how it works, in three steps, then three ways in.
                    ui.add_space(36.0);
                    let large = ui.available_width().min(860.0);
                    ui.scope(|ui| {
                        ui.set_max_width(large);
                        ui.label(titre(l("Pour commencer", "Getting started"), 20.0, t.encre));
                        ui.add_space(4.0);
                        ui.label(phrase(l("Tu décris, ton IA écrit le film, Motion Studio le dessine et te donne la vidéo.", "You describe, your AI writes the film, Motion Studio draws it and gives you the video."), 14.0, t.doux));
                        ui.add_space(12.0);
                        if etape(ui, 1, ia, l("Choisis ton IA", "Choose your AI"), l("Avec ton compte, une clé, ou un modèle gratuit sur ce PC.", "With your account, a key, or a free model on this PC."), l("Choisir une IA", "Choose an AI"), t) {
                            guide = Some(Suite::Modeles);
                        }
                        if etape(ui, 2, false, l("Décris ton film", "Describe your film"), l("Une phrase suffit. L’IA prépare le projet et tu la regardes travailler.", "One sentence is enough. The AI sets up the project and you watch it work."), l("Écrire mon idée", "Write my idea"), t) {
                            guide = Some(Suite::Ecrire);
                        }
                        etape(ui, 3, false, l("Regarde, corrige, puis fais la vidéo", "Watch, fix, then make the video"), l("En mode Montage, chaque plan se règle à la main. « Faire la vidéo » donne le MP4.", "In Editing mode, each scene can be set by hand. “Make the video” gives the MP4."), "", t);
                        ui.add_space(26.0);
                        ui.label(titre(l("Ou pars de…", "Or start from…"), 16.0, t.encre));
                        ui.add_space(10.0);
                        let un = ((large - 3.0 * 16.0) / 4.0).max(160.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 16.0;
                            if depart(ui, un, style::icone::ECRIRE, l("Une idée", "An idea"), l("Écris-la dans la barre en bas.", "Write it in the bar below."), t) {
                                guide = Some(Suite::Ecrire);
                            }
                            if depart(ui, un, style::icone::VIDEO, l("Une vidéo de moi", "A video of me"), l("Les silences partent, le motion design vient autour.", "Silences go, motion design comes around."), t) {
                                voulue = rfd::FileDialog::new().add_filter(l("Vidéos", "Videos"), &VIDEOS).pick_file();
                            }
                            if depart(ui, un, style::icone::PRISE, l("Capturer écran / caméra", "Capture screen / camera"), l("Enregistre ta prise et importe tes clips.", "Record your take and import your clips."), t) {
                                self.capture.open_panel();
                            }
                            if depart(ui, un, style::icone::INSPIRATION, l("Une vidéo que j’aime", "A video I like"), l("L’IA en tire un style pour tes films.", "The AI draws a style for your films."), t) {
                                guide = Some(Suite::Inspiration);
                            }
                        });
                        crate::capture_ui::render_accueil_status(ui, &self.capture, t);
                    });
                    return;
                }
                Some(Ok(_)) if !ia => {
                    // Films are there, but nobody would answer: said once, at the top, with its way out.
                    ui.add_space(8.0);
                    if etape(ui, 1, false, l("Choisis ton IA", "Choose your AI"), l("Tes demandes partent vers elle. Sans IA, la barre en bas ne peut rien envoyer.", "Your requests go to it. Without an AI, the bar below cannot send anything."), l("Choisir une IA", "Choose an AI"), t) {
                        guide = Some(Suite::Modeles);
                    }
                    ui.add_space(18.0);
                    match &self.fiches { Some(Ok(f)) => f, _ => return }
                }
                Some(Ok(f)) => f,
            };
            crate::capture_ui::render_accueil_status(ui, &self.capture, t);
            ui.add_space(6.0);
            let mots = self.cherche.trim().to_lowercase();
            let montres: Vec<(usize, &Fiche)> = fiches
                .iter()
                .enumerate()
                .filter(|(_, f)| f.titre.to_lowercase().contains(&mots))
                .collect();
            if montres.is_empty() {
                ui.add_space(20.0);
                ui.label(phrase(dis!("Aucun film ne s’appelle « {mots} ».", "No film is called “{mots}”."), 14.5, t.doux));
                return;
            }
            let large = ui.available_width();
            let (vide, voulu) = (34.0, 318.0);
            let colonnes = ((large + vide) / (voulu + vide)).floor().max(1.0);
            let un = ((large - vide * (colonnes - 1.0)) / colonnes).min(372.0);
            for rang in montres.chunks(colonnes as usize) {
                ui.horizontal(|ui| {
                    for (k, (i, f)) in rang.iter().enumerate() {
                        let i = *i;
                        if k > 0 {
                            ui.add_space(vide);
                        }
                        let vues = self.vues.get(&f.id).and_then(Option::as_ref);
                        let ouvert = self.ouvre.is_some_and(|o| o.0 == i);
                        let vif = rendus.iter().find(|r| r.film_id == f.id && r.status == RenderStatus::Running);
                        let dessous = vif.map_or_else(|| f.dessous.clone(), |r| format!("{} {} %", l("Se dessine,", "Being drawn,"), r.progress));
                        let d = Dossier { titre: &f.titre, dessous: &dessous, vues: vues.map_or(&[], |v| v), ouvert, rang: i };
                        let rep = verre::dossier(ui, un, &d, t);
                        if vues.is_none() && ui.is_rect_visible(rep.rect) && !self.vues.contains_key(&f.id) {
                            self.vues.insert(f.id.clone(), None);
                            let _ = self.demande.send(Demande::Vues(f.id.clone()));
                        }
                        let mut ouvrir = rep.clicked();
                        crate::menus::droit(&rep, t, |ui| {
                            ouvrir |= crate::menus::choix(ui, style::icone::CREATION, l("Ouvrir", "Open"), "", true, t);
                            let ici = l("Montrer dans le dossier", "Show in its folder");
                            if crate::menus::choix(ui, style::icone::DOSSIER, ici, "", true, t) {
                                let d = f.fichier.parent().unwrap_or(&f.fichier);
                                crate::atelier::ouvre_dossier(&d.to_string_lossy());
                            }
                        });
                        if ouvrir && self.ouvre.is_none() {
                            self.ouvre = Some((i, ctx.input(|i| i.time)));
                        }
                    }
                });
                ui.add_space(26.0);
            }
            ui.add_space(bas);
        });
        if let Some(clip) = self.capture.show(&ctx, t) {
            voulue = Some(clip);
        }
        if let Some(v) = voulue {
            self.monte(v, &ctx);
        }
        // What goes under the bar fades before it.
        let place = ui.max_rect();
        let voile = Rect::from_min_max(
            pos2(place.left() - 20.0, place.bottom() - bas - 24.0),
            pos2(place.right(), place.bottom()),
        );
        let mut m = Mesh::default();
        for (y, a) in [(0.0, 0.0), (0.55, 0.86), (1.0, 1.0)] {
            for x in [voile.left(), voile.right()] {
                m.colored_vertex(
                    pos2(x, voile.top() + y * voile.height()),
                    t.page.gamma_multiply(a),
                );
            }
        }
        for k in 0..4 {
            m.add_triangle(k, k + 1, k + 2);
        }
        ui.painter().add(m);
        // The folder has the time to open before its film takes the window.
        if let Some((i, depuis)) = self.ouvre {
            if est_calme(&ctx) || ctx.input(|i| i.time) - depuis > 0.46 {
                self.ouvre = None;
                suite = self
                    .fiches
                    .as_ref()
                    .and_then(|f| f.as_ref().ok()?.get(i).cloned())
                    .map(Suite::Ouvre);
            }
            ctx.request_repaint();
        }
        if let Some(f) = &self.faute {
            ecris(
                ui.painter(),
                pos2(place.left(), place.bottom() - bas),
                texte(f, 13.5, 550.0, t.mal),
            );
        }
        suite.or(guide)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_come_from_all_the_film() {
        let tous: Vec<usize> = (0..100).collect();
        assert_eq!(etale(&tous, 4), [12, 37, 62, 87]);
        assert_eq!(etale(&tous[..2], 4), [0, 1]);
        assert!(etale::<usize>(&[], 4).is_empty());
    }

    #[test]
    fn an_idea_gives_a_short_name() {
        assert_eq!(
            nom_de("Un film sur le café, de la fleur à la tasse."),
            "Un film sur le café, de"
        );
        assert_eq!(nom_de("  Mercure !  "), "Mercure");
    }
}
