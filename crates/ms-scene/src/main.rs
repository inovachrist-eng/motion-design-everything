//! Moteur 3D de Motion Studio : une scène en JSON, des images qui vont droit à l'encodeur vidéo.
//!
//!   moteur-3d --scene scene.json --vers image.png [--t 2]          une image
//!   moteur-3d --scene scene.json --vers planche.jpg --t 0.5,2,4     plusieurs secondes, rangées sur une image
//!   moteur-3d --scene scene.json --vers film.mp4 [--duree 6]       une vidéo, par FFmpeg
//!   moteur-3d --scene scene.json --vers rien [--duree 6]           les images sont faites puis jetées : pour mesurer
//!   moteur-3d --lieu temple                                        la scène d'un lieu, à copier et changer
//!   moteur-3d --verifie                                            relit la scène donnée sur l'entrée, sans dessiner
//!   moteur-3d --liste                                              formes, matières, lieux
//!   moteur-3d --carte                                              ce que la machine sait faire
//!   moteur-3d --sert                                               ordres JSON sur l'entrée, une ligne chacun
use ms_scene::{formes, maille, matiere, modele, nuee, scene};
mod encodeur;
mod rendu;
mod service;
#[cfg(test)]
mod v076_tests;

use encodeur::{Film, Seance};
use rendu::{Atelier, Carte};
use scene::Prete;
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[cfg(feature = "uv-atlas")]
fn run_uv_atlas_cmd(args: &[String]) -> Result<(), String> {
    let mut input_path: Option<String> = None;
    let mut config = ms_uv_atlas::UvAtlasConfig::default();
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            "--input" | "-i" if k + 1 < args.len() => {
                input_path = Some(args[k + 1].clone());
                k += 2;
            }
            "--preset" if k + 1 < args.len() => {
                config.preset = ms_uv_atlas::UvPreset::from_name(&args[k + 1])?;
                k += 2;
            }
            "--margin" if k + 1 < args.len() => {
                config.margin_px = args[k + 1]
                    .parse::<u32>()
                    .map_err(|e| format!("--margin invalide : {e}"))?;
                k += 2;
            }
            "--resolution" if k + 1 < args.len() => {
                config.resolution = args[k + 1]
                    .parse::<u32>()
                    .map_err(|e| format!("--resolution invalide : {e}"))?;
                k += 2;
            }
            "--front" if k + 1 < args.len() => {
                config.front_axis = Some(args[k + 1].clone());
                k += 2;
            }
            "--no-weld" => {
                config.weld_positions = false;
                k += 1;
            }
            "--compact" => {
                config.compact_output = true;
                k += 1;
            }
            "--help" | "-h" => {
                println!(
                    "moteur-3d uv-atlas [--input <file>] [--preset balanced|fewer-islands|low-stretch|compact] [--margin <px>] [--resolution <px>] [--front <axis>] [--no-weld] [--compact]"
                );
                return Ok(());
            }
            other => return Err(format!("option uv-atlas inconnue ou incomplète : {other}")),
        }
    }
    let payload = match input_path {
        Some(path) => std::fs::read_to_string(&path).map_err(|e| format!("{path} : {e}"))?,
        None => {
            let mut s = String::new();
            std::io::stdin()
                .read_to_string(&mut s)
                .map_err(|e| e.to_string())?;
            s
        }
    };
    let mesh: ms_uv_atlas::UvMeshInput =
        serde_json::from_str(&payload).map_err(|e| format!("maillage JSON illisible : {e}"))?;
    let output = ms_uv_atlas::generate_uv_atlas(&mesh, &config)?;
    let encoded = if config.compact_output {
        serde_json::to_string(&output)
    } else {
        serde_json::to_string_pretty(&output)
    }
    .map_err(|e| e.to_string())?;
    println!("{encoded}");
    Ok(())
}

fn lance() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(feature = "uv-atlas")]
    if matches!(
        args.first().map(String::as_str),
        Some("uv-atlas") | Some("--uv-atlas")
    ) {
        return run_uv_atlas_cmd(&args[1..]);
    }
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
        return service::sert();
    }
    if a("--verifie") {
        let mut s = String::new();
        std::io::stdin()
            .read_to_string(&mut s)
            .map_err(|e| e.to_string())?;
        let taille = lu("--taille").unwrap_or("1920x1080".into());
        let (l, h) = taille
            .split_once('x')
            .and_then(|(l, h)| Some((l.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
            .ok_or("--taille s'écrit 1920x1080")?;
        let duree = nombre("--duree", 5.)?;
        let fps = nombre("--fps", 30.)?;
        let frames = (duree * fps).round().max(1.) as u32;
        let prete = Prete::lire(&s, duree)?;
        let report = prete.scene.verify_proof(l, h, frames);
        if !report.ok {
            let details: Vec<String> = report
                .violations
                .iter()
                .map(|v| format!("{}: {}", v.code, v.message))
                .collect();
            return Err(format!("preuve de scène invalide : {}", details.join("; ")));
        }
        return Ok(());
    }
    if a("--liste") {
        let formes: serde_json::Map<String, Value> = formes::FORMES
            .iter()
            .map(|f| (f.0.into(), json!({ "role": f.1, "matieres": f.2 })))
            .collect();
        println!("{}", serde_json::to_string_pretty(&json!({ "lieux": scene::lieux(), "sols": scene::SOLS, "moments": scene::MOMENTS, "cameras": scene::CAMERAS, "atmospheres": scene::ATMOSPHERES, "matieres": matiere::noms(), "formes": formes, "nuees": { "genres": nuee::GENRES, "formes": nuee::FORMES } })).unwrap());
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
    let mut at = Atelier::ouvre(
        &mut c,
        Prete::lire_dans(&json, duree, Some(&dossier))?,
        &dossier,
        l,
        h,
    )?;
    at.ips = fps;
    let t_scene = debut.elapsed().as_millis() as u64 - t_carte;
    let a_calque_png = lu("--calque").is_some();
    if let Some(f) = lu("--calque") {
        at.calque(
            &c,
            Some(&std::fs::read(&f).map_err(|e| format!("{f} : {e}"))?),
        )?;
    }
    let calques_2d = if !a_calque_png {
        let layers = at.calques_2d();
        (!layers.is_empty()).then(|| {
            (
                ms_2d::Renderer2D::new(l, h),
                ms_2d::Scene2D {
                    width: l,
                    height: h,
                    background: None,
                    layers: layers.to_vec(),
                },
            )
        })
    } else {
        None
    };
    let rien = vers.as_os_str() == "rien";
    let film = vers.extension().is_some_and(|e| e == "mp4" || e == "mkv");
    let mut calques_2d = calques_2d;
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
        let instants = lu("--t").unwrap_or((duree / 2.).to_string());
        let instants: Vec<f32> = instants
            .split(',')
            .map(|v| v.trim().parse())
            .collect::<Result<_, _>>()
            .map_err(|_| {
                format!("--t attend une seconde, ou plusieurs : 0.5,2,4 ; pas « {instants} »")
            })?;
        if let (Some((r2d, s2d)), [t]) = (calques_2d.as_mut(), instants.as_slice()) {
            let rgba = r2d.render_scene(s2d, *t);
            at.calque_brut(&c, &rgba)?;
        }
        at.planche(&c, &instants, &vers)?;
        None
    };
    let en_film = film.is_some() || rien;
    let mut s = Seance::nouvelle(at, film);
    if en_film {
        for k in 0..(duree * fps).round().max(1.) as usize {
            let t = k as f32 / fps;
            if let Some((r2d, s2d)) = calques_2d.as_mut() {
                let rgba = r2d.render_scene(s2d, t);
                s.a.calque_brut(&c, &rgba)?;
            }
            s.image(&c, t)?;
        }
    }
    let fin = s.ferme(&c)?;
    let images = fin["ferme"]["images"].as_u64().unwrap_or(0).max(1);
    let summary = json!({
        "vers": vers,
        "carte": c.nom,
        "niveau": c.niveau.nom,
        "carte_ms": t_carte,
        "scene_ms": t_scene,
        "images": fin["ferme"]["images"],
        "ms_par_image": fin["ferme"]["ms"].as_u64().unwrap_or(0) as f32 / images as f32,
        "avg_ms": fin["ferme"]["avg_ms"],
        "p50_ms": fin["ferme"]["p50_ms"],
        "p95_ms": fin["ferme"]["p95_ms"],
        "p99_ms": fin["ferme"]["p99_ms"],
        "max_ms": fin["ferme"]["max_ms"],
    });
    if en_film && !rien {
        let metrics_path = PathBuf::from(format!("{}.metrics.json", vers.display()));
        if let Ok(text) = serde_json::to_string_pretty(&summary) {
            let _ = std::fs::write(&metrics_path, text);
        }
    }
    println!("{summary}");
    Ok(())
}

fn main() {
    if let Err(e) = lance() {
        eprintln!("moteur-3d : {e}");
        std::process::exit(1);
    }
}
