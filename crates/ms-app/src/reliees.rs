//! What stands behind each AI on this computer, looked at apart so that the window never waits.

use eframe::egui::Context;
use ms_agents::ias::{Ia, Parle, Porte, TOUTES};
use ms_agents::{claude_connecte, cles, modeles, Avance};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Etat {
    pub programme: Option<PathBuf>,
    pub cle: bool,
    /// Its local service answers.
    pub ouvert: bool,
    /// Claude says whether the person is signed in; the others only say it once they are opened.
    pub connectee: Option<bool>,
}
impl Etat {
    pub fn prete(&self, ia: &Ia) -> bool {
        match ia.porte() {
            Porte::Compte => self.programme.is_some(),
            Porte::Ici => self.ouvert,
            Porte::Cle => self.cle,
        }
    }
}
pub type Modeles = Result<Vec<String>, String>;
enum Recu {
    Etats(Vec<Etat>),
    Vu,
    Modeles(&'static str, Modeles),
    Avance(&'static str, Avance),
    Entree(&'static Ia, Result<(), String>),
}
/// A sign-in on its way.
struct Entree {
    nom: &'static str,
    avance: Avance,
    stop: Arc<AtomicBool>,
}
pub struct Reliees {
    pub etats: Vec<Etat>,
    pub regarde: bool,
    /// The models each AI said it has, or why it did not say.
    pub modeles: Vec<(&'static str, Option<Modeles>)>,
    entrees: Vec<Entree>,
    /// Those the person signed in with since the window opened.
    connues: Vec<&'static str>,
    /// Sign-ins that ended, for the window to act on.
    pub finies: Vec<(&'static Ia, Result<(), String>)>,
    envoi: Sender<Recu>,
    recu: Receiver<Recu>,
}

fn ouvert(ia: &Ia) -> bool {
    let Parle::Service { base } = ia.parle else {
        return false;
    };
    let Some(a) = base
        .strip_prefix("http://")
        .and_then(|b| b.split('/').next()?.parse::<SocketAddr>().ok())
    else {
        return false;
    };
    TcpStream::connect_timeout(&a, Duration::from_millis(250)).is_ok()
}

impl Reliees {
    pub fn new(ctx: &Context) -> Self {
        let (envoi, recu) = channel();
        let mut r = Self {
            etats: vec![Etat::default(); TOUTES.len()],
            regarde: false,
            modeles: Vec::new(),
            entrees: Vec::new(),
            connues: Vec::new(),
            finies: Vec::new(),
            envoi,
            recu,
        };
        r.regarde(ctx);
        r
    }
    pub fn regarde(&mut self, ctx: &Context) {
        if std::mem::replace(&mut self.regarde, true) {
            return;
        }
        let (envoi, ctx) = (self.envoi.clone(), ctx.clone());
        std::thread::spawn(move || {
            let un = |i: &Ia| Etat {
                programme: i.trouve(),
                cle: i.porte() == Porte::Cle && cles::lis(i.nom).is_some(),
                ouvert: ouvert(i),
                connectee: None,
            };
            let mut etats: Vec<Etat> = TOUTES.iter().map(un).collect();
            let _ = envoi.send(Recu::Etats(etats.clone()));
            ctx.request_repaint();
            // Slower to answer: its program has to start.
            for (i, e) in TOUTES.iter().zip(&mut etats) {
                if let (Parle::Claude, Some(p)) = (i.parle, &e.programme) {
                    e.connectee = claude_connecte(p);
                }
            }
            let _ = envoi.send(Recu::Etats(etats));
            let _ = envoi.send(Recu::Vu);
            ctx.request_repaint();
        });
    }
    /// Asks an AI for its models. It is also how a key is tried.
    pub fn demande_modeles(&mut self, ctx: &Context, ia: &'static Ia) {
        self.modeles.retain(|m| m.0 != ia.nom);
        self.modeles.push((ia.nom, None));
        let (envoi, ctx) = (self.envoi.clone(), ctx.clone());
        std::thread::spawn(move || {
            let m = modeles(ia, cles::lis(ia.nom).as_deref());
            let _ = envoi.send(Recu::Modeles(ia.nom, m));
            ctx.request_repaint();
        });
    }
    /// Signs in to a brand, fetching its program first when it is missing. The window never waits.
    pub fn entre(&mut self, ctx: &Context, ia: &'static Ia) {
        if self.avance(ia.nom).is_some() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.entrees.push(Entree {
            nom: ia.nom,
            avance: Avance::Demarre,
            stop: stop.clone(),
        });
        let (envoi, ctx) = (self.envoi.clone(), ctx.clone());
        std::thread::spawn(move || {
            let fin = ms_agents::entre(ia, &stop, &|a| {
                let _ = envoi.send(Recu::Avance(ia.nom, a));
                ctx.request_repaint();
            });
            let _ = envoi.send(Recu::Entree(ia, fin));
            ctx.request_repaint();
        });
    }
    pub fn annule(&self, nom: &str) {
        for e in self.entrees.iter().filter(|e| e.nom == nom) {
            e.stop.store(true, Ordering::Relaxed);
        }
    }
    pub fn avance(&self, nom: &str) -> Option<Avance> {
        self.entrees.iter().find(|e| e.nom == nom).map(|e| e.avance)
    }
    pub fn modeles_de(&self, nom: &str) -> Option<&Option<Modeles>> {
        self.modeles.iter().find(|m| m.0 == nom).map(|m| &m.1)
    }
    pub fn recois(&mut self) {
        while let Ok(r) = self.recu.try_recv() {
            match r {
                Recu::Etats(e) => {
                    self.etats = e;
                    self.retient();
                }
                Recu::Avance(nom, a) => {
                    if let Some(e) = self.entrees.iter_mut().find(|e| e.nom == nom) {
                        e.avance = a;
                    }
                }
                Recu::Entree(ia, fin) => {
                    self.entrees.retain(|e| e.nom != ia.nom);
                    if fin.is_ok() {
                        self.connues.push(ia.nom);
                    }
                    if let Some(i) = TOUTES.iter().position(|j| j.nom == ia.nom) {
                        self.etats[i].programme = ia.trouve();
                    }
                    self.retient();
                    self.finies.push((ia, fin));
                }
                Recu::Vu => self.regarde = false,
                Recu::Modeles(nom, m) => {
                    if let Some(place) = self.modeles.iter_mut().find(|p| p.0 == nom) {
                        place.1 = Some(m);
                    }
                }
            }
        }
    }
    fn retient(&mut self) {
        for (i, e) in TOUTES.iter().zip(&mut self.etats) {
            if self.connues.contains(&i.nom) && e.programme.is_some() {
                e.connectee = Some(true);
            }
        }
    }
    pub fn pretes(&self) -> impl Iterator<Item = &'static Ia> + '_ {
        TOUTES
            .iter()
            .zip(&self.etats)
            .filter(|(i, e)| e.prete(i))
            .map(|(i, _)| i)
    }
}
