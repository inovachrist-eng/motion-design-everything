//! The two languages of the program. A text is always written in both, at the same place.

use std::sync::atomic::{AtomicBool, Ordering};

static ANGLAIS: AtomicBool = AtomicBool::new(false);

pub fn parle_anglais(oui: bool) {
    ANGLAIS.store(oui, Ordering::Relaxed);
}
pub fn anglais() -> bool {
    ANGLAIS.load(Ordering::Relaxed)
}
/// French, then English.
pub fn l<T>(francais: T, en_anglais: T) -> T {
    if anglais() {
        en_anglais
    } else {
        francais
    }
}
/// The same for a sentence that carries values: `dis!("{n} plans", "{n} scenes")`.
#[macro_export]
macro_rules! dis {
    ($fr:literal, $en:literal $(, $a:expr)* $(,)?) => {
        if $crate::langue::anglais() {
            format!($en $(, $a)*)
        } else {
            format!($fr $(, $a)*)
        }
    };
}
