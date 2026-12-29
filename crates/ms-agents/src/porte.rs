//! « Se connecter » : one gesture. The program of the brand is fetched if it is missing, then opens the browser of
//! the person by itself. What is typed there goes to the brand; only « signed in » comes back here.

use crate::ias::{Ia, Parle};
use crate::{acp, claude, pose};
use ms_core::langue::l;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Avance {
    /// Received, and to receive (0 when it is not said), in bytes.
    Telecharge(u64, u64),
    Demarre,
    Navigateur,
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
        Parle::Claude => claude::entre(&programme, stop, dit),
        Parle::Acp(args) => acp::entre(&programme, args, stop, dit),
        Parle::Service { .. } => Ok(()),
    }
}
