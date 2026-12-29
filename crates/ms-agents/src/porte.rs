//! « Se connecter » : one gesture. The program of the brand is fetched if it is missing, then opens the browser of
//! the person by itself. What is typed there goes to the brand; only « signed in » comes back here.

use crate::ias::{Ia, Parle};
use crate::{acp, cles, pose, service, Modele, Offre};
use ms_core::langue::l;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Avance {
    /// Received, and to receive (0 when it is not said), in bytes.
    Telecharge(u64, u64),
    Demarre,
    Navigateur,
}

/// The models an AI has now. `None`: the person must sign in before it says them.
pub fn modeles(ia: &Ia, cle: Option<&str>) -> Result<Option<Offre>, String> {
    if let Parle::Acp(args) = ia.parle {
        let programme = ia.trouve().ok_or(l(
            "Ce programme n'est pas sur ce PC.",
            "This program is not on this PC.",
        ))?;
        return acp::modeles(&programme, args);
    }
    let liste: Vec<Modele> = service::modeles(ia, cle)?
        .into_iter()
        .map(|id| Modele {
            nom: id.clone(),
            id,
        })
        .collect();
    let actuel = (liste.len() == 1).then(|| liste[0].clone());
    Ok(Some(Offre {
        liste,
        actuel,
        ..Offre::default()
    }))
}

/// Leaves an AI: its account, or its key. False when only its own program can do it.
pub fn sors(ia: &Ia) -> Result<bool, String> {
    match ia.parle {
        Parle::Acp(args) => match ia.trouve() {
            Some(p) => acp::sors(&p, args),
            None => Ok(true),
        },
        Parle::Service { .. } => {
            cles::oublie(ia.nom);
            Ok(cles::lis(ia.nom).is_none())
        }
    }
}

/// Blocks until the person is signed in, or `stop`. An empty fault means they gave up themselves.
pub fn entre(ia: &Ia, stop: &AtomicBool, dit: &dyn Fn(Avance)) -> Result<(), String> {
    let programme = match (ia.trouve(), &ia.paquet) {
        (Some(p), _) => p,
        (None, Some(q)) => {
            dit(Avance::Telecharge(0, 0));
            pose::pose(ia.programme(), q, stop, &|a, b| {
                dit(Avance::Telecharge(a, b))
            })?
        }
        _ => {
            return Err(l(
                "Ce programme n'est pas sur ce PC.",
                "This program is not on this PC.",
            )
            .into())
        }
    };
    dit(Avance::Demarre);
    match ia.parle {
        Parle::Acp(args) => acp::entre(&programme, args, stop, dit),
        Parle::Service { .. } => Ok(()),
    }
}
