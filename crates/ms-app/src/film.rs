//! What the window knows of a film: its text, its scenes on the clock, its sound.

use crate::style::l;
use ms_core::dis;
use ms_films::source::{scenes, Fault, Script};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub struct Calque {
    pub nom: String,
    /// Made for this film, not taken from the library.
    pub maison: bool,
}
pub struct Plan {
    pub cle: String,
    pub debut: f32,
    pub duree: f32,
    pub voix: String,
    pub calques: Vec<Calque>,
    /// Moments of the scene, in seconds of the film.
    pub reperes: Vec<f32>,
    /// It has a title of its own, before its length.
    titre: bool,
}
pub struct Film {
    pub fichier: PathBuf,
    pub titre: String,
    pub format: String,
    /// film.mdsl, as it is written.
    pub texte: String,
    /// What it gives once compiled, and where each scene is written.
    lu: Script,
    /// Why the film on the disk cannot be read in full.
    pub faute: Option<String>,
    pub plans: Vec<Plan>,
    /// Highest point of the voice, `ONDE` times each second, from 0 to 1.
    pub onde: Vec<f32>,
    /// The words of a recorded voice, and the second of the film where each begins.
    mots: Vec<(f32, String)>,
    avant: Vec<String>,
    apres: Vec<String>,
    /// The scenes another program has just written.
    pub touches: Vec<usize>,
    vu: Option<SystemTime>,
}
pub const ONDE: usize = 25;
/// The shortest scene, in seconds.
pub const COURT: f32 = 0.3;

fn plans(v: &Value) -> Vec<Plan> {
    let mut at = 0.0;
    let list = v["scenes"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    list.iter()
        .enumerate()
        .map(|(i, s)| {
            let duree = s["durationSec"].as_f64().unwrap_or(5.0) as f32;
            let debut = at;
            at += duree;
            let calques = s["layers"].as_array().into_iter().flatten();
            let reperes = s["cues"].as_array().into_iter().flatten();
            Plan {
                cle: s["id"]
                    .as_str()
                    .or(s["key"].as_str())
                    .map_or_else(|| format!("plan {}", i + 1), str::to_owned),
                debut,
                duree,
                voix: s["voiceover"].as_str().unwrap_or_default().to_owned(),
                calques: calques
                    .filter_map(|l| l["use"].as_str())
                    .map(|u| Calque {
                        nom: Path::new(u)
                            .file_stem()
                            .map_or(u.into(), |n| n.to_string_lossy().into_owned()),
                        maison: u.starts_with('.'),
                    })
                    .collect(),
                reperes: reperes
                    .filter_map(|c| c["atSec"].as_f64())
                    .map(|t| debut + t as f32)
                    .collect(),
                titre: s["title"].is_string(),
            }
        })
        .collect()
}

/// The voice as it is heard, from a plain 16-bit file. Anything else is shown without its shape.
fn onde(fichier: &Path) -> Option<Vec<f32>> {
    let b = std::fs::read(fichier).ok()?;
    if b.get(0..4)? != b"RIFF" || b.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut i, mut canaux, mut rythme) = (12, 0usize, 0usize);
    loop {
        let nom = b.get(i..i + 4)?;
        let long = u32::from_le_bytes(b.get(i + 4..i + 8)?.try_into().ok()?) as usize;
        let corps = i + 8;
        if nom == b"fmt " {
            let mot = |k: usize| Some(u16::from_le_bytes(b.get(k..k + 2)?.try_into().ok()?));
            if mot(corps)? != 1 || mot(corps + 14)? != 16 {
                return None;
            }
            canaux = mot(corps + 2)? as usize;
            rythme = u32::from_le_bytes(b.get(corps + 4..corps + 8)?.try_into().ok()?) as usize;
        } else if nom == b"data" {
            let pas = (canaux * rythme / ONDE * 2).max(2);
            let son = &b[corps..b.len().min(corps.saturating_add(long))];
            let haut = |c: &[u8]| {
                c.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|p| i16::from_le_bytes([p[0], p[1]]).unsigned_abs())
                    .max()
                    .unwrap_or(0) as f32
                    / 32768.0
            };
            return Some(son.chunks(pas).map(haut).collect());
        }
        i = corps + long + long % 2;
    }
}

/// What was heard in the recording, word by word, when it was listened to.
fn mots(dossier: &Path, v: &Value) -> Vec<(f32, String)> {
    if v["direction"]["audioTrack"].is_null() {
        return Vec::new();
    }
    let donnees = v["imports"]["data"].as_object().into_iter().flatten();
    let lu = donnees
        .filter(|(nom, _)| nom.ends_with("-mots"))
        .filter_map(|(_, f)| std::fs::read(dossier.join(f.as_str()?)).ok())
        .find_map(|b| serde_json::from_slice::<Value>(&b).ok())
        .unwrap_or_default();
    let rythme = lu["sampleRate"].as_f64().unwrap_or(1.0).max(1.0);
    let liste = lu["words"].as_array().into_iter().flatten();
    liste
        .filter_map(|m| {
            Some((
                (m["start"].as_f64()? / rythme) as f32,
                m["w"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

fn date(p: &Path) -> Option<SystemTime> {
    p.metadata().and_then(|m| m.modified()).ok()
}

/// The way a scene moves in the film.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Geste {
    Avant,
    Apres,
    Double,
    Retire,
}
impl Geste {
    /// Does to a list what it does to the scenes.
    pub fn range<T: Clone>(self, l: &mut Vec<T>, i: usize) {
        match self {
            Geste::Avant if i > 0 && i < l.len() => l.swap(i, i - 1),
            Geste::Apres if i + 1 < l.len() => l.swap(i, i + 1),
            Geste::Double if i < l.len() => l.insert(i, l[i].clone()),
            Geste::Retire if i < l.len() => drop(l.remove(i)),
            _ => {}
        }
    }
}

/// The first fault, for the person: where it is, and what it says.
fn dite(f: &Fault, ligne: usize) -> String {
    dis!(
        "Ligne {}, colonne {} : {}",
        "Line {}, column {}: {}",
        ligne,
        f.col,
        f.words
    )
}
fn premiere(s: &Script) -> Option<String> {
    let f = s.faults.first()?;
    Some(format!("{} · {}", f.file, dite(f, f.line)))
}

impl Film {
    /// A film with a fault opens too, with what could be read: the person, or their AI, must be able to correct it.
    pub fn ouvre(fichier: &Path) -> Result<Self, String> {
        let lu = Script::open(fichier)?;
        let mut f = Self::neuf(fichier, "Sans titre");
        f.vu = date(fichier);
        f.prends(lu);
        Ok(f)
    }
    /// A project whose film is not written yet.
    pub fn neuf(fichier: &Path, titre: &str) -> Self {
        Self {
            fichier: fichier.to_owned(),
            titre: titre.to_owned(),
            format: "16:9".into(),
            texte: String::new(),
            lu: Script::of(String::new(), fichier),
            faute: None,
            plans: Vec::new(),
            onde: Vec::new(),
            mots: Vec::new(),
            avant: Vec::new(),
            apres: Vec::new(),
            touches: Vec::new(),
            vu: None,
        }
    }
    fn lis(&self, texte: String) -> Script {
        Script::of(texte, &self.fichier)
    }
    fn prends(&mut self, lu: Script) {
        let v = &lu.film;
        if let Some(t) = v["title"].as_str() {
            self.titre = t.to_owned();
        }
        self.format = v["direction"]["format"]
            .as_str()
            .unwrap_or("16:9")
            .to_owned();
        self.plans = plans(v);
        let dossier = self.fichier.parent().unwrap_or(Path::new("."));
        self.mots = mots(dossier, v);
        if self.onde.is_empty() {
            self.onde = v["direction"]["audioTrack"]
                .as_str()
                .and_then(|p| onde(&dossier.join(p)))
                .unwrap_or_default();
        }
        self.faute = premiere(&lu);
        self.texte = lu.text.clone();
        self.lu = lu;
    }
    /// Where a scene is written. One made by a loop or a template has no text of its own.
    fn place(&self, i: usize) -> Result<std::ops::Range<usize>, String> {
        let p = self.lu.places.get(i).ok_or_else(|| {
            l("Ce plan n’existe plus.", "This scene no longer exists.").to_owned()
        })?;
        p.text.clone().ok_or_else(|| {
            dis!(
                "Ce plan vient d’une boucle, d’un modèle ou d’un autre fichier ({}). Il se change là, dans le texte du film, ou en le demandant à l’IA.",
                "This scene comes from a loop, a template or another file ({}). It is changed there, in the text of the film, or by asking the AI.",
                p.at
            )
        })
    }
    /// What is said during a scene, written for it or heard in the recording.
    pub fn dit(&self, p: &Plan) -> String {
        if !p.voix.is_empty() {
            return p.voix.clone();
        }
        let la = self
            .mots
            .iter()
            .filter(|m| (p.debut..p.debut + p.duree).contains(&m.0));
        la.map(|m| m.1.as_str()).collect::<Vec<_>>().join(" ")
    }
    /// Takes what an AI, or another program, wrote. True when the film is no longer the same.
    pub fn relis(&mut self) -> bool {
        let d = date(&self.fichier);
        if d.is_none() || d == self.vu {
            return false;
        }
        let Ok(neuf) = std::fs::read_to_string(&self.fichier) else {
            return false;
        };
        if neuf == self.texte {
            self.vu = d;
            return false;
        }
        // Seen in the middle of a writing, it does not read yet: it will be looked at again.
        let neuf = self.lis(neuf);
        if !neuf.faults.is_empty() {
            return false;
        }
        let avant = self.texte.clone();
        self.vu = d;
        let valeurs = |s: &Script| s.film["scenes"].as_array().cloned().unwrap_or_default();
        let vieux = valeurs(&self.lu);
        self.touches = valeurs(&neuf)
            .iter()
            .enumerate()
            .filter(|(_, s)| !vieux.contains(s))
            .map(|(i, _)| i)
            .collect();
        self.prends(neuf);
        if !avant.is_empty() {
            self.avant.push(avant);
            self.apres.clear();
        }
        true
    }
    fn garde(&mut self, neuf: String) -> Result<(), String> {
        let neuf = self.lis(neuf);
        if let Some(f) = premiere(&neuf) {
            return Err(f);
        }
        neuf.write(&self.fichier)?;
        self.vu = date(&self.fichier);
        self.avant.push(self.texte.clone());
        self.apres.clear();
        self.prends(neuf);
        Ok(())
    }
    /// Moves, doubles or removes a scene, and says which one to look at then.
    pub fn monte(&mut self, i: usize, g: Geste) -> Result<usize, String> {
        let perdu = || l("Ce plan n’existe plus.", "This scene no longer exists.").to_owned();
        let ici = self.place(i)?;
        let (neuf, vers) = match g {
            Geste::Avant => {
                let k = i.checked_sub(1).ok_or_else(perdu)?;
                (scenes::swapped(&self.texte, &self.place(k)?, &ici), k)
            }
            Geste::Apres => (
                scenes::swapped(&self.texte, &ici, &self.place(i + 1)?),
                i + 1,
            ),
            Geste::Retire => (
                scenes::without(&self.texte, &ici),
                i.min(self.plans.len().saturating_sub(2)),
            ),
            Geste::Double => {
                // Two scenes never have the same name.
                let pris = |n: &str| self.plans.iter().any(|p| p.cle == n);
                let cle = &self.plans.get(i).ok_or_else(perdu)?.cle;
                let nom = (2..)
                    .map(|k| format!("{cle}-{k}"))
                    .find(|n| !pris(n))
                    .unwrap_or_default();
                let double = scenes::with_id(&self.code(i), &nom).ok_or_else(perdu)?;
                (scenes::with_after(&self.texte, &ici, &double), i + 1)
            }
        };
        self.garde(neuf)?;
        Ok(vers)
    }
    /// Takes a scene to another place, in one change.
    pub fn deplace(&mut self, de: usize, vers: usize) -> Result<(), String> {
        if de == vers {
            return Ok(());
        }
        let neuf = scenes::moved(&self.texte, &self.place(de)?, &self.place(vers)?);
        self.garde(neuf)
    }
    /// Gives a scene another length, in seconds.
    pub fn dure(&mut self, i: usize, s: f32) -> Result<(), String> {
        let s = (f64::from(s.max(COURT)) * 100.0).round() / 100.0;
        let ici = self.place(i)?;
        let neuf = scenes::with_seconds(&self.texte[ici], s, self.plans[i].titre)
            .ok_or(l("Ce plan n’existe plus.", "This scene no longer exists."))?;
        self.change(i, &neuf)
    }
    pub fn duree(&self) -> f32 {
        self.plans.last().map_or(0.0, |p| p.debut + p.duree)
    }
    pub fn plan_a(&self, t: f32) -> usize {
        self.plans
            .partition_point(|p| p.debut <= t)
            .saturating_sub(1)
    }
    /// The text of one scene, as it is in the file. Empty when a loop or a template writes it.
    pub fn code(&self, i: usize) -> String {
        self.place(i)
            .map_or_else(|_| String::new(), |r| self.texte[r].to_owned())
    }
    /// Why the text of a scene cannot be changed alone.
    pub fn sans_code(&self, i: usize) -> Option<String> {
        self.place(i).err()
    }
    /// What is wrong in a scene before it is written, at its line in the scene itself.
    pub fn essaie(&self, i: usize, scene: &str) -> Option<String> {
        let ici = match self.place(i) {
            Ok(r) => r,
            Err(e) => return Some(e),
        };
        let avant = self.texte[..ici.start].matches('\n').count();
        let s = self.lis(scenes::with(&self.texte, &ici, scene));
        let f = s.faults.first()?;
        let dedans = f
            .line
            .checked_sub(avant)
            .filter(|n| (1..=scene.lines().count()).contains(n));
        Some(match dedans {
            Some(n) => dite(f, n),
            None => format!("{} · {}", f.file, dite(f, f.line)),
        })
    }
    /// Writes one scene. A film that would no longer be read is never written.
    pub fn change(&mut self, i: usize, scene: &str) -> Result<(), String> {
        let neuf = scenes::with(&self.texte, &self.place(i)?, scene);
        self.garde(neuf)
    }
    pub fn peut_annuler(&self) -> bool {
        !self.avant.is_empty()
    }
    pub fn peut_refaire(&self) -> bool {
        !self.apres.is_empty()
    }
    fn remet(&mut self, t: String) -> Result<(), String> {
        let t = self.lis(t);
        // It was on the disk before: it goes back there as it was, even with a fault.
        if t.faults.is_empty() {
            t.write(&self.fichier)?;
        } else {
            std::fs::write(&self.fichier, &t.text).map_err(|e| e.to_string())?;
        }
        self.vu = date(&self.fichier);
        self.prends(t);
        Ok(())
    }
    pub fn annule(&mut self) -> Result<(), String> {
        let Some(avant) = self.avant.last().cloned() else {
            return Ok(());
        };
        let ici = self.texte.clone();
        self.remet(avant)?;
        self.avant.pop();
        self.apres.push(ici);
        Ok(())
    }
    pub fn refais(&mut self) -> Result<(), String> {
        let Some(apres) = self.apres.last().cloned() else {
            return Ok(());
        };
        let ici = self.texte.clone();
        self.remet(apres)?;
        self.apres.pop();
        self.avant.push(ici);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn essai(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ms-app-{}-{nom}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("film.mdsl");
        let film =
            "mde 5\ntitle T\n\n// Le début.\nscene a \"A\" 2s\n\nscene b 3s {\n  cue 1s\n}\n";
        std::fs::write(&p, film).unwrap();
        p
    }
    fn range(p: &Path) {
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }
    fn noms(f: &Film) -> String {
        let l: Vec<_> = f.plans.iter().map(|p| p.cle.clone()).collect();
        l.join(" ")
    }

    #[test]
    fn puts_the_scenes_on_the_clock() {
        let p = essai("horloge");
        let f = Film::ouvre(&p).unwrap();
        assert_eq!(f.duree(), 5.0);
        assert_eq!(
            (f.plan_a(0.0), f.plan_a(1.9), f.plan_a(2.0), f.plan_a(99.0)),
            (0, 0, 1, 1)
        );
        assert_eq!(f.plans[1].reperes, [3.0]);
        range(&p);
    }

    #[test]
    fn a_recorded_voice_says_its_words_in_the_right_scene() {
        let p = essai("mots");
        let mots = r#"{"sampleRate":100,"words":[{"w":"Bonjour","start":10},{"w":"toi","start":150},{"w":"demain","start":200}]}"#;
        std::fs::write(p.with_file_name("m.json"), mots).unwrap();
        let film = "mde 5\ndirection { audioTrack ./v.wav }\ndata v-mots ./m.json\nscene a 2s\nscene b 3s\n";
        std::fs::write(&p, film).unwrap();
        let f = Film::ouvre(&p).unwrap();
        assert_eq!(
            (f.dit(&f.plans[0]), f.dit(&f.plans[1])),
            ("Bonjour toi".into(), "demain".into())
        );
        range(&p);
    }

    #[test]
    fn a_change_is_written_then_undone_and_a_fault_is_refused() {
        let p = essai("change");
        let avant = std::fs::read_to_string(&p).unwrap();
        let mut f = Film::ouvre(&p).unwrap();
        // The line is that of the scene, not of the film.
        let faute = f.essaie(1, "scene b 3s {\n  duree: 4\n}").unwrap();
        assert!(faute.contains("2, "), "{faute}");
        assert!(f.change(1, "scene b 3s {\n  duree: 4\n}").is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), avant);
        assert!(f.essaie(0, "scene a 4s").is_none());
        f.change(0, "scene a 4s").unwrap();
        assert_eq!(f.duree(), 7.0);
        // What the engine reads follows, and is never what the person writes.
        let fait = std::fs::read_to_string(p.with_file_name("film.json")).unwrap();
        assert!(fait.contains("\"durationSec\":4"), "{fait}");
        f.annule().unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), avant);
        f.refais().unwrap();
        assert!(f.duree() == 7.0 && !f.peut_refaire());
        f.annule().unwrap();
        f.dure(1, 1.0).unwrap();
        assert!(!f.peut_refaire() && f.code(1).starts_with("scene b 1s {"));
        range(&p);
    }

    #[test]
    fn a_scene_is_moved_and_the_film_of_another_is_seen() {
        let p = essai("monte");
        let mut f = Film::ouvre(&p).unwrap();
        assert_eq!(f.monte(0, Geste::Apres), Ok(1));
        assert_eq!(noms(&f), "b a");
        assert_eq!(f.monte(1, Geste::Double), Ok(2));
        assert_eq!(noms(&f), "b a a-2");
        f.deplace(2, 0).unwrap();
        assert_eq!(noms(&f), "a-2 b a");
        f.deplace(0, 2).unwrap();
        assert_eq!(noms(&f), "b a a-2");
        f.deplace(2, 1).unwrap();
        assert_eq!(noms(&f), "b a-2 a");
        f.annule().unwrap();
        assert_eq!(f.monte(0, Geste::Retire), Ok(0));
        assert_eq!(noms(&f), "a a-2");
        assert!(f.texte.contains("// Le début.\nscene a "), "{}", f.texte);
        assert!(f.monte(0, Geste::Avant).is_err() && f.monte(1, Geste::Apres).is_err());
        f.deplace(0, 1).unwrap();
        assert_eq!(noms(&f), "a-2 a");
        f.annule().unwrap();
        assert_eq!(noms(&f), "a a-2");
        f.dure(0, 0.0).unwrap();
        assert_eq!(f.plans[0].duree, COURT);
        assert!(!f.relis());
        std::thread::sleep(std::time::Duration::from_millis(30));
        let ecrit = f
            .texte
            .replace("scene a-2 \"A\" 2s", "scene a-2 \"A\" 2s { note 1 }");
        std::fs::write(&p, ecrit).unwrap();
        assert!(f.relis() && f.touches == [1]);
        f.annule().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::fs::write(&p, "mde 5\ntitle N\n").unwrap();
        assert!(f.relis() && f.titre == "N" && f.plans.is_empty());
        f.annule().unwrap();
        assert_eq!(noms(&f), "a a-2");
        range(&p);
    }

    #[test]
    fn a_film_with_a_fault_opens_and_a_scene_of_a_loop_is_left_alone() {
        let p = essai("boucle");
        std::fs::write(
            &p,
            "mde 5\nscene a 1s\nfor i in 0..2 {\n  scene (\"b\" + $i) 1s\n}\n",
        )
        .unwrap();
        let mut f = Film::ouvre(&p).unwrap();
        assert_eq!(noms(&f), "a b0 b1");
        let dit = f.dure(1, 3.0).unwrap_err();
        assert!(dit.contains("film.mdsl:4"), "{dit}");
        assert!(f.sans_code(1).is_some() && f.code(1).is_empty() && f.sans_code(0).is_none());
        std::fs::write(&p, "mde 5\nscene a 1s\nfps: 30\n").unwrap();
        let f = Film::ouvre(&p).unwrap();
        assert!(noms(&f) == "a" && f.faute.unwrap().contains("film.mdsl"));
        range(&p);
    }
}
