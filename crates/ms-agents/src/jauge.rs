//! How full the memory of an AI is. The whole is what it announces; its parts are weighed from the words that went
//! through here, so they are an estimate and are told as such.

/// Characters for one token, about, in French and in the code of a film.
pub(crate) const LETTRES: f64 = 3.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Memoire {
    pub pris: u64,
    /// Its size, when the AI says it.
    pub place: Option<u64>,
    /// Its instructions and tools, what it read, what was said. Their sum is `pris`.
    pub parts: [u64; 3],
}
#[derive(Default)]
pub struct Jauge {
    lu: usize,
    dit: usize,
    pub place: Option<u64>,
}
impl Jauge {
    pub fn lit(&mut self, mots: &str) {
        self.lu += mots.chars().count();
    }
    pub fn parle(&mut self, mots: &str) {
        self.dit += mots.chars().count();
    }
    pub fn mesure(&self, pris: u64) -> Memoire {
        let (lu, dit) = (self.lu as f64 / LETTRES, self.dit as f64 / LETTRES);
        // An AI that summed up its past holds less than all that was said.
        let e = (pris as f64 / (lu + dit).max(1.0)).min(1.0);
        let (lu, dit) = ((lu * e) as u64, (dit * e) as u64);
        Memoire {
            pris,
            place: self.place.filter(|p| *p > 0),
            parts: [pris.saturating_sub(lu + dit), lu, dit],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_always_make_the_whole() {
        let mut j = Jauge::default();
        j.lit(&"a".repeat(3500));
        j.parle(&"é".repeat(350));
        assert_eq!(j.mesure(5000).parts, [3900, 1000, 100]);
        let court = j.mesure(110);
        assert_eq!(court.parts.iter().sum::<u64>(), 110);
        assert!(court.parts[1] > 9 * court.parts[2]);
        assert_eq!(Jauge::default().mesure(0).parts, [0; 3]);
    }
}
