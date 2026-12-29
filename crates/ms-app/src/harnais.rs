//! What Motion Studio does after the AI, without being asked: checks the film, gives back what is wrong, asks for a review.

use crate::style::l;
use ms_agents::capacites::Auto;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::SystemTime;

/// Corrections asked in a row before the person is left to judge.
const RONDES: u8 = 2;

#[derive(Default)]
pub struct Harnais {
    occupait: bool,
    /// The film as it was before the AI worked.
    avant: Option<SystemTime>,
    rondes: u8,
    relu: bool,
    /// The person stopped the AI: nothing starts again by itself.
    tenu: bool,
    controle: Option<Receiver<Result<(), String>>>,
    /// The video being made for the open film.
    rendu: Option<String>,
}
/// What is going on, for one picture of the window.
pub struct Vu<'a> {
    pub film: &'a Path,
    pub occupe: bool,
    /// The last answer ended by a fault, or waits for the person.
    pub bloque: bool,
    pub rendu: Option<&'a str>,
    pub rate: Option<(&'a str, &'a str)>,
}

fn ecrit(f: &Path) -> Option<SystemTime> {
    f.metadata().and_then(|m| m.modified()).ok()
}

/// The faults of a film, out of the report of the engine. Warnings are left to the person.
fn fautes(rapport: &str) -> Option<String> {
    let v: Value =
        serde_json::from_str(rapport.get(rapport.find('{')?..=rapport.rfind('}')?)?).ok()?;
    let l: Vec<String> = v["issues"]
        .as_array()?
        .iter()
        .filter(|i| i["severity"] == "error")
        .take(12)
        .map(|i| {
            let mot = |c: &str| i[c].as_str().unwrap_or_default();
            format!(
                "- {} {} ({})",
                mot("message"),
                mot("suggestion"),
                mot("jsonPath")
            )
        })
        .collect();
    (!l.is_empty()).then(|| l.join("\n"))
}

/// The same check as before a render: about a second.
fn controle(
    node: PathBuf,
    script: PathBuf,
    film: PathBuf,
    ctx: eframe::egui::Context,
) -> Receiver<Result<(), String>> {
    let (envoi, recu) = channel();
    std::thread::spawn(move || {
        let mut c = Command::new(node);
        c.args(["--experimental-strip-types", "--no-warnings"])
            .arg(script)
            .arg("--spec")
            .arg(film)
            .stdin(Stdio::null());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
        // A check that cannot run says nothing: the film may be right.
        let r = c.output().ok().filter(|o| !o.status.success());
        let r = r.and_then(|o| fautes(&String::from_utf8_lossy(&o.stdout)));
        let _ = envoi.send(r.map_or(Ok(()), Err));
        ctx.request_repaint();
    });
    recu
}

impl Harnais {
    /// The person asks for something: everything is allowed again.
    pub fn demande(&mut self) {
        (self.rondes, self.relu, self.tenu) = (0, false, false);
        self.controle = None;
    }
    pub fn arrete(&mut self) {
        self.tenu = true;
        self.controle = None;
    }
    /// A check is on its way: the AI may have to work again.
    pub fn controle(&self) -> bool {
        self.controle.is_some()
    }

    /// What to ask the AI now: what the person reads, and what the AI is told with it.
    pub fn suit(
        &mut self,
        auto: Auto,
        v: &Vu,
        outils: Option<(&Path, &Path)>,
        ctx: &eframe::egui::Context,
    ) -> Option<(String, String)> {
        if v.occupe {
            if !self.occupait {
                (self.occupait, self.avant) = (true, ecrit(v.film));
            }
            return None;
        }
        if std::mem::take(&mut self.occupait)
            && auto.controle | auto.relit
            && !self.tenu
            && !v.bloque
            && ecrit(v.film) != self.avant
        {
            self.controle = outils.map(|(node, moteur)| {
                controle(
                    node.into(),
                    moteur.join("scripts/validate-mde.mjs"),
                    v.film.into(),
                    ctx.clone(),
                )
            });
        }
        if let Some(r) = self.controle.as_ref().and_then(|c| c.try_recv().ok()) {
            self.controle = None;
            match r {
                Err(f) if auto.controle && self.rondes < RONDES => {
                    self.rondes += 1;
                    return Some((
                        l(
                            "Contrôle automatique : corrige ce que le moteur refuse",
                            "Automatic check: fix what the engine refuses",
                        )
                        .into(),
                        format!(
                            "Le moteur refuse le film tel qu'il est. Corrige seulement ceci :\n{f}"
                        ),
                    ));
                }
                Ok(()) if auto.relit && !self.relu => {
                    self.relu = true;
                    return Some((
                        l("Relecture automatique du film", "Automatic review of the film").into(),
                        "Relis le film entier avec un œil neuf, par le spécialiste de la relecture si tu en as un. Corrige seulement les vrais défauts. S'il n'y en a pas, dis-le en une phrase.".into(),
                    ));
                }
                _ => {}
            }
        }
        if let Some(id) = v.rendu {
            if self.rendu.as_deref() != Some(id) {
                self.rendu = Some(id.into());
            }
        } else if let Some(id) = self.rendu.take() {
            // Only a video seen being made: one that failed long ago is an old story.
            if let Some((_, mots)) = v.rate.filter(|r| r.0 == id && auto.repare && !v.bloque) {
                return Some((
                    l(
                        "Vidéo ratée : corrige le film",
                        "The video failed: fix the film",
                    )
                    .into(),
                    format!(
                        "La vidéo n'a pas pu être faite. Corrige le film. Le moteur dit :\n{mots}"
                    ),
                ));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOUT: Auto = Auto {
        controle: true,
        repare: true,
        relit: true,
    };

    #[test]
    fn only_real_faults_go_back_to_the_ai() {
        let r = r#"avant {"issues": [{"severity": "warn", "message": "vieux"}, {"severity": "error", "message": "Faux.", "suggestion": "Change.", "jsonPath": "$.a"}]}"#;
        assert_eq!(fautes(r).unwrap(), "- Faux. Change. ($.a)");
        assert_eq!(fautes(r#"{"issues": [{"severity": "warn"}]}"#), None);
        assert_eq!(fautes("rien"), None);
    }

    #[test]
    fn it_corrects_twice_at_most_then_leaves_the_person() {
        let (ctx, mut h) = (eframe::egui::Context::default(), Harnais::default());
        let vu = Vu {
            film: Path::new("rien"),
            occupe: false,
            bloque: false,
            rendu: None,
            rate: None,
        };
        let dit = |h: &mut Harnais, r: Result<(), String>| {
            let (e, c) = channel();
            e.send(r).unwrap();
            h.controle = Some(c);
            h.suit(TOUT, &vu, None, &ctx).is_some()
        };
        let mal = || Err("x".to_owned());
        assert_eq!(
            [dit(&mut h, mal()), dit(&mut h, mal()), dit(&mut h, mal())],
            [true, true, false]
        );
        assert_eq!(
            [dit(&mut h, Ok(())), dit(&mut h, Ok(()))],
            [true, false],
            "one review"
        );
        h.demande();
        assert!(dit(&mut h, mal()));
    }

    #[test]
    fn a_video_that_fails_goes_to_the_ai_once_and_never_an_old_one() {
        let (ctx, mut h) = (eframe::egui::Context::default(), Harnais::default());
        let vu = |rendu, rate| Vu {
            film: Path::new("rien"),
            occupe: false,
            bloque: false,
            rendu,
            rate,
        };
        let vieux = Some(("a", "mots"));
        assert!(h.suit(TOUT, &vu(None, vieux), None, &ctx).is_none());
        assert!(h.suit(TOUT, &vu(Some("b"), vieux), None, &ctx).is_none());
        let neuf = Some(("b", "mots"));
        assert!(h.suit(TOUT, &vu(None, neuf), None, &ctx).is_some());
        assert!(h.suit(TOUT, &vu(None, neuf), None, &ctx).is_none());
    }
}
