//! Les images dessinées vont droit à FFmpeg, sans passer par un fichier.
use crate::rendu::{Atelier, Carte};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::Instant;

/// Images dessinées avant la première lue : la carte et l'encodeur travaillent en même temps.
/// Une seule : au-delà, le pilote bloque par à-coups jusqu'à 80 ms, et rien ne va plus vite.
const EN_VOL: usize = 1;

/// L'encodeur, nourri par un fil à part.
pub struct Film {
    ff: Child,
    donne: Option<SyncSender<Vec<u8>>>,
    rend: Receiver<Vec<u8>>,
    fil: Option<std::thread::JoinHandle<std::io::Result<()>>>,
    mots: Option<std::thread::JoinHandle<String>>,
}
impl Film {
    pub fn ouvre(args: &[String]) -> Result<Film, String> {
        let mut c = Command::new(&args[0]);
        c.args(&args[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000 | 0x0000_4000);
        let mut ff = c
            .spawn()
            .map_err(|e| format!("{} ne démarre pas : {e}", args[0]))?;
        let mut entree = ff.stdin.take().expect("entrée ouverte");
        let mut plainte = ff.stderr.take().expect("sortie ouverte");
        let (donne, recoit) = sync_channel::<Vec<u8>>(3);
        let (rendu, rend) = sync_channel::<Vec<u8>>(8);
        let fil = std::thread::spawn(move || {
            for i in recoit {
                entree.write_all(&i)?;
                let _ = rendu.try_send(i);
            }
            Ok(())
        });
        let mots = std::thread::spawn(move || {
            let mut s = vec![];
            let _ = plainte.read_to_end(&mut s);
            let s = String::from_utf8_lossy(&s).into_owned();
            s.chars()
                .skip(s.chars().count().saturating_sub(600))
                .collect()
        });
        Ok(Film {
            ff,
            donne: Some(donne),
            rend,
            fil: Some(fil),
            mots: Some(mots),
        })
    }
    fn image(&mut self, a: &mut Atelier, c: &Carte) -> Result<(), String> {
        let mut o = self.rend.try_recv().unwrap_or_default();
        a.recoit(c, &mut o)?;
        if self.donne.as_ref().is_none_or(|d| d.send(o).is_err()) {
            return Err(self
                .ferme()
                .err()
                .unwrap_or_else(|| "FFmpeg s'est arrêté avant la fin".into()));
        }
        Ok(())
    }
    fn ferme(&mut self) -> Result<(), String> {
        drop(self.donne.take());
        let ecrit = self.fil.take().map(|f| f.join());
        let fin = self.ff.wait().map_err(|e| e.to_string())?;
        let mots = self
            .mots
            .take()
            .and_then(|m| m.join().ok())
            .unwrap_or_default();
        match ecrit {
            // FFmpeg qui a toutes ses images peut fermer avant la dernière : c'est lui qui dit si tout va bien.
            Some(Ok(_)) if fin.success() => Ok(()),
            _ => Err(format!("FFmpeg s'est arrêté ({fin}) : {}", mots.trim())),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MetriquesRendu {
    pub images: u32,
    pub total_ms: f64,
    pub avg_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
}

pub fn calcule_metriques(samples_ms: &[f64]) -> MetriquesRendu {
    if samples_ms.is_empty() {
        return MetriquesRendu {
            images: 0,
            total_ms: 0.0,
            avg_ms: 0.0,
            p50_ms: 0.0,
            p95_ms: 0.0,
            p99_ms: 0.0,
            max_ms: 0.0,
        };
    }
    let mut sorted = samples_ms.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let total_ms: f64 = sorted.iter().sum();
    let avg_ms = total_ms / sorted.len() as f64;
    let pct = |p: f64| -> f64 {
        let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    };
    MetriquesRendu {
        images: sorted.len() as u32,
        total_ms,
        avg_ms,
        p50_ms: pct(0.50),
        p95_ms: pct(0.95),
        p99_ms: pct(0.99),
        max_ms: *sorted.last().unwrap(),
    }
}

/// Une scène ouverte, et l'encodeur qui reçoit ses images quand il y en a un.
pub struct Seance {
    pub a: Atelier,
    pub images: usize,
    film: Option<Film>,
    debut: Instant,
    durees_ms: Vec<f64>,
}
impl Seance {
    pub fn nouvelle(a: Atelier, film: Option<Film>) -> Seance {
        Seance {
            a,
            film,
            debut: Instant::now(),
            images: 0,
            durees_ms: Vec::new(),
        }
    }
    pub fn image(&mut self, c: &Carte, t: f32) -> Result<(), String> {
        let t0 = Instant::now();
        self.a.dessine(c, t);
        self.images += 1;
        self.a.envoie(c);
        while self.a.en_attente() > EN_VOL {
            self.sort(c)?;
        }
        self.durees_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        Ok(())
    }
    fn sort(&mut self, c: &Carte) -> Result<(), String> {
        match &mut self.film {
            Some(f) => f.image(&mut self.a, c),
            None => self.a.recoit(c, &mut vec![]),
        }
    }
    pub fn ferme(mut self, c: &Carte) -> Result<Value, String> {
        while self.a.en_attente() > 0 {
            self.sort(c)?;
        }
        if let Some(mut f) = self.film.take() {
            f.ferme()?;
        }
        let m = calcule_metriques(&self.durees_ms);
        Ok(json!({
            "ferme": {
                "images": self.images,
                "ms": self.debut.elapsed().as_millis() as u64,
                "avg_ms": m.avg_ms,
                "p50_ms": m.p50_ms,
                "p95_ms": m.p95_ms,
                "p99_ms": m.p99_ms,
                "max_ms": m.max_ms,
            }
        }))
    }
}
