//! What Motion Studio does after the AI, without being asked: checks the film, gives back what is wrong, then shows it
//! real pictures, of the film and of the finished video, so that it judges what it sees and not what it wrote.

use crate::style::l;
use ms_agents::capacites::Auto;
use ms_films::library::written;
use ms_films::source::Script;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::SystemTime;

/// Corrections asked in a row before the person is left to judge.
const RONDES: u8 = 2;
/// Looks at the film, then at the video, for one request: the second one judges the correction.
const REGARDS: u8 = 2;
/// Maximum characters returned by `fautes()` to avoid flooding the AI context.
const FAUTES_MAX: usize = 2_400;
/// Maximum distinct locations printed per deduplicated fault group.
const LIEUX_MAX: usize = 8;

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
    /// Normalized signature of the last fault sent back for auto-correction, to break stuck loops.
    derniere_faute: Option<String>,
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

/// Normalized signature of a fault report so repeated identical faults stop auto-retries early.
fn signature_faute(faute: &str) -> String {
    faute
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Truncate formatted fault lines cleanly to at most `max` characters, appending a concise note.
fn borne_fautes(lignes: &[String], max: usize) -> String {
    let tout = lignes.join("\n");
    if tout.chars().count() <= max {
        return tout;
    }
    let mut out = String::new();
    let mut pris = 0usize;
    for (idx, ligne) in lignes.iter().enumerate() {
        let reste = lignes.len() - idx;
        let note = if pris == 0 && reste == 1 {
            "\n… [tronqué]".to_owned()
        } else {
            format!("\n… [+{reste} erreur(s) tronquée(s)]")
        };
        let sep = if out.is_empty() { "" } else { "\n" };
        let avec_ligne = out.chars().count() + sep.chars().count() + ligne.chars().count();
        let note_apres = lignes.len().saturating_sub(idx + 1);
        let note_suiv = if note_apres > 0 {
            format!("\n… [+{note_apres} erreur(s) tronquée(s)]")
                .chars()
                .count()
        } else {
            0
        };
        if avec_ligne + note_suiv <= max {
            out.push_str(sep);
            out.push_str(ligne);
            pris += 1;
        } else {
            if pris == 0 {
                let budget = max.saturating_sub(note.chars().count());
                out = ligne.chars().take(budget).collect();
            }
            out.push_str(&note);
            return out;
        }
    }
    out
}

/// The faults of a film, out of the report of the engine, each at its line of film.mdsl.
/// Identical error+suggestion pairs are deduplicated with `(xN)` and capped to `FAUTES_MAX` chars.
/// Warnings are left to the person.
fn fautes(rapport: &str, film: &Script) -> Option<String> {
    let v: Value =
        serde_json::from_str(rapport.get(rapport.find('{')?..=rapport.rfind('}')?)?).ok()?;
    let mut groupes: Vec<(String, String, usize, Vec<String>)> = Vec::new();
    let mut index: HashMap<(String, String), usize> = HashMap::new();
    for i in v["issues"].as_array()?.iter() {
        if i["severity"] != "error" {
            continue;
        }
        let mot = |c: &str| i[c].as_str().unwrap_or_default().trim();
        let msg = mot("message").to_owned();
        let sug = mot("suggestion").to_owned();
        let ou = i["jsonPath"].as_str().unwrap_or_default();
        let ou = film.line_of(ou).unwrap_or(ou).trim().to_owned();
        let cle = (msg.clone(), sug.clone());
        if let Some(&pos) = index.get(&cle) {
            let g = &mut groupes[pos];
            g.2 += 1;
            if !ou.is_empty() && !g.3.contains(&ou) {
                g.3.push(ou);
            }
        } else {
            let pos = groupes.len();
            let lieux = if ou.is_empty() { vec![] } else { vec![ou] };
            groupes.push((msg, sug, 1, lieux));
            index.insert(cle, pos);
        }
    }
    if groupes.is_empty() {
        return None;
    }
    let lignes: Vec<String> = groupes
        .into_iter()
        .map(|(msg, sug, n, lieux)| {
            let detail = if sug.is_empty() {
                msg
            } else {
                format!("{msg} {sug}")
            };
            let ou = if lieux.len() > LIEUX_MAX {
                format!(
                    "{} (+{} autres)",
                    lieux[..LIEUX_MAX].join(", "),
                    lieux.len() - LIEUX_MAX
                )
            } else {
                lieux.join(", ")
            };
            match (ou.is_empty(), n > 1) {
                (true, true) => format!("- (x{n}) : {detail}"),
                (true, false) => format!("- : {detail}"),
                (false, true) => format!("- {ou} (x{n}) : {detail}"),
                (false, false) => format!("- {ou} : {detail}"),
            }
        })
        .collect();
    Some(borne_fautes(&lignes, FAUTES_MAX))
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
        self.derniere_faute = None;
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
                    let sig = signature_faute(&f);
                    if self.derniere_faute.as_deref() == Some(sig.as_str()) {
                        return None;
                    }
                    self.derniere_faute = Some(sig);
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
                Ok(()) => {
                    self.derniere_faute = None;
                    if auto.relit && self.regards[0] < REGARDS && v.rendu.is_none() {
                        self.regards[0] += 1;
                        self.regard = Some((Cible::Film, montre(Cible::Film)));
                    }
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
                    let sig = signature_faute(&e);
                    if self.derniere_faute.as_deref() == Some(sig.as_str()) {
                        return None;
                    }
                    self.derniere_faute = Some(sig);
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
    fn duplicate_faults_are_deduplicated_with_count_and_locations() {
        let issues: Vec<Value> = (0..6)
            .map(|n| {
                serde_json::json!({
                    "severity": "error",
                    "message": "Durée trop courte.",
                    "suggestion": "Augmente la durée.",
                    "jsonPath": format!("$.scenes[{n}]")
                })
            })
            .chain(std::iter::once(serde_json::json!({
                "severity": "error",
                "message": "Police introuvable.",
                "suggestion": "Choisis Inter.",
                "jsonPath": "$.scenes[2]"
            })))
            .chain(std::iter::once(serde_json::json!({
                "severity": "warn",
                "message": "Avertissement ignoré.",
                "suggestion": "Rien.",
                "jsonPath": "$.scenes[0]"
            })))
            .collect();
        let rapport = serde_json::json!({"issues": issues}).to_string();
        let film = Script::of(
            "mde 5\nscene a 1s\nscene b 1s\nscene c 1s\nscene d 1s\nscene e 1s\nscene f 1s".into(),
            Path::new("film.mdsl"),
        );
        let dit = fautes(&rapport, &film).unwrap();
        let lignes: Vec<&str> = dit.lines().collect();
        assert_eq!(lignes.len(), 2, "{dit}");
        assert!(
            lignes[0].contains("(x6)")
                && lignes[0].contains("film.mdsl:2")
                && lignes[0].contains("film.mdsl:7")
                && lignes[0].ends_with("Durée trop courte. Augmente la durée."),
            "{}",
            lignes[0]
        );
        assert_eq!(
            lignes[1],
            "- film.mdsl:4:1 : Police introuvable. Choisis Inter."
        );
    }

    #[test]
    fn faults_output_is_capped_at_2400_chars() {
        let msg = "x".repeat(260);
        let issues: Vec<Value> = (0..20)
            .map(|n| {
                serde_json::json!({
                    "severity": "error",
                    "message": format!("Erreur {n}: {msg}"),
                    "suggestion": "Corrige.",
                    "jsonPath": format!("$.scenes[{n}]")
                })
            })
            .collect();
        let rapport = serde_json::json!({"issues": issues}).to_string();
        let film = Script::of("mde 5".into(), Path::new("film.mdsl"));
        let dit = fautes(&rapport, &film).unwrap();
        assert!(
            dit.chars().count() <= FAUTES_MAX,
            "got {} chars > {FAUTES_MAX}",
            dit.chars().count()
        );
        assert!(dit.contains("tronqué"), "{dit}");

        // Single huge issue must also respect the cap cleanly.
        let huge = serde_json::json!({
            "issues": [{
                "severity": "error",
                "message": "z".repeat(4_000),
                "suggestion": "Raccourcis.",
                "jsonPath": "$.scenes[0]"
            }]
        })
        .to_string();
        let dit_huge = fautes(&huge, &film).unwrap();
        assert!(
            dit_huge.chars().count() <= FAUTES_MAX,
            "got {} chars > {FAUTES_MAX}",
            dit_huge.chars().count()
        );
        assert!(dit_huge.contains("tronqué"), "{dit_huge}");
    }

    #[test]
    fn identical_fault_stops_retry_loop_early() {
        let (ctx, mut h) = (eframe::egui::Context::default(), Harnais::default());
        let dit = |h: &mut Harnais, r: Result<(), String>| {
            let (e, c) = channel();
            e.send(r).unwrap();
            h.controle = Some(c);
            h.suit(TOUT, &calme(), None, &ctx, &planche)
        };
        assert!(dit(&mut h, Err("  Durée  invalide\n".into())).is_some());
        // Exact same fault (ignoring whitespace/case) stops auto-retry immediately without a vision sheet.
        assert!(dit(&mut h, Err("durée invalide".into())).is_none());
        assert!(h.regard.is_none());
        // A different fault is still allowed for the second round.
        assert!(dit(&mut h, Err("autre erreur".into())).is_some());
        // demande() resets derniere_faute and rondes.
        h.demande();
        assert!(dit(&mut h, Err("autre erreur".into())).is_some());
        // Passing validation starts the film review and clears derniere_faute.
        let revue = dit(&mut h, Ok(())).expect("passing check should show the film");
        assert_eq!(revue.images, [PathBuf::from("p.jpg")]);
        assert!(dit(&mut h, Err("autre erreur".into())).is_some());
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
        assert_eq!(
            ["x", "y", "z"].map(|e| dit(&mut h, Err(e.to_owned())).is_some()),
            [true, true, false]
        );
        // The film, then its correction, are looked at as pictures; then the AI is left alone.
        let vues = [(); 3].map(|()| dit(&mut h, Ok(())).map_or(0, |s| s.images.len()));
        assert_eq!(vues, [1, 1, 0]);
        h.demande();
        assert!(dit(&mut h, Err("x".to_owned())).is_some());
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
