//! What the person hands to the AI with their words: pictures, videos, sounds, texts.

use crate::accueil::VIDEOS;
use crate::style::{dessin, etiquette, icone, l, touche, Teintes};
use eframe::egui::{
    self, pos2, vec2, ColorImage, Context, Rect, Sense, TextureHandle, TextureOptions, Ui,
};
use ms_core::dis;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

const IMAGES: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];
const SONS: [&str; 6] = ["wav", "mp3", "m4a", "ogg", "flac", "aac"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sorte {
    Image,
    Video,
    Son,
    Papier,
}
pub fn sorte(f: &Path) -> Sorte {
    let ext = f.extension().unwrap_or_default().to_string_lossy();
    let ext = ext.to_lowercase();
    match ext.as_str() {
        e if IMAGES.contains(&e) => Sorte::Image,
        e if VIDEOS.contains(&e) => Sorte::Video,
        e if SONS.contains(&e) => Sorte::Son,
        _ => Sorte::Papier,
    }
}
pub struct Jointe {
    pub fichier: PathBuf,
    vue: Option<TextureHandle>,
    recu: Option<Receiver<ColorImage>>,
}
impl Jointe {
    fn new(fichier: PathBuf, ctx: &Context) -> Self {
        let recu = (sorte(&fichier) == Sorte::Image).then(|| {
            let (envoi, recu) = channel();
            let (f, ctx) = (fichier.clone(), ctx.clone());
            // A photo of a phone takes a moment to open: never on the thread that draws.
            std::thread::spawn(move || {
                let Ok(i) = image::open(f) else { return };
                let i = i.thumbnail(112, 112).to_rgba8();
                let taille = [i.width() as usize, i.height() as usize];
                let _ = envoi.send(ColorImage::from_rgba_unmultiplied(taille, &i));
                ctx.request_repaint();
            });
            recu
        });
        Self {
            fichier,
            vue: None,
            recu,
        }
    }
}
/// Adds files, each one once. A folder is not a file to hand over.
pub fn ajoute(l: &mut Vec<Jointe>, fichiers: Vec<PathBuf>, ctx: &Context) {
    for f in fichiers {
        if f.is_file() && l.iter().all(|j| j.fichier != f) {
            l.push(Jointe::new(f, ctx));
        }
    }
}
pub fn nom(f: &Path) -> String {
    f.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The files above the words, each with its cross. `fige`: they are being copied.
pub fn montre(ui: &mut Ui, l_: &mut Vec<Jointe>, fige: bool, t: &Teintes) {
    let mut ote = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for (i, j) in l_.iter_mut().enumerate() {
            if let Some(v) = j.recu.as_ref().and_then(|r| r.try_recv().ok()) {
                let nom = format!("jointe-{}", j.fichier.display());
                j.vue = Some(ui.ctx().load_texture(nom, v, TextureOptions::LINEAR));
            }
            let nom = nom(&j.fichier);
            let g = etiquette(ui.painter(), &nom, 12.5, 540.0, t.encre, 150.0);
            let (r, rep) = ui.allocate_exact_size(vec2(g.size().x + 88.0, 44.0), Sense::hover());
            ui.painter().rect_filled(r, 12.0, t.creux);
            let carre = Rect::from_min_size(r.min + vec2(5.0, 5.0), vec2(34.0, 34.0));
            if let Some(v) = &j.vue {
                // The middle of the picture, whatever its shape.
                let [x, y] = v.resolution().map(|n| n as f32);
                let c = x.min(y);
                let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(c / x, c / y));
                egui::Image::new(v)
                    .uv(uv)
                    .corner_radius(8)
                    .paint_at(ui, carre);
            } else {
                let quoi = match sorte(&j.fichier) {
                    Sorte::Image => icone::IMAGE,
                    Sorte::Video => icone::VIDEO,
                    Sorte::Son => icone::SON,
                    Sorte::Papier => icone::PAPIER,
                };
                dessin(ui.painter(), carre.center(), quoi, 17.0, t.doux);
            }
            ui.painter().galley(
                pos2(r.left() + 47.0, r.center().y - g.size().y / 2.0),
                g,
                t.encre,
            );
            rep.on_hover_text(&nom);
            if fige {
                continue;
            }
            let croix =
                Rect::from_center_size(pos2(r.right() - 20.0, r.center().y), vec2(28.0, 28.0));
            let c = ui.interact(
                croix,
                ui.scope_id().with(("ote", &j.fichier)),
                Sense::click(),
            );
            let teinte = if c.hovered() || c.has_focus() {
                t.encre
            } else {
                t.doux
            };
            dessin(ui.painter(), croix.center(), icone::FERMER, 13.0, teinte);
            touche(ui, &c, &dis!("Retirer {nom}", "Remove {nom}"), false, t);
            if c.clicked() {
                ote = Some(i);
            }
        }
    });
    if let Some(i) = ote {
        l_.remove(i);
    }
}

/// The files, now in the project, as the AI is told about them.
pub fn consigne(dossier: &Path, fichiers: &[PathBuf]) -> String {
    let un = |f: &PathBuf| {
        let quoi = match sorte(f) {
            Sorte::Image => "image",
            Sorte::Video => "vidéo",
            Sorte::Son => "son",
            Sorte::Papier => "document",
        };
        let ici = f.strip_prefix(dossier).unwrap_or(f);
        format!("./{} ({quoi})", ici.to_string_lossy().replace('\\', "/"))
    };
    let l: Vec<String> = fichiers.iter().map(un).collect();
    format!(
        "Fichiers joints par la personne, déjà copiés dans le projet : {}. Sers-t'en tels quels : une image se découpe ou s'anime, elle ne se redessine pas.",
        l.join(", ")
    )
}

/// What can be chosen in the box of Windows.
pub fn choisis() -> Vec<PathBuf> {
    let medias: Vec<&str> = IMAGES.iter().chain(&VIDEOS).chain(&SONS).copied().collect();
    rfd::FileDialog::new()
        .add_filter(
            l("Images, vidéos, sons", "Pictures, videos, sounds"),
            &medias,
        )
        .add_filter(l("Tous les fichiers", "All files"), &["*"])
        .pick_files()
        .unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_told_by_its_place_in_the_project() {
        let d = Path::new("/films/a");
        let c = consigne(
            d,
            &[
                d.join("medias").join("affiche.PNG"),
                d.join("medias/voix.mp3"),
            ],
        );
        assert!(c.contains("./medias/affiche.PNG (image), ./medias/voix.mp3 (son)"));
        assert_eq!(sorte(Path::new("notes.md")), Sorte::Papier);
    }
}
