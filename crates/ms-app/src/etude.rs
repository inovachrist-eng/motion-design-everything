//! Studies a video the person brings: what this computer measures of it, then what an AI draws from it, kept in the
//! atelier as skills. The video itself is never copied into a film.

use crate::moteur::Moteur;
use crate::onglets::Qui;
use crate::style::{anglais, l};
use ms_agents::{Choix, Demande, Demarrage, Evenement, Genre, Lien, Ordre, Outils, Rendu};
use ms_core::dis;
use ms_films::{AtelierKind, SaveAtelier};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

/// A study reads ten minutes at most: beyond, a small computer would wait too long.
const LONGUEUR: &str = "600";
/// Skills for one video: more would say the same thing twice.
const AU_PLUS: usize = 6;

pub enum Source {
    Fichier(PathBuf),
    /// The address of a video file.
    Lien(String),
}
/// A skill drawn from the video, as the atelier keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Savoir {
    pub id: String,
    pub nom: String,
    pub dit: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Etude {
    pub dossier: PathBuf,
    pub nom: String,
    /// What the person likes in it.
    pub gout: String,
    /// One picture for each shot, then twelve moments from start to end.
    pub planches: Vec<PathBuf>,
    pub mesure: Value,
    /// What makes it work, in one sentence of the AI.
    #[serde(default)]
    pub idee: String,
    #[serde(default)]
    pub skills: Vec<Savoir>,
}
impl Etude {
    fn fiche(dossier: &Path) -> PathBuf {
        dossier.join("etude.json")
    }
    pub fn garde(&self) {
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(Self::fiche(&self.dossier), b);
        }
    }
    /// The studies of this computer, the newest first.
    pub fn toutes(racine: &Path) -> Vec<Self> {
        let mut l: Vec<Self> = std::fs::read_dir(racine)
            .into_iter()
            .flatten()
            .filter_map(|d| {
                serde_json::from_slice(&std::fs::read(Self::fiche(&d.ok()?.path())).ok()?).ok()
            })
            .collect();
        l.sort_by(|a, b| b.dossier.cmp(&a.dossier));
        l
    }
    /// How long each shot lasts, in seconds.
    pub fn plans(&self) -> Vec<f32> {
        let p = self.mesure["plans"].as_array().into_iter().flatten();
        p.filter_map(|p| Some(p[1].as_f64()? as f32)).collect()
    }
    pub fn palette(&self) -> Vec<(String, f32)> {
        // The accent takes little room on the picture, and is what the eye keeps.
        let accent = self.mesure["couleurs"]["accent"]
            .as_str()
            .map(|a| (a.to_owned(), 0.0));
        let p = self.mesure["palette"].as_array().into_iter().flatten();
        let p = p.filter_map(|c| {
            Some((
                c["couleur"].as_str()?.to_owned(),
                c["part"].as_f64()? as f32,
            ))
        });
        let (mut l, mut vues) = (Vec::new(), std::collections::HashSet::new());
        for c in accent.into_iter().chain(p) {
            if vues.insert(c.0.clone()) {
                l.push(c);
            }
        }
        l
    }
}

/// Its folder: the date first, so that the names sort themselves.
fn dossier_de(racine: &Path, nom: &str) -> PathBuf {
    let court: String = ms_core::slugify(nom).chars().take(30).collect();
    racine.join(format!("{:013}-{court}", ms_agents::conso::maintenant()))
}
/// The name of a video, for a person: that of its file, or the end of its address.
fn nom_de(s: &Source) -> String {
    let brut = match s {
        Source::Fichier(f) => f
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        Source::Lien(u) => {
            let sans = u.split(['?', '#']).next().unwrap_or(u);
            let bout = sans
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or(sans);
            bout.rsplit_once('.').map_or(bout, |b| b.0).to_owned()
        }
    };
    let n: String = brut.replace(['_', '-'], " ").chars().take(48).collect();
    if n.trim().is_empty() {
        l("Vidéo", "Video").into()
    } else {
        n.trim().into()
    }
}

async fn va_chercher(m: &Moteur, url: &str, dossier: &Path) -> Result<PathBuf, String> {
    if !(url.starts_with("https://") || url.starts_with("http://"))
        || url.contains(char::is_whitespace)
    {
        return Err(l(
            "Colle une adresse qui commence par https://",
            "Paste an address that starts with https://",
        )
        .into());
    }
    let vers = dossier.join("video.mkv");
    let mut c = m.places().command("ffmpeg");
    c.args([
        "-v",
        "error",
        "-nostdin",
        "-y",
        "-protocol_whitelist",
        "http,https,tcp,tls,crypto",
    ])
    .args(["-rw_timeout", "20000000", "-t", LONGUEUR, "-i", url])
    .args(["-map", "0:v:0", "-map", "0:a:0?", "-c", "copy"])
    .arg(&vers);
    let fini = tokio::time::timeout(Duration::from_secs(300), c.output()).await;
    match fini {
        Ok(Ok(o)) if o.status.success() && vers.metadata().is_ok_and(|m| m.len() > 0) => Ok(vers),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err(l("La vidéo met plus de cinq minutes à arriver. Télécharge-la toi-même, puis dépose le fichier ici.", "The video takes over five minutes to come. Download it yourself, then drop the file here.").into()),
        // A page of a site is not a video: its player decides who may read it.
        _ => Err(l("Cette adresse mène à une page, pas à un fichier vidéo. Enregistre la vidéo sur ton PC, puis dépose le fichier ici.", "This address leads to a page, not to a video file. Save the video on your computer, then drop the file here.").into()),
    }
}

/// Measures the video on this computer: no AI, nothing leaves.
pub fn mesure(
    m: &Moteur,
    source: Source,
    gout: String,
    ctx: &eframe::egui::Context,
) -> Receiver<Result<Etude, String>> {
    let (envoi, recu) = channel();
    let (m, ctx) = (m.clone(), ctx.clone());
    let nom = nom_de(&source);
    let dossier = dossier_de(&racine(&m), &nom);
    m.rt.clone().spawn(async move {
        let r = etudie(&m, source, nom, gout, &dossier).await;
        if let Ok(e) = &r {
            e.garde();
        } else {
            let _ = std::fs::remove_dir_all(&dossier);
        }
        let _ = envoi.send(r);
        ctx.request_repaint();
    });
    recu
}
pub fn racine(m: &Moteur) -> PathBuf {
    m.places().data.join("inspirations")
}

async fn etudie(
    m: &Moteur,
    source: Source,
    nom: String,
    gout: String,
    dossier: &Path,
) -> Result<Etude, String> {
    std::fs::create_dir_all(dossier).map_err(|e| e.to_string())?;
    let video = match source {
        Source::Fichier(f) => f,
        Source::Lien(u) => va_chercher(m, &u, dossier).await?,
    };
    let mut c = m.places().command("node");
    c.arg(m.places().engine.join("scripts/study-video.mjs"))
        .arg("--video")
        .arg(&video)
        .arg("--project")
        .arg(dossier)
        .args(["--a", LONGUEUR]);
    let o = c.output().await.map_err(|e| e.to_string())?;
    let mesure: Value = serde_json::from_slice(&o.stdout).map_err(|_| {
        let dit = String::from_utf8_lossy(&o.stderr);
        let dit = dit.trim().lines().last().unwrap_or_default().to_owned();
        dis!(
            "Cette vidéo ne se lit pas : {dit}",
            "This video cannot be read: {dit}"
        )
    })?;
    let mut planches: Vec<PathBuf> = mesure["planche"]
        .as_str()
        .map(PathBuf::from)
        .into_iter()
        .collect();
    // One picture for each shot does not show how things move: twelve moments do.
    if let Ok(p) = m.queue.library().sheet(&video).await {
        let ici = dossier.join("moments.jpg");
        if std::fs::copy(&p, &ici).is_ok() {
            planches.push(ici);
        }
    }
    Ok(Etude {
        dossier: dossier.into(),
        nom,
        gout,
        planches,
        mesure,
        idee: String::new(),
        skills: vec![],
    })
}

/// An AI that only looks and answers: it has no tool here.
struct Sans;
impl Outils for Sans {
    fn liste(&self) -> Vec<(&'static str, String, Value)> {
        vec![]
    }
    fn genre(&self, _: &str) -> Genre {
        Genre::Autre
    }
    fn appelle(&self, nom: &str, _: &Value) -> Result<Rendu, String> {
        Err(format!(
            "Il n'y a pas d'outil {nom} ici : réponds avec ce que tu vois."
        ))
    }
}

/// What the AI proposes, before the atelier has it.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
struct Propose {
    nom: String,
    dit: String,
    quand: String,
    eviter: String,
    mots: Vec<String>,
    methode: String,
}
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Lecon {
    idee: String,
    skills: Vec<Propose>,
}

/// The conversation in which an AI reads a study.
pub struct Lecture {
    pub dossier: PathBuf,
    lien: Lien,
    dit: String,
}
impl Lecture {
    pub fn lance(e: &Etude, qui: &Qui, ctx: &eframe::egui::Context) -> Option<Self> {
        let ctx = ctx.clone();
        let lien = Lien::ouvre(Demarrage {
            ia: qui.ia?,
            dossier: e.dossier.clone(),
            consigne: "Tu es directeur artistique en motion design. Tu regardes une vidéo de référence et tu en tires des méthodes réutilisables. Tu n'utilises aucun outil, tu n'écris aucun fichier, tu ne lances aucune commande. Tu réponds seulement par un objet JSON.".into(),
            modele: qui.modele.as_ref().map(|m| m.id.clone()),
            effort: qui.effort.clone(),
            session: None,
            passe: vec![],
            mcp: vec![],
            outils: Arc::new(Sans),
            reveille: Arc::new(move || ctx.request_repaint()),
        });
        lien.ordonne(Ordre::Demande(Demande {
            mots: question(e),
            images: e.planches.clone(),
        }));
        Some(Self {
            dossier: e.dossier.clone(),
            lien,
            dit: String::new(),
        })
    }
    /// The answer, once it is whole.
    pub fn suit(&mut self) -> Option<Result<Lecon, String>> {
        while let Some(e) = self.lien.suivant() {
            match e {
                Evenement::Texte(m) => self.dit += &m,
                Evenement::Faute(f) => return Some(Err(f)),
                Evenement::SeConnecter(_) => {
                    return Some(Err(l(
                        "Connecte d’abord cette IA, dans la page Modèles.",
                        "Connect this AI first, in the Models page.",
                    )
                    .into()))
                }
                Evenement::Permission { id, choix, .. } => {
                    let non = choix.into_iter().find(|c: &Choix| !c.oui).map(|c| c.id);
                    self.lien.ordonne(Ordre::Permet { id, choix: non });
                }
                Evenement::Fini => return Some(lis(&self.dit)),
                _ => {}
            }
        }
        None
    }
}

fn question(e: &Etude) -> String {
    let m = &e.mesure;
    let mesures = serde_json::json!({"rythme": m["rythme"], "taille": m["taille"], "son": m["son"], "couleurs": m["couleurs"], "palette": m["palette"], "plans": m["plans"]});
    let gout = if e.gout.trim().is_empty() {
        String::new()
    } else {
        format!(
            "\nCe qui plaît à la personne dans cette vidéo : « {} ». Commence par là.",
            e.gout.trim()
        )
    };
    let langue = if anglais() { "anglais" } else { "français" };
    format!(
        "Voici une vidéo de référence, en images : d'abord une image par plan, puis douze moments du début à la fin. \
Mesuré par l'ordinateur (secondes, parts de l'image de 0 à 1) : {mesures}{gout}\n\n\
Regarde vraiment les images : rythme et coupes, composition, typographie, mouvements des objets et de la caméra, transitions, couleurs et lumière, structure du récit. \
Tire-en de 2 à {AU_PLUS} skills. Un skill est une méthode qu'une autre IA peut suivre pour un tout autre sujet, avec des durées, des tailles et des valeurs précises. \
Un skill par idée, sans répétition. Ne cite ni marque, ni personne, ni texte de la vidéo, et ne propose de copier aucun de ses éléments. \
N'affirme pas ce que les images ne montrent pas : le son et ce qui se passe entre deux images se devinent, dis-le.\n\n\
Réponds en {langue}, seulement par ce JSON, sans rien autour :\n\
{{\"idee\": \"ce qui fait marcher cette vidéo, en une phrase\", \"skills\": [{{\"nom\": \"2 à 5 mots\", \"dit\": \"ce qu'il fait et quand s'en servir, 10 à 250 caractères\", \"quand\": \"pour quels films\", \"eviter\": \"quand ne pas s'en servir\", \"mots\": [\"mots pour le retrouver\"], \"methode\": \"les étapes, en Markdown\"}}]}}"
    )
}

fn lis(dit: &str) -> Result<Lecon, String> {
    let lu = dit
        .find('{')
        .zip(dit.rfind('}'))
        .and_then(|(a, b)| dit.get(a..=b));
    let mut r: Lecon = lu
        .and_then(|j| serde_json::from_str(j).ok())
        .unwrap_or_default();
    r.skills
        .retain(|s| !s.nom.trim().is_empty() && s.methode.trim().chars().count() >= 60);
    r.skills.truncate(AU_PLUS);
    if r.skills.is_empty() {
        return Err(l("L’IA n’a pas rendu de skill lisible. Relance, ou choisis un modèle qui voit les images.", "The AI gave no skill that can be read. Try again, or choose a model that sees pictures.").into());
    }
    Ok(r)
}

/// Puts the skills in the atelier. One the person already has under that name is never written over.
pub fn range(m: &Moteur, e: &mut Etude, lecon: Lecon) -> Result<(), String> {
    let mut faute = None;
    let mut faits = Vec::new();
    for s in lecon.skills {
        let nom: String = s.nom.trim().chars().take(50).collect();
        let dit: String = s.dit.trim().chars().take(280).collect();
        // Studied again: the skill this video already gave becomes better, and its former version is kept.
        let ancien = e
            .skills
            .iter()
            .find(|a| a.nom.eq_ignore_ascii_case(&nom))
            .map(|a| a.id.clone());
        let demande = |id: Option<String>, nom: &str| SaveAtelier {
            id,
            kind: AtelierKind::Skill,
            name: nom.to_owned(),
            summary: if dit.chars().count() < 10 {
                format!("{nom} : {}", e.nom)
            } else {
                dit.clone()
            },
            words: s.mots.iter().take(12).cloned().collect(),
            needs: vec![],
            body: s.methode.trim().to_owned(),
            files: vec![],
            licence: None,
            origin: Some(dis!(
                "Étude de la vidéo « {} »",
                "Study of the video “{}”",
                e.nom
            )),
            project: None,
            conditions: Some(s.quand.clone()),
            limits: Some(s.eviter.clone()),
            proof: None,
        };
        let mut r = m
            .atelier
            .save(demande(ancien.clone(), &nom))
            .map(|f| (f.id, nom.clone()));
        for n in 2..6 {
            if r.is_ok() || ancien.is_some() || m.atelier.detail(&ms_core::slugify(&nom)).is_err() {
                break;
            }
            let autre = format!("{nom} {n}");
            r = m.atelier.save(demande(None, &autre)).map(|f| (f.id, autre));
        }
        match r {
            Ok((id, nom)) => faits.push(Savoir { id, nom, dit }),
            Err(x) => faute = Some(x.to_string()),
        }
    }
    if faits.is_empty() {
        return Err(faute.unwrap_or_default());
    }
    // What an earlier reading gave stays in the atelier, and in this list.
    e.skills.retain(|a| !faits.iter().any(|f| f.id == a.id));
    faits.append(&mut e.skills);
    (e.skills, e.idee) = (faits, lecon.idee.trim().to_owned());
    e.garde();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_video_has_a_name_a_person_can_read() {
        let lien = |u: &str| nom_de(&Source::Lien(u.into()));
        assert_eq!(
            lien("https://exemple.org/a/mon_film-final.mp4?x=1"),
            "mon film final"
        );
        assert_eq!(
            nom_de(&Source::Fichier("C:/v/Pub été.mov".into())),
            "Pub été"
        );
    }

    #[test]
    fn the_answer_is_read_with_words_around_it_and_an_empty_one_is_refused() {
        let m =
            "Pose le mot au centre pendant 0,4 s, puis pousse la caméra de 8 % jusqu'à la coupe.";
        let r = lis(&format!("Voici :\n```json\n{{\"idee\": \"Un mot.\", \"skills\": [{{\"nom\": \"Mot pivot\", \"methode\": \"{m}\"}}, {{\"nom\": \"Vide\", \"methode\": \"rien\"}}]}}\n```")).unwrap();
        assert_eq!(
            (r.idee.as_str(), r.skills.len(), r.skills[0].nom.as_str()),
            ("Un mot.", 1, "Mot pivot")
        );
        assert!(lis("Je ne vois pas les images.").is_err());
        assert!(lis("{\"skills\": []}").is_err());
    }
}
