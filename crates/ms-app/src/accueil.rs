//! The first page: the films of the person, each one a glass folder.

use crate::mouvement::est_calme;
use crate::style::{ecris, phrase, texte, titre, Teintes};
use crate::verre::{self, Dossier, Vue, VueLue};
use eframe::egui::{pos2, vec2, Context, Mesh, Rect, ScrollArea, Sense, Ui};
use ms_films::{pictures::drawn, CreateFilm, Library, Places};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// The ground of the folder, and what stands in it.
const VUES: usize = 4;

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
}
pub enum Suite {
    Ouvre(Fiche),
    /// The project was just made for this idea.
    Commence(Fiche, String),
}
pub struct Accueil {
    demande: Sender<Demande>,
    recu: Receiver<Recu>,
    fiches: Option<Result<Vec<Fiche>, String>>,
    vues: HashMap<String, Option<Vec<Vue>>>,
    /// The folder that opens, and since when.
    ouvre: Option<(usize, f64)>,
    idee: Option<String>,
    pub faute: Option<String>,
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
    let fichier = e.dir.join("film.json");
    let v: serde_json::Value = std::fs::read(&fichier)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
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
        0 => "pas encore de plan".into(),
        1 => "1 plan".into(),
        n => format!("{n} plans"),
    });
    Fiche {
        id: e.film.id.clone(),
        titre: e.film.title.clone(),
        fichier,
        dessous: mots.join(", "),
    }
}

fn travaille(places: Places, demandes: Receiver<Demande>, envoi: Sender<Recu>, ctx: Context) {
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    let films = Library::new(Arc::new(places));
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
                    fichier: Path::new(&c.path).join("film.json"),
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

/// The first words of an idea name its project; the AI finds a better title later.
fn nom_de(idee: &str) -> String {
    let mots: Vec<&str> = idee.split_whitespace().take(6).collect();
    let nom: String = mots.join(" ").chars().take(48).collect();
    nom.trim_end_matches([',', '.', ':', ';', '!', '?', ' '])
        .to_owned()
}

impl Accueil {
    pub fn new(ctx: &Context, places: Places) -> Self {
        let (demande, demandes) = channel();
        let (envoi, recu) = channel();
        let c = ctx.clone();
        std::thread::spawn(move || travaille(places, demandes, envoi, c));
        let a = Self {
            demande,
            recu,
            fiches: None,
            vues: HashMap::new(),
            ouvre: None,
            idee: None,
            faute: None,
        };
        a.relis();
        a
    }
    pub fn relis(&self) {
        let _ = self.demande.send(Demande::Liste);
    }
    pub fn commence(&mut self, idee: &str) {
        self.idee = Some(idee.to_owned());
        let _ = self.demande.send(Demande::Cree(CreateFilm {
            title: nom_de(idee),
            idea: Some(idee.to_owned()),
        }));
    }
    pub fn pret(&self) -> bool {
        self.fiches.is_some() && self.vues.values().all(Option::is_some)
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
                Recu::Cree(Ok(f)) => {
                    suite = self.idee.take().map(|i| Suite::Commence(f, i));
                    self.relis();
                }
                Recu::Cree(Err(e)) => {
                    self.faute = Some(format!("Le projet n’a pas pu être créé : {e}"))
                }
            }
        }
        suite
    }

    pub fn page(&mut self, ui: &mut Ui, bas: f32, t: &Teintes) -> Option<Suite> {
        let ctx = ui.ctx().clone();
        let mut suite = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
            ecris(ui.painter(), pos2(r.left(), r.top() + 40.0), titre("Tes films", 32.0, t.encre));
            let fiches = match &self.fiches {
                None => return,
                Some(Err(e)) => {
                    ui.label(phrase(format!("Tes films n’ont pas pu être lus : {e}"), 14.0, t.mal));
                    return;
                }
                Some(Ok(f)) if f.is_empty() => {
                    ui.add_space(ui.available_height() * 0.22);
                    ui.vertical_centered(|ui| {
                        ui.label(titre("Ton premier film commence par une phrase.", 22.0, t.encre));
                        ui.add_space(8.0);
                        ui.label(phrase("Écris ton idée en bas. L’IA prépare le projet, et tu la regardes travailler.", 14.5, t.doux));
                    });
                    return;
                }
                Some(Ok(f)) => f,
            };
            let large = ui.available_width();
            let (vide, voulu) = (34.0, 318.0);
            let colonnes = ((large + vide) / (voulu + vide)).floor().max(1.0);
            let un = ((large - vide * (colonnes - 1.0)) / colonnes).min(372.0);
            for (n, rang) in fiches.chunks(colonnes as usize).enumerate() {
                ui.horizontal(|ui| {
                    for (k, f) in rang.iter().enumerate() {
                        let i = n * colonnes as usize + k;
                        if k > 0 {
                            ui.add_space(vide);
                        }
                        let vues = self.vues.get(&f.id).and_then(Option::as_ref);
                        let ouvert = self.ouvre.is_some_and(|o| o.0 == i);
                        let d = Dossier { titre: &f.titre, dessous: &f.dessous, vues: vues.map_or(&[], |v| v), ouvert, rang: i };
                        let rep = verre::dossier(ui, un, &d, t);
                        if vues.is_none() && ui.is_rect_visible(rep.rect) && !self.vues.contains_key(&f.id) {
                            self.vues.insert(f.id.clone(), None);
                            let _ = self.demande.send(Demande::Vues(f.id.clone()));
                        }
                        if rep.clicked() && self.ouvre.is_none() {
                            self.ouvre = Some((i, ctx.input(|i| i.time)));
                        }
                    }
                });
                ui.add_space(26.0);
            }
            ui.add_space(bas);
        });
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
        suite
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
