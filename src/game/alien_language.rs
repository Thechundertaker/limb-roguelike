//! The aliens' language. Below tier 4 the player reads the names and
//! effects of alien parts as gibberish (Chig): every letter becomes a
//! symbol, by an alphabet the run's seed picks, so a word looks the same
//! all run and different in the next one.
//!
//! `Game::read_alien_parts` puts the text on the parts themselves
//! (`Part::read_as`), so every line and screen that asks a part for its
//! name gets it as the player reads it.

use super::*;
use crate::body::{AlienText, PartDef};

/// What letters and digits turn into: ASCII, which the game's font has, and
/// no vowels, so no article in the log reads wrong.
const SYMBOLS: &[u8] = b"<>^~|=*:;/\\_#$&@!?xzqkvjwy";
/// Sets the alphabet's dice apart from the run's own.
const ALPHABET_SEED: u64 = 0xA11E_17A9;

/// `text` in the alien script of the run with this seed. Spaces and
/// punctuation stay; digits turn too, so an effect's numbers can't be read.
fn gibberish(seed: u64, text: &str) -> String {
    let mut symbols = SYMBOLS.to_vec();
    let mut rng = Rng::new(seed ^ ALPHABET_SEED);
    for i in (1..symbols.len()).rev() {
        symbols.swap(i, rng.index(i + 1));
    }
    let turned = |c: char| match c.to_ascii_lowercase() {
        l @ 'a'..='z' => symbols[(l as u8 - b'a') as usize] as char,
        d @ '0'..='9' => symbols[(d as u8 - b'0') as usize] as char,
        _ => c,
    };
    text.chars().map(turned).collect()
}

/// An alien template's effects in plain words.
fn effects_of(def: &PartDef) -> String {
    let attack = def.attack.as_ref().map(|a| a.verb.to_string());
    let shot = def.ranged.as_ref().map(|r| r.verb.to_string());
    let effects = def.extra.iter().map(|e| e.describe());
    attack.into_iter().chain(shot).chain(effects).collect::<Vec<_>>().join(", ")
}

impl Game {
    /// Whether the player can read the aliens' language: with a tier 4 mind.
    pub fn reads_alien(&self) -> bool {
        self.player().body.intelligence_tier() >= 4
    }

    /// `text` as the player reads it when an alien wrote it.
    pub fn in_alien_script(&self, text: &str) -> String {
        if self.reads_alien() {
            text.to_string()
        } else {
            gibberish(self.seed, text)
        }
    }

    pub(super) fn alien_text(&self, def: &'static PartDef, readable: bool) -> &'static AlienText {
        let whole = body::whole_part(def);
        let read = |text: &str| crate::mutate::intern(&self.in_alien_script(text));
        // Leaked: the player's mind rarely crosses tier 4, and a pointer
        // keeps every other part small.
        Box::leak(Box::new(AlienText { name: read(whole.name), effects: read(&effects_of(whole)), readable }))
    }

    /// Give every alien part in the run its name and effects as the player
    /// reads them now. Called wherever the player's mind or the parts
    /// around them may have changed.
    pub(crate) fn read_alien_parts(&mut self) {
        self.read_alien_names();
        let readable = self.reads_alien();
        // Most runs hold none, so look before taking anything apart.
        let unread = |p: &Part| p.is_alien() && p.read_as.is_none_or(|t| t.readable != readable);
        let mut defs: Vec<&'static PartDef> = Vec::new();
        self.each_part(&mut |p| {
            if unread(p) && !defs.iter().any(|d| std::ptr::eq(*d, p.def)) {
                defs.push(p.def);
            }
        });
        for def in defs {
            let text = self.alien_text(def, readable);
            self.each_part(&mut |p| {
                if std::ptr::eq(p.def, def) {
                    p.read_as = Some(text);
                }
            });
        }
    }

    /// Every part the player could be shown: worn, carried, lying about,
    /// remembered, on a boss they can pick from.
    fn each_part(&mut self, see: &mut dyn FnMut(&mut Part)) {
        let worn = self.actors.iter_mut().flat_map(|a| a.body.parts.iter_mut());
        let lying = self.floor.iter_mut().map(|(_, p)| p);
        let seen = self.last_seen.iter_mut().flat_map(|m| m.parts_mut());
        let picks = self.boss.iter_mut().flat_map(|b| &mut b.picks).flat_map(|p| p.best.body.parts.iter_mut());
        worn.chain(lying).chain(self.inventory.iter_mut()).chain(seen).chain(picks).for_each(see);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_reads_the_same_all_run_and_differs_between_runs() {
        assert_eq!(gibberish(5, "bulb skull"), gibberish(5, "Bulb SKULL"));
        assert_ne!(gibberish(5, "bulb skull"), gibberish(6, "bulb skull"));
        let text = gibberish(5, "bulb, 12 skulls");
        assert!(text.is_ascii());
        assert_eq!((&text[4..6], &text[8..9]), (", ", " "), "words keep their lengths");
        assert!(!text.contains(|c: char| c.is_ascii_digit()), "{text}");
    }

    #[test]
    fn every_letter_has_a_symbol_of_its_own() {
        let mut turned: Vec<char> = gibberish(9, "abcdefghijklmnopqrstuvwxyz").chars().collect();
        turned.sort();
        turned.dedup();
        assert_eq!(turned.len(), 26);
    }
}
