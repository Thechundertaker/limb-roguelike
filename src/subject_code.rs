//! Subject codes (Chig, 2026-12-26): a run's seed as the player sees it and
//! can type it in, such as "K7Q-4MX". It is the seed written in base 30, so
//! every seed has one; those of new runs are six symbols long.

/// The digits of a code: numbers and capitals without the look-alikes 0, O,
/// 1, I, L and U. GUESS.
const SYMBOLS: &[u8; 30] = b"23456789ABCDEFGHJKMNPQRSTVWXYZ";
/// The fewest symbols in a code.
const SHORTEST: usize = 6;
/// The most: what the biggest seed takes.
pub const LONGEST: usize = 14;
/// Symbols between two dashes.
const GROUP: usize = 3;
/// How many codes are as short as can be. A new run has one of them.
const SHORT_CODES: u64 = (SYMBOLS.len() as u64).pow(SHORTEST as u32);

/// The code of a seed.
pub fn code(seed: u64) -> String {
    let base = SYMBOLS.len() as u64;
    let mut symbols = Vec::new();
    let mut left = seed;
    while left > 0 || symbols.len() < SHORTEST {
        symbols.push(char::from(SYMBOLS[(left % base) as usize]));
        left /= base;
    }
    symbols.reverse();
    grouped(&symbols)
}

/// Symbols with a dash after every third.
pub fn grouped(symbols: &[char]) -> String {
    let groups: Vec<String> = symbols.chunks(GROUP).map(|g| g.iter().collect()).collect();
    groups.join("-")
}

/// The symbol a typed letter or digit stands for, if codes have it.
pub fn symbol(typed: char) -> Option<char> {
    let c = typed.to_ascii_uppercase();
    SYMBOLS.contains(&u8::try_from(c).ok()?).then_some(c)
}

/// The seed of a code, in capitals or not, with or without its dashes. None
/// if it is no run's code.
pub fn seed_of(text: &str) -> Option<u64> {
    let mut seed: u64 = 0;
    for c in text.chars().filter(|c| *c != '-' && !c.is_whitespace()) {
        let digit = SYMBOLS.iter().position(|s| Some(char::from(*s)) == symbol(c))?;
        seed = seed.checked_mul(SYMBOLS.len() as u64)?.checked_add(digit as u64)?;
    }
    // One code a seed: neither too short nor with zeros in front.
    let plain = |s: &str| s.chars().filter_map(symbol).collect::<String>();
    (plain(&code(seed)) == plain(text)).then_some(seed)
}

/// The seed `--seed=` asks for, if it is there: a number, or else a code.
pub fn from_args(args: impl Iterator<Item = String>) -> Option<u64> {
    let seed = |text: &str| text.parse().ok().or_else(|| seed_of(text));
    args.skip(1).find_map(|a| a.strip_prefix("--seed=").and_then(seed))
}

/// A seed with a short code, from a number that is never the same twice,
/// such as the time. Neighbouring numbers give codes far apart.
pub fn scrambled(n: u64) -> u64 {
    // The last step of splitmix64: every bit of `n` moves every bit of it.
    let mut x = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (x ^ (x >> 31)) % SHORT_CODES
}

impl crate::game::Game {
    /// The code that gives this run again. The test hall and the tutorial
    /// have none.
    pub fn subject_code(&self) -> Option<String> {
        (!self.arena && self.tutorial.is_none()).then(|| code(self.seed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seed_has_a_code_that_leads_back_to_it() {
        // 0.7.1 made seeds of the time in milliseconds.
        let old = 1_798_252_800_000;
        for (seed, len) in [(0, 7), (1, 7), (SHORT_CODES - 1, 7), (SHORT_CODES, 9), (old, 11), (u64::MAX, 18)] {
            let c = code(seed);
            assert_eq!((c.len(), seed_of(&c)), (len, Some(seed)), "{c}");
        }
        assert_eq!((code(0), code(SHORT_CODES - 1)), ("222-222".into(), "ZZZ-ZZZ".into()));
        assert_eq!(code(u64::MAX).replace('-', "").len(), LONGEST);
        for n in 0..5_000 {
            let seed = scrambled(n);
            assert!(seed < SHORT_CODES);
            assert_eq!(seed_of(&code(seed)), Some(seed));
        }
    }

    #[test]
    fn case_dashes_and_spaces_do_not_matter() {
        let seed = seed_of("K7Q-4MX");
        assert!(seed.is_some());
        for text in ["k7q-4mx", "K7Q4MX", " k7q 4mx ", "k-7-q-4-m-x"] {
            assert_eq!(seed_of(text), seed, "{text}");
        }
    }

    #[test]
    fn what_is_no_code_is_refused() {
        // Too short, look-alikes, other signs, zeros in front, too big.
        for text in
            ["", "-", "K7Q", "K7Q-4M", "K7O-4MX", "K7Q-4M1", "K7Q-4M?", "K7Q-4MÄ", "2K7Q-4MX", "ZZZ-ZZZ-ZZZ-ZZZ-ZZ"]
        {
            assert_eq!(seed_of(text), None, "{text}");
        }
    }

    #[test]
    fn runs_started_together_get_codes_far_apart() {
        let codes: Vec<String> = (0..50).map(|n| code(scrambled(1_798_252_800_000 + n))).collect();
        let starts: std::collections::HashSet<&str> = codes.iter().map(|c| &c[..3]).collect();
        assert!(starts.len() > 40, "{codes:?}");
    }

    #[test]
    fn the_flag_takes_a_number_or_a_code() {
        let given = |flag: &str| from_args(["game", "--gear", flag].map(String::from).into_iter());
        assert_eq!(given("--seed=42"), Some(42));
        // All digits: a number, as it always was.
        assert_eq!(given("--seed=234567"), Some(234_567));
        assert_eq!(given("--seed=k7q-4mx"), seed_of("K7Q-4MX"));
        assert_eq!((given("--seed=nonsense!"), given("--seeds")), (None, None));
    }
}
