//! What stands behind each AI on this computer, looked at apart so that the window never waits.

use eframe::egui::Context;
use ms_agents::ias::{toutes, Ia, Parle, Porte};
use ms_agents::{cles, modeles, Avance, Offre};
use std::collections::HashMap;
use std::net::{TcpStream, ToSocketAddrs};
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
    /// A program says it only when it is opened.
    pub connectee: Option<bool>,
}
impl Etat {
    pub fn prete(&self, ia: &Ia) -> bool {
        match ia.porte() {
            Porte::Compte => self.programme.is_some(),
            Porte::Ici => self.ouvert,
            // One of the person may need no key.
            Porte::Cle => self.cle || ia.perso,
        }
    }
}
/// `None`: it says them once the person has signed in.
pub type Modeles = Result<Option<Offre>, String>;
enum Recu {
    Etats(HashMap<&'static str, Etat>),
    Vu,
    Modeles(&'static str, Modeles, u64),
    Avance(&'static str, Avance),
    Entree(&'static Ia, Result<(), String>),
    Sortie(&'static Ia, Result<bool, String>),
}
/// A sign-in on its way.
struct Entree {
    nom: &'static str,
    avance: Avance,
    stop: Arc<AtomicBool>,
}
pub struct Reliees {
    etats: HashMap<&'static str, Etat>,
    pub regarde: bool,
    /// The models each AI said it has, or why it did not say.
    pub modeles: Vec<(&'static str, Option<Modeles>)>,
    /// What each one took to say them, in thousandths of a second.
    pub delais: HashMap<&'static str, u64>,
    entrees: Vec<Entree>,
    /// Those that said, since the window opened, whether the person is signed in.
    connues: Vec<(&'static str, bool)>,
    /// Sign-ins that ended, for the window to act on.
    pub finies: Vec<(&'static Ia, Result<(), String>)>,
    /// Those the person left. False: only its own program can do it.
    pub sorties: Vec<(&'static Ia, Result<bool, String>)>,
    envoi: Sender<Recu>,
    recu: Receiver<Recu>,
}

fn ouvert(ia: &Ia) -> bool {
    let Parle::Service { base } = ia.parle else {
        return false;
    };
    let Some(hote) = base
        .strip_prefix("http://")
        .and_then(|b| b.split('/').next())
    else {
        return false;
    };
    let adresse = if hote.contains(':') {
        hote.to_owned()
    } else {
        format!("{hote}:80")
    };
    let mut l = adresse.to_socket_addrs().into_iter().flatten();
    l.any(|a| TcpStream::connect_timeout(&a, Duration::from_millis(250)).is_ok())
}

impl Reliees {
    pub fn new(ctx: &Context) -> Self {
        let (envoi, recu) = channel();
        let mut r = Self {
            etats: HashMap::new(),
            regarde: false,
            modeles: Vec::new(),
            delais: HashMap::new(),
            entrees: Vec::new(),
            connues: Vec::new(),
            finies: Vec::new(),
            sorties: Vec::new(),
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
            let _ = envoi.send(Recu::Etats(
                toutes().into_iter().map(|i| (i.nom, un(i))).collect(),
            ));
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
            let cle = cles::lis(ia.nom);
            let depart = std::time::Instant::now();
            let m = modeles(ia, cle.as_deref());
            let ms = depart.elapsed().as_millis() as u64;
            let _ = envoi.send(Recu::Modeles(ia.nom, m, ms));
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
                        self.sait(ia.nom, true);
                        // It says its models now.
                        self.modeles.retain(|m| m.0 != ia.nom);
                    }
                    self.etats.entry(ia.nom).or_default().programme = ia.trouve();
                    self.retient();
                    self.finies.push((ia, fin));
                }
                Recu::Vu => self.regarde = false,
                Recu::Sortie(ia, fin) => {
                    if fin == Ok(true) {
                        self.sait(ia.nom, false);
                        self.modeles.retain(|m| m.0 != ia.nom);
                        self.etats.entry(ia.nom).or_default().cle = false;
                    }
                    self.sorties.push((ia, fin));
                }
                Recu::Modeles(nom, m, ms) => {
                    self.delais.insert(nom, ms);
                    if let Ok(o) = &m {
                        self.sait(nom, o.is_some());
                    }
                    if let Some(place) = self.modeles.iter_mut().find(|p| p.0 == nom) {
                        place.1 = Some(m);
                    }
                }
            }
        }
    }
    pub fn sait(&mut self, nom: &'static str, connectee: bool) {
        self.connues.retain(|c| c.0 != nom);
        self.connues.push((nom, connectee));
        self.retient();
    }
    fn retient(&mut self) {
        for i in toutes().into_iter().filter(|i| i.porte() == Porte::Compte) {
            if let Some(e) = self.etats.get_mut(i.nom).filter(|e| e.programme.is_some()) {
                e.connectee = self.connues.iter().find(|c| c.0 == i.nom).map(|c| c.1);
            }
        }
    }
    pub fn a_connecter(&self, ia: &Ia) -> bool {
        self.etat(ia).connectee == Some(false)
    }
    pub fn etat(&self, ia: &Ia) -> Etat {
        self.etats.get(ia.nom).cloned().unwrap_or_default()
    }
    /// Leaves an AI: its account, or its key.
    pub fn sors(&self, ctx: &Context, ia: &'static Ia) {
        let (envoi, ctx) = (self.envoi.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = envoi.send(Recu::Sortie(ia, ms_agents::sors(ia)));
            ctx.request_repaint();
        });
    }
    pub fn pretes(&self) -> impl Iterator<Item = &'static Ia> + '_ {
        toutes().into_iter().filter(|i| self.etat(i).prete(i))
    }
}
