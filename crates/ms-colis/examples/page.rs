//! Shows the page with a small program to install, all in a folder apart: nothing of the account is written.
//! `cargo run -p ms-colis --example page -- <folder> [--deja 0.4.0] [--lourd MB] [--essai DIR --pas "x,y! x,y"] [--clair] [--anime] [--retirer] [--anglais]`

#[cfg(windows)]
fn main() {
    use ms_colis::{colis, mots, page, place, systeme::Traces, travail};
    use ms_style::essai::{Essai, Etape};
    use std::fs;
    use std::path::{Path, PathBuf};

    let mots_: Vec<String> = std::env::args().skip(1).collect();
    let dit = |m: &str| mots_.iter().any(|x| x == m);
    let apres = |m: &str| {
        let i = mots_.iter().position(|x| x == m)?;
        mots_.get(i + 1).cloned()
    };
    let d = std::path::absolute(&mots_[0]).expect("a folder");
    let (source, dossier) = (d.join("source"), d.join("Programmes/MotionStudio"));
    let lourd: usize = apres("--lourd").and_then(|n| n.parse().ok()).unwrap_or(4);
    let paquet = |version: &str, vers: &Path| {
        let _ = fs::remove_dir_all(&source);
        fs::create_dir_all(source.join("moteur")).unwrap();
        fs::write(source.join(place::PROGRAMME), version).unwrap();
        // Bytes that do not shrink, so that copying takes the time of a real one.
        let mut n = 0x9e37_79b9_7f4a_7c15u64;
        for i in 0..lourd * 8 {
            let b: Vec<u8> = std::iter::repeat_with(|| {
                n ^= n << 13;
                n ^= n >> 7;
                n ^= n << 17;
                n.to_le_bytes()
            })
            .take(16_384)
            .flatten()
            .collect();
            fs::write(source.join(format!("moteur/{i:04}.bin")), b).unwrap();
        }
        let moi = std::env::current_exe().unwrap();
        colis::emballe(&moi, &source, version, 1, vers).unwrap()
    };
    let traces = Traces::essai(&d);
    let installeur: PathBuf = d.join("essai.exe");
    if let Some(v) = apres("--deja") {
        let c = paquet(&v, &installeur);
        let demande = travail::Demande {
            installeur: &installeur,
            colis: &c,
            dossier: &dossier,
            bureau: true,
            traces: &traces,
        };
        travail::pose(&demande, &Default::default(), &|_, _| ()).unwrap();
    }
    let c = paquet("0.5.0", &installeur);
    mots::en_anglais(dit("--anglais"));
    let etape = |m: &str| {
        let (x, y) = m.trim_end_matches('!').split_once(',')?;
        Some(Etape {
            a: [x.parse().ok()?, y.parse().ok()?],
            clic: m.ends_with('!'),
            droit: false,
            ecrit: String::new(),
        })
    };
    let fini = page::ouvre(page::Ouverture {
        installeur,
        colis: Some(c),
        traces,
        dossier: Some(dossier),
        retirer: dit("--retirer"),
        essai: apres("--essai").map(|e| Essai {
            dossier: e.into(),
            attend: 0.0,
            etapes: apres("--pas")
                .unwrap_or_default()
                .split_whitespace()
                .filter_map(etape)
                .collect(),
        }),
        clair: Some(dit("--clair")),
        anime: dit("--anime"),
    });
    if let Err(e) = fini {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
#[cfg(not(windows))]
fn main() {}
