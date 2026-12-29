//! Les films du dépôt : chacun se relit en texte MDE et redonne exactement le même film.json.

use std::path::{Path, PathBuf};

use ms_mde_lang::{compile_file, decompile, parse_json};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn films(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if p.is_dir() {
            if name != "node_modules" && name != "target" {
                films(&p, out);
            }
        } else if name == "film.json" || name == "projet.json" || name.ends_with(".mde.json") {
            out.push(p);
        }
    }
}

#[test]
fn every_film_of_the_repository_comes_back_identical() {
    let root = repo();
    let mut all = vec![];
    for d in [
        "examples",
        ".agents/skills/mde/exemples",
        "benchmarks/inputs",
        "benchmark/analysis",
    ] {
        films(&root.join(d), &mut all);
    }
    assert!(
        all.len() >= 10,
        "les films du dépôt n'ont pas été trouvés : {}",
        all.len()
    );
    for f in &all {
        let text = std::fs::read_to_string(f).unwrap();
        let film = parse_json(&text).unwrap_or_else(|d| {
            panic!("{} : {:?}", f.display(), d.first().map(|d| d.render(None)))
        });
        let mde = decompile(&film);
        let back = parse_json(&mde).unwrap_or_else(|d| {
            panic!(
                "{} : le texte produit ne se relit pas : {}\n{mde}",
                f.display(),
                d.first().map(|d| d.render(Some(&mde))).unwrap_or_default()
            )
        });
        assert!(
            back.same(&film),
            "{} : {}",
            f.display(),
            film.first_difference(&back, "").unwrap_or_default()
        );
        // Relire le texte produit doit redonner le même texte : la forme est stable.
        assert_eq!(decompile(&back), mde, "{}", f.display());
    }
}

#[test]
fn nexora_rewritten_gives_the_same_film() {
    let root = repo();
    let reference =
        std::fs::read_to_string(root.join("benchmark/analysis/nexora-scene-hdr/film.json"))
            .unwrap();
    let reference = parse_json(&reference).unwrap();
    let out = compile_file(&root.join("crates/ms-mde-lang/tests/films/nexora.mdsl")).unwrap();
    assert!(
        out.ok(),
        "{:?}",
        out.diags.iter().map(|d| d.render(None)).collect::<Vec<_>>()
    );
    assert!(
        out.diags.is_empty(),
        "{:?}",
        out.diags.iter().map(|d| d.render(None)).collect::<Vec<_>>()
    );
    assert!(
        out.value.same(&reference),
        "{}",
        reference
            .first_difference(&out.value, "")
            .unwrap_or_default()
    );
}
