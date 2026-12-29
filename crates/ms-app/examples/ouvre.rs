//! Opens the window with its data apart: `cargo run -p ms-app --example ouvre -- [film.json or a video] [--films DIR] [--images DIR] [--donnees DIR] [--essai DIR [--pas "x,y x,y! x,y!~mot"] [--attend SECONDS]] [--clair] [--montre modeles|skills|mcp|plugins|auto|atelier|reseau|mises|inspiration|voix|reglages|plan|code] [--taille 1360x820]`

use std::path::PathBuf;

fn etape(mot: &str) -> Option<ms_app::Etape> {
    let (mot, ecrit) = mot.split_once('~').unwrap_or((mot, ""));
    let (x, y) = mot.trim_end_matches(['!', '?']).split_once(',')?;
    Some(ms_app::Etape {
        a: [x.parse().ok()?, y.parse().ok()?],
        clic: mot.ends_with(['!', '?']),
        droit: mot.ends_with('?'),
        ecrit: ecrit.replace('_', " "),
    })
}

fn main() {
    let mots: Vec<String> = std::env::args().skip(1).collect();
    let apres = |nom: &str| {
        mots.iter()
            .position(|m| m == nom)
            .and_then(|i| mots.get(i + 1))
            .cloned()
    };
    let film = mots
        .first()
        .filter(|m| !m.starts_with("--"))
        .map(PathBuf::from);
    // Never the data of the person: what is tried here stays here.
    let donnees = apres("--donnees").map_or_else(
        || std::env::temp_dir().join("motion-studio-essai"),
        PathBuf::from,
    );
    let programme = std::env::current_exe().unwrap_or_default();
    let mut images: Vec<PathBuf> = apres("--images")
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "png"))
        .collect();
    images.sort();
    let taille = apres("--taille")
        .and_then(|t| {
            t.split_once('x')
                .and_then(|(l, h)| Some([l.parse().ok()?, h.parse().ok()?]))
        })
        .unwrap_or([1360.0, 820.0]);
    let films = apres("--films").map(PathBuf::from);
    let mut places = ms_app::Places::find(&programme, Some(donnees), films.clone());
    if films.is_some() {
        // Only the folder that was given: the projects of the person stay out of a trial.
        places.others.clear();
    }
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let moteur = match rt.block_on(ms_app::Moteur::seul(places)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let o = ms_app::Ouverture {
        moteur,
        poignee: ms_app::Poignee::default(),
        adresse: None,
        film,
        images,
        essai: apres("--essai").map(|d| ms_app::Essai {
            dossier: d.into(),
            attend: apres("--attend")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.0),
            // A place ends with « ! » when the pointer presses there (« ? » with the right button), then « ~word » or « ~[key] ».
            etapes: apres("--pas")
                .unwrap_or_default()
                .split_whitespace()
                .filter_map(etape)
                .collect(),
        }),
        clair: mots.iter().any(|m| m == "--clair"),
        montre: apres("--montre"),
        taille,
    };
    if let Err(e) = ms_app::ouvre(o) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
