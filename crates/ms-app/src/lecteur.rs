//! A finished video, played in the window with its sound. FFmpeg reads it, so nothing depends on the computer's own
//! players. The sound leads: a picture that is late is left aside, never the voice.

use crate::son::{outil, Son};
use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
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
}
pub struct Lecteur {
    ffmpeg: PathBuf,
    pub fichier: PathBuf,
    taille: [usize; 2],
    flux: Option<Flux>,
    image: Option<TextureHandle>,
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
        let pair = |v: f32| (v / 2.0).round() as usize * 2;
        let taille = if format >= 1.0 {
            [1280, pair(1280.0 / format)]
        } else {
            [pair(1080.0 * format), 1080]
        };
        Self {
            ffmpeg,
            fichier,
            taille,
            flux: None,
            image: None,
        }
    }
    pub fn image(&self) -> Option<&TextureHandle> {
        self.image.as_ref()
    }
    /// Reads from a moment. Without `joue`: one picture, no sound.
    pub fn va(&mut self, ctx: &Context, t: f32, joue: bool) {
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
        });
    }
    /// A picture is on its way.
    pub fn occupe(&self) -> bool {
        self.flux.is_some()
    }
    /// Shows the picture of this moment.
    pub fn avance(&mut self, ctx: &Context) -> Tour {
        let maintenant = ctx.input(|i| i.time);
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
        if let Some(i) = montre {
            match &mut self.image {
                Some(t) => t.set(i, TextureOptions::LINEAR),
                None => self.image = Some(ctx.load_texture("video", i, TextureOptions::LINEAR)),
            }
        }
        let t = f.debut + ecoule as f32;
        if fini && f.suivante.is_none() {
            let vu = f.joue;
            self.flux = None;
            return if vu { Tour::Fini } else { Tour::Pose };
        }
        ctx.request_repaint();
        Tour::A(if f.joue { t } else { f.debut })
    }
}
