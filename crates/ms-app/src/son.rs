//! Sound, heard as it is read: FFmpeg reads any file, the sound card plays it. Nothing is written on the disk.

use eframe::egui::Context;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Duration;

const PAR_SECONDE: usize = 48_000;
/// Two ears, two bytes each.
const POIDS: usize = 4;
/// A tenth of a second.
const BLOC: usize = PAR_SECONDE * POIDS / 10;

/// A program of the package, started without a black window.
pub fn outil(p: &Path) -> Command {
    let mut c = Command::new(p);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c.stdin(Stdio::null()).stderr(Stdio::null());
    c
}

#[derive(Default)]
struct Etat {
    arret: AtomicBool,
    /// Thousandths of a second already heard.
    entendu: AtomicU64,
    /// 0: being opened. 1: heard. 2: over, or there was no sound at all.
    phase: AtomicU8,
}
/// Stops when it is let go.
pub struct Son(Arc<Etat>);
impl Drop for Son {
    fn drop(&mut self) {
        self.0.arret.store(true, Relaxed);
    }
}
impl Son {
    pub fn joue(ffmpeg: PathBuf, fichier: PathBuf, debut: f32, ctx: &Context) -> Self {
        let (e, ctx) = (Arc::new(Etat::default()), ctx.clone());
        let ici = e.clone();
        std::thread::spawn(move || {
            lis_et_joue(&ffmpeg, &fichier, debut, &ici);
            ici.phase.store(2, Relaxed);
            ctx.request_repaint();
        });
        Self(e)
    }
    pub fn entendu(&self) -> f64 {
        self.0.entendu.load(Relaxed) as f64 / 1000.0
    }
    pub fn fini(&self) -> bool {
        self.0.phase.load(Relaxed) == 2
    }
    /// There is something to hear, or there will be in a moment.
    pub fn compte(&self) -> bool {
        self.0.phase.load(Relaxed) == 1
    }
}

fn remplis(de: &mut impl Read, bloc: &mut [u8]) -> usize {
    let mut n = 0;
    while n < bloc.len() {
        match de.read(&mut bloc[n..]) {
            Ok(0) | Err(_) => break,
            Ok(k) => n += k,
        }
    }
    n
}

fn lis_et_joue(ffmpeg: &Path, fichier: &Path, debut: f32, e: &Etat) {
    let mut c = outil(ffmpeg);
    c.args(["-v", "quiet", "-ss", &format!("{debut:.3}"), "-i"])
        .arg(fichier)
        .args(["-vn", "-f", "s16le", "-ac", "2", "-ar", "48000", "-"]);
    let Ok(mut enfant) = c.stdout(Stdio::piped()).spawn() else {
        return;
    };
    let mut source = enfant.stdout.take().expect("piped");
    let mut bloc = vec![0; BLOC];
    let mut n = remplis(&mut source, &mut bloc);
    if n > 0 {
        if let Some(mut s) = sortie::Sortie::ouvre() {
            while n > 0 && !e.arret.load(Relaxed) && s.pousse(&bloc[..n], e) {
                n = remplis(&mut source, &mut bloc);
            }
            s.finis(e);
        }
    }
    let _ = enfant.kill();
    let _ = enfant.wait();
}

/// The shape of a sound: `n` heights from 0 to 1, the loudest being 1.
pub fn forme(ffmpeg: &Path, fichier: &Path, n: usize) -> Option<Vec<f32>> {
    let mut c = outil(ffmpeg);
    c.args(["-v", "quiet", "-i"])
        .arg(fichier)
        // Ten minutes are enough to draw its shape.
        .args([
            "-vn", "-t", "600", "-f", "s16le", "-ac", "1", "-ar", "4000", "-",
        ]);
    let lu = c.output().ok()?.stdout;
    let points: Vec<f32> = lu
        .as_chunks()
        .0
        .iter()
        .map(|b| f32::from(i16::from_le_bytes(*b)) / 32_768.0)
        .collect();
    (!points.is_empty()).then(|| hauteurs(&points, n))
}
pub fn hauteurs(points: &[f32], n: usize) -> Vec<f32> {
    let pas = (points.len() / n).max(1);
    let tout: Vec<f32> = (0..n)
        .map(|i| {
            let b = &points[(i * pas).min(points.len())..((i + 1) * pas).min(points.len())];
            (b.iter().map(|p| p * p).sum::<f32>() / pas as f32).sqrt()
        })
        .collect();
    let fort = tout.iter().copied().fold(1e-6, f32::max);
    tout.iter().map(|h| h / fort).collect()
}

#[cfg(windows)]
mod sortie {
    use super::*;
    use windows_sys::Win32::Media::Audio::*;
    use windows_sys::Win32::Media::{MMTIME, TIME_BYTES};

    const TOUR: usize = 5;
    /// The card of the computer, and the blocks lent to it. Windows keeps their address: the list never grows.
    pub struct Sortie {
        h: HWAVEOUT,
        blocs: Vec<(WAVEHDR, Vec<u8>)>,
        suivant: usize,
    }
    const TETE: u32 = size_of::<WAVEHDR>() as u32;
    impl Sortie {
        pub fn ouvre() -> Option<Self> {
            let f = WAVEFORMATEX {
                wFormatTag: 1,
                nChannels: 2,
                nSamplesPerSec: PAR_SECONDE as u32,
                nAvgBytesPerSec: (PAR_SECONDE * POIDS) as u32,
                nBlockAlign: POIDS as u16,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut h: HWAVEOUT = std::ptr::null_mut();
            // SAFETY: both pointers live for the call, and nothing is called back.
            let r = unsafe { waveOutOpen(&raw mut h, WAVE_MAPPER, &raw const f, 0, 0, 0) };
            // SAFETY: a header of zeros is the empty header Windows expects.
            let vide = || (unsafe { std::mem::zeroed::<WAVEHDR>() }, Vec::new());
            (r == 0).then(|| Self {
                h,
                blocs: (0..TOUR).map(|_| vide()).collect(),
                suivant: 0,
            })
        }
        fn entends(&self, e: &Etat) {
            // SAFETY: `t` is a plain structure, filled by the call.
            unsafe {
                let mut t: MMTIME = std::mem::zeroed();
                t.wType = TIME_BYTES;
                if waveOutGetPosition(self.h, &raw mut t, size_of::<MMTIME>() as u32) == 0 {
                    let ms = u64::from(t.u.cb) * 1000 / (PAR_SECONDE * POIDS) as u64;
                    e.entendu.store(ms, Relaxed);
                    if ms > 0 {
                        e.phase.store(1, Relaxed);
                    }
                }
            }
        }
        fn libre(&self, i: usize) -> bool {
            let f = self.blocs[i].0.dwFlags;
            f == 0 || f & WHDR_DONE != 0
        }
        /// Waits for a free place, then gives the block. False when the person stopped it.
        pub fn pousse(&mut self, sons: &[u8], e: &Etat) -> bool {
            while !self.libre(self.suivant) {
                if e.arret.load(Relaxed) {
                    return false;
                }
                self.entends(e);
                std::thread::sleep(Duration::from_millis(8));
            }
            let (h, b) = (self.h, &mut self.blocs[self.suivant]);
            // SAFETY: the block is no longer held by the card, and stays at its place until `drop`.
            let r = unsafe {
                if b.0.dwFlags != 0 {
                    waveOutUnprepareHeader(h, &raw mut b.0, TETE);
                }
                b.1.clear();
                b.1.extend_from_slice(sons);
                b.0 = std::mem::zeroed();
                b.0.lpData = b.1.as_mut_ptr();
                b.0.dwBufferLength = b.1.len() as u32;
                waveOutPrepareHeader(h, &raw mut b.0, TETE);
                waveOutWrite(h, &raw mut b.0, TETE)
            };
            self.suivant = (self.suivant + 1) % TOUR;
            r == 0
        }
        /// Lets the last blocks be heard.
        pub fn finis(&self, e: &Etat) {
            while !e.arret.load(Relaxed) && !(0..TOUR).all(|i| self.libre(i)) {
                self.entends(e);
                std::thread::sleep(Duration::from_millis(8));
            }
        }
    }
    impl Drop for Sortie {
        fn drop(&mut self) {
            // SAFETY: the reset gives every block back before their memory goes.
            unsafe {
                waveOutReset(self.h);
                for b in &mut self.blocs {
                    if b.0.dwFlags != 0 {
                        waveOutUnprepareHeader(self.h, &raw mut b.0, TETE);
                    }
                }
                waveOutClose(self.h);
            }
        }
    }
}

/// Every Linux desktop has one of these programs; the window needs no sound library of its own to start.
#[cfg(not(windows))]
mod sortie {
    use super::*;
    use std::io::Write;
    use std::process::Child;
    use std::time::Instant;

    pub struct Sortie {
        enfant: Child,
        depuis: Instant,
        donne: f64,
    }
    impl Sortie {
        pub fn ouvre() -> Option<Self> {
            let essais: [(&str, &[&str]); 3] = [
                (
                    "pacat",
                    &[
                        "--format=s16le",
                        "--rate=48000",
                        "--channels=2",
                        "--latency-msec=80",
                    ],
                ),
                (
                    "pw-cat",
                    &["-p", "--format=s16", "--rate=48000", "--channels=2", "-"],
                ),
                (
                    "aplay",
                    &["-q", "-t", "raw", "-f", "S16_LE", "-c", "2", "-r", "48000"],
                ),
            ];
            let enfant = essais.iter().find_map(|(nom, args)| {
                outil(Path::new(nom))
                    .args(*args)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .spawn()
                    .ok()
            })?;
            Some(Self {
                enfant,
                depuis: Instant::now(),
                donne: 0.0,
            })
        }
        fn entends(&self, e: &Etat) {
            let s = self.depuis.elapsed().as_secs_f64().min(self.donne);
            e.entendu.store((s * 1000.0) as u64, Relaxed);
            e.phase.store(1, Relaxed);
        }
        pub fn pousse(&mut self, sons: &[u8], e: &Etat) -> bool {
            let ecrit = self
                .enfant
                .stdin
                .as_mut()
                .is_some_and(|s| s.write_all(sons).is_ok());
            self.donne += sons.len() as f64 / (PAR_SECONDE * POIDS) as f64;
            // Never far ahead of the ear: a pause must be heard at once.
            while self.donne - self.depuis.elapsed().as_secs_f64() > 0.4 {
                if e.arret.load(Relaxed) {
                    return false;
                }
                self.entends(e);
                std::thread::sleep(Duration::from_millis(8));
            }
            ecrit
        }
        pub fn finis(&self, e: &Etat) {
            while !e.arret.load(Relaxed) && self.depuis.elapsed().as_secs_f64() < self.donne {
                self.entends(e);
                std::thread::sleep(Duration::from_millis(8));
            }
        }
    }
    impl Drop for Sortie {
        fn drop(&mut self) {
            let _ = self.enfant.kill();
            let _ = self.enfant.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_is_drawn_by_its_strength() {
        let points: Vec<f32> = (0..1000).map(|i| if i < 500 { 0.1 } else { 0.4 }).collect();
        let h = hauteurs(&points, 4);
        assert!((h[0] - 0.25).abs() < 0.01 && (h[3] - 1.0).abs() < 0.01);
        assert_eq!(hauteurs(&[], 3), [0.0; 3]);
    }
    #[test]
    fn a_file_without_sound_ends_at_once() {
        let s = Son::joue(
            "ffmpeg-absent".into(),
            "rien.wav".into(),
            0.0,
            &Context::default(),
        );
        let depuis = std::time::Instant::now();
        while !s.fini() && depuis.elapsed().as_secs() < 5 {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(s.fini() && s.entendu() == 0.0);
    }
}
