//! What an AI that only has words can do to the open film: read it, write its scenes, read its folder.

use crate::moteur::Moteur;
use ms_agents::capacites::Skill;
use ms_agents::{avis_d_ecriture, avis_d_outil, Avis, Genre, Greffe, Outils, Rendu, Serveur};
use ms_core::dis;
use ms_films::source::{is_made, scenes, Script, FILM};
use ms_films::AtelierFound;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

pub struct Mains {
    pub dossier: PathBuf,
    /// One change at a time, or the second would write over the first.
    tour: Mutex<()>,
    skills: Vec<Skill>,
    greffes: Vec<Greffe>,
    /// Started at their first use, and kept until the conversation ends.
    ouverts: Mutex<HashMap<String, Serveur>>,
    moteur: Option<Moteur>,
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
    pub fn new(dossier: PathBuf, skills: Vec<Skill>, greffes: Vec<Greffe>) -> Self {
        Self {
            dossier,
            tour: Mutex::new(()),
            skills,
            greffes,
            ouverts: Mutex::default(),
            moteur: None,
        }
    }
    /// With the atelier at hand: what it holds is taken, not written again.
    pub fn avec(mut self, moteur: Moteur) -> Self {
        self.moteur = Some(moteur);
        self
    }
    /// One line for each thing that helps.
    fn ranges(l: &[AtelierFound]) -> String {
        let une = |f: &AtelierFound| {
            let dit: String = f.card.summary.chars().take(170).collect();
            format!("- {} ({:?}) : {dit}", f.card.id, f.card.kind)
        };
        l.iter().map(une).collect::<Vec<_>>().join("\n")
    }
    fn serveur<T>(
        &self,
        nom: &str,
        fais: impl FnOnce(&mut Serveur) -> Result<T, String>,
    ) -> Result<T, String> {
        let g = self.greffes.iter().find(|g| g.nom == nom).ok_or_else(|| {
            let l: Vec<&str> = self.greffes.iter().map(|g| g.nom.as_str()).collect();
            format!(
                "Il n'y a pas de serveur « {nom} ». Il y a : {}.",
                l.join(", ")
            )
        })?;
        let mut o = self.ouverts.lock().map_err(|e| e.to_string())?;
        if !o.contains_key(nom) {
            o.insert(nom.into(), Serveur::ouvre(g, &self.dossier)?);
        }
        let r = fais(o.get_mut(nom).ok_or("Serveur perdu.")?);
        if r.is_err() {
            // It may have stopped: the next call starts it again.
            o.remove(nom);
        }
        r
    }
    fn film(&self) -> PathBuf {
        self.dossier.join(FILM)
    }
    fn lis(&self) -> Result<Script, String> {
        let f = self.film();
        if f.is_file() {
            Script::open(&f)
        } else {
            Err("Ce film n'a pas encore de film.mdsl. Écris-le en entier avec ecrire_film.".into())
        }
    }
    /// Writes the film, and what the engine reads. With a fault, nothing is written and each one is said at its line.
    fn garde(&self, neuf: String) -> Result<(), String> {
        let f = self.film();
        let s = Script::of(neuf, &f);
        if let Some(dit) = s.said() {
            return Err(format!("Rien n'est écrit, à corriger d'abord :\n{dit}"));
        }
        s.write(&f).map(drop)
    }
    /// A number from 1, or the name of the scene.
    fn plan(film: &Script, avec: &Value) -> Result<usize, String> {
        let plans = film.film["scenes"]
            .as_array()
            .ok_or("Ce film n'a pas de plan.")?;
        let q = &avec["plan"];
        let numero = q
            .as_u64()
            .or_else(|| q.as_str()?.parse().ok())
            .and_then(|n| (n as usize).checked_sub(1));
        plans
            .iter()
            .position(|s| q.is_string() && s["id"] == *q)
            .or(numero.filter(|n| *n < plans.len()))
            .ok_or_else(|| format!("Il n'y a pas de plan {q}. Le film en a {}.", plans.len()))
    }
    /// Where the scene is written. A loop or a template writes several at once: they are changed there.
    fn place(film: &Script, i: usize) -> Result<std::ops::Range<usize>, String> {
        let p = film.places.get(i).ok_or("Ce plan ne se lit pas.")?;
        p.text.clone().ok_or_else(|| {
            format!("Ce plan est écrit par une boucle, un modèle ou un autre fichier, à {}. Lis film.mdsl avec lire_fichier et rends-le entier avec ecrire_film et « remplace ».", p.at)
        })
    }
    /// The film without the detail of its scenes: what is written around them, then one line for each.
    fn vu(film: &Script) -> String {
        let mut autour = String::new();
        let mut ici = 0;
        let mut textes: Vec<_> = film.places.iter().filter_map(|p| p.text.clone()).collect();
        textes.sort_by_key(|r| r.start);
        for r in textes {
            autour += &film.text[ici..r.start.max(ici)];
            ici = r.end.max(ici);
        }
        autour += &film.text[ici..];
        let autour: Vec<&str> = autour.lines().filter(|l| !l.trim().is_empty()).collect();
        let une = |(i, s): (usize, &Value)| {
            let mot = |c: &str| s[c].as_str().unwrap_or_default();
            let calques: Vec<&str> = s["layers"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|l| l["use"].as_str())
                .collect();
            let mut dit = format!(
                "{}. {} \"{}\" {}s",
                i + 1,
                mot("id"),
                mot("title"),
                s["durationSec"]
            );
            if !mot("voiceover").is_empty() {
                dit += &format!(" // voix : {}", mot("voiceover"));
            }
            if !calques.is_empty() {
                dit += &format!(" // calques : {}", calques.join(", "));
            }
            if let Some(p) = film.places.get(i).filter(|p| p.text.is_none()) {
                dit += &format!(" // écrit à {}", p.at);
            }
            dit
        };
        let plans = film.film["scenes"].as_array().cloned().unwrap_or_default();
        let plans: Vec<String> = plans.iter().enumerate().map(une).collect();
        let mut dit = format!("{}\n\nPlans :\n{}", autour.join("\n"), plans.join("\n"));
        if let Some(f) = film.said() {
            dit += &format!("\n\nÀ corriger :\n{f}");
        }
        dit
    }
    /// A file of the folder, and never one beside it.
    fn dedans(dossier: &Path, nom: &str) -> Result<PathBuf, String> {
        let p = Path::new(nom);
        if p.components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err("Seuls les fichiers de ce dossier se lisent ici.".into());
        }
        let vrai = dossier
            .join(p)
            .canonicalize()
            .map_err(|_| format!("Il n'y a pas de fichier {nom}."))?;
        let chez = dossier.canonicalize().map_err(|e| e.to_string())?;
        if vrai.starts_with(chez) {
            Ok(vrai)
        } else {
            Err("Seuls les fichiers de ce dossier se lisent ici.".into())
        }
    }
}

impl Outils for Mains {
    fn liste(&self) -> Vec<(&'static str, String, Value)> {
        let plan = json!({"description": "Numéro à partir de 1, ou nom du plan", "type": ["integer", "string"]});
        let mut l: Vec<(&'static str, String, Value)> = [
            ("voir_film", "Donne film.mdsl sans le détail des plans : ce qui est écrit autour d'eux, puis, pour chaque plan, son nom, sa durée, sa voix et ses calques.", json!({"type": "object", "properties": {}})),
            ("lire_plan", "Donne le texte d'un plan, comme il est écrit dans film.mdsl.", json!({"type": "object", "properties": {"plan": plan}, "required": ["plan"]})),
            ("ecrire_plan", "Remplace un plan par son nouveau texte, en entier : scene nom \"Titre\" 4s { … }. Lis-le d'abord.", json!({"type": "object", "properties": {"plan": plan, "code": {"type": "string"}}, "required": ["plan", "code"]})),
            ("ecrire_film", "Écrit film.mdsl en entier : pour un film qui n'a pas encore de plan. Pour changer ce qui n'est pas dans un plan (titre, direction, boucle, modèle), lis film.mdsl avec lire_fichier et rends-le entier avec « remplace ».", json!({"type": "object", "properties": {"code": {"type": "string"}, "remplace": {"type": "boolean"}}, "required": ["code"]})),
            ("lire_fichier", "Lit un fichier texte du dossier du film, comme VISION.md ou un calque.", json!({"type": "object", "properties": {"fichier": {"type": "string"}}, "required": ["fichier"]})),
        ]
        .map(|(n, u, f)| (n, u.to_owned(), f))
        .into();
        if self.moteur.is_some() {
            l.push(("chercher_atelier", "Cherche ce qui existe déjà : composants, scripts, sons, styles, leçons. À faire avant d'écrire du neuf.".into(), json!({"type": "object", "properties": {"mots": {"type": "string"}}, "required": ["mots"]})));
            l.push((
                "voir_projets",
                "Donne les films de la personne, avec leur id.".into(),
                json!({"type": "object", "properties": {}}),
            ));
            l.push(("ouvrir_projet", "Met un autre film à l'écran, dans son onglet. Seulement quand la personne le nomme.".into(), json!({"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]})));
            l.push(("prendre_atelier", "Copie une chose de l'atelier dans le film, avec ce qu'il lui faut, et dit comment s'en servir.".into(), json!({"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]})));
        }
        if !self.skills.is_empty() {
            let noms: Vec<&str> = self.skills.iter().map(|s| s.nom.as_str()).collect();
            l.push(("lire_skill", "Donne une méthode choisie par la personne, ou un des fichiers qu'elle cite.".into(), json!({"type": "object", "properties": {"nom": {"type": "string", "enum": noms}, "fichier": {"type": "string"}}, "required": ["nom"]})));
        }
        // Two doors for all the servers: their tools, sometimes a hundred, are read only when they serve.
        if !self.greffes.is_empty() {
            let noms: Vec<&str> = self.greffes.iter().map(|g| g.nom.as_str()).collect();
            l.push(("voir_outils", format!("Donne les outils d'un serveur : {}. motion-studio dessine des images du film, lance le rendu et vérifie le son. Avec « outil » : comment s'en servir.", noms.join(", ")), json!({"type": "object", "properties": {"serveur": {"type": "string", "enum": noms}, "outil": {"type": "string"}}, "required": ["serveur"]})));
            l.push(("appeler_outil", "Se sert d'un outil d'un serveur. Lis d'abord sa forme avec voir_outils.".into(), json!({"type": "object", "properties": {"serveur": {"type": "string", "enum": noms}, "outil": {"type": "string"}, "avec": {"type": "object"}}, "required": ["serveur", "outil"]})));
        }
        l
    }
    fn genre(&self, nom: &str) -> Genre {
        match nom {
            "ecrire_plan" | "ecrire_film" | "prendre_atelier" => Genre::Ecrire,
            "voir_film" | "lire_plan" | "lire_fichier" | "lire_skill" => Genre::Lire,
            "voir_outils" | "chercher_atelier" | "voir_projets" => Genre::Chercher,
            "appeler_outil" => Genre::Lancer,
            _ => Genre::Autre,
        }
    }
    fn aide(&self, question: &str) -> Option<String> {
        let m = self.moteur.as_ref()?;
        // Where the person is comes first, in brackets: only their words are looked for.
        let mots = match question
            .strip_prefix('(')
            .and_then(|q| q.split_once(")\n\n"))
        {
            Some((_, mots)) => mots,
            None => question,
        };
        let mut l = m.atelier.suited(mots, 3);
        let is_3d = std::fs::read_to_string(self.film())
            .is_ok_and(|t| t.contains("scene-hdr") || t.contains("scene-3d"));
        if is_3d {
            l.retain(|f| f.card.id != "finish");
        }
        (!l.is_empty()).then(|| {
            format!(
                "Déjà dans l'atelier, à reprendre si cela convient plutôt que d'écrire du neuf :\n{}",
                Self::ranges(&l)
            )
        })
    }
    fn avis(&self, nom: &str, avec: &Value) -> Avis {
        if matches!(nom, "ecrire_plan" | "ecrire_film") {
            return avis_d_ecriture(FILM, &self.dossier);
        }
        if nom != "appeler_outil" {
            return Avis::Oui;
        }
        let mot = |c: &str| avec[c].as_str().unwrap_or_default();
        match (mot("serveur"), mot("outil")) {
            ("motion-studio", o) => avis_d_outil(o),
            // What another server does, only the person knows.
            (s, o) => Avis::Demande(dis!(
                "Me servir de l’outil {o} de {s}.",
                "Use the {o} tool of {s}."
            )),
        }
    }
    fn appelle(&self, nom: &str, avec: &Value) -> Result<Rendu, String> {
        if nom != "appeler_outil" {
            return self.fais(nom, avec).map(Rendu::from);
        }
        let _un = self.tour.lock();
        let outil = avec["outil"].as_str().ok_or("Il manque l'outil.")?;
        let nom = avec["serveur"].as_str().unwrap_or_default();
        // A refusal of the tool is an answer: its server stays.
        let r = self.serveur(nom, |s| Ok(s.appelle(outil, &avec["avec"])))?;
        r.map(|r| Rendu {
            mots: r.mots.chars().take(LONG).collect(),
            images: r.images,
        })
    }
}

impl Mains {
    fn fais(&self, nom: &str, avec: &Value) -> Result<String, String> {
        let _un = self.tour.lock();
        let code = || avec["code"].as_str().ok_or("Il manque le code.".to_owned());
        match nom {
            "voir_film" => Ok(Self::vu(&self.lis()?).chars().take(LONG).collect()),
            "lire_plan" => {
                let film = self.lis()?;
                let ici = Self::place(&film, Self::plan(&film, avec)?)?;
                Ok(film.text[ici].to_owned())
            }
            "ecrire_plan" => {
                let film = self.lis()?;
                let ici = Self::place(&film, Self::plan(&film, avec)?)?;
                let (avant, apres) = (&film.text[ici.clone()], code()?.trim());
                self.garde(scenes::with(&film.text, &ici, apres))?;
                Ok(ecart(avant, apres))
            }
            "ecrire_film" => {
                let film = self.lis().ok();
                let avant = film.as_ref().map_or("", |f| f.text.as_str());
                if film.as_ref().is_some_and(|f| !f.places.is_empty()) {
                    if avec["remplace"] != true {
                        return Err("Ce film a déjà des plans. Change-les un par un avec ecrire_plan ; pour le reste, rends film.mdsl entier avec « remplace ».".into());
                    }
                    // What was cut when it was read would be lost when it is written.
                    if avant.chars().count() > LONG {
                        return Err("film.mdsl est trop long pour être rendu en une fois. Change ses plans un par un avec ecrire_plan.".into());
                    }
                }
                let apres = format!("{}\n", code()?.trim_end());
                let dit = ecart(avant, &apres);
                self.garde(apres)?;
                Ok(format!("film.mdsl est écrit.\n{dit}").trim_end().to_owned())
            }
            "lire_fichier" => {
                let nom = avec["fichier"].as_str().unwrap_or_default();
                if is_made(nom) {
                    return Err(
                        "Ce fichier est fabriqué par Motion Studio. Le film se lit dans film.mdsl."
                            .into(),
                    );
                }
                let p = Self::dedans(&self.dossier, nom)?;
                if p.file_name().is_some_and(|n| is_made(&n.to_string_lossy())) {
                    return Err(
                        "Ce fichier est fabriqué par Motion Studio. Le film se lit dans film.mdsl."
                            .into(),
                    );
                }
                let s = std::fs::read_to_string(p).map_err(|_| "Ce fichier n'est pas du texte.")?;
                Ok(s.chars().take(LONG).collect())
            }
            "lire_skill" => {
                let q = avec["nom"].as_str().unwrap_or_default();
                let s = self.skills.iter().find(|s| s.nom == q);
                let s = s.ok_or_else(|| format!("Il n'y a pas de skill « {q} »."))?;
                let p = Self::dedans(&s.dossier, avec["fichier"].as_str().unwrap_or("SKILL.md"))?;
                let t = std::fs::read_to_string(p).map_err(|_| "Ce fichier n'est pas du texte.")?;
                Ok(t.chars().take(LONG).collect())
            }
            "voir_outils" => self.serveur(avec["serveur"].as_str().unwrap_or_default(), |s| {
                // Their shapes weigh ten times their names: one is given only when it is asked for.
                if let Some(q) = avec["outil"].as_str() {
                    let o = s.outils.iter().find(|o| o.nom == q);
                    let o = o.ok_or_else(|| format!("Ce serveur n'a pas d'outil « {q} »."))?;
                    let usage: String = o.usage.chars().take(1500).collect();
                    return Ok(format!("{} : {usage}\n{}", o.nom, o.forme));
                }
                let l: Vec<String> = s
                    .outils
                    .iter()
                    .map(|o| {
                        let dit = o.usage.split(". ").next().unwrap_or_default();
                        let dit: String = dit.chars().take(110).collect();
                        format!("{} : {dit}", o.nom)
                    })
                    .collect();
                Ok(l.join("\n").chars().take(LONG).collect())
            }),
            "chercher_atelier" => {
                let m = self.moteur.as_ref().ok_or("L'atelier n'est pas là.")?;
                let mots = avec["mots"].as_str().unwrap_or_default();
                let l = m.atelier.search(mots, None, 6);
                if l.is_empty() {
                    return Ok("Rien de proche. À écrire.".into());
                }
                Ok(Self::ranges(&l))
            }
            "prendre_atelier" => {
                let m = self.moteur.as_ref().ok_or("L'atelier n'est pas là.")?;
                let id = avec["id"].as_str().ok_or("Il manque l'id.")?;
                let film = self.dossier.to_string_lossy();
                let pris =
                    m.rt.block_on(m.atelier.take(id, &film))
                        .map_err(|e| e.to_string())?;
                let note = m.atelier.detail(id).map(|d| d.body).unwrap_or_default();
                let note: String = note.chars().take(2500).collect();
                let pris = serde_json::to_string(&pris.items).map_err(|e| e.to_string())?;
                Ok(format!("{pris}\n\n{note}"))
            }
            "voir_projets" => {
                let m = self.moteur.as_ref().ok_or("Les projets ne sont pas là.")?;
                let l =
                    m.rt.block_on(m.queue.library().list())
                        .map_err(|e| e.to_string())?;
                let une = |f: &ms_films::Film| format!("- {} : {}", f.id, f.title);
                Ok(l.iter().take(80).map(une).collect::<Vec<_>>().join("\n"))
            }
            "ouvrir_projet" => {
                let m = self.moteur.as_ref().ok_or("Les projets ne sont pas là.")?;
                let id = avec["id"].as_str().ok_or("Il manque l'id.")?;
                let e =
                    m.rt.block_on(m.queue.library().entry(id))
                        .map_err(|e| e.to_string())?;
                m.queue.journal().open_on_screen(&e.film.id);
                Ok(format!(
                    "« {} » s'ouvre dans son onglet. Ici, tu travailles toujours sur le film de cette discussion ; pour changer l'autre, donne son id ({}) aux outils project_* de motion-studio.",
                    e.film.title, e.film.id
                ))
            }
            _ => Err(format!("Il n'y a pas d'outil {nom}.")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_own_tools_are_free_and_those_of_others_are_asked() {
        let m = Mains::new(".".into(), vec![], vec![]);
        let a = |s: &str, o: &str| m.avis("appeler_outil", &json!({"serveur": s, "outil": o}));
        assert_eq!(m.avis("ecrire_plan", &json!({})), Avis::Oui);
        assert_eq!(a("motion-studio", "project_render"), Avis::Oui);
        assert!(matches!(a("motion-studio", "sound_make"), Avis::Demande(_)));
        assert!(matches!(a("motion-studio", "sound_keep"), Avis::Note(_)));
        assert!(matches!(a("motion-studio", "sound_find"), Avis::Note(_)));
        assert!(matches!(
            a("motion-studio", "download_media"),
            Avis::Note(_)
        ));
        assert!(matches!(a("autre", "project_render"), Avis::Demande(_)));
    }

    #[test]
    fn it_reads_and_writes_the_scenes_of_film_mdsl() {
        let d = std::env::temp_dir().join(format!("ms-app-mains-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let m = Mains::new(d.clone(), vec![], vec![]);
        let fais = |nom: &str, avec: Value| m.appelle(nom, &avec).map(|r| r.mots);
        let lu = |f: &str| std::fs::read_to_string(d.join(f)).unwrap();
        assert!(fais("voir_film", json!({}))
            .unwrap_err()
            .contains("film.mdsl"));
        // JSON is no longer a way to write a film.
        let json = r#"{"title": "T", "scenes": [{"id": "a"}]}"#;
        assert!(fais("ecrire_film", json!({"code": json})).is_err());
        assert!(!d.join("film.mdsl").exists() && !d.join("film.json").exists());

        let film = "mde 5\ntitle T\n\nscene a 1s\n\nscene b \"B\" 2s {\n  voiceover \"Bonjour.\"\n}\n\nfor i in 0..2 {\n  scene (\"c\" + $i) 1s\n}";
        fais("ecrire_film", json!({"code": film})).unwrap();
        let vu = fais("voir_film", json!({})).unwrap();
        assert!(vu.starts_with("mde 5\ntitle T\nfor i in 0..2 {"), "{vu}");
        assert!(vu.contains("2. b \"B\" 2s // voix : Bonjour."), "{vu}");
        assert!(vu.contains("4. c1 \"\" 1s // écrit à film.mdsl:11"), "{vu}");

        let neuf = "scene b \"B\" 3s {\n  voiceover \"Salut.\"\n}";
        let dit = fais("ecrire_plan", json!({"plan": "b", "code": neuf})).unwrap();
        assert!(dit.contains("- scene b \"B\" 2s {") && dit.contains("+ scene b \"B\" 3s {"));
        assert_eq!(fais("lire_plan", json!({"plan": 2})).unwrap(), neuf);
        // The engine follows, and what is around the scene has not moved.
        assert_eq!(
            lu("film.mdsl"),
            film.replace("2s {\n  voiceover \"Bonjour.", "3s {\n  voiceover \"Salut.") + "\n"
        );
        let fait: Value = serde_json::from_str(&lu("film.json")).unwrap();
        assert_eq!(fait["scenes"][1]["durationSec"], 3);

        let avant = lu("film.mdsl");
        for code in ["{\"id\": \"b\"}", "scene b 3s {\n  duree: 4\n}"] {
            let e = fais("ecrire_plan", json!({"plan": 2, "code": code})).unwrap_err();
            assert!(e.contains("film.mdsl:"), "{e}");
        }
        // Two scenes of one loop have no text of their own.
        assert!(fais("lire_plan", json!({"plan": "c0"}))
            .unwrap_err()
            .contains("film.mdsl:11"));
        assert!(fais("ecrire_film", json!({"code": "mde 5"})).is_err());
        assert_eq!(lu("film.mdsl"), avant);
        let autre = "mde 5\nscene z 1s";
        fais("ecrire_film", json!({"code": autre, "remplace": true})).unwrap();
        assert_eq!(lu("film.mdsl"), format!("{autre}\n"));

        for f in [
            "../x",
            "C:/Windows/win.ini",
            "/etc/passwd",
            "film.json",
            "film.json.",
            "film.json:stream",
            "film.old-20261230-111900.json",
            ".film.json.sha256",
            "essai.film.json",
            "essai.film.old-1.json",
            ".essai.film.json.sha256",
        ] {
            if !f.contains("..") && !f.contains(':') && !f.starts_with('/') && !f.ends_with('.') {
                std::fs::write(d.join(f), "{}").unwrap();
            }
            let e = fais("lire_fichier", json!({"fichier": f})).unwrap_err();
            if f.contains("film") {
                assert!(e.contains("fabriqué"), "{f}: {e}");
            }
        }
        assert!(fais("lire_fichier", json!({"fichier": "film.mdsl"})).is_ok());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn what_the_atelier_holds_is_proposed_only_when_the_words_name_it() {
        let d = std::env::temp_dir().join(format!("ms-app-aide-{}", std::process::id()));
        let rt = tokio::runtime::Runtime::new().unwrap();
        let exe = std::env::current_exe().unwrap();
        let mut places = ms_films::Places::find(&exe, Some(d.join("data")), Some(d.join("films")));
        places.engine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let m = rt.block_on(Moteur::seul(places)).unwrap();
        let mains = Mains::new(d.clone(), vec![], vec![]).avec(m);
        assert!(mains
            .aide("(ici)\n\najoute des sous-titres")
            .unwrap()
            .contains("subtitles"));
        assert_eq!(mains.aide("bonjour"), None);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_change_shows_only_its_lines() {
        assert_eq!(ecart("a\nb\nc", "a\nx\ny\nc"), "- b\n+ x\n+ y");
        assert_eq!(ecart("a", "a"), "");
    }
}
