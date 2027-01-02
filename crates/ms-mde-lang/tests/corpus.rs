//! Les films du dépôt sont tous en .mdsl, et chacun se compile.

use std::path::{Path, PathBuf};

use ms_mde_lang::compile_file;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_dir() {
            out.push(p);
        } else if p
            .file_name()
            .is_some_and(|n| n != "node_modules" && n != "target")
        {
            files(&p, out);
        }
    }
}

#[test]
fn every_film_of_the_repository_is_written_in_mdsl_and_compiles() {
    let root = repo();
    let mut all = vec![];
    for d in [
        "examples",
        ".agents/skills/mde/exemples",
        "packages/artistique/exemples",
    ] {
        files(&root.join(d), &mut all);
    }
    let name = |p: &Path| p.file_name().unwrap().to_string_lossy().into_owned();
    // film.json est fabriqué ici par le programme quand un exemple est ouvert : git ne le garde pas.
    let old: Vec<_> = all
        .iter()
        .filter(|p| name(p).ends_with(".mde.json"))
        .collect();
    assert!(old.is_empty(), "des films en JSON : {old:?}");
    let films: Vec<_> = all
        .iter()
        .filter(|p| name(p).ends_with(".mdsl") && !name(p).ends_with(".promises.mdsl"))
        .collect();
    assert!(films.len() >= 14, "{} films trouvés", films.len());
    for f in films {
        let out = compile_file(f).unwrap();
        let said = |d: &[ms_mde_lang::Diag]| -> Vec<String> {
            d.iter()
                .filter(|d| d.is_error())
                .map(|d| d.render(None))
                .collect()
        };
        assert!(out.ok(), "{} : {:?}", f.display(), said(&out.diags));
        assert!(
            out.checks.iter().all(|d| !d.is_error()),
            "{} ne se rendrait pas : {:?}",
            f.display(),
            said(&out.checks)
        );
    }
}

#[test]
fn nexora_still_compiles_without_a_word() {
    let out = compile_file(&repo().join("crates/ms-mde-lang/tests/films/nexora.mdsl")).unwrap();
    let said: Vec<_> = out.diags.iter().map(|d| d.render(None)).collect();
    assert!(out.ok() && said.is_empty(), "{said:?}");
}
