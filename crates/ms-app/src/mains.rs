//! What an AI that only has words can do to the open film: read it, write its scenes, read its folder.

use crate::texte;
use ms_agents::{Genre, Outils};
use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

pub struct Mains {
    pub dossier: PathBuf,
    /// One change at a time, or the second would write over the first.
    tour: Mutex<()>,
}
const LONG: usize = 24_000;

/// What changed between two texts: the lines that left, the lines that came.
pub fn ecart(avant: &str, apres: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (avant.lines().collect(), apres.lines().collect());
    let tete = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let queue = a[tete..]
        .iter()
        .rev()
        .zip(b[tete..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let moins = a[tete..a.len() - queue].iter().map(|l| format!("- {l}"));
    let plus = b[tete..b.len() - queue].iter().map(|l| format!("+ {l}"));
    moins.chain(plus).collect::<Vec<_>>().join("\n")
}

impl Mains {
    pub fn new(dossier: PathBuf) -> Self {
        Self {
            dossier,
            tour: Mutex::new(()),
        }
    }
    fn film(&self) -> PathBuf {
        self.dossier.join("film.json")
    }
    fn lis(&self) -> Result<String, String> {
        std::fs::read_to_string(self.film()).map_err(|_| {
            "Ce film n'a pas encore de film.json. Écris-le en entier avec ecrire_film.".into()
        })
    }
    fn garde(&self, neuf: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(neuf)
            .map_err(|e| format!("Ce JSON ne se lit pas, rien n'est écrit : {e}"))?;
        if !v["scenes"].is_array() {
            return Err("Il manque « scenes », rien n'est écrit.".into());
        }
        std::fs::write(self.film(), neuf).map_err(|e| e.to_string())
    }
    /// A number from 1, or the name of the scene.
    fn plan(&self, film: &str, avec: &Value) -> Result<usize, String> {
        let v: Value = serde_json::from_str(film).map_err(|e| e.to_string())?;
        let plans = v["scenes"].as_array().ok_or("Ce film n'a pas de plan.")?;
        let q = &avec["plan"];
        let nomme = |s: &Value| q.is_string() && (s["id"] == *q || s["key"] == *q);
        let numero = q
            .as_u64()
            .or_else(|| q.as_str()?.parse().ok())
            .and_then(|n| (n as usize).checked_sub(1));
        plans
            .iter()
            .position(nomme)
            .or(numero.filter(|n| *n < plans.len()))
            .ok_or_else(|| format!("Il n'y a pas de plan {q}. Le film en a {}.", plans.len()))
    }
    /// A file of the film, and never one beside it.
    fn dedans(&self, nom: &str) -> Result<PathBuf, String> {
        let p = Path::new(nom);
        if p.components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err("Seuls les fichiers du film se lisent ici.".into());
        }
        let vrai = self
            .dossier
            .join(p)
            .canonicalize()
            .map_err(|_| format!("Il n'y a pas de fichier {nom}."))?;
        let chez = self.dossier.canonicalize().map_err(|e| e.to_string())?;
        if vrai.starts_with(chez) {
            Ok(vrai)
        } else {
            Err("Seuls les fichiers du film se lisent ici.".into())
        }
    }
}

impl Outils for Mains {
    fn liste(&self) -> Vec<(&'static str, &'static str, Value)> {
        let plan = json!({"description": "Numéro à partir de 1, ou nom du plan", "type": ["integer", "string"]});
        vec![
            ("voir_film", "Donne le film en entier, sans le détail des plans : titre, direction, et pour chaque plan son nom, sa durée, sa voix et ses calques.", json!({"type": "object", "properties": {}})),
            ("lire_plan", "Donne le code JSON complet d'un plan.", json!({"type": "object", "properties": {"plan": plan}, "required": ["plan"]})),
            ("ecrire_plan", "Remplace un plan par son nouveau code JSON complet. Lis-le d'abord.", json!({"type": "object", "properties": {"plan": plan, "code": {"type": "string"}}, "required": ["plan", "code"]})),
            ("ecrire_film", "Écrit film.json en entier. Seulement pour un film qui n'existe pas encore.", json!({"type": "object", "properties": {"code": {"type": "string"}}, "required": ["code"]})),
            ("lire_fichier", "Lit un fichier texte du dossier du film, comme VISION.md ou un calque.", json!({"type": "object", "properties": {"fichier": {"type": "string"}}, "required": ["fichier"]})),
        ]
    }
    fn genre(&self, nom: &str) -> Genre {
        match nom {
            "ecrire_plan" | "ecrire_film" => Genre::Ecrire,
            "voir_film" | "lire_plan" | "lire_fichier" => Genre::Lire,
            _ => Genre::Autre,
        }
    }
    fn appelle(&self, nom: &str, avec: &Value) -> Result<String, String> {
        let _un = self.tour.lock();
        let code = || avec["code"].as_str().ok_or("Il manque le code.".to_owned());
        let morceau = |film: &str, i: usize| {
            texte::scenes(film)
                .and_then(|s| Some(film[s.get(i)?.clone()].to_owned()))
                .ok_or("Ce plan ne se lit pas.".to_owned())
        };
        match nom {
            "voir_film" => {
                let mut v: Value = serde_json::from_str(&self.lis()?).map_err(|e| e.to_string())?;
                for s in v["scenes"].as_array_mut().into_iter().flatten() {
                    let calques: Vec<Value> = s["layers"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|l| l["use"].clone())
                        .collect();
                    *s = json!({"id": s["id"], "durationSec": s["durationSec"], "voiceover": s["voiceover"], "layers": calques});
                }
                Ok(v.to_string())
            }
            "lire_plan" => {
                let film = self.lis()?;
                morceau(&film, self.plan(&film, avec)?)
            }
            "ecrire_plan" => {
                let film = self.lis()?;
                let i = self.plan(&film, avec)?;
                let (avant, apres) = (morceau(&film, i)?, code()?);
                self.garde(&texte::with_scene(&film, i, apres).ok_or("Ce plan ne se lit pas.")?)?;
                Ok(ecart(&avant, apres))
            }
            "ecrire_film" => {
                if self.film().exists() {
                    return Err(
                        "Ce film existe déjà. Change ses plans un par un avec ecrire_plan.".into(),
                    );
                }
                self.garde(code()?)?;
                Ok("film.json est écrit.".into())
            }
            "lire_fichier" => {
                let p = self.dedans(avec["fichier"].as_str().unwrap_or_default())?;
                let s = std::fs::read_to_string(p).map_err(|_| "Ce fichier n'est pas du texte.")?;
                Ok(s.chars().take(LONG).collect())
            }
            _ => Err(format!("Il n'y a pas d'outil {nom}.")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_scene_and_never_leaves_the_film() {
        let d = std::env::temp_dir().join(format!("ms-app-mains-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let m = Mains::new(d.clone());
        assert!(m.appelle("voir_film", &json!({})).is_err());
        m.appelle(
            "ecrire_film",
            &json!({"code": "{\"scenes\": [{\"id\": \"a\"}, {\"id\": \"b\"}]}"}),
        )
        .unwrap();
        assert!(m
            .appelle("ecrire_film", &json!({"code": "{\"scenes\": []}"}))
            .is_err());
        assert_eq!(
            m.appelle(
                "ecrire_plan",
                &json!({"plan": "b", "code": "{\"id\": \"c\"}"})
            )
            .unwrap(),
            "- {\"id\": \"b\"}\n+ {\"id\": \"c\"}"
        );
        assert_eq!(
            m.appelle("lire_plan", &json!({"plan": 2})).unwrap(),
            "{\"id\": \"c\"}"
        );
        assert!(m
            .appelle("ecrire_plan", &json!({"plan": 1, "code": "{\"id\": "}))
            .is_err());
        assert_eq!(
            std::fs::read_to_string(d.join("film.json")).unwrap(),
            "{\"scenes\": [{\"id\": \"a\"}, {\"id\": \"c\"}]}"
        );
        for f in ["../x", "C:/Windows/win.ini", "/etc/passwd"] {
            assert!(m.appelle("lire_fichier", &json!({"fichier": f})).is_err());
        }
        assert!(m
            .appelle("lire_fichier", &json!({"fichier": "film.json"}))
            .is_ok());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_change_shows_only_its_lines() {
        assert_eq!(ecart("a\nb\nc", "a\nx\ny\nc"), "- b\n+ x\n+ y");
        assert_eq!(ecart("a", "a"), "");
    }
}
