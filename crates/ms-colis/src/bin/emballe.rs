//! Makes the one file a person downloads: `emballe <MotionStudio-Installer.exe> <package folder> <version> <result.exe> [level]`

#[cfg(not(windows))]
fn main() {
    eprintln!("L'installeur se fabrique sous Windows.");
    std::process::exit(2);
}

#[cfg(windows)]
fn main() {
    use std::path::Path;

    let a: Vec<String> = std::env::args().skip(1).collect();
    let [outil, dossier, version, vers, reste @ ..] = &a[..] else {
        eprintln!(
            "emballe <installeur.exe> <dossier du paquet> <version> <résultat.exe> [niveau 1 à 19]"
        );
        std::process::exit(2);
    };
    let niveau = reste.first().and_then(|n| n.parse().ok()).unwrap_or(19);
    let vers = Path::new(vers);
    match ms_colis::colis::emballe(Path::new(outil), Path::new(dossier), version, niveau, vers) {
        Ok(c) => println!(
            "{} : {} fichiers, {} Mo une fois installé, {} Mo à télécharger.",
            vers.display(),
            c.fichiers,
            c.poids / 1_000_000,
            std::fs::metadata(vers).map_or(0, |m| m.len()) / 1_000_000
        ),
        Err(e) => {
            eprintln!("emballe : {e}");
            std::process::exit(1);
        }
    }
}
