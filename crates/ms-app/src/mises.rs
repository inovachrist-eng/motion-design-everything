//! The layouts of a scene: a picture the engine really drew for each, when to use it, and its scene to copy.

use crate::atelier::Suite;
use crate::mouvement::eveil;
use crate::style::{
    self, bouton, etiquette, icone, l, machine, phrase, puce, texte, titre, touche, Teintes,
};
use eframe::egui::{
    self, epaint::RectShape, pos2, vec2, Color32, Context, Rect, ScrollArea, Sense, Stroke,
    TextureHandle, TextureOptions, Ui,
};
use ms_core::dis;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

struct Mise {
    id: String,
    famille: String,
    tags: String,
    champs: Vec<String>,
    dure: [f64; 3],
    scene: String,
}
/// Its name, then what it is for.
fn nomme(id: &str) -> [&'static str; 2] {
    let (nom, dit) = match id {
        "cinema-title" => (
            ("Titre de cinéma", "Cinema title"),
            (
                "Une photo plein cadre, un titre dessus.",
                "A full picture, a title on it.",
            ),
        ),
        "collage-nostalgia" => (
            ("Collage de photos", "Photo collage"),
            (
                "Des tirages posés de travers, avec leur date.",
                "Prints laid at an angle, with their date.",
            ),
        ),
        "split-story" => (
            ("Texte et photo", "Words and photo"),
            (
                "Le récit d’un côté, l’image de l’autre.",
                "The story on one side, the picture on the other.",
            ),
        ),
        "video-overlay-card" => (
            ("Vidéo dans un cadre", "Framed video"),
            (
                "Une vidéo d’archive, son année et une remarque.",
                "An archive video, its year and a remark.",
            ),
        ),
        "code" => (
            ("Code", "Code"),
            (
                "Un fichier lu comme dans un éditeur.",
                "A file read as in an editor.",
            ),
        ),
        "code-evolution" => (
            ("Code avant et après", "Code before and after"),
            (
                "Deux versions du même code, face à face.",
                "Two versions of the same code, face to face.",
            ),
        ),
        "hybrid-tool-cards" => (
            ("Commandes", "Commands"),
            (
                "Des outils, chacun avec la ligne à taper.",
                "Tools, each with the line to type.",
            ),
        ),
        "data-chart" => (
            ("Courbe ou barres", "Line or bars"),
            (
                "Des chiffres qui montent ou qui descendent.",
                "Figures that go up or down.",
            ),
        ),
        "donut-breakdown" => (
            ("Parts d’un tout", "Parts of a whole"),
            (
                "Un anneau, et la part de chacun.",
                "A ring, and the part of each.",
            ),
        ),
        "editorial-data" => (
            ("Un seul rapport", "A single ratio"),
            (
                "Une proportion qu’on voit d’un coup.",
                "A proportion seen at a glance.",
            ),
        ),
        "latency-brace" => (
            ("Deux durées", "Two durations"),
            (
                "Le temps passé à attendre, comparé.",
                "The time spent waiting, compared.",
            ),
        ),
        "before-after" => (
            ("Avant et après", "Before and after"),
            (
                "Deux listes : ce qui était, ce qui est.",
                "Two lists: what was, what is.",
            ),
        ),
        "chapter-card" => (
            ("Chapitre", "Chapter"),
            (
                "Une pause entre deux parties.",
                "A pause between two parts.",
            ),
        ),
        "character-stage" => (
            ("Personnages", "Characters"),
            (
                "Un ou deux personnages dessinés qui parlent.",
                "One or two drawn characters who talk.",
            ),
        ),
        "comparison-arena" => (
            ("Face à face", "Side by side"),
            (
                "Quelques choix, et celui qu’on retient.",
                "A few choices, and the one to keep.",
            ),
        ),
        "comparison-matrix" => (
            ("Tableau de choix", "Choice table"),
            (
                "Qui sait faire quoi, ligne par ligne.",
                "Who can do what, line by line.",
            ),
        ),
        "cycle-loop" => (
            ("Cycle", "Cycle"),
            (
                "Des étapes qui reviennent au départ.",
                "Steps that come back to the start.",
            ),
        ),
        "decomposition-tree" => (
            ("Arbre", "Tree"),
            (
                "Une chose et ce qui la compose.",
                "A thing and what it is made of.",
            ),
        ),
        "flow-diagram" => (
            ("Plusieurs vers un", "Many into one"),
            ("Des sources qui se rejoignent.", "Sources that meet."),
        ),
        "inline-char-diff" => (
            ("Un signe de différence", "One sign apart"),
            (
                "Deux lignes presque pareilles.",
                "Two lines almost the same.",
            ),
        ),
        "kinetic-text" => (
            ("Phrase animée", "Moving words"),
            ("Les mots arrivent un par un.", "The words come one by one."),
        ),
        "metaphor-diagram" => (
            ("Mécanisme", "Mechanism"),
            (
                "Un circuit, une balance, une pyramide.",
                "A circuit, a balance, a pyramid.",
            ),
        ),
        "migration-grid" => (
            ("Avancement", "Progress"),
            (
                "Des morceaux faits, d’autres à faire.",
                "Pieces done, others to do.",
            ),
        ),
        "punchline" => (
            ("Formule", "Punchline"),
            (
                "Une phrase courte, beaucoup de vide.",
                "A short line, a lot of room.",
            ),
        ),
        "strikethrough-stamp" => (
            ("Idée fausse", "False idea"),
            (
                "Une phrase barrée, puis la vraie.",
                "A line struck out, then the true one.",
            ),
        ),
        "timeline-rail" => (
            ("Frise de dates", "Timeline"),
            ("Des dates dans l’ordre.", "Dates in order."),
        ),
        "isometric-voxel" => (
            ("Couches", "Layers"),
            ("Un empilement vu de biais.", "A stack seen at an angle."),
        ),
        "spatial-3d" => (
            ("Points reliés", "Linked points"),
            (
                "Un petit réseau qui tourne dans l’espace.",
                "A small network turning in space.",
            ),
        ),
        "browser-tour" => (
            ("Page web", "Web page"),
            (
                "Une page dans son navigateur, qui défile.",
                "A page in its browser, scrolling.",
            ),
        ),
        _ => (("Mise en page", "Layout"), ("", "")),
    };
    [l(nom.0, nom.1), l(dit.0, dit.1)]
}
fn famille(f: &str) -> &'static str {
    match f {
        "cinema-media" => l("Images", "Pictures"),
        "code-terminal" => l("Code", "Code"),
        "data-viz" => l("Chiffres", "Figures"),
        "editorial-2d" => l("Idées", "Ideas"),
        "spatial-3d" => l("Volume", "Volume"),
        _ => l("Web", "Web"),
    }
}
fn lis(catalogue: &Path) -> Option<Vec<Mise>> {
    let v: Value = serde_json::from_slice(&std::fs::read(catalogue).ok()?).ok()?;
    let mots = |v: &Value| -> Vec<String> {
        let l = v.as_array().into_iter().flatten();
        l.filter_map(|x| x.as_str().map(str::to_owned)).collect()
    };
    let tous = v["layouts"].as_array()?.iter().filter_map(|m| {
        let d = |n: &str| m["durationSec"][n].as_f64().unwrap_or(0.0);
        Some(Mise {
            id: m["id"].as_str()?.to_owned(),
            famille: m["family"].as_str()?.to_owned(),
            tags: format!("{} {}", mots(&m["intentTags"]).join(" "), m["description"])
                .to_lowercase(),
            champs: mots(&m["requiredContentFields"]),
            dure: [d("min"), d("ideal"), d("max")],
            scene: m["sampleScene"].as_str()?.to_owned(),
        })
    });
    Some(tous.collect())
}

pub struct Mises {
    dossier: PathBuf,
    liste: Vec<Mise>,
    images: HashMap<String, TextureHandle>,
    arrive: Option<Receiver<(String, egui::ColorImage)>>,
    famille: Option<String>,
    pub choisi: Option<String>,
}
impl Mises {
    pub fn new(moteur: &Path) -> Self {
        Self {
            dossier: moteur.join("packages/artistique"),
            liste: Vec::new(),
            images: HashMap::new(),
            arrive: None,
            famille: None,
            choisi: None,
        }
    }
    /// The catalogue and its pictures are read when the page is opened, not before.
    fn entre(&mut self, ctx: &Context) {
        if self.liste.is_empty() && self.arrive.is_none() {
            self.liste = lis(&self.dossier.join("catalog.json")).unwrap_or_default();
            let ids: Vec<String> = self.liste.iter().map(|m| m.id.clone()).collect();
            let (envoi, arrive) = channel();
            let (d, ctx) = (self.dossier.join("exemples/apercus"), ctx.clone());
            std::thread::spawn(move || {
                for id in ids {
                    let Some(i) = crate::atelier::lis_image(&d.join(format!("{id}.webp"))) else {
                        continue;
                    };
                    if envoi.send((id, i)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            });
            self.arrive = Some(arrive);
        }
        let Some(a) = &self.arrive else { return };
        loop {
            match a.try_recv() {
                Ok((id, i)) => {
                    let o = TextureOptions {
                        mipmap_mode: Some(egui::TextureFilter::Linear),
                        ..TextureOptions::LINEAR
                    };
                    let v = ctx.load_texture(format!("mise-{id}"), i, o);
                    self.images.insert(id, v);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(_) => break,
            }
        }
        self.arrive = None;
    }
    pub fn pret(&self) -> bool {
        self.arrive.is_none()
    }
    fn montre(&self, p: &egui::Painter, r: Rect, id: &str, t: &Teintes) {
        p.rect_filled(r, 14.0, t.surface);
        if let Some(v) = self.images.get(id) {
            let tout = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            p.add(RectShape::filled(r, 14.0, Color32::WHITE).with_texture(v.id(), tout));
        }
    }

    pub fn galerie(&mut self, ui: &mut Ui, cherche: &str, t: &Teintes) {
        self.entre(ui.ctx());
        let mots = cherche.trim().to_lowercase();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            if puce(ui, "", l("Toutes", "All"), self.famille.is_none(), t).clicked() {
                self.famille = None;
            }
            let mut vues: Vec<&str> = Vec::new();
            for m in &self.liste {
                if !vues.contains(&m.famille.as_str()) {
                    vues.push(&m.famille);
                }
            }
            for f in vues {
                let la = self.famille.as_deref() == Some(f);
                if puce(ui, "", famille(f), la, t).clicked() {
                    self.famille = (!la).then(|| f.to_owned());
                    break;
                }
            }
        });
        ui.add_space(18.0);
        let garde: Vec<usize> = (0..self.liste.len())
            .filter(|i| {
                let m = &self.liste[*i];
                let [nom, dit] = nomme(&m.id);
                self.famille.as_ref().is_none_or(|f| *f == m.famille)
                    && (mots.is_empty()
                        || format!("{} {nom} {dit} {}", m.id, m.tags)
                            .to_lowercase()
                            .contains(&mots))
            })
            .collect();
        if garde.is_empty() {
            let dit = if self.liste.is_empty() {
                l(
                    "Le catalogue n’a pas pu être lu.",
                    "The catalogue could not be read.",
                )
            } else {
                l("Aucune mise en page ne correspond.", "No layout matches.")
            };
            ui.label(phrase(dit, 14.0, t.doux));
            return;
        }
        let (vide, large) = (22.0, ui.available_width() - 24.0);
        let colonnes = ((large + vide) / (250.0 + vide)).floor().max(1.0);
        let un = (large - vide * (colonnes - 1.0)) / colonnes;
        for rang in garde.chunks(colonnes as usize) {
            ui.horizontal(|ui| {
                for (k, i) in rang.iter().enumerate() {
                    if k > 0 {
                        ui.add_space(vide);
                    }
                    let id = self.liste[*i].id.clone();
                    if self.tuile(ui, &id, un, t) {
                        self.choisi = Some(id);
                    }
                }
            });
            ui.add_space(12.0);
        }
        ui.add_space(24.0);
    }
    fn tuile(&self, ui: &mut Ui, id: &str, large: f32, t: &Teintes) -> bool {
        let haut = large * 0.5625;
        let (tout, rep) = ui.allocate_exact_size(vec2(large, haut + 62.0), Sense::click());
        if !ui.is_rect_visible(tout) {
            return rep.clicked();
        }
        let ici = self.choisi.as_deref() == Some(id);
        let vu = eveil(
            ui.ctx(),
            rep.id.with("vu"),
            ici || rep.hovered() || rep.has_focus(),
        );
        let r = Rect::from_min_size(tout.min - vec2(0.0, 3.0 * vu), vec2(large, haut));
        let mut o = crate::barre::ombre((16.0 + 40.0 * vu) as u8);
        o.offset = [0, 6];
        ui.painter().add(o.as_shape(r, 14.0));
        self.montre(ui.painter(), r, id, t);
        if ici {
            let trait_ = Stroke::new(2.0, t.encre);
            ui.painter()
                .rect_stroke(r.expand(2.0), 16.0, trait_, egui::StrokeKind::Outside);
        }
        let [nom, dit] = nomme(id);
        let g = etiquette(ui.painter(), nom, 14.0, 620.0, t.encre, large);
        ui.painter()
            .galley(pos2(tout.left(), tout.top() + haut + 8.0), g, t.encre);
        let mut j = texte(dit, 12.5, 440.0, t.doux);
        j.wrap = egui::text::TextWrapping::truncate_at_width(large);
        let g = ui.painter().layout_job(j);
        ui.painter()
            .galley(pos2(tout.left(), tout.top() + haut + 29.0), g, t.doux);
        touche(ui, &rep, nom, ici, t);
        rep.clicked()
    }

    /// The chosen one, in large, with its scene to copy.
    pub fn piece(&mut self, ui: &mut Ui, film: bool, t: &Teintes) -> Option<Suite> {
        let mut suite = None;
        let id = self.choisi.clone()?;
        let m = self.liste.iter().find(|m| m.id == id)?;
        let mut ferme = false;
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(texte(famille(&m.famille), 13.0, 520.0, t.doux));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let nom = l("Fermer (Échap)", "Close (Esc)");
                ferme = style::bouton_icone(ui, icone::FERMER, nom, false, t).clicked();
            });
        });
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let large = ui.available_width() - 6.0;
            let (r, _) = ui.allocate_exact_size(vec2(large, large * 0.5625), Sense::hover());
            self.montre(ui.painter(), r, &id, t);
            ui.add_space(14.0);
            let [nom, dit] = nomme(&id);
            ui.label(titre(nom, 23.0, t.encre));
            ui.add_space(2.0);
            ui.label(phrase(dit, 14.0, t.doux));
            ui.add_space(12.0);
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
                        suite = Some(Suite::Utilise(dis!(
                            "Fais une scène avec la mise en page « {nom} » ({id}) : ",
                            "Make a scene with the layout “{nom}” ({id}): "
                        )));
                    }
                });
                if puce(
                    ui,
                    icone::COPIER,
                    l("Copier la scène", "Copy the scene"),
                    false,
                    t,
                )
                .clicked()
                {
                    ui.ctx().copy_text(m.scene.clone());
                }
            });
            ui.add_space(16.0);
            let [min, ideal, max] = m.dure;
            let dure = dis!(
                "{ideal} s, de {min} à {max}",
                "{ideal} s, from {min} to {max}"
            );
            let champs = m.champs.join(", ");
            for (nom, dit) in [
                (l("Durée qui lui va", "Length that suits it"), dure.as_str()),
                (
                    l("Ce qu’il faut remplir", "What must be filled"),
                    champs.as_str(),
                ),
            ] {
                if !dit.is_empty() {
                    ui.label(texte(nom, 13.0, 640.0, t.encre));
                    ui.label(phrase(dit, 13.5, t.doux));
                    ui.add_space(10.0);
                }
            }
            ui.label(texte(
                l("Cette scène, dans film.mdsl", "This scene, in film.mdsl"),
                13.0,
                640.0,
                t.encre,
            ));
            ui.add_space(6.0);
            let mut j = machine(m.scene.as_str(), 11.5, t.doux);
            j.wrap.max_width = large;
            ui.add(egui::Label::new(j).selectable(true));
            ui.add_space(30.0);
        });
        if ferme {
            self.choisi = None;
        }
        suite
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_layout_has_its_name_its_picture_and_its_scene() {
        let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/artistique");
        let toutes = super::lis(&d.join("catalog.json")).unwrap();
        assert!(toutes.len() >= 29);
        for m in toutes {
            assert_ne!(super::nomme(&m.id)[1], "", "{}", m.id);
            assert!(
                d.join(format!("exemples/apercus/{}.webp", m.id)).is_file(),
                "{}",
                m.id
            );
            let film = format!("mde 5\n{}", m.scene);
            let film = ms_films::source::Script::of(film, "film.mdsl".as_ref());
            assert_eq!(film.said(), None, "{}", m.id);
            assert_eq!(film.film["scenes"][0]["layout"], m.id.as_str());
        }
    }
}
