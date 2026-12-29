//! What Motion Studio does after the AI, without being asked: checks the film, gives back what is wrong, then shows it
//! real pictures, of the film and of the finished video, so that it judges what it sees and not what it wrote.

use crate::style::l;
use ms_agents::capacites::Auto;
use ms_films::library::written;
use ms_films::source::Script;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::SystemTime;

/// Corrections asked in a row before the person is left to judge.
const RONDES: u8 = 2;
/// Looks at the film, then at the video, for one request: the second one judges the correction.
const REGARDS: u8 = 2;

/// What the AI is made to look at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cible {
    Film,
    Video,
}
type Planche = Result<PathBuf, String>;
/// What to ask the AI: what the person reads, what the AI is told with it, and what it is shown.
#[derive(Debug, PartialEq)]
pub struct Suite {
    pub mots: String,
    pub detail: String,
    pub images: Vec<PathBuf>,
}

#[derive(Default)]
pub struct Harnais {
    occupait: bool,
    /// The film as it was before the AI worked.
    avant: Option<SystemTime>,
    rondes: u8,
    regards: [u8; 2],
    regard: Option<(Cible, Receiver<Planche>)>,
    /// The person has asked this AI for something: a video they make alone costs them nothing.
    demandee: bool,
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
    /// The last video of this film that was finished.
    pub faite: Option<&'a str>,
}

/// The faults of a film, out of the report of the engine, each at its line of film.mdsl. Warnings are left to the person.
fn fautes(rapport: &str, film: &Script) -> Option<String> {
    let v: Value =
        serde_json::from_str(rapport.get(rapport.find('{')?..=rapport.rfind('}')?)?).ok()?;
    let l: Vec<String> = v["issues"]
        .as_array()?
        .iter()
        .filter(|i| i["severity"] == "error")
        .take(12)
        .map(|i| {
            let mot = |c: &str| i[c].as_str().unwrap_or_default();
            let ou = mot("jsonPath");
            let ou = film.line_of(ou).unwrap_or(ou);
            format!("- {ou} : {} {}", mot("message"), mot("suggestion"))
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
        let lu = Script::open(&film).and_then(|s| Ok((s.make(&film)?, s)));
        let (fait, lu) = match lu {
            Ok(l) => l,
            Err(dit) => {
                let _ = envoi.send(Err(dit));
                return ctx.request_repaint();
            }
        };
        let mut c = Command::new(node);
        c.args(["--experimental-strip-types", "--no-warnings"])
            .arg(script)
            .arg("--spec")
            .arg(fait)
            .stdin(Stdio::null());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
        // A check that cannot run says nothing: the film may be right.
        let r = c.output().ok().filter(|o| !o.status.success());
        let r = r.and_then(|o| fautes(&String::from_utf8_lossy(&o.stdout), &lu));
        let _ = envoi.send(r.map_or(Ok(()), Err));
        ctx.request_repaint();
    });
    recu
}

impl Harnais {
    /// The person asks for something: everything is allowed again.
    pub fn demande(&mut self) {
        (self.rondes, self.regards, self.tenu) = (0, [0; 2], false);
        (self.controle, self.regard, self.demandee) = (None, None, true);
    }
    pub fn arrete(&mut self) {
        self.tenu = true;
        (self.controle, self.regard) = (None, None);
    }
    /// A check is on its way: the AI may have to work again.
    pub fn controle(&self) -> bool {
        self.controle.is_some() || self.regard.is_some()
    }
    /// What it does now, for the person who waits.
    pub fn fait(&self) -> Option<&'static str> {
        match (&self.controle, &self.regard) {
            (Some(_), _) => Some(l("Contrôle le film", "Checks the film")),
            (_, Some((Cible::Film, _))) => Some(l(
                "Dessine chaque plan pour le faire regarder",
                "Draws each scene to have it looked at",
            )),
            (_, Some((Cible::Video, _))) => Some(l(
                "Prend des images de la vidéo finie",
                "Takes pictures of the finished video",
            )),
            _ => None,
        }
    }

    /// What to ask the AI now. `montre` starts a drawing, and never waits for it.
    pub fn suit(
        &mut self,
        auto: Auto,
        v: &Vu,
        outils: Option<(&Path, &Path)>,
        ctx: &eframe::egui::Context,
        montre: &dyn Fn(Cible) -> Receiver<Planche>,
    ) -> Option<Suite> {
        let suite = |mots: &str, detail: String, images| {
            Some(Suite {
                mots: mots.into(),
                detail,
                images,
            })
        };
        if v.occupe {
            if !self.occupait {
                (self.occupait, self.avant) = (true, written(v.film));
            }
            return None;
        }
        if std::mem::take(&mut self.occupait)
            && auto.controle | auto.relit
            && !self.tenu
            && !v.bloque
            && written(v.film) != self.avant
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
                    return suite(
                        l(
                            "Contrôle automatique : corrige ce que le moteur refuse",
                            "Automatic check: fix what the engine refuses",
                        ),
                        format!(
                            "Le moteur refuse le film tel qu'il est. Corrige seulement ceci :\n{f}"
                        ),
                        vec![],
                    );
                }
                // While a video is being made, the computer is busy: the finished video will be looked at instead.
                Ok(()) if auto.relit && self.regards[0] < REGARDS && v.rendu.is_none() => {
                    self.regards[0] += 1;
                    self.regard = Some((Cible::Film, montre(Cible::Film)));
                }
                _ => {}
            }
        }
        if let Some((quoi, r)) = self
            .regard
            .as_ref()
            .and_then(|(q, r)| Some((*q, r.try_recv().ok()?)))
        {
            self.regard = None;
            let encore = self.regards[quoi as usize] > 1;
            return match (r, quoi) {
                (Ok(planche), Cible::Film) => suite(
                    if encore {
                        l("Regarde la correction", "Look at the correction")
                    } else {
                        l("Regarde ton film, plan par plan", "Look at your film, scene by scene")
                    },
                    format!("{REGARDE} Chaque case porte le nom du plan et sa seconde. Corrige les vrais défauts en une fois. {RIEN}"),
                    vec![planche],
                ),
                (Ok(planche), Cible::Video) => suite(
                    l("Regarde la vidéo finie", "Look at the finished video"),
                    format!("{REGARDE} Ce sont douze moments de la vidéo finie, de la première à la dernière image. Si un vrai défaut se voit, corrige le film et relance la vidéo dans la même qualité. {RIEN}"),
                    vec![planche],
                ),
                (Err(e), Cible::Film) if auto.controle && self.rondes < RONDES => {
                    self.rondes += 1;
                    suite(
                        l("Les images du film ne se dessinent pas", "The pictures of the film cannot be drawn"),
                        format!("Le moteur n'a pas pu dessiner le film. Si la cause est dans le film, corrige-la. Sinon dis-le en une phrase. Il dit :\n{e}"),
                        vec![],
                    )
                }
                (Err(_), _) => None,
            };
        }
        if let Some(id) = v.rendu {
            if self.rendu.as_deref() != Some(id) {
                self.rendu = Some(id.into());
            }
        } else if let Some(id) = self.rendu.take() {
            // Only a video seen being made: one that failed long ago is an old story.
            if let Some((_, mots)) = v.rate.filter(|r| r.0 == id && auto.repare && !v.bloque) {
                return suite(
                    l(
                        "Vidéo ratée : corrige le film",
                        "The video failed: fix the film",
                    ),
                    format!(
                        "La vidéo n'a pas pu être faite. Corrige le film. Le moteur dit :\n{mots}"
                    ),
                    vec![],
                );
            }
            let a_voir = self.demandee && !self.tenu && !v.bloque && self.regards[1] < REGARDS;
            if v.faite == Some(id.as_str()) && auto.relit && a_voir {
                self.regards[1] += 1;
                self.regard = Some((Cible::Video, montre(Cible::Video)));
            }
        }
        None
    }
}

const REGARDE: &str = "Voici de vraies images, dessinées par le moteur. Regarde-les une par une avant de répondre, comme quelqu'un qui ne connaît pas le film : ce qui sort du cadre, se chevauche, se lit mal, reste vide, cache un visage, ou ne correspond pas à la demande.";
const RIEN: &str = "Si tout va bien, dis en une phrase ce que tu as vérifié. Si tu ne vois pas les images, dis-le, et ne juge pas.";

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
        let r = r#"avant {"issues": [{"severity": "warn", "message": "vieux"}, {"severity": "error", "message": "Faux.", "suggestion": "Change.", "jsonPath": "$.scenes[1]"}]}"#;
        let film = Script::of(
            "mde 5\nscene a 1s\nscene b 1s".into(),
            Path::new("film.mdsl"),
        );
        let dit = fautes(r, &film).unwrap();
        assert!(
            dit.starts_with("- film.mdsl:3") && dit.ends_with(" : Faux. Change."),
            "{dit}"
        );
        assert_eq!(fautes(r#"{"issues": [{"severity": "warn"}]}"#, &film), None);
        assert_eq!(fautes("rien", &film), None);
    }

    fn calme() -> Vu<'static> {
        Vu {
            film: Path::new("rien"),
            occupe: false,
            bloque: false,
            rendu: None,
            rate: None,
            faite: None,
        }
    }
    fn planche(_: Cible) -> Receiver<Planche> {
        let (e, r) = channel();
        e.send(Ok("p.jpg".into())).unwrap();
        r
    }

    #[test]
    fn it_corrects_twice_at_most_then_leaves_the_person() {
        let (ctx, mut h) = (eframe::egui::Context::default(), Harnais::default());
        let dit = |h: &mut Harnais, r: Result<(), String>| {
            let (e, c) = channel();
            e.send(r).unwrap();
            h.controle = Some(c);
            h.suit(TOUT, &calme(), None, &ctx, &planche)
        };
        let mal = || Err("x".to_owned());
        assert_eq!(
            [(); 3].map(|()| dit(&mut h, mal()).is_some()),
            [true, true, false]
        );
        // The film, then its correction, are looked at as pictures; then the AI is left alone.
        let vues = [(); 3].map(|()| dit(&mut h, Ok(())).map_or(0, |s| s.images.len()));
        assert_eq!(vues, [1, 1, 0]);
        h.demande();
        assert!(dit(&mut h, mal()).is_some());
    }

    #[test]
    fn a_video_that_fails_goes_to_the_ai_once_and_never_an_old_one() {
        let (ctx, mut h) = (eframe::egui::Context::default(), Harnais::default());
        let vu = |rendu, rate| Vu {
            rendu,
            rate,
            ..calme()
        };
        let mut suit = |v| h.suit(TOUT, &v, None, &ctx, &planche).is_some();
        let (vieux, neuf) = (Some(("a", "mots")), Some(("b", "mots")));
        assert!(!suit(vu(None, vieux)));
        assert!(!suit(vu(Some("b"), vieux)));
        assert!(suit(vu(None, neuf)));
        assert!(!suit(vu(None, neuf)));
    }

    #[test]
    fn a_finished_video_is_looked_at_when_the_ai_worked_on_it() {
        let ctx = eframe::egui::Context::default();
        let vu = |rendu, faite| Vu {
            rendu,
            faite,
            ..calme()
        };
        let fin = |h: &mut Harnais, auto| {
            h.suit(auto, &vu(Some("b"), Some("a")), None, &ctx, &planche);
            // The drawing starts, then its picture is given.
            h.suit(auto, &vu(None, Some("b")), None, &ctx, &planche)
                .or_else(|| h.suit(auto, &vu(None, Some("b")), None, &ctx, &planche))
        };
        let mut h = Harnais::default();
        assert_eq!(fin(&mut h, TOUT), None, "a video made alone");
        h.demande();
        let s = fin(&mut h, TOUT).unwrap();
        assert_eq!(s.images, [PathBuf::from("p.jpg")]);
        assert!(s.detail.contains("finie"));
        assert!(fin(&mut h, TOUT).is_some(), "its correction");
        assert_eq!(fin(&mut h, TOUT), None, "and no more");
        h.demande();
        let sans = Auto {
            relit: false,
            ..TOUT
        };
        assert_eq!(fin(&mut h, sans), None);
        h.arrete();
        assert_eq!(fin(&mut h, TOUT), None, "the person said stop");
    }
}
