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

/// Une scène ouverte, et l'encodeur qui reçoit ses images quand il y en a un.
pub struct Seance {
    pub a: Atelier,
    pub images: usize,
    film: Option<Film>,
    debut: Instant,
}
impl Seance {
    pub fn nouvelle(a: Atelier, film: Option<Film>) -> Seance {
        Seance {
            a,
            film,
            debut: Instant::now(),
            images: 0,
        }
    }
    pub fn image(&mut self, c: &Carte, t: f32) -> Result<(), String> {
        self.a.dessine(c, t);
        self.images += 1;
        self.a.envoie(c);
        while self.a.en_attente() > EN_VOL {
            self.sort(c)?;
        }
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
        Ok(
            json!({ "ferme": { "images": self.images, "ms": self.debut.elapsed().as_millis() as u64 } }),
        )
    }
}
