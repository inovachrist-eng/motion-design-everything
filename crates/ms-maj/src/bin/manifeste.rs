//! Makes the list and the pack of a package folder, for the release:
//! `manifeste <dossier du paquet> <windows-x64|linux-x64> <sortie sans extension> [--en-plus chemin=fichier]… [--niveau 1-19]`
//! Writes `<sortie>.json` (without its version: the release writes it, then signs) and `<sortie>.pack`.

use std::path::PathBuf;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [dossier, plateforme, sortie, reste @ ..] = &a[..] else {
        eprintln!("manifeste <dossier du paquet> <windows-x64|linux-x64> <sortie sans extension> [--en-plus chemin=fichier]… [--niveau 1-19]");
        std::process::exit(2);
    };
    let (mut en_plus, mut niveau) = (Vec::new(), 19);
    let mut r = reste.iter();
    while let Some(x) = r.next() {
        match (x.as_str(), r.next()) {
            ("--en-plus", Some(v)) => {
                let Some((chemin, fichier)) = v.split_once('=') else {
                    eprintln!("--en-plus chemin=fichier");
                    std::process::exit(2);
                };
                en_plus.push((chemin.to_owned(), PathBuf::from(fichier)));
            }
            ("--niveau", Some(v)) => niveau = v.parse().unwrap_or(19),
            _ => {
                eprintln!("option inconnue : {x}");
                std::process::exit(2);
            }
        }
    }
    let paquet = PathBuf::from(format!("{sortie}.pack"));
    match ms_maj::manifeste::fabrique(dossier.as_ref(), plateforme, &en_plus, niveau, &paquet) {
        Ok(m) => {
            let json = serde_json::to_string_pretty(&m).unwrap_or_default();
            if let Err(e) = std::fs::write(format!("{sortie}.json"), json + "\n") {
                eprintln!("manifeste : {e}");
                std::process::exit(1);
            }
            let poids: u64 = m.fichiers.iter().map(|f| f.taille).sum();
            println!(
                "{} : {} fichiers, {} Mo une fois installés, {} Mo dans le paquet.",
                paquet.display(),
                m.fichiers.len(),
                poids / 1_000_000,
                m.taille_paquet / 1_000_000
            );
        }
        Err(e) => {
            eprintln!("manifeste : {e}");
            std::process::exit(1);
        }
    }
}
