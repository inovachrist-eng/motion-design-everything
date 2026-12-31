//! Pictures of the scenes: a small one for each, and a large one only for those being looked at.
//! They are read apart, so the window opens and answers at once.

use eframe::egui::{ColorImage, Context, TextureFilter, TextureHandle, TextureOptions};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};

const PETITE: u32 = 330;
const GRANDE: u32 = 1920;
/// The one on screen, the one before, and one ahead.
const GARDEES: usize = 3;

enum Demande {
    Grande(usize),
    /// The scenes were moved: the files follow.
    Ordre(usize, crate::film::Geste),
    /// A scene has been drawn again.
    Neuve(usize, PathBuf),
}

pub struct Images {
    petites: Vec<Option<TextureHandle>>,
    /// The colours of each scene, for the light around the film.
    lueurs: Vec<Option<TextureHandle>>,
    /// Small ones still to come.
    reste: usize,
    grandes: Vec<(usize, Option<TextureHandle>)>,
    attendues: Vec<usize>,
    demande: Sender<Demande>,
    recu: Receiver<(usize, bool, Option<[ColorImage; 2]>)>,
}

/// The picture, and its blur.
fn lis(p: &std::path::Path, cote: u32) -> Option<[ColorImage; 2]> {
    let i = image::open(p).ok()?;
    let i = if i.width().max(i.height()) > cote {
        i.resize(cote, cote, image::imageops::FilterType::Triangle)
    } else {
        i
    }
    .to_rgba8();
    Some([
        ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i),
        crate::verre::floute(&i),
    ])
}

impl Images {
    pub fn new(ctx: &Context, fichiers: Vec<PathBuf>) -> Self {
        let (demande, demandes) = channel::<Demande>();
        let (envoi, recu) = channel();
        let (reste, ctx) = (fichiers.len(), ctx.clone());
        std::thread::spawn(move || {
            let mut fichiers = fichiers;
            let rend = |fichiers: &[PathBuf], i: usize, grande: bool| {
                let vue = fichiers
                    .get(i)
                    .and_then(|p| lis(p, if grande { GRANDE } else { PETITE }));
                let suit = envoi.send((i, grande, vue)).is_ok();
                ctx.request_repaint();
                suit
            };
            // What the person looks at goes before the small ones that remain.
            let mut gardees = Vec::new();
            for i in 0..fichiers.len() {
                while let Ok(d) = demandes.try_recv() {
                    match d {
                        Demande::Grande(g) => drop(rend(&fichiers, g, true)),
                        autre => gardees.push(autre),
                    }
                }
                if !rend(&fichiers, i, false) {
                    return;
                }
            }
            let mut gardees = gardees.into_iter();
            while let Some(d) = gardees.next().or_else(|| demandes.recv().ok()) {
                match d {
                    Demande::Grande(g) => {
                        if !rend(&fichiers, g, true) {
                            return;
                        }
                    }
                    Demande::Ordre(i, g) => g.range(&mut fichiers, i),
                    Demande::Neuve(i, p) => {
                        if let Some(f) = fichiers.get_mut(i) {
                            *f = p;
                        }
                        if !rend(&fichiers, i, false) || !rend(&fichiers, i, true) {
                            return;
                        }
                    }
                }
            }
        });
        Self {
            petites: vec![None; reste],
            lueurs: vec![None; reste],
            reste,
            grandes: Vec::new(),
            attendues: Vec::new(),
            demande,
            recu,
        }
    }
    /// Takes what was read since the last picture of the window.
    pub fn recois(&mut self, ctx: &Context) {
        while let Ok((i, grande, vue)) = self.recu.try_recv() {
            let lisse = TextureOptions {
                mipmap_mode: (!grande).then_some(TextureFilter::Linear),
                ..TextureOptions::LINEAR
            };
            let (vue, floue) = vue.map_or((None, None), |[v, f]| (Some(v), Some(f)));
            let t = vue.map(|v| ctx.load_texture(format!("plan-{i}-{grande}"), v, lisse));
            if !grande {
                self.reste -= 1;
                self.petites[i] = t;
                self.lueurs[i] = floue.map(|f| {
                    ctx.load_texture(format!("plan-{i}-lueur"), f, TextureOptions::LINEAR)
                });
            } else if let Some(g) = self.grandes.iter_mut().find(|g| g.0 == i) {
                // A scene that has no picture has been looked at too.
                self.attendues.retain(|a| *a != i);
                g.1 = t;
            }
        }
    }
    pub fn petite(&self, i: usize) -> Option<&TextureHandle> {
        self.petites.get(i)?.as_ref()
    }
    pub fn lueur(&self, i: usize) -> Option<&TextureHandle> {
        self.lueurs.get(i)?.as_ref()
    }
    /// The best picture there is now.
    pub fn grande(&self, i: usize) -> Option<&TextureHandle> {
        self.grandes
            .iter()
            .find(|g| g.0 == i)
            .and_then(|g| g.1.as_ref())
            .or_else(|| self.petite(i))
    }
    pub fn regarde(&mut self, i: usize) {
        for i in [i + 1, i] {
            if i >= self.petites.len() {
                continue;
            }
            let g = match self.grandes.iter().position(|g| g.0 == i) {
                Some(k) => self.grandes.remove(k),
                None => {
                    let _ = self.demande.send(Demande::Grande(i));
                    self.attendues.push(i);
                    (i, None)
                }
            };
            self.grandes.push(g);
        }
        while self.grandes.len() > GARDEES {
            self.grandes.remove(0);
        }
    }
    /// Read again without leaving the old picture before the new one is there.
    pub fn redessine(&mut self, i: usize, fichier: PathBuf) {
        if i < self.petites.len() {
            self.reste += 1;
            let _ = self.demande.send(Demande::Neuve(i, fichier));
        }
    }
    pub fn nombre(&self) -> usize {
        self.petites.len()
    }
    /// The scenes were moved: each keeps its picture.
    pub fn suit(&mut self, i: usize, g: crate::film::Geste) {
        if self.reste > 0 || i >= self.petites.len() {
            return;
        }
        for l in [&mut self.petites, &mut self.lueurs] {
            g.range(l, i);
        }
        // The large ones are read again from their files, in the new order.
        self.grandes.clear();
        let _ = self.demande.send(Demande::Ordre(i, g));
    }
    /// All that is awaited has come.
    pub fn pretes(&self) -> bool {
        self.reste == 0
            && self
                .attendues
                .iter()
                .all(|a| !self.grandes.iter().any(|g| g.0 == *a))
    }
}
