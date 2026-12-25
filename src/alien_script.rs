//! The aliens' script: how text of theirs looks to a mind that can't read
//! it (Chig, 2026-12-25). To a tier 1 mind every letter keeps shifting. At
//! tier 2 what hardly matters holds still, at tier 3 all of it does, and
//! what holds still can be decoded: a letter or digit has one symbol all
//! run, by an alphabet the run's seed picks. A tier 4 mind reads it plain.
//! Whatever the mind, the more a worn part is accepted the more letters of
//! it show as they are.

use crate::rng::Rng;
use std::borrow::Cow;

/// What letters turn into: ASCII, which the game's font has, and nothing
/// the text itself may hold, so that a letter that shows is never taken for
/// a symbol. No vowels, so no article in the log reads wrong.
const LETTERS: &[u8; 26] = b"!#$&*/;<=>?@[\\]^_{|}~XZQKV";
/// What digits turn into: symbols of their own, or no number could be
/// decoded.
const DIGITS: &[u8; 10] = b"BDFGHJMNRT";
/// Sets the alphabet's dice apart from the run's own.
const ALPHABET_SEED: u64 = 0xA11E_17A9;
/// Stands for a letter that keeps shifting. `ui::scale` draws another symbol
/// there every moment. One byte, so cutting and wrapping text needs no care.
pub const SHIFTING: char = '\u{1}';
/// Words no longer than this say little, and hold still at tier 2. GUESS.
const SMALL_WORD: usize = 3;
/// Acceptance shows letters in steps of this many percent. GUESS.
const STEP: u32 = 5;

/// How much a text's words matter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    /// None do: a name.
    Light,
    /// All but the small words do.
    Heavy,
}

/// How the player reads a text of the aliens'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The run's, for its alphabet.
    seed: u64,
    /// Intelligence tier.
    tier: u32,
    /// Percent of the letters that show as they are.
    shown: u32,
}

impl Reading {
    pub fn new(seed: u64, tier: u32) -> Reading {
        Reading { seed, tier, shown: 0 }
    }

    /// The same mind reading a part it wears at this acceptance (0 to 1).
    pub fn accepted(self, acceptance: f32) -> Reading {
        // Allow for float drift after many small steps, as `add_acceptance`.
        let steps = ((acceptance.clamp(0.0, 1.0) + 1e-4) * 100.0) as u32 / STEP;
        Reading { shown: steps * STEP, ..self }
    }

    /// Whether everything is in plain words.
    pub fn is_plain(self) -> bool {
        self.tier >= 4 || self.shown >= 100
    }

    /// `text` as it looks. Spaces and punctuation always stay.
    pub fn read(self, text: &str, weight: Weight) -> String {
        if self.is_plain() {
            return text.to_string();
        }
        let shows = self.letters_shown(text);
        let alphabet = Alphabet::of_run(self.seed);
        let mut nth = shows.iter();
        let mut out = String::with_capacity(text.len());
        for word in text.split_inclusive(|c: char| !c.is_ascii_alphanumeric()) {
            let still = self.holds_still(word, weight);
            out.extend(word.chars().map(|c| match c {
                _ if !c.is_ascii_alphanumeric() => c,
                _ if nth.next() == Some(&true) => c,
                _ if still => alphabet.symbol(c),
                _ => SHIFTING,
            }));
        }
        out
    }

    /// Whether the hidden letters of a word can be decoded.
    fn holds_still(self, word: &str, weight: Weight) -> bool {
        let letters = word.chars().filter(char::is_ascii_alphanumeric);
        let small = || letters.clone().count() <= SMALL_WORD && letters.clone().all(|c| c.is_ascii_alphabetic());
        self.tier >= 3 || self.tier == 2 && (weight == Weight::Light || small())
    }

    /// Which of a text's letters and digits show as they are. One that shows
    /// goes on showing as acceptance grows.
    fn letters_shown(self, text: &str) -> Vec<bool> {
        let n = text.chars().filter(char::is_ascii_alphanumeric).count();
        let mut order: Vec<usize> = (0..n).collect();
        shuffle(&mut order, self.seed ^ n as u64);
        let mut shows = vec![false; n];
        for i in &order[..n * self.shown as usize / 100] {
            shows[*i] = true;
        }
        shows
    }
}

/// A run's symbols, in the order of what they stand for.
struct Alphabet {
    letters: [u8; 26],
    digits: [u8; 10],
}

impl Alphabet {
    fn of_run(seed: u64) -> Alphabet {
        let mut of = Alphabet { letters: *LETTERS, digits: *DIGITS };
        shuffle(&mut of.letters, seed ^ ALPHABET_SEED);
        shuffle(&mut of.digits, seed ^ ALPHABET_SEED);
        of
    }

    /// The symbol of a letter, whatever its case, or of a digit.
    fn symbol(&self, c: char) -> char {
        match c.to_ascii_lowercase() {
            l @ 'a'..='z' => self.letters[(l as u8 - b'a') as usize] as char,
            d @ '0'..='9' => self.digits[(d as u8 - b'0') as usize] as char,
            _ => c,
        }
    }
}

fn shuffle<T>(list: &mut [T], seed: u64) {
    let mut rng = Rng::new(seed);
    for i in (1..list.len()).rev() {
        list.swap(i, rng.index(i + 1));
    }
}

/// `text` with a symbol in place of every shifting letter, picked by
/// `moment` and the letter's place.
pub fn at_moment(text: &str, moment: u64) -> Cow<'_, str> {
    if !text.contains(SHIFTING) {
        return Cow::Borrowed(text);
    }
    let mut rng = Rng::new(moment);
    let symbol = |c| if c == SHIFTING { LETTERS[rng.index(LETTERS.len())] as char } else { c };
    Cow::Owned(text.chars().map(symbol).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Weight::{Heavy, Light};

    const EFFECT: &str = "leap up to 3 tiles every 8 turns (J)";

    fn shifting(text: &str) -> usize {
        text.matches(SHIFTING).count()
    }

    #[test]
    fn a_tier_1_mind_sees_nothing_hold_still() {
        let text = Reading::new(5, 1).read(EFFECT, Heavy);
        assert_eq!(text.len(), EFFECT.len());
        assert_eq!(shifting(&text), 26, "{text:?}");
        assert!(text.ends_with(')') && text.contains(' '));
    }

    #[test]
    fn a_tier_2_mind_can_decode_what_hardly_matters() {
        let of = |tier, text, weight| Reading::new(5, tier).read(text, weight);
        assert_eq!(of(2, "backward leg", Light), of(3, "backward leg", Light));
        let words: Vec<String> = of(2, EFFECT, Heavy).split(' ').map(str::to_string).collect();
        let still: Vec<bool> = words.iter().map(|w| shifting(w) == 0).collect();
        // leap, up, to, 3, tiles, every, 8, turns, (J): numbers matter.
        assert_eq!(still, [false, true, true, false, false, false, false, false, true]);
    }

    #[test]
    fn a_tier_3_mind_can_decode_all_of_it() {
        let read = |seed, text| Reading::new(seed, 3).read(text, Heavy);
        let all = read(9, "abcdefghijklmnopqrstuvwxyz0123456789");
        let mut symbols: Vec<char> = all.chars().collect();
        symbols.sort();
        symbols.dedup();
        assert_eq!((symbols.len(), shifting(&all)), (36, 0), "one symbol each: {all}");
        assert!(!all.contains(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit()));
        assert_eq!(read(5, "bulb skull"), read(5, "Bulb SKULL"), "the same all run");
        assert_ne!(read(5, "bulb skull"), read(6, "bulb skull"), "another in the next");
    }

    #[test]
    fn a_tier_4_mind_or_full_acceptance_reads_it_plain() {
        assert_eq!(Reading::new(5, 4).read(EFFECT, Heavy), EFFECT);
        assert_eq!(Reading::new(5, 1).accepted(1.0).read(EFFECT, Heavy), EFFECT);
        assert!(!Reading::new(5, 1).accepted(0.99).is_plain());
    }

    #[test]
    fn acceptance_shows_ever_more_letters() {
        for tier in 1..=3 {
            let mut before = vec![false; EFFECT.len()];
            for percent in 0..=100 {
                let text = Reading::new(5, tier).accepted(percent as f32 / 100.0).read(EFFECT, Heavy);
                let now: Vec<bool> = text.chars().zip(EFFECT.chars()).map(|(a, b)| a == b).collect();
                assert!(before.iter().zip(&now).all(|(b, n)| *n || !*b), "tier {tier}, {percent}%: {text}");
                before = now;
            }
            assert!(before.iter().all(|b| *b));
        }
        let half = Reading::new(5, 1).accepted(0.5).read(EFFECT, Heavy);
        assert_eq!(shifting(&half), 13);
    }

    #[test]
    fn shifting_letters_change_from_moment_to_moment() {
        let text = Reading::new(5, 1).read("grey trunk", Light);
        let (a, b) = (at_moment(&text, 1), at_moment(&text, 2));
        assert_ne!(a, b);
        assert_eq!((a.len(), shifting(&a), a.find(' ')), (10, 0, Some(4)));
        assert_eq!(at_moment("grey trunk", 1), "grey trunk");
    }
}
