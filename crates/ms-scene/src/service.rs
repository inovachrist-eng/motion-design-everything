//! Le moteur au service d'un autre programme.
use crate::encodeur::{Film, Seance};
use crate::rendu::{Atelier, Carte};
use crate::scene::Prete;
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Ordre {
    /// Prépare une scène ; `ffmpeg` : le programme et ses arguments, les images arrivent sur son entrée en NV12.
    Ouvre {
        scene: Value,
        dossier: PathBuf,
        largeur: u32,
        hauteur: u32,
        duree: f32,
        /// Images par seconde du film.
        #[serde(default = "trente")]
        ips: f32,
        #[serde(default)]
        ffmpeg: Vec<String>,
    },
    /// Tant d'octets de PNG suivent ; 0 enlève le calque.
    Calque(usize),
    /// Tant d'octets bruts suivent, quatre par point.
    CalqueBrut(usize),
    /// Dessine cette seconde et la donne à l'encodeur.
    Image(f32),
    /// Dessine cette seconde dans un fichier.
    Photo {
        t: f32,
        fichier: PathBuf,
    },
    /// Range la dernière image dessinée, en petit, pour qui regarde.
    Montre(PathBuf),
    Ferme,
}

fn trente() -> f32 {
    30.
}

/// Reste ouvert et obéit : une ligne JSON par ordre, une ligne JSON par réponse. C'est tout ce que Node connaît du moteur.
pub fn sert() -> Result<(), String> {
    let mut c = Carte::ouvre()?;
    let mut entree = std::io::BufReader::with_capacity(1 << 20, std::io::stdin().lock());
    let mut sortie = std::io::stdout().lock();
    let mut dit = move |v: Value| {
        let _ = writeln!(sortie, "{v}").and_then(|_| sortie.flush());
    };
    dit(json!({ "pret": { "carte": c.nom, "niveau": c.niveau.nom } }));
    let mut seance: Option<Seance> = None;
    let mut ligne = String::new();
    loop {
        ligne.clear();
        if entree.read_line(&mut ligne).map_err(|e| e.to_string())? == 0 {
            return Ok(());
        }
        if ligne.trim().is_empty() {
            continue;
        }
        let ordre: Ordre =
            serde_json::from_str(&ligne).map_err(|e| format!("ordre incompris : {e}"))?;
        let ouverte =
            |s: &mut Option<Seance>| s.take().ok_or_else(|| "aucune scène ouverte".to_string());
        // Les octets qui suivent un ordre sont lus même quand il échoue : le suivant reste lisible.
        let png = if let Ordre::Calque(n @ 1..) | Ordre::CalqueBrut(n) = ordre {
            let mut o = vec![0; n];
            entree.read_exact(&mut o).map_err(|e| e.to_string())?;
            Some(o)
        } else {
            None
        };
        let fait = || -> Result<Value, String> {
            if let Ordre::Ouvre {
                scene,
                dossier,
                largeur,
                hauteur,
                duree,
                ips,
                ffmpeg,
            } = ordre
            {
                let mut a = Atelier::ouvre(
                    &mut c,
                    Prete::lire_dans(&scene.to_string(), duree, Some(&dossier))?,
                    &dossier,
                    largeur,
                    hauteur,
                )?;
                a.ips = ips;
                let film = if ffmpeg.is_empty() {
                    None
                } else {
                    Some(Film::ouvre(&ffmpeg)?)
                };
                seance = Some(Seance::nouvelle(a, film));
                return Ok(json!({ "ouvert": true }));
            }
            let mut s = ouverte(&mut seance)?;
            let r = match ordre {
                Ordre::Calque(_) => {
                    s.a.calque(&c, png.as_deref())?;
                    json!({ "calque": true })
                }
                Ordre::CalqueBrut(_) => {
                    s.a.calque_brut(&c, png.as_deref().unwrap_or_default())?;
                    json!({ "calque": true })
                }
                Ordre::Image(t) => {
                    s.image(&c, t)?;
                    json!({ "image": s.images })
                }
                Ordre::Photo { t, fichier } => {
                    s.a.dessine(&c, t);
                    let mut warnings = s.a.warnings(t);
                    let blown = s.a.photo_avec_stats(&c, &fichier, None)?;
                    if blown > 0.12 {
                        warnings.push(format!(
                            "{}% blown-out white pixels at {t:.2}s",
                            (blown * 100.).round() as u32
                        ));
                    }
                    json!({ "photo": fichier, "warnings": warnings })
                }
                Ordre::Montre(f) => {
                    s.a.photo(&c, &f, Some(960))?;
                    json!({ "montre": f })
                }
                Ordre::Ferme | Ordre::Ouvre { .. } => return s.ferme(&c),
            };
            seance = Some(s);
            Ok(r)
        };
        let r = fait().unwrap_or_else(|e| json!({ "erreur": e }));
        dit(r);
    }
}
