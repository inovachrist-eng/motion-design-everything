//! The desktop side of the program: who opens the window, who closes it, and what stays when it is closed.
//!
//! The server lives on its own thread. The main thread belongs to the window, as Windows wants it, and to the icon near
//! the clock while no window is open. Closing the window frees its memory and stops nothing.

use ms_app::{Moteur, Poignee};
use std::sync::mpsc::{Receiver, Sender};

pub enum Ordre {
    /// The server listens. `ouvre`: the window is wanted at once.
    Pret {
        moteur: Box<Moteur>,
        ouvre: bool,
    },
    Ouvre,
    Quitte,
}

/// Gives orders to the main thread, from anywhere.
#[derive(Clone)]
pub struct Bureau {
    envoi: Sender<Ordre>,
    pub poignee: Poignee,
    #[cfg(windows)]
    fil: u32,
}
impl Bureau {
    /// To call on the main thread.
    pub fn new() -> (Self, Receiver<Ordre>) {
        let (envoi, recu) = std::sync::mpsc::channel();
        let b = Self {
            envoi,
            poignee: Poignee::default(),
            #[cfg(windows)]
            fil: crate::tray::ce_fil(),
        };
        (b, recu)
    }
    pub fn donne(&self, o: Ordre) {
        match o {
            // It is already there: it only comes forward.
            Ordre::Ouvre if self.poignee.montre() => return,
            Ordre::Quitte => {
                self.poignee.ferme();
            }
            _ => {}
        }
        let _ = self.envoi.send(o);
        #[cfg(windows)]
        crate::tray::reveille(self.fil);
    }
}

/// True when a window can be drawn at all.
fn ecran() -> bool {
    cfg!(windows)
        || ["DISPLAY", "WAYLAND_DISPLAY"]
            .iter()
            .any(|v| std::env::var_os(v).is_some_and(|v| !v.is_empty()))
}

/// Shows the window until it is closed. On a computer that cannot draw it, says why, and keeps serving the AIs.
pub fn montre(b: &Bureau, moteur: &Moteur, url: &str) {
    ms_app::set_session_observers(crate::diary::set_gpu_info, crate::diary::inc_redraw);
    let o = ms_app::Ouverture {
        moteur: moteur.clone(),
        poignee: b.poignee.clone(),
        adresse: Some(url.to_owned()),
        film: None,
        images: vec![],
        essai: None,
        clair: false,
        montre: None,
        taille: [1360.0, 820.0],
    };
    let fin = if ecran() {
        // A driver that falls must not take the server and its renders with it.
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ms_app::ouvre(o)))
            .unwrap_or_else(|_| Err("the window fell".into()))
    } else {
        Err("no screen".into())
    };
    if let Err(e) = fin {
        b.poignee.oublie();
        tracing::error!("The window could not be shown: {e}");
        crate::dis_sans_fenetre(&e);
    }
}

/// Without an icon near the clock, closing the window ends the program, once the videos under way are done.
#[cfg(not(windows))]
pub fn mene(b: &Bureau, recu: &Receiver<Ordre>, url: &str) {
    use ms_films::RenderStatus::{Queued, Running};
    let mut moteur: Option<Moteur> = None;
    loop {
        let veut = match recu.recv() {
            Ok(Ordre::Pret { moteur: m, ouvre }) => {
                moteur = Some(*m);
                ouvre
            }
            Ok(Ordre::Ouvre) => true,
            Ok(Ordre::Quitte) | Err(_) => return,
        };
        let Some(m) = moteur.as_ref().filter(|_| veut) else {
            continue;
        };
        montre(b, m, url);
        if !ecran() {
            continue;
        }
        loop {
            let reste = m.rt.block_on(m.queue.state()).is_ok_and(|q| {
                !q.paused
                    && q.renders
                        .iter()
                        .any(|r| matches!(r.status, Queued | Running))
            });
            if !reste {
                return;
            }
            match recu.recv_timeout(std::time::Duration::from_secs(2)) {
                Ok(Ordre::Ouvre) => montre(b, m, url),
                Ok(Ordre::Quitte) => return,
                _ => {}
            }
        }
    }
}
