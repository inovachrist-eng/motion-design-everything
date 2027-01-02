//! Drives the window by itself and keeps its pictures: how a movement is judged without a hand on the mouse.

use eframe::egui::{self, pos2, Event, Modifiers, PointerButton, Pos2, RawInput};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// A place for the pointer, and whether it presses once there.
#[derive(Clone)]
pub struct Etape {
    pub a: [f32; 2],
    pub clic: bool,
    /// The press is made with the right button.
    pub droit: bool,
    /// Words written once there. Between brackets, a key: `[F1]`, `[ctrl+K]`. After `@`, a file dropped on the window.
    pub ecrit: String,
}

/// `dossier` receives one PNG for each picture; with no `etapes`, a single one is kept.
#[derive(Clone)]
pub struct Essai {
    pub dossier: PathBuf,
    pub etapes: Vec<Etape>,
    /// Seconds to stay once all is pressed, one picture every four: an AI needs its time.
    pub attend: f32,
}

/// A file dropped by a trial.
#[derive(Debug)]
struct Depose(PathBuf);
impl egui::DroppedFile for Depose {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

const PAR_SECONDE: usize = 30;
const TRAJET: usize = 14;
const POSE: usize = 26;
/// Pictures left aside while the window settles.
const DEBUT: usize = 20;

pub struct Pilote {
    essai: Essai,
    image: usize,
    ecrites: Arc<AtomicUsize>,
    reste: Option<Instant>,
    suivante: usize,
}

impl Pilote {
    pub fn new(essai: Essai) -> Self {
        let _ = std::fs::create_dir_all(&essai.dossier);
        Self {
            essai,
            image: 0,
            ecrites: Arc::default(),
            reste: None,
            suivante: 0,
        }
    }
    fn total(&self) -> usize {
        self.essai.etapes.len() * (TRAJET + POSE) + 1
    }
    fn souris(&self, n: usize) -> Option<(Pos2, usize, Etape)> {
        let (k, reste) = (n / (TRAJET + POSE), n % (TRAJET + POSE));
        let vers = self.essai.etapes.get(k)?.clone();
        let de = if k == 0 {
            vers.a
        } else {
            self.essai.etapes[k - 1].a
        };
        let t = (reste as f32 / TRAJET as f32).min(1.0);
        let t = t * t * (3.0 - 2.0 * t);
        Some((
            pos2(
                de[0] + (vers.a[0] - de[0]) * t,
                de[1] + (vers.a[1] - de[1]) * t,
            ),
            reste,
            vers,
        ))
    }
    /// Time goes by equal steps, whatever the computer takes to draw.
    pub fn entree(&mut self, brut: &mut RawInput) {
        brut.time = Some(self.image as f64 / PAR_SECONDE as f64);
        brut.focused = true;
        brut.events.retain(|e| {
            !matches!(
                e,
                Event::PointerMoved(_) | Event::PointerGone | Event::MouseMoved(_)
            )
        });
        if let Some((p, reste, etape)) = self.image.checked_sub(DEBUT).and_then(|n| self.souris(n))
        {
            brut.events.push(Event::PointerMoved(p));
            let nom = etape
                .ecrit
                .strip_prefix('[')
                .and_then(|e| e.strip_suffix(']'));
            if let Some(nom) = nom.filter(|_| reste == TRAJET + 14) {
                let (avec, k) = nom.rsplit_once('+').unwrap_or(("", nom));
                if let Some(key) = egui::Key::from_name(k) {
                    let modifiers = Modifiers {
                        ctrl: avec.contains("ctrl"),
                        command: avec.contains("ctrl"),
                        shift: avec.contains("shift"),
                        alt: avec.contains("alt"),
                        ..Modifiers::NONE
                    };
                    brut.events.push(Event::Key {
                        key,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers,
                    });
                }
            } else if let Some(f) = etape.ecrit.strip_prefix('@') {
                if reste == TRAJET + 14 {
                    brut.dropped_files.push(Arc::new(Depose(f.into())));
                }
            } else if !etape.ecrit.is_empty() && nom.is_none() && reste == TRAJET + 14 {
                brut.events.push(Event::Text(etape.ecrit));
            }
            if etape.clic && (reste == TRAJET + 8 || reste == TRAJET + 11) {
                brut.events.push(Event::PointerButton {
                    pos: p,
                    button: if etape.droit {
                        PointerButton::Secondary
                    } else {
                        PointerButton::Primary
                    },
                    pressed: reste == TRAJET + 8,
                    modifiers: Modifiers::NONE,
                });
            }
        }
    }
    fn garde(&self, ctx: &egui::Context, n: usize) {
        let fichier = self.essai.dossier.join(format!("{n:04}.png"));
        let ecrites = self.ecrites.clone();
        ctx.request_screenshot(move |i| {
            let points: Vec<u8> = i.pixels().iter().flat_map(|p| p.to_array()).collect();
            let [l, h] = [i.width() as u32, i.height() as u32];
            if let Err(e) = image::save_buffer(&fichier, &points, l, h, image::ColorType::Rgba8) {
                eprintln!("{e}");
            }
            ecrites.fetch_add(1, Ordering::Relaxed);
        });
    }
    pub fn image(&mut self, ctx: &egui::Context, pret: bool) {
        ctx.request_repaint();
        if !pret && self.image == DEBUT - 1 {
            return;
        }
        let total = self.total();
        let fini = self.ecrites.load(Ordering::Relaxed) >= total;
        if fini && self.essai.attend > 0.0 {
            let t = self.reste.get_or_insert_with(Instant::now).elapsed();
            if t.as_secs_f32() < self.essai.attend {
                let n = total + t.as_secs() as usize / 4;
                if n >= self.suivante {
                    self.suivante = n + 1;
                    self.garde(ctx, n);
                }
                self.image += 1;
                return;
            }
        }
        if let Some(n) = self.image.checked_sub(DEBUT).filter(|n| *n < total) {
            self.garde(ctx, n);
        }
        self.image += 1;
        if fini || self.image > DEBUT + total + 200 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_goes_from_place_to_place() {
        let e = |x, clic| Etape {
            a: [x, 5.0],
            clic,
            droit: false,
            ecrit: String::new(),
        };
        let p = Pilote::new(Essai {
            dossier: PathBuf::new(),
            etapes: vec![e(10.0, false), e(50.0, true)],
            attend: 0.0,
        });
        assert_eq!(p.souris(0).unwrap().0.x, 10.0);
        assert_eq!(p.souris(TRAJET + POSE).unwrap().0.x, 10.0);
        assert_eq!(p.souris(2 * TRAJET + POSE).unwrap().0.x, 50.0);
        assert!(p.souris(2 * (TRAJET + POSE)).is_none());
    }
}
