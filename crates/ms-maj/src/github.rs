//! What GitHub says about the last release, and its files. No key and no account: the repository is public.
//!
//! The content is protected by the owner's Ed25519 signature over the list and by the SHA-256 of each file, not by
//! TLS. So the certificates of the system are trusted, as a browser does: an antivirus or the network of a school
//! that re-signs HTTPS (Kaspersky, ESET, Avast, a proxy) must not stop the update. Until 0.7.6 only Mozilla's roots
//! were accepted, and behind such a network every check failed in silence.

use crate::prepare::Source;
use serde::Deserialize;
use std::io::{self, Read};
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The notes of the release, as written on GitHub.
    pub notes: String,
    /// Its page, for the person who prefers to look first.
    pub page: String,
    pub fichiers: Vec<Joint>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Joint {
    #[serde(rename = "name")]
    pub nom: String,
    #[serde(rename = "browser_download_url")]
    pub lien: String,
    #[serde(rename = "size")]
    pub taille: u64,
}
impl Release {
    pub fn joint(&self, nom: &str) -> Option<&Joint> {
        self.fichiers.iter().find(|j| j.nom == nom)
    }
}

#[derive(Deserialize)]
struct Brute {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Joint>,
}

/// Reads the answer of `releases/latest`. A draft or a test release is not offered.
pub fn lis_release(json: &str) -> Result<Release, String> {
    let b: Brute =
        serde_json::from_str(json).map_err(|e| format!("réponse de GitHub illisible : {e}"))?;
    if b.draft || b.prerelease {
        return Err("la dernière release n'est pas publiée".into());
    }
    Ok(Release {
        version: b.tag_name.trim_start_matches('v').to_owned(),
        notes: b
            .body
            .unwrap_or_default()
            .replace("\r\n", "\n")
            .trim()
            .to_owned(),
        page: b.html_url,
        fichiers: b.assets,
    })
}

/// Only addresses of GitHub are followed: a list that names another server is not read.
pub fn de_github(lien: &str) -> bool {
    let reste = lien.strip_prefix("https://").unwrap_or_default();
    let hote = reste.split(['/', '?', '#']).next().unwrap_or_default();
    hote == "github.com" || hote == "api.github.com" || hote.ends_with(".githubusercontent.com")
}

fn hote_https(lien: &str) -> Option<&str> {
    if lien.contains(char::is_whitespace) {
        return None;
    }
    let reste = lien.strip_prefix("https://")?;
    let hote = reste.split(['/', '?', '#']).next()?;
    (!hote.is_empty()).then_some(hote)
}

/// Checks that a download or redirect URL stays on GitHub (default) or on the configured HTTPS mirror host.
pub fn origine_autorisee(lien: &str, base_miroir: Option<&str>) -> bool {
    let Some(base) = base_miroir.map(str::trim).filter(|s| !s.is_empty()) else {
        return de_github(lien);
    };
    let (Some(hote_base), Some(hote_lien)) = (hote_https(base), hote_https(lien)) else {
        return false;
    };
    hote_lien == hote_base
}

/// The roots trusted: those of the system (the store of Windows, OpenSSL's on Linux), or, with
/// `MDE_CERTIFICATS=<bundle.pem>`, only the certificates of that file (a test, or a network the system ignores).
fn racines() -> ureq::tls::RootCerts {
    let Some(f) = std::env::var_os("MDE_CERTIFICATS").filter(|v| !v.is_empty()) else {
        return ureq::tls::RootCerts::PlatformVerifier;
    };
    let pem = match std::fs::read(&f) {
        Ok(pem) => pem,
        Err(e) => {
            eprintln!(
                "ms-maj: MDE_CERTIFICATS ({}) illisible ({e}), retour aux certificats du système",
                Path::new(&f).display()
            );
            return ureq::tls::RootCerts::PlatformVerifier;
        }
    };
    let certs: Vec<_> = ureq::tls::parse_pem(&pem)
        .filter_map(|p| match p {
            Ok(ureq::tls::PemItem::Certificate(c)) => Some(c),
            _ => None,
        })
        .collect();
    if certs.is_empty() {
        eprintln!(
            "ms-maj: MDE_CERTIFICATS ({}) ne contient aucun certificat PEM, retour aux certificats du système",
            Path::new(&f).display()
        );
        return ureq::tls::RootCerts::PlatformVerifier;
    }
    ureq::tls::RootCerts::new_with_certs(&certs)
}

pub fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(racines())
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .user_agent(format!("MotionStudio/{}", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(Duration::from_secs(8)))
        // A stalled transfer stops: a part of the pack never takes this long.
        .timeout_recv_body(Some(Duration::from_secs(60)))
        // Each address of GitHub is read by hand: the one it leads to is checked before it is followed.
        .max_redirects(0)
        .max_redirects_will_error(false)
        .build()
        .into()
}

/// Asks once, follows GitHub's own addresses (or the configured HTTPS mirror host) only.
fn demande_autorisee(
    agent: &ureq::Agent,
    lien: &str,
    plage: Option<(u64, u64)>,
    base_miroir: Option<&str>,
) -> Result<ureq::http::Response<ureq::Body>, String> {
    let mut lien = lien.to_owned();
    for _ in 0..5 {
        if !origine_autorisee(&lien, base_miroir) {
            return Err(format!("adresse refusée : {lien}"));
        }
        let mut r = agent.get(&lien);
        if let Some((a, b)) = plage {
            r = r.header("Range", format!("bytes={a}-{}", b - 1));
        }
        let rep = r.call().map_err(|e| en_clair(&e.to_string()))?;
        if rep.status().is_redirection() {
            lien = rep
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or("GitHub renvoie ailleurs sans dire où")?
                .to_owned();
            continue;
        }
        if !rep.status().is_success() {
            let entete = |n: &str| {
                rep.headers()
                    .get(n)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned)
            };
            return Err(refus_http(
                rep.status().as_u16(),
                entete("x-ratelimit-remaining").as_deref(),
                entete("x-ratelimit-reset").as_deref(),
            ));
        }
        return Ok(rep);
    }
    Err("trop de renvois".into())
}

/// Asks once, follows GitHub's own addresses only.
fn demande(
    agent: &ureq::Agent,
    lien: &str,
    plage: Option<(u64, u64)>,
) -> Result<ureq::http::Response<ureq::Body>, String> {
    demande_autorisee(agent, lien, plage, None)
}

/// Words for the person, from what the network said. Classified for logs by [`genre_erreur`].
pub fn en_clair(e: &str) -> String {
    let bas = e.to_ascii_lowercase();
    if bas.contains("certificate")
        || bas.contains("certificat")
        || bas.contains("self-signed")
        || bas.contains("untrusted")
        || bas.contains("revoked")
        || bas.contains("sec_e_")
    {
        format!(
            "certificat refusé : un antivirus ou le réseau remplace le certificat de GitHub et le système ne le reconnaît pas ({e})"
        )
    } else if bas.contains("dns") || bas.contains("resolve") || bas.contains("lookup") {
        format!("pas de réseau : l'adresse de GitHub est introuvable ({e})")
    } else if bas.contains("connection refused") {
        format!("pas de réseau : la connexion à GitHub a été refusée ({e})")
    } else if bas.contains("timed out") || bas.contains("timeout") {
        format!("réseau trop lent : GitHub n'a pas répondu à temps ({e})")
    } else {
        format!("GitHub ne répond pas ({e})")
    }
}

/// Short ASCII category of an error message from this module, for structured logs.
pub fn genre_erreur(msg: &str) -> &'static str {
    if msg.starts_with("certificat refusé") {
        "cert_refused"
    } else if msg.starts_with("limite de GitHub") {
        "rate_limited"
    } else if msg.starts_with("pas de réseau") && msg.contains("introuvable") {
        "dns"
    } else if msg.starts_with("réseau trop lent") {
        "timeout"
    } else if msg.starts_with("GitHub répond") {
        "http"
    } else if msg.starts_with("pas de réseau")
        || msg.starts_with("GitHub ne répond pas")
        || msg.starts_with("réponse de GitHub coupée")
        || msg.starts_with("téléchargement coupé")
    {
        "network"
    } else {
        "other"
    }
}

/// An answer that is not a success. `reste`, `reprise`: the `x-ratelimit-*` headers of the API.
pub fn refus_http(code: u16, reste: Option<&str>, reprise: Option<&str>) -> String {
    let limite = code == 429 || (code == 403 && reste.is_some_and(|r| r.trim() == "0"));
    if !limite {
        return format!("GitHub répond {code}");
    }
    match reprise.and_then(|r| r.trim().parse::<u64>().ok()) {
        Some(t) => {
            let (h, m) = ((t % 86_400) / 3600, (t % 3600) / 60);
            format!("limite de GitHub atteinte ({code}) : reprise vers {h:02}:{m:02} UTC")
        }
        None => format!("limite de GitHub atteinte ({code})"),
    }
}

/// Reads the answer of `releases/latest` or picks the highest release from `releases` for a channel.
pub fn lis_release_pour_canal(json: &str, canal: crate::reglage::Canal) -> Result<Release, String> {
    if canal == crate::reglage::Canal::Stable {
        return lis_release(json);
    }
    let liste: Vec<Brute> =
        serde_json::from_str(json).map_err(|e| format!("réponse de GitHub illisible : {e}"))?;
    let meilleure = liste
        .into_iter()
        .filter(|b| !b.draft)
        .filter_map(|b| {
            let v = b.tag_name.trim_start_matches('v').to_owned();
            let parsed = crate::version::lis(&v)?;
            Some((parsed, b, v))
        })
        .max_by(|(a, _, _), (b, _, _)| a.cmp(b))
        .ok_or("aucune release beta disponible")?;
    let (_, b, version) = meilleure;
    Ok(Release {
        version,
        notes: b
            .body
            .unwrap_or_default()
            .replace("\r\n", "\n")
            .trim()
            .to_owned(),
        page: b.html_url,
        fichiers: b.assets,
    })
}

/// Validates and builds a [`Release`] descriptor from an independent HTTPS mirror base URL
/// serving `MotionStudio-<os>.json`, `.json.sig`, and `.pack` (no GitHub account or API required).
/// Integrity remains strictly enforced by Ed25519 manifest signature + per-file SHA-256.
pub fn release_de_miroir(
    base_url: &str,
    version: &str,
    plateforme: &str,
) -> Result<Release, String> {
    let base = base_url.trim().trim_end_matches('/');
    if !base.starts_with("https://") {
        return Err(format!(
            "source de mise à jour refusée (https:// requis) : {base}"
        ));
    }
    let host = base
        .strip_prefix("https://")
        .unwrap_or_default()
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    if host.is_empty() || base.contains(char::is_whitespace) {
        return Err(format!("source de mise à jour invalide : {base}"));
    }
    let v = version.trim().trim_start_matches('v');
    if crate::version::lis(v).is_none() {
        return Err(format!("version de miroir invalide : {version}"));
    }
    let lien = |n: &str| format!("{base}/{n}");
    Ok(Release {
        version: v.to_owned(),
        notes: String::new(),
        page: base.to_owned(),
        fichiers: noms_pour(plateforme)
            .into_iter()
            .map(|nom| Joint {
                lien: lien(&nom),
                nom,
                taille: 0,
            })
            .collect(),
    })
}

/// The last release for the selected channel: `Stable` uses `releases/latest` (+ page fallback);
/// `Beta` queries `releases?per_page=10` and picks the highest non-draft release including prereleases.
pub fn derniere_pour_canal(
    agent: &ureq::Agent,
    canal: crate::reglage::Canal,
) -> Result<Release, String> {
    if canal == crate::reglage::Canal::Stable {
        return derniere(agent);
    }
    let lien = format!(
        "https://api.github.com/repos/{}/releases?per_page=10",
        crate::DEPOT
    );
    let rep = demande(agent, &lien, None)?;
    let texte = rep
        .into_body()
        .read_to_string()
        .map_err(|e| format!("réponse de GitHub coupée : {e}"))?;
    lis_release_pour_canal(&texte, canal)
}

/// The last release: the API first, then, when the API refuses or cannot be reached, the page of the last release
/// on github.com, which needs no API and counts apart from its limit of 60 questions an hour.
pub fn derniere(agent: &ureq::Agent) -> Result<Release, String> {
    match derniere_par_api(agent) {
        Ok(r) => Ok(r),
        // A certificate or a network that fails for the API fails for the page too: said once.
        Err(api) if !passe_par_la_page(&api) => Err(api),
        Err(api) => derniere_par_page(agent).map_err(|page| format!("{api} ; page : {page}")),
    }
}

/// The API refused or answered something unreadable: github.com itself may still answer.
pub fn passe_par_la_page(faute: &str) -> bool {
    !(faute.starts_with("certificat refusé")
        || faute.starts_with("pas de réseau")
        || faute.starts_with("réseau trop lent"))
}

/// The names of the files of a release that the update reads, for one system.
pub fn noms_pour(plateforme: &str) -> [String; 3] {
    let base = format!("MotionStudio-{plateforme}");
    [
        format!("{base}.json"),
        format!("{base}.json.sig"),
        format!("{base}.pack"),
    ]
}

/// `https://github.com/<depot>/releases/tag/v1.2.3` → `1.2.3`. Any other address or prerelease is refused.
pub fn version_de_page(lien: &str, depot: &str) -> Option<String> {
    let tag = lien
        .strip_prefix(&format!("https://github.com/{depot}/releases/tag/"))?
        .split(['?', '#'])
        .next()?;
    let v = tag.trim_start_matches('v');
    let parsed = crate::version::lis(v)?;
    if !parsed.pre.is_empty() {
        return None;
    }
    Some(v.to_owned())
}

/// What the page knows: the version, and the addresses of the files built from it. No notes, no sizes.
pub fn release_de_page(version: &str, depot: &str, plateforme: &str) -> Release {
    let lien = |n: &str| format!("https://github.com/{depot}/releases/download/v{version}/{n}");
    Release {
        version: version.to_owned(),
        notes: String::new(),
        page: format!("https://github.com/{depot}/releases/tag/v{version}"),
        fichiers: noms_pour(plateforme)
            .into_iter()
            .map(|nom| Joint {
                lien: lien(&nom),
                nom,
                taille: 0,
            })
            .collect(),
    }
}

pub fn derniere_par_page(agent: &ureq::Agent) -> Result<Release, String> {
    let lien = format!("https://github.com/{}/releases/latest", crate::DEPOT);
    let rep = agent
        .get(&lien)
        .call()
        .map_err(|e| en_clair(&e.to_string()))?;
    if !rep.status().is_redirection() {
        return Err(format!("GitHub répond {}", rep.status().as_u16()));
    }
    let vers = rep
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let version = version_de_page(vers, crate::DEPOT)
        .ok_or_else(|| format!("la page de la dernière release mène ailleurs : {vers}"))?;
    Ok(release_de_page(
        &version,
        crate::DEPOT,
        crate::manifeste::plateforme(),
    ))
}

pub fn derniere_par_api(agent: &ureq::Agent) -> Result<Release, String> {
    let lien = format!(
        "https://api.github.com/repos/{}/releases/latest",
        crate::DEPOT
    );
    let mut rep = demande(agent, &lien, None)?;
    let texte = rep
        .body_mut()
        .with_config()
        .limit(2 << 20)
        .read_to_string()
        .map_err(|e| format!("réponse de GitHub coupée : {e}"))?;
    lis_release(&texte)
}

/// Fetches the signed manifest and optional `.sig` from an independent HTTPS mirror.
/// Integrity remains strictly enforced by Ed25519 signature + per-file SHA-256 in `examine`.
pub fn derniere_de_miroir(
    agent: &ureq::Agent,
    base_url: &str,
    plateforme: &str,
) -> Result<(Release, Vec<u8>, Option<String>), String> {
    let base = base_url.trim().trim_end_matches('/');
    if hote_https(base).is_none() {
        return Err(format!(
            "source de mise à jour refusée (https:// requis) : {base}"
        ));
    }
    let [nom_json, nom_sig, _] = noms_pour(plateforme);
    let url_json = format!("{base}/{nom_json}");
    let octets = petit_depuis(agent, &url_json, Some(base))?;
    let manifeste = crate::manifeste::Manifeste::lis(&octets)
        .map_err(|e| format!("liste du miroir invalide : {e}"))?;
    let url_sig = format!("{base}/{nom_sig}");
    let signature = match petit_depuis(agent, &url_sig, Some(base)) {
        Ok(sig) => Some(String::from_utf8_lossy(&sig).into_owned()),
        Err(_) => None,
    };
    let release = release_de_miroir(base, &manifeste.version, plateforme)?;
    Ok((release, octets, signature))
}

/// A small file of the release: the list, or its signature.
pub fn petit_depuis(
    agent: &ureq::Agent,
    lien: &str,
    base_miroir: Option<&str>,
) -> Result<Vec<u8>, String> {
    let mut rep = demande_autorisee(agent, lien, None, base_miroir)?;
    rep.body_mut()
        .with_config()
        .limit(16 << 20)
        .read_to_vec()
        .map_err(|e| format!("téléchargement coupé : {e}"))
}

/// A small file of the release from GitHub.
pub fn petit(agent: &ureq::Agent, lien: &str) -> Result<Vec<u8>, String> {
    petit_depuis(agent, lien, None)
}

/// The pack of a release, read in parts.
pub struct Paquet {
    pub agent: ureq::Agent,
    pub lien: String,
    pub base_autorisee: Option<String>,
}
impl Source for Paquet {
    fn ouvre(&mut self, debut: u64, fin: u64) -> io::Result<Box<dyn Read + '_>> {
        let rep = demande_autorisee(
            &self.agent,
            &self.lien,
            Some((debut, fin)),
            self.base_autorisee.as_deref(),
        )
        .map_err(io::Error::other)?;
        let partiel = rep.status().as_u16() == 206;
        if partiel {
            let annonce = rep
                .headers()
                .get("content-range")
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default();
            if !annonce.starts_with(&format!("bytes {debut}-")) {
                return Err(io::Error::other(format!(
                    "GitHub envoie une autre partie : {annonce}"
                )));
            }
        }
        let mut lu = rep.into_body().into_reader();
        // A server that ignores the part asked sends the whole: what comes before is skipped.
        if !partiel {
            io::copy(&mut (&mut lu).take(debut), &mut io::sink())?;
        }
        Ok(Box::new(lu.take(fin - debut)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_of_github_is_read() {
        let r = lis_release(include_str!("../tests/essai/release.json")).unwrap();
        assert_eq!(r.version, "0.8.0");
        assert!(r.notes.starts_with("## Motion Studio 0.8.0"));
        assert_eq!(r.joint("MotionStudio-linux-x64.json").unwrap().taille, 760);
        let brouillon = include_str!("../tests/essai/release.json")
            .replace("\"draft\": false", "\"draft\": true");
        assert!(lis_release(&brouillon).is_err());
    }

    #[test]
    fn the_page_of_the_last_release_gives_the_version_and_the_files() {
        let d = "inovachrist-eng/motion-design-everything";
        assert_eq!(
            version_de_page(&format!("https://github.com/{d}/releases/tag/v0.7.6"), d).as_deref(),
            Some("0.7.6")
        );
        assert!(version_de_page(&format!("https://github.com/{d}/releases"), d).is_none());
        assert!(version_de_page("https://github.com/autre/depot/releases/tag/v9.0.0", d).is_none());
        assert!(
            version_de_page(&format!("https://github.com/{d}/releases/tag/nightly"), d).is_none()
        );
        assert!(version_de_page(
            &format!("https://github.com/{d}/releases/tag/v0.7.8-rc.1"),
            d
        )
        .is_none());
        assert!(version_de_page(
            &format!("https://github.com/{d}/releases/tag/v1.0.0-alpha.2"),
            d
        )
        .is_none());
        let r = release_de_page("0.7.6", d, "windows-x64");
        assert_eq!(r.version, "0.7.6");
        let l = r.joint("MotionStudio-windows-x64.json.sig").unwrap();
        assert_eq!(
            l.lien,
            format!(
                "https://github.com/{d}/releases/download/v0.7.6/MotionStudio-windows-x64.json.sig"
            )
        );
        assert!(r.fichiers.iter().all(|j| de_github(&j.lien)));
        assert!(r.joint("MotionStudio-windows-x64.pack").is_some());
    }

    #[test]
    fn failures_are_said_in_words_a_person_can_act_on() {
        let c = en_clair("native-tls: error:0A000086:SSL routines:tls_post_process_server_certificate:certificate verify failed (self-signed certificate in certificate chain)");
        assert!(c.starts_with("certificat refusé"), "{c}");
        assert!(
            en_clair("io: failed to lookup address information: dns error")
                .starts_with("pas de réseau")
        );
        assert!(en_clair("timeout: global").starts_with("réseau trop lent"));
        assert_eq!(refus_http(404, None, None), "GitHub répond 404");
        assert_eq!(
            refus_http(403, Some("12"), Some("1767225600")),
            "GitHub répond 403"
        );
        assert_eq!(
            refus_http(403, Some("0"), Some("1767229200")),
            "limite de GitHub atteinte (403) : reprise vers 01:00 UTC"
        );
        assert!(refus_http(429, None, None).starts_with("limite de GitHub atteinte"));
        assert!(passe_par_la_page(&refus_http(403, Some("0"), None)));
        assert!(passe_par_la_page("GitHub répond 502"));
        assert!(!passe_par_la_page(&c));

        // Windows SChannel certificate & connection errors.
        let schannel = en_clair("schannel: SEC_E_UNTRUSTED_ROOT (0x80090325)");
        assert!(schannel.starts_with("certificat refusé"), "{schannel}");
        assert_eq!(genre_erreur(&schannel), "cert_refused");
        assert_eq!(
            genre_erreur(&en_clair("schannel: certificate chain untrusted")),
            "cert_refused"
        );
        assert_eq!(
            genre_erreur(&en_clair("schannel: credential revoked")),
            "cert_refused"
        );
        let refused = en_clair("io: connection refused");
        assert!(refused.starts_with("pas de réseau"), "{refused}");
        assert_eq!(genre_erreur(&refused), "network");

        // All structured error categories.
        assert_eq!(genre_erreur(&c), "cert_refused");
        assert_eq!(genre_erreur(&refus_http(429, None, None)), "rate_limited");
        assert_eq!(genre_erreur(&en_clair("dns lookup failed")), "dns");
        assert_eq!(genre_erreur(&en_clair("timeout: global")), "timeout");
        assert_eq!(genre_erreur(&refus_http(404, None, None)), "http");
        assert_eq!(genre_erreur(&en_clair("unexpected eof")), "network");
        assert_eq!(genre_erreur("téléchargement coupé : eof"), "network");
        assert_eq!(
            genre_erreur("adresse refusée : https://example.org/a.pack"),
            "other"
        );
    }

    #[test]
    fn only_the_addresses_of_github_are_followed() {
        assert!(de_github("https://github.com/inovachrist-eng/motion-design-everything/releases/download/v0.8.0/a.pack"));
        assert!(de_github(
            "https://release-assets.githubusercontent.com/github-production-release-asset/1?x=y"
        ));
        assert!(de_github(
            "https://api.github.com/repos/a/b/releases/latest"
        ));
        assert!(!de_github("http://github.com/a"));
        assert!(!de_github("https://github.com.example.org/a"));
        assert!(!de_github("https://example.org/?github.com"));
        assert!(!de_github("https://evilgithubusercontent.com/a"));
    }

    #[test]
    fn beta_channel_picks_highest_non_draft_including_prerelease() {
        let json = r#"[
            {"tag_name":"v0.7.7","html_url":"https://github.com/a/b/releases/tag/v0.7.7","draft":false,"prerelease":false,"assets":[]},
            {"tag_name":"v0.8.0-beta.2","html_url":"https://github.com/a/b/releases/tag/v0.8.0-beta.2","draft":false,"prerelease":true,"assets":[]},
            {"tag_name":"v0.9.0-alpha.1","html_url":"https://github.com/a/b/releases/tag/v0.9.0-alpha.1","draft":true,"prerelease":true,"assets":[]}
        ]"#;
        let r = lis_release_pour_canal(json, crate::reglage::Canal::Beta).unwrap();
        assert_eq!(r.version, "0.8.0-beta.2");
    }

    #[test]
    fn non_github_mirror_requires_https_and_builds_signed_asset_urls() {
        assert!(release_de_miroir("http://mirror.example.com/ms", "0.7.8", "windows-x64").is_err());
        assert!(release_de_miroir("https://", "0.7.8", "windows-x64").is_err());
        assert!(
            release_de_miroir("https://mirror.example.com/ms", "not-a-ver", "windows-x64").is_err()
        );
        let r =
            release_de_miroir("https://mirror.example.com/ms/", "v0.7.8", "windows-x64").unwrap();
        assert_eq!(r.version, "0.7.8");
        assert_eq!(
            r.joint("MotionStudio-windows-x64.json").unwrap().lien,
            "https://mirror.example.com/ms/MotionStudio-windows-x64.json"
        );
        assert_eq!(
            r.joint("MotionStudio-windows-x64.json.sig").unwrap().lien,
            "https://mirror.example.com/ms/MotionStudio-windows-x64.json.sig"
        );
        assert_eq!(
            r.joint("MotionStudio-windows-x64.pack").unwrap().lien,
            "https://mirror.example.com/ms/MotionStudio-windows-x64.pack"
        );
    }

    #[test]
    fn origine_autorisee_pins_mirror_to_same_https_host() {
        let base = Some("https://mirror.example.com/ms/");
        assert!(origine_autorisee(
            "https://mirror.example.com/ms/MotionStudio-windows-x64.json",
            base
        ));
        assert!(origine_autorisee(
            "https://mirror.example.com/cdn/MotionStudio-windows-x64.pack",
            base
        ));
        assert!(!origine_autorisee(
            "http://mirror.example.com/ms/MotionStudio-windows-x64.json",
            base
        ));
        assert!(!origine_autorisee(
            "https://evil.example.com/ms/MotionStudio-windows-x64.json",
            base
        ));
        assert!(!origine_autorisee(
            "https://mirror.example.com/bad path",
            base
        ));
        assert!(origine_autorisee(
            "https://github.com/inovachrist-eng/motion-design-everything",
            None
        ));
        assert!(!origine_autorisee(
            "https://mirror.example.com/ms/MotionStudio-windows-x64.json",
            None
        ));
    }
}
