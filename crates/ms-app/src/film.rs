//! What the window knows of a film: its text, its scenes on the clock, its sound.

use crate::style::l;
use crate::texte;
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
}
pub struct Film {
    pub fichier: PathBuf,
    pub titre: String,
    pub format: String,
    pub texte: String,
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

impl Film {
    pub fn ouvre(fichier: &Path) -> Result<Self, String> {
        let texte = std::fs::read_to_string(fichier).map_err(|e| e.to_string())?;
        let mut f = Self::neuf(fichier, "Sans titre");
        f.vu = date(fichier);
        f.lis(texte)?;
        Ok(f)
    }
    /// A project whose film is not written yet.
    pub fn neuf(fichier: &Path, titre: &str) -> Self {
        Self {
            fichier: fichier.to_owned(),
            titre: titre.to_owned(),
            format: "16:9".into(),
            texte: String::new(),
            plans: Vec::new(),
            onde: Vec::new(),
            mots: Vec::new(),
            avant: Vec::new(),
            apres: Vec::new(),
            touches: Vec::new(),
            vu: None,
        }
    }
    fn lis(&mut self, texte: String) -> Result<(), String> {
        let v: Value = serde_json::from_str(&texte).map_err(|e| e.to_string())?;
        if let Some(t) = v["title"].as_str() {
            self.titre = t.to_owned();
        }
        self.format = v["direction"]["format"]
            .as_str()
            .unwrap_or("16:9")
            .to_owned();
        self.plans = plans(&v);
        let dossier = self.fichier.parent().unwrap_or(Path::new("."));
        self.mots = mots(dossier, &v);
        if self.onde.is_empty() {
            self.onde = v["direction"]["audioTrack"]
                .as_str()
                .and_then(|p| onde(&dossier.join(p)))
                .unwrap_or_default();
        }
        self.texte = texte;
        Ok(())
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
        let avant = self.texte.clone();
        // Seen in the middle of a writing, it does not read yet: it will be looked at again.
        if self.lis(neuf).is_err() {
            return false;
        }
        self.vu = d;
        let morceaux = |t: &str| -> Vec<String> {
            let s = texte::scenes(t).unwrap_or_default();
            s.into_iter().map(|r| t[r].to_owned()).collect()
        };
        let vieux = morceaux(&avant);
        self.touches = morceaux(&self.texte)
            .iter()
            .enumerate()
            .filter(|(_, s)| !vieux.contains(s))
            .map(|(i, _)| i)
            .collect();
        if !avant.is_empty() {
            self.avant.push(avant);
            self.apres.clear();
        }
        true
    }
    fn garde(&mut self, neuf: String) -> Result<(), String> {
        let v: Value = serde_json::from_str(&neuf).map_err(|e| e.to_string())?;
        std::fs::write(&self.fichier, &neuf).map_err(|e| e.to_string())?;
        self.vu = date(&self.fichier);
        self.avant.push(std::mem::replace(&mut self.texte, neuf));
        self.apres.clear();
        self.plans = plans(&v);
        Ok(())
    }
    /// Moves, doubles or removes a scene, and says which one to look at then.
    pub fn monte(&mut self, i: usize, g: Geste) -> Result<usize, String> {
        let perdu = || l("Ce plan n’existe plus.", "This scene no longer exists.").to_owned();
        let (neuf, ici) = match g {
            Geste::Avant => (
                texte::swapped(&self.texte, i.checked_sub(1).ok_or_else(perdu)?),
                i - 1,
            ),
            Geste::Apres => (texte::swapped(&self.texte, i), i + 1),
            Geste::Retire => (
                texte::without_scene(&self.texte, i),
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
                let double = texte::with_value(&self.code(i), "id", &Value::from(nom).to_string())
                    .ok_or_else(perdu)?;
                (texte::with_scene_after(&self.texte, i, &double), i + 1)
            }
        };
        self.garde(neuf.ok_or_else(perdu)?)?;
        Ok(ici)
    }
    /// Takes a scene to another place, in one change.
    pub fn deplace(&mut self, de: usize, vers: usize) -> Result<(), String> {
        let perdu = || l("Ce plan n’existe plus.", "This scene no longer exists.").to_owned();
        let mut t = self.texte.clone();
        let mut i = de;
        while i != vers {
            let gauche = if vers > i { i } else { i - 1 };
            t = texte::swapped(&t, gauche).ok_or_else(perdu)?;
            i = if vers > i { i + 1 } else { i - 1 };
        }
        if de == vers {
            return Ok(());
        }
        self.garde(t)
    }
    /// Gives a scene another length, in seconds.
    pub fn dure(&mut self, i: usize, s: f32) -> Result<(), String> {
        let s = (s.max(COURT) * 100.0).round() / 100.0;
        let neuf = texte::with_value(&self.code(i), "durationSec", &format!("{s}"))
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
    /// The text of one scene, as it is in the file.
    pub fn code(&self, i: usize) -> String {
        texte::scenes(&self.texte)
            .and_then(|s| s.get(i).cloned())
            .map_or_else(String::new, |r| self.texte[r].to_owned())
    }
    /// Writes one scene. A film that would no longer be read is never written.
    pub fn change(&mut self, i: usize, scene: &str) -> Result<(), String> {
        let neuf = texte::with_scene(&self.texte, i, scene)
            .ok_or(l("Ce plan n’existe plus.", "This scene no longer exists."))?;
        self.garde(neuf)
    }
    pub fn peut_annuler(&self) -> bool {
        !self.avant.is_empty()
    }
    pub fn peut_refaire(&self) -> bool {
        !self.apres.is_empty()
    }
    fn remet(&mut self, t: String) -> Result<(), String> {
        std::fs::write(&self.fichier, &t).map_err(|e| e.to_string())?;
        self.vu = date(&self.fichier);
        self.lis(t)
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
        let p = std::env::temp_dir().join(format!("ms-app-{}-{nom}.json", std::process::id()));
        std::fs::write(&p, r#"{"title":"T","scenes":[{"id":"a","durationSec":2},{"id":"b","durationSec":3,"cues":[{"atSec":1}]}]}"#).unwrap();
        p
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
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn a_recorded_voice_says_its_words_in_the_right_scene() {
        let d = std::env::temp_dir().join(format!("ms-app-mots-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let mots = r#"{"sampleRate":100,"words":[{"w":"Bonjour","start":10},{"w":"toi","start":150},{"w":"demain","start":200}]}"#;
        std::fs::write(d.join("m.json"), mots).unwrap();
        let film = r#"{"direction":{"audioTrack":"./v.wav"},"imports":{"data":{"v-mots":"./m.json"}},"scenes":[{"id":"a","durationSec":2},{"id":"b","durationSec":3}]}"#;
        std::fs::write(d.join("film.json"), film).unwrap();
        let f = Film::ouvre(&d.join("film.json")).unwrap();
        assert_eq!(
            (f.dit(&f.plans[0]), f.dit(&f.plans[1])),
            ("Bonjour toi".into(), "demain".into())
        );
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_change_is_written_then_undone_and_a_fault_is_refused() {
        let p = essai("change");
        let avant = std::fs::read_to_string(&p).unwrap();
        let mut f = Film::ouvre(&p).unwrap();
        assert!(f.change(0, r#"{"id": "#).is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), avant);
        f.change(0, r#"{"id":"a","durationSec":4}"#).unwrap();
        assert_eq!(f.duree(), 7.0);
        f.annule().unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), avant);
        f.refais().unwrap();
        assert!(f.duree() == 7.0 && !f.peut_refaire());
        f.annule().unwrap();
        f.dure(1, 1.0).unwrap();
        assert!(!f.peut_refaire());
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn a_scene_is_moved_and_the_film_of_another_is_seen() {
        let p = essai("monte");
        let mut f = Film::ouvre(&p).unwrap();
        let noms = |f: &Film| {
            f.plans
                .iter()
                .map(|p| p.cle.clone())
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(f.monte(0, Geste::Apres), Ok(1));
        assert_eq!(noms(&f), "b a");
        assert_eq!(f.monte(1, Geste::Double), Ok(2));
        assert_eq!(noms(&f), "b a a-2");
        assert_eq!(f.monte(0, Geste::Retire), Ok(0));
        assert_eq!(noms(&f), "a a-2");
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
            .replace("\"id\":\"a-2\",", "\"id\":\"a-2\",\"note\":1,");
        std::fs::write(&p, ecrit).unwrap();
        assert!(f.relis() && f.touches == [1]);
        f.annule().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::fs::write(&p, r#"{"title":"N","scenes":[]}"#).unwrap();
        assert!(f.relis() && f.titre == "N" && f.plans.is_empty());
        f.annule().unwrap();
        assert_eq!(noms(&f), "a a-2");
        std::fs::remove_file(p).unwrap();
    }
}
