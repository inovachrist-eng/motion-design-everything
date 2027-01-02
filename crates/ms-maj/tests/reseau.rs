//! Asks the real GitHub. Not run by `cargo test`: `cargo test -p ms-maj --test reseau -- --ignored`.

use ms_maj::github::{self, Paquet};
use ms_maj::prepare::Source;
use std::io::Read;

/// The program trusts the system's roots by default. A machine whose network re-signs every site with a
/// certificate the system does not know names its own with `MDE_CERTIFICATS=<bundle.pem>`.
fn agent() -> ureq::Agent {
    let Some(f) = std::env::var_os("MDE_CERTIFICATS") else {
        return github::agent();
    };
    let pem = std::fs::read(f).unwrap();
    let certs: Vec<_> = ureq::tls::parse_pem(&pem)
        .filter_map(|p| match p {
            Ok(ureq::tls::PemItem::Certificate(c)) => Some(c),
            _ => None,
        })
        .collect();
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::new_with_certs(&certs))
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .user_agent("MotionStudio/essai")
        .max_redirects(0)
        .max_redirects_will_error(false)
        .build()
        .into()
}

#[test]
#[ignore = "needs the network"]
fn the_last_release_is_read_and_a_part_of_its_file_comes_alone() {
    let r = github::derniere(&agent()).unwrap();
    assert!(ms_maj::version::lis(&r.version).is_some(), "{}", r.version);
    let gros = r.fichiers.iter().max_by_key(|j| j.taille).unwrap();
    let mut p = Paquet {
        agent: agent(),
        lien: gros.lien.clone(),
        base_autorisee: None,
    };
    let lis = |p: &mut Paquet, a: u64, b: u64| {
        let mut v = Vec::new();
        p.ouvre(a, b).unwrap().read_to_end(&mut v).unwrap();
        v
    };
    let court = lis(&mut p, 1000, 1100);
    let long = lis(&mut p, 900, 1300);
    assert_eq!(court.len(), 100);
    assert_eq!(long.len(), 400);
    assert_eq!(&long[100..200], &court[..]);
}

#[test]
#[ignore = "needs the network"]
fn the_page_of_the_last_release_gives_the_same_version_as_the_api() {
    let a = agent();
    let api = github::derniere_par_api(&a).unwrap();
    let page = github::derniere_par_page(&a).unwrap();
    assert_eq!(api.version, page.version);
    // The addresses built from the page lead to the files the API lists.
    let nom = format!("MotionStudio-{}.json", ms_maj::manifeste::plateforme());
    let liste = github::petit(&a, &page.joint(&nom).unwrap().lien).unwrap();
    assert_eq!(
        liste.len() as u64,
        api.joint(&nom).unwrap().taille,
        "{}",
        page.joint(&nom).unwrap().lien
    );
}
