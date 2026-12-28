//! Moteur 3D de Motion Studio : une scène en JSON, des images qui vont droit à l'encodeur vidéo.
//!
//!   moteur-3d --scene scene.json --vers image.png [--t 2]          une image
//!   moteur-3d --scene scene.json --vers film.mp4 [--duree 6]       une vidéo, par FFmpeg
//!   moteur-3d --scene scene.json --vers rien [--duree 6]           les images sont faites puis jetées : pour mesurer
//!   moteur-3d --lieu temple                                        la scène d'un lieu, à copier et changer
//!   moteur-3d --verifie                                            relit la scène donnée sur l'entrée, sans dessiner
//!   moteur-3d --liste                                              formes, matières, lieux
//!   moteur-3d --carte                                              ce que la machine sait faire
//!   moteur-3d --sert                                               ordres JSON sur l'entrée, une ligne chacun
mod formes;
mod maille;
mod matiere;
mod modele;
mod rendu;
mod scene;

use rendu::{Atelier, Carte};
use scene::Prete;
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::Instant;

/// Images dessinées avant la première lue : la carte et l'encodeur travaillent en même temps.
const EN_VOL: usize = 3;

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
        #[serde(default)]
        ffmpeg: Vec<String>,
    },
    /// Tant d'octets de PNG suivent ; 0 enlève le calque.
    Calque(usize),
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

/// L'encodeur, nourri par un fil à part.
struct Film {
    ff: Child,
    donne: Option<SyncSender<Vec<u8>>>,
    rend: Receiver<Vec<u8>>,
    fil: Option<std::thread::JoinHandle<std::io::Result<()>>>,
    mots: Option<std::thread::JoinHandle<String>>,
}
impl Film {
    fn ouvre(args: &[String]) -> Result<Film, String> {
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

struct Seance {
    a: Atelier,
    film: Option<Film>,
    debut: Instant,
    images: usize,
}
impl Seance {
    fn image(&mut self, c: &Carte, t: f32) -> Result<(), String> {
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
    fn ferme(mut self, c: &Carte) -> Result<Value, String> {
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

fn sert() -> Result<(), String> {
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
        let png = if let Ordre::Calque(n @ 1..) = ordre {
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
                ffmpeg,
            } = ordre
            {
                let a = Atelier::ouvre(
                    &mut c,
                    Prete::lire(&scene.to_string(), duree)?,
                    &dossier,
                    largeur,
                    hauteur,
                )?;
                let film = if ffmpeg.is_empty() {
                    None
                } else {
                    Some(Film::ouvre(&ffmpeg)?)
                };
                seance = Some(Seance {
                    a,
                    film,
                    debut: Instant::now(),
                    images: 0,
                });
                return Ok(json!({ "ouvert": true }));
            }
            let mut s = ouverte(&mut seance)?;
            let r = match ordre {
                Ordre::Calque(_) => {
                    s.a.calque(&c, png.as_deref())?;
                    json!({ "calque": true })
                }
                Ordre::Image(t) => {
                    s.image(&c, t)?;
                    json!({ "image": s.images })
                }
                Ordre::Photo { t, fichier } => {
                    s.a.dessine(&c, t);
                    s.a.photo(&c, &fichier, None)?;
                    json!({ "photo": fichier })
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

fn lance() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    const SEULS: &[&str] = &["--liste", "--carte", "--sert", "--verifie"];
    const AVEC: &[&str] = &[
        "--scene", "--vers", "--t", "--duree", "--taille", "--lieu", "--fps", "--calque",
    ];
    let mut k = 0;
    while k < args.len() {
        let a = args[k].as_str();
        if AVEC.contains(&a) && k + 1 < args.len() {
            k += 2;
        } else if SEULS.contains(&a) {
            k += 1;
        } else {
            let aide: Vec<&str> = include_str!("main.rs")
                .lines()
                .take_while(|l| l.starts_with("//!"))
                .map(|l| l.trim_start_matches("//!").trim_end())
                .collect();
            println!("{}", aide.join("\n"));
            return if matches!(a, "--help" | "-h") {
                Ok(())
            } else {
                Err(format!("option inconnue ou incomplète : {a}"))
            };
        }
    }
    let lu = |n: &str| {
        args.iter()
            .position(|a| a == n)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let nombre = |n: &str, d: f32| {
        lu(n).map_or(Ok(d), |v| {
            v.parse::<f32>()
                .map_err(|_| format!("{n} attend un nombre, pas « {v} »"))
        })
    };
    let a = |n: &str| args.iter().any(|x| x == n);
    if a("--sert") {
        return sert();
    }
    if a("--verifie") {
        let mut s = String::new();
        std::io::stdin()
            .read_to_string(&mut s)
            .map_err(|e| e.to_string())?;
        return Prete::lire(&s, 5.).map(|_| ());
    }
    if a("--liste") {
        let formes: serde_json::Map<String, Value> = formes::FORMES
            .iter()
            .map(|f| (f.0.into(), json!({ "role": f.1, "matieres": f.2 })))
            .collect();
        println!("{}", serde_json::to_string_pretty(&json!({ "lieux": scene::lieux(), "sols": scene::SOLS, "moments": scene::MOMENTS, "cameras": scene::CAMERAS, "atmospheres": scene::ATMOSPHERES, "matieres": matiere::noms(), "formes": formes })).unwrap());
        return Ok(());
    }
    if a("--carte") {
        let c = Carte::ouvre()?;
        println!("{}", json!({ "carte": c.nom, "niveau": c.niveau.nom }));
        return Ok(());
    }
    if let (Some(nom), None) = (lu("--lieu"), lu("--vers")) {
        println!(
            "{}",
            scene::lieu(&nom).ok_or_else(|| format!(
                "lieu inconnu : {nom}. Choix : {}",
                scene::lieux().join(", ")
            ))?
        );
        return Ok(());
    }
    let vers = PathBuf::from(lu("--vers").ok_or("il manque --vers <image.png ou film.mp4>")?);
    let (json, dossier) = match (lu("--scene"), lu("--lieu")) {
        (Some(f), _) => (
            std::fs::read_to_string(&f).map_err(|e| format!("{f} : {e}"))?,
            Path::new(&f)
                .parent()
                .unwrap_or(Path::new("."))
                .to_path_buf(),
        ),
        (None, Some(l)) => (json!({ "lieu": l }).to_string(), PathBuf::from(".")),
        _ => return Err("il manque --scene <fichier.json> ou --lieu <nom>".into()),
    };
    let taille = lu("--taille").unwrap_or("1920x1080".into());
    let (l, h) = taille
        .split_once('x')
        .and_then(|(l, h)| Some((l.parse().ok()?, h.parse().ok()?)))
        .ok_or("--taille s'écrit 1920x1080")?;
    let (duree, fps) = (nombre("--duree", 6.)?, nombre("--fps", 30.)?);
    let debut = Instant::now();
    let mut c = Carte::ouvre()?;
    let t_carte = debut.elapsed().as_millis() as u64;
    let mut at = Atelier::ouvre(&mut c, Prete::lire(&json, duree)?, &dossier, l, h)?;
    let t_scene = debut.elapsed().as_millis() as u64 - t_carte;
    if let Some(f) = lu("--calque") {
        at.calque(
            &c,
            Some(&std::fs::read(&f).map_err(|e| format!("{f} : {e}"))?),
        )?;
    }
    let rien = vers.as_os_str() == "rien";
    let film = vers.extension().is_some_and(|e| e == "mp4" || e == "mkv");
    let film = if film {
        let s = |x: &str| x.to_string();
        Some(Film::ouvre(&[
            s("ffmpeg"),
            s("-y"),
            s("-v"),
            s("error"),
            s("-f"),
            s("rawvideo"),
            s("-pix_fmt"),
            s("nv12"),
            s("-s"),
            format!("{l}x{h}"),
            s("-r"),
            fps.to_string(),
            s("-i"),
            s("-"),
            s("-c:v"),
            s("libx264"),
            s("-preset"),
            s("veryfast"),
            s("-crf"),
            s("18"),
            s("-pix_fmt"),
            s("yuv420p"),
            vers.display().to_string(),
        ])?)
    } else if rien {
        None
    } else {
        at.dessine(&c, nombre("--t", duree / 2.)?);
        at.photo(&c, &vers, None)?;
        None
    };
    let en_film = film.is_some() || rien;
    let mut s = Seance {
        a: at,
        film,
        debut: Instant::now(),
        images: 0,
    };
    if en_film {
        for k in 0..(duree * fps).round().max(1.) as usize {
            s.image(&c, k as f32 / fps)?;
        }
    }
    let fin = s.ferme(&c)?;
    let images = fin["ferme"]["images"].as_u64().unwrap_or(0).max(1);
    println!(
        "{}",
        json!({ "vers": vers, "carte": c.nom, "niveau": c.niveau.nom, "carte_ms": t_carte, "scene_ms": t_scene, "images": fin["ferme"]["images"], "ms_par_image": fin["ferme"]["ms"].as_u64().unwrap_or(0) as f32 / images as f32 })
    );
    Ok(())
}

fn main() {
    if let Err(e) = lance() {
        eprintln!("moteur-3d : {e}");
        std::process::exit(1);
    }
}
