//! The voice of the person, taken by the microphone while they speak, then written in the bar. Nothing is kept.

use crate::moteur::Moteur;
use crate::style::{self, l};
use eframe::egui::Context;
use ms_films::ears;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Instant;

const PAR_SECONDE: usize = 16_000;
/// A request longer than this is not a request.
const LONG: usize = 180;

#[derive(Default)]
struct Partage {
    fini: AtomicBool,
    jete: AtomicBool,
    comprend: AtomicBool,
    /// The strength of the last moment, from 0 to 1000.
    niveau: AtomicU32,
}
/// Stops when it is let go.
pub struct Ecoute {
    p: Arc<Partage>,
    recu: Receiver<Result<String, String>>,
    pub depuis: Instant,
}
impl Drop for Ecoute {
    fn drop(&mut self) {
        self.p.jete.store(true, Relaxed);
        self.p.fini.store(true, Relaxed);
    }
}
impl Ecoute {
    pub fn commence(m: &Moteur, ctx: &Context) -> Self {
        let (p, (envoi, recu)) = (Arc::new(Partage::default()), channel());
        let (ici, m, ctx) = (p.clone(), m.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = prends(&ici, &ctx).and_then(|voix| {
                if ici.jete.load(Relaxed) {
                    return Ok(String::new());
                }
                ici.comprend.store(true, Relaxed);
                ctx.request_repaint();
                ecris(&m, &voix)
            });
            let _ = envoi.send(r);
            ctx.request_repaint();
        });
        Self {
            p,
            recu,
            depuis: Instant::now(),
        }
    }
    /// The person has said everything: what was heard becomes words.
    pub fn finis(&self) {
        self.p.fini.store(true, Relaxed);
    }
    pub fn comprend(&self) -> bool {
        self.p.comprend.load(Relaxed)
    }
    pub fn niveau(&self) -> f32 {
        self.p.niveau.load(Relaxed) as f32 / 1000.0
    }
    pub fn recois(&self) -> Option<Result<String, String>> {
        self.recu.try_recv().ok()
    }
}

/// The voice, until the person stops.
fn prends(p: &Partage, ctx: &Context) -> Result<Vec<i16>, String> {
    let mut entree = entree::Entree::ouvre()?;
    let (mut voix, mut fort) = (Vec::new(), 0u16);
    while !p.fini.load(Relaxed) && voix.len() < LONG * PAR_SECONDE {
        let bloc = entree.lis(p)?;
        if bloc.is_empty() {
            continue;
        }
        let haut = bloc.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        fort = fort.max(haut);
        let force = bloc
            .iter()
            .map(|s| (f32::from(*s) / 32_768.0).powi(2))
            .sum::<f32>();
        let force = (force / bloc.len() as f32).sqrt();
        p.niveau
            .store(((force * 6.0).min(1.0) * 1000.0) as u32, Relaxed);
        voix.extend(bloc);
        ctx.request_repaint();
    }
    // Windows gives silence, not a refusal, to a program that may not listen.
    if fort < 40 && !p.jete.load(Relaxed) {
        return Err(muet());
    }
    Ok(voix)
}
fn muet() -> String {
    l(
        "Je n’ai rien entendu. Vérifie que ton micro est branché, et qu’il est permis dans Windows : Paramètres, Confidentialité, Microphone.",
        "I heard nothing. Check that your microphone is plugged in and allowed in Windows: Settings, Privacy, Microphone.",
    )
    .into()
}

fn entete(octets: u32) -> Vec<u8> {
    let mut t = b"RIFF".to_vec();
    t.extend((36 + octets).to_le_bytes());
    t.extend(b"WAVEfmt ");
    t.extend(16u32.to_le_bytes());
    for v in [1u16, 1] {
        t.extend(v.to_le_bytes());
    }
    t.extend((PAR_SECONDE as u32).to_le_bytes());
    t.extend((PAR_SECONDE as u32 * 2).to_le_bytes());
    for v in [2u16, 16] {
        t.extend(v.to_le_bytes());
    }
    t.extend(b"data");
    t.extend(octets.to_le_bytes());
    t
}
fn ecris(m: &Moteur, voix: &[i16]) -> Result<String, String> {
    let f = m
        .places()
        .data
        .join(format!("voix-{}.wav", ms_core::new_id()));
    let mut t = entete(voix.len() as u32 * 2);
    t.extend(voix.iter().flat_map(|s| s.to_le_bytes()));
    std::fs::write(&f, t).map_err(|e| e.to_string())?;
    let depart = Instant::now();
    let langue = if style::anglais() { "en" } else { "fr" };
    let dit = m.rt.block_on(ears::hear(m.places(), &f, langue));
    let _ = std::fs::remove_file(&f);
    let (heard_ms, seconds) = (
        depart.elapsed().as_millis() as u64,
        (voix.len() / PAR_SECONDE) as u64,
    );
    tracing::info!(target: "mesure", heard_ms, seconds, "dictée");
    match dit {
        Ok(d) if d.is_empty() => Err(l(
            "Je n’ai pas compris de mots. Parle plus près du micro.",
            "I understood no words. Speak closer to the microphone.",
        )
        .into()),
        r => r,
    }
}

#[cfg(windows)]
mod entree {
    use super::*;
    use std::time::Duration;
    use windows_sys::Win32::Media::Audio::*;

    const TOUR: usize = 4;
    /// A tenth of a second.
    const BLOC: usize = PAR_SECONDE / 10;
    const TETE: u32 = size_of::<WAVEHDR>() as u32;
    /// The microphone Windows uses by default. It keeps the address of the blocks: the list never grows.
    pub struct Entree {
        h: HWAVEIN,
        blocs: Vec<(WAVEHDR, Vec<i16>)>,
        suivant: usize,
        attend: Instant,
    }
    fn refus(code: u32) -> String {
        match code {
            // Used by another program that keeps it for itself.
            4 => l(
                "Un autre programme garde le micro. Ferme-le, puis réessaie.",
                "Another program keeps the microphone. Close it, then try again.",
            )
            .into(),
            2 | 6 => l("Aucun micro n’est branché.", "No microphone is plugged in.").into(),
            _ => l(
                "Windows refuse le micro. Permets-le dans Paramètres, Confidentialité, Microphone.",
                "Windows refuses the microphone. Allow it in Settings, Privacy, Microphone.",
            )
            .into(),
        }
    }
    impl Entree {
        pub fn ouvre() -> Result<Self, String> {
            // SAFETY: a plain question, without a pointer.
            if unsafe { waveInGetNumDevs() } == 0 {
                return Err(refus(2));
            }
            let f = WAVEFORMATEX {
                wFormatTag: 1,
                nChannels: 1,
                nSamplesPerSec: PAR_SECONDE as u32,
                nAvgBytesPerSec: PAR_SECONDE as u32 * 2,
                nBlockAlign: 2,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut h: HWAVEIN = std::ptr::null_mut();
            // SAFETY: both pointers live for the call, and nothing is called back.
            let r = unsafe { waveInOpen(&raw mut h, WAVE_MAPPER, &raw const f, 0, 0, 0) };
            if r != 0 {
                return Err(refus(r));
            }
            let mut e = Self {
                h,
                // SAFETY: a header of zeros is the empty header Windows expects.
                blocs: (0..TOUR)
                    .map(|_| (unsafe { std::mem::zeroed() }, vec![0; BLOC]))
                    .collect(),
                suivant: 0,
                attend: Instant::now(),
            };
            for i in 0..TOUR {
                e.prete(i);
            }
            // SAFETY: the microphone is open.
            match unsafe { waveInStart(e.h) } {
                0 => Ok(e),
                r => Err(refus(r)),
            }
        }
        fn prete(&mut self, i: usize) {
            let (h, b) = (self.h, &mut self.blocs[i]);
            // SAFETY: the block is not held by Windows here, and stays at its place until `drop`.
            unsafe {
                if b.0.dwFlags != 0 {
                    waveInUnprepareHeader(h, &raw mut b.0, TETE);
                }
                b.0 = std::mem::zeroed();
                b.0.lpData = b.1.as_mut_ptr().cast();
                b.0.dwBufferLength = (BLOC * 2) as u32;
                waveInPrepareHeader(h, &raw mut b.0, TETE);
                waveInAddBuffer(h, &raw mut b.0, TETE);
            }
        }
        /// The next tenth of a second, or nothing when the person stopped before it came.
        pub fn lis(&mut self, p: &Partage) -> Result<Vec<i16>, String> {
            let i = self.suivant;
            let marque = &raw const self.blocs[i].0.dwFlags;
            // SAFETY: Windows writes this mark from outside the program: it is read again at each turn.
            while unsafe { marque.read_volatile() } & WHDR_DONE == 0 {
                if p.fini.load(Relaxed) {
                    return Ok(Vec::new());
                }
                if self.attend.elapsed() > Duration::from_secs(4) {
                    return Err(muet());
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            self.attend = Instant::now();
            let n = (self.blocs[i].0.dwBytesRecorded as usize / 2).min(BLOC);
            let dit = self.blocs[i].1[..n].to_vec();
            self.prete(i);
            self.suivant = (i + 1) % TOUR;
            Ok(dit)
        }
    }
    impl Drop for Entree {
        fn drop(&mut self) {
            // SAFETY: the reset gives every block back before their memory goes.
            unsafe {
                waveInReset(self.h);
                for b in &mut self.blocs {
                    if b.0.dwFlags != 0 {
                        waveInUnprepareHeader(self.h, &raw mut b.0, TETE);
                    }
                }
                waveInClose(self.h);
            }
        }
    }
}

/// Every Linux desktop has one of these programs.
#[cfg(not(windows))]
mod entree {
    use super::*;
    use std::io::Read;
    use std::path::Path;
    use std::process::{Child, Stdio};

    pub struct Entree(Child);
    impl Entree {
        pub fn ouvre() -> Result<Self, String> {
            let essais: [(&str, &[&str]); 2] = [
                (
                    "parec",
                    &[
                        "--format=s16le",
                        "--rate=16000",
                        "--channels=1",
                        "--latency-msec=100",
                    ],
                ),
                (
                    "arecord",
                    &["-q", "-t", "raw", "-f", "S16_LE", "-c", "1", "-r", "16000"],
                ),
            ];
            let enfant = essais.iter().find_map(|(nom, args)| {
                let mut c = crate::son::outil(Path::new(nom));
                c.args(*args).stdout(Stdio::piped()).spawn().ok()
            });
            enfant.map(Self).ok_or_else(muet)
        }
        pub fn lis(&mut self, _: &Partage) -> Result<Vec<i16>, String> {
            let mut b = vec![0; PAR_SECONDE / 5];
            let lu = self
                .0
                .stdout
                .as_mut()
                .is_some_and(|s| s.read_exact(&mut b).is_ok());
            if !lu {
                return Err(muet());
            }
            Ok(b.as_chunks()
                .0
                .iter()
                .map(|c| i16::from_le_bytes(*c))
                .collect())
        }
    }
    impl Drop for Entree {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_of_the_voice_says_its_length() {
        let t = entete(32_000);
        assert_eq!((t.len(), &t[36..40]), (44, &b"data"[..]));
        assert_eq!(u32::from_le_bytes(t[24..28].try_into().unwrap()), 16_000);
    }
}
