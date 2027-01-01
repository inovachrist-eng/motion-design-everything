//! A finished video, played in the window with its sound. FFmpeg reads it, so nothing depends on the computer's own
//! players. The sound leads: a picture that is late is left aside, never the voice.

use crate::son::{outil, Son};
use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use ms_films::pictures::Reel;
use std::io::Read;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};

const PAR_SECONDE: f64 = 30.0;
/// Pictures read ahead. Each one weighs 3.5 MB.
const AVANCE: usize = 4;

struct Flux {
    recu: Receiver<ColorImage>,
    debut: f32,
    /// When the first picture was shown.
    depart: Option<f64>,
    son: Option<Son>,
    suivante: Option<ColorImage>,
    rang: u64,
    joue: bool,
    /// When it was asked for, until its first picture is there.
    demande: Option<std::time::Instant>,
}
/// The hand has stopped on a moment: seconds without a move.
const REPOS: f64 = 0.12;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ModeApercu {
    #[default]
    Auto,
    Proxy,
    Hd,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QualiteApercu {
    Proxy,
    Hd,
}

fn pair_u32(v: f32) -> u32 {
    ((v / 2.0).round() as u32 * 2).max(2)
}

fn borne_long_edge(native: [u32; 2], max_edge: u32) -> [u32; 2] {
    let [w, h] = [native[0].max(2), native[1].max(2)];
    let long = w.max(h);
    let scale = if long > max_edge {
        max_edge as f32 / long as f32
    } else {
        1.0
    };
    [pair_u32(w as f32 * scale), pair_u32(h as f32 * scale)]
}

/// Adaptive smart preview resolution:
/// - `Auto`: `Proxy` (<= 640px long edge) while playing/scrubbing, `Hd` (<= 1920px long edge) when paused/settled.
/// - `Proxy`: always `Proxy`.
/// - `Hd`: always `Hd`.
pub fn taille_pour(
    mode: ModeApercu,
    joue: bool,
    glisse: bool,
    native: [u32; 2],
) -> (QualiteApercu, [u32; 2]) {
    let qualite = match mode {
        ModeApercu::Auto if joue || glisse => QualiteApercu::Proxy,
        ModeApercu::Auto => QualiteApercu::Hd,
        ModeApercu::Proxy => QualiteApercu::Proxy,
        ModeApercu::Hd => QualiteApercu::Hd,
    };
    let max_edge = match qualite {
        QualiteApercu::Proxy => 640,
        QualiteApercu::Hd => 1920,
    };
    (qualite, borne_long_edge(native, max_edge))
}

pub struct Lecteur {
    ffmpeg: PathBuf,
    pub fichier: PathBuf,
    native: [u32; 2],
    taille: [usize; 2],
    qualite: QualiteApercu,
    hd_taille: [usize; 2],
    flux: Option<Flux>,
    image: Option<TextureHandle>,
    bobine: Option<Reel>,
    /// The moment to draw exactly, and when the hand last moved.
    vise: Option<(f32, f64)>,
}
pub enum Tour {
    /// Second of the video that is on screen.
    A(f32),
    Fini,
    /// Nothing is being read.
    Pose,
}

impl Lecteur {
    /// `format`: width over height.
    pub fn new(ffmpeg: PathBuf, fichier: PathBuf, format: f32) -> Self {
        let pair = |v: f32| pair_u32(v);
        let native = if format >= 1.0 {
            [1920, pair(1920.0 / format)]
        } else {
            [pair(1920.0 * format), 1920]
        };
        let (qualite, hd) = taille_pour(ModeApercu::Auto, false, false, native);
        let hd_taille = [hd[0] as usize, hd[1] as usize];
        Self {
            ffmpeg,
            fichier,
            native,
            taille: hd_taille,
            qualite,
            hd_taille,
            flux: None,
            image: None,
            bobine: None,
            vise: None,
        }
    }
    pub fn native(&self) -> [u32; 2] {
        self.native
    }
    pub fn qualite(&self) -> QualiteApercu {
        self.qualite
    }
    pub fn set_taille(&mut self, taille: [usize; 2], qualite: QualiteApercu) {
        self.taille = taille;
        self.qualite = qualite;
        if qualite == QualiteApercu::Hd {
            self.hd_taille = taille;
        }
    }
    #[allow(dead_code)]
    pub fn set_settle_taille(&mut self, taille: [usize; 2]) {
        self.hd_taille = taille;
    }
    pub fn apprend(&mut self, b: Reel) {
        self.bobine = Some(b);
    }
    fn pose(&mut self, ctx: &Context, i: ColorImage) {
        match &mut self.image {
            Some(t) => t.set(i, TextureOptions::LINEAR),
            None => self.image = Some(ctx.load_texture("video", i, TextureOptions::LINEAR)),
        }
    }
    /// The hand moves on the film: the nearest small picture now, the exact one when it rests.
    pub fn glisse(&mut self, ctx: &Context, t: f32) {
        let depart = std::time::Instant::now();
        let petite = self.bobine.as_ref().and_then(|b| {
            let rang = (f64::from(t) / b.step) as usize;
            let f = b.pictures.get(rang.min(b.pictures.len().checked_sub(1)?))?;
            let i = image::load_from_memory_with_format(f, image::ImageFormat::Jpeg).ok()?;
            let i = i.to_rgba8();
            let taille = [i.width() as usize, i.height() as usize];
            Some(ColorImage::from_rgba_unmultiplied(taille, &i))
        });
        if let Some(i) = petite {
            // An older picture on its way would take the hand back.
            self.flux = None;
            self.pose(ctx, i);
            let ms = depart.elapsed().as_secs_f32() * 1000.0;
            tracing::debug!(target: "glisse", ms, "petite image");
            self.vise = Some((t, ctx.input(|i| i.time)));
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(REPOS));
        } else if !self.occupe() {
            self.va(ctx, t, false);
        } else {
            self.vise = Some((t, ctx.input(|i| i.time)));
        }
    }
    pub fn image(&self) -> Option<&TextureHandle> {
        self.image.as_ref()
    }
    /// Reads from a moment. Without `joue`: one picture, no sound.
    pub fn va(&mut self, ctx: &Context, t: f32, joue: bool) {
        self.vise = None;
        let [l, h] = self.taille;
        let mut c = outil(&self.ffmpeg);
        c.args(["-v", "quiet", "-ss", &format!("{t:.3}"), "-i"])
            .arg(&self.fichier);
        if !joue {
            c.args(["-frames:v", "1"]);
        }
        c.args(["-an", "-r", "30", "-vf"])
            .arg(format!(
                "scale={l}:{h}:force_original_aspect_ratio=decrease,pad={l}:{h}:-1:-1"
            ))
            .args(["-f", "rawvideo", "-pix_fmt", "rgba", "-"]);
        let (envoi, recu) = sync_channel(AVANCE);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let Ok(mut enfant) = c.stdout(Stdio::piped()).spawn() else {
                return;
            };
            let mut source = enfant.stdout.take().expect("piped");
            let mut points = vec![0; l * h * 4];
            while source.read_exact(&mut points).is_ok() {
                let i = ColorImage::from_rgba_premultiplied([l, h], &points);
                if envoi.send(i).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
            let _ = enfant.kill();
            let _ = enfant.wait();
            drop(envoi);
            ctx.request_repaint();
        });
        self.flux = Some(Flux {
            recu,
            debut: t,
            depart: None,
            son: None,
            suivante: None,
            rang: 0,
            joue,
            demande: Some(std::time::Instant::now()),
        });
    }
    /// A picture is on its way.
    pub fn occupe(&self) -> bool {
        self.flux.is_some()
    }
    /// Shows the picture of this moment.
    pub fn avance(&mut self, ctx: &Context) -> Tour {
        let maintenant = ctx.input(|i| i.time);
        if let Some((t, quand)) = self.vise {
            if maintenant - quand >= REPOS && self.flux.is_none() {
                self.va(ctx, t, false);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(REPOS));
            }
        }
        let Some(f) = &mut self.flux else {
            return Tour::Pose;
        };
        let mut montre = None;
        let mut fini = false;
        let ecoule = loop {
            if f.suivante.is_none() {
                match f.recu.try_recv() {
                    Ok(i) => f.suivante = Some(i),
                    Err(TryRecvError::Disconnected) => fini = true,
                    Err(TryRecvError::Empty) => {}
                }
            }
            if f.suivante.is_some() && f.depart.is_none() {
                f.depart = Some(maintenant);
                if let Some(d) = f.demande.take() {
                    let first_ms = d.elapsed().as_millis() as u64;
                    let playing = u64::from(f.joue);
                    let width = self.taille[0];
                    let height = self.taille[1];
                    tracing::info!(
                        target: "mesure",
                        duration_ms = first_ms,
                        first_ms,
                        playing,
                        width,
                        height,
                        backend = "wgpu",
                        "première image"
                    );
                }
                f.son = f
                    .joue
                    .then(|| Son::joue(self.ffmpeg.clone(), self.fichier.clone(), f.debut, ctx));
            }
            let horloge = f.depart.map_or(0.0, |d| maintenant - d);
            let ecoule = match &f.son {
                Some(s) if s.compte() => s.entendu(),
                // The sound card opens: the first picture waits for it, a second at most.
                Some(s) if !s.fini() && horloge < 1.0 => 0.0,
                // The sound ends before the picture.
                Some(s) if s.entendu() > 0.0 => s.entendu().max(horloge),
                _ => horloge,
            };
            if f.suivante.is_none() || f.rang as f64 / PAR_SECONDE > ecoule {
                break ecoule;
            }
            montre = f.suivante.take();
            f.rang += 1;
        };
        let (joue, debut, vide) = (f.joue, f.debut, f.suivante.is_none());
        if let Some(i) = montre {
            self.pose(ctx, i);
        }
        let t = debut + ecoule as f32;
        if fini && vide {
            let vu = joue;
            self.flux = None;
            return if vu { Tour::Fini } else { Tour::Pose };
        }
        ctx.request_repaint();
        Tour::A(if joue { t } else { debut })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_of_the_hand_shows_its_picture_at_once() {
        let photo = image::RgbImage::from_fn(480, 270, |x, y| {
            image::Rgb([
                (x * 7 % 256) as u8,
                (y * 5 % 256) as u8,
                (x * y % 256) as u8,
            ])
        });
        let mut jpeg = std::io::Cursor::new(Vec::new());
        photo
            .write_to(&mut jpeg, image::ImageFormat::Jpeg)
            .expect("a picture");
        let mut l = Lecteur::new("ffmpeg".into(), "rien.mp4".into(), 16.0 / 9.0);
        l.apprend(Reel {
            step: 0.25,
            pictures: std::sync::Arc::new(vec![jpeg.into_inner(); 40]),
        });
        let ctx = Context::default();
        let quickest = [0.1, 4.0, 60.0].map(|t| {
            let start = std::time::Instant::now();
            l.glisse(&ctx, t);
            assert!(l.image().is_some());
            start.elapsed()
        });
        println!("{quickest:?}");
        assert!(quickest.iter().min().unwrap().as_millis() < 100);
    }
}
