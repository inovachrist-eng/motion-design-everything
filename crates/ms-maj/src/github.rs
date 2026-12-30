//! What GitHub says about the last release, and its files. No key and no account: the repository is public.

use crate::prepare::Source;
use serde::Deserialize;
use std::io::{self, Read};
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

pub fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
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

/// Asks once, follows GitHub's own addresses only.
fn demande(
    agent: &ureq::Agent,
    lien: &str,
    plage: Option<(u64, u64)>,
) -> Result<ureq::http::Response<ureq::Body>, String> {
    let mut lien = lien.to_owned();
    for _ in 0..5 {
        if !de_github(&lien) {
            return Err(format!("adresse refusée : {lien}"));
        }
        let mut r = agent.get(&lien);
        if let Some((a, b)) = plage {
            r = r.header("Range", format!("bytes={a}-{}", b - 1));
        }
        let rep = r
            .call()
            .map_err(|e| format!("GitHub ne répond pas : {e}"))?;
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
            return Err(format!("GitHub répond {}", rep.status().as_u16()));
        }
        return Ok(rep);
    }
    Err("trop de renvois".into())
}

pub fn derniere(agent: &ureq::Agent) -> Result<Release, String> {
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

/// A small file of the release: the list, or its signature.
pub fn petit(agent: &ureq::Agent, lien: &str) -> Result<Vec<u8>, String> {
    let mut rep = demande(agent, lien, None)?;
    rep.body_mut()
        .with_config()
        .limit(16 << 20)
        .read_to_vec()
        .map_err(|e| format!("téléchargement coupé : {e}"))
}

/// The pack of a release, read in parts.
pub struct Paquet {
    pub agent: ureq::Agent,
    pub lien: String,
}
impl Source for Paquet {
    fn ouvre(&mut self, debut: u64, fin: u64) -> io::Result<Box<dyn Read + '_>> {
        let rep = demande(&self.agent, &self.lien, Some((debut, fin))).map_err(io::Error::other)?;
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
}
