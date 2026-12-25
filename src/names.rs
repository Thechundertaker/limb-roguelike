//! Personal names for the creatures worth remembering: each floor's
//! loner and a mutant guardian get one ("Grishak"), shown after their type
//! ("the winged fire rat Grishak"); a swarm guardian gets one for the whole
//! pack ("Grishak's pack"), shown when you look at one of it. Names are built from syllables in a
//! voice that fits the creature: hissing for serpents, clicking for
//! bugs, shrill for birds, hollow for the dead, lofty for the clever
//! (intelligence tier 3) and guttural for every other beast.
//!
//! A name comes from its own random stream, seeded from the run's seed
//! and the creature's id, so naming never shifts any other roll.

use crate::creatures::roster::Group;
use crate::game::Species;
use crate::rng::Rng;

/// A name kept for the rest of the program: a static one, or one stored by
/// `mutate::intern`. Fields that are saved use this alias, because serde's
/// derive wants to borrow anything spelled `&str` from the file.
pub type Name = &'static str;

/// The sound of a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Beast,
    Serpent,
    Bug,
    Bird,
    Dead,
    Lofty,
    /// The aliens' own language.
    Alien,
}

struct Syllables {
    starts: &'static [&'static str],
    middles: &'static [&'static str],
    ends: &'static [&'static str],
}

const BEAST: Syllables = Syllables {
    starts: &[
        "Gr", "Kr", "Br", "Th", "Ug", "Rok", "Dur", "Gor", "Mar", "Var", "Hrun", "Bol", "Zug", "Tor", "Hak", "Drog",
        "Vulk", "Skar",
    ],
    middles: &["a", "u", "o", "ar", "ug", "ok", "ra", "ru"],
    ends: &[
        "ak", "uk", "ash", "or", "og", "un", "ark", "ush", "gar", "ruk", "mok", "dun", "gash", "rath", "olg", "narr",
    ],
};

const SERPENT: Syllables = Syllables {
    starts: &["S", "Ss", "Sh", "Z", "Ish", "As", "Ves", "Nas", "Siv", "Xi", "Ys", "Sza", "Hiss", "Vip", "Naj", "Oph"],
    middles: &["a", "i", "e", "ia", "ess", "ith", "ah", "y"],
    ends: &["ith", "ess", "ash", "iss", "ra", "ix", "ssa", "ethys", "ul", "ys", "assk", "izz", "aja", "eth"],
};

const BUG: Syllables = Syllables {
    starts: &["K", "Tk", "Kz", "Ch", "Zik", "Tik", "Kri", "Vik", "Ix", "Skr", "Tch"],
    middles: &["i", "a", "ix", "ik", "it", "ez", "ka"],
    ends: &["ix", "ik", "ak", "itch", "zek", "rik", "ttik", "chak", "ex", "isk"],
};

const BIRD: Syllables = Syllables {
    starts: &["Kee", "Ar", "Ky", "Ree", "Sk", "Ai", "Cra", "Pil", "Tal", "Hye", "Kaw", "Skree", "Wri", "Cor"],
    middles: &["a", "e", "i", "ri", "lo", "ee", "ya"],
    ends: &["ra", "ree", "kka", "rah", "wyn", "ek", "ila", "on", "ari", "ow", "aw", "ick", "eela", "rook"],
};

const DEAD: Syllables = Syllables {
    starts: &["Mor", "Ghul", "Vel", "Dre", "Nhar", "Os", "Wra", "Kar", "Sep", "Grav", "Mol", "Cryp", "Tomb", "Ner"],
    middles: &["o", "u", "a", "oth", "ul", "ae", "ar"],
    ends: &["ghast", "oth", "ul", "ane", "ex", "ush", "orn", "aith", "ath", "us", "ozar", "emort", "umn", "ither"],
};

const LOFTY: Syllables = Syllables {
    starts: &["Ael", "Mor", "Sel", "Vae", "Ith", "Cal", "Eph", "Lir", "Ozy", "Thal", "Ner", "Ari"],
    middles: &["a", "e", "i", "o", "an", "el", "ir", "us"],
    ends: &["andor", "ethis", "oriel", "amun", "ixa", "aris", "eth", "ion", "ael", "ondra", "ys", "esh"],
};

const ALIEN: Syllables = Syllables {
    starts: &["Xo", "Uu", "Iq", "Zhe", "Oum", "Ny", "Qua", "Ee", "Vli", "Hum", "Tlo", "Aio"],
    middles: &["o", "uu", "i", "mm", "e", "li", "ou"],
    ends: &["loq", "mun", "xi", "bhe", "oon", "iq", "zul", "nou", "eem", "vli", "pto", "hahn"],
};

fn syllables(voice: Voice) -> &'static Syllables {
    match voice {
        Voice::Beast => &BEAST,
        Voice::Serpent => &SERPENT,
        Voice::Bug => &BUG,
        Voice::Bird => &BIRD,
        Voice::Dead => &DEAD,
        Voice::Lofty => &LOFTY,
        Voice::Alien => &ALIEN,
    }
}

/// Words in a species name that make it hiss, outside the serpent group
/// (all of which does): reptiles and other long wet things.
const SERPENT_WORDS: &[&str] = &[
    "snake",
    "cobra",
    "python",
    "lizard",
    "komodo dragon",
    "crocodile",
    "chameleon",
    "salamander",
    "leech",
    "lizardman",
    "titanoboa",
    "sarcosuchus",
    "mosasaurus",
    "nothosaurus",
    "elasmosaurus",
    "kronosaurus",
    "ichthyosaurus",
    "tanystropheus",
];

/// Species that sound like birds (and the other fliers that shriek).
const BIRD_WORDS: &[&str] = &[
    "eagle",
    "owl",
    "crow",
    "vulture",
    "harpy",
    "phoenix",
    "thunderbird",
    "ostrich",
    "cassowary",
    "peryton",
    "cockatrice",
    "griffin",
    "hippogriff",
    "bat",
    "pteranodon",
    "quetzalcoatlus",
    "dimorphodon",
    "anurognathus",
    "microraptor",
    "roc",
    "chamrosh",
    "impundulu",
    "bird",
    "anzu",
    "gandaberunda",
    "simurgh",
    "ziz",
    "gamayun",
    "cockatoo",
    "magpie",
    "raven",
    "pelican",
    "falcon",
    "archaeopteryx",
    "hatzegopteryx",
    "tengu",
    "siren",
    "crane",
];

/// The dead and the things that feed on them (every species of the
/// undead group sounds dead too).
const DEAD_WORDS: &[&str] = &[
    "zombie",
    "skeleton",
    "ghoul",
    "lich",
    "wendigo",
    "dullahan",
    "will-o'-wisp",
    "barghest",
    "nuckelavee",
    "hand of glory",
];

/// Which voice names a creature of `species`; `clever` is whether its
/// body has intelligence tier 3.
pub fn voice(species: Species, clever: bool) -> Voice {
    let name = species.name();
    let has = |words: &[&str]| name.split([' ', '-']).any(|w| words.contains(&w)) || words.contains(&name);
    if has(DEAD_WORDS) || species.group() == Group::Undead {
        Voice::Dead
    } else if clever || species.group() == Group::Celestial {
        Voice::Lofty
    } else if species.group() == Group::Serpent || has(SERPENT_WORDS) {
        Voice::Serpent
    } else if species.group() == Group::Arthropod || matches!(name, "spiderling" | "clockwork beetle") {
        Voice::Bug
    } else if has(BIRD_WORDS) {
        Voice::Bird
    } else {
        Voice::Beast
    }
}

fn pick(rng: &mut Rng, from: &[&'static str]) -> &'static str {
    from[rng.index(from.len())]
}

/// Glue two pieces without three of the same letter in a row or a
/// doubled vowel pair like "aa" across the join.
fn join(front: &mut String, piece: &str) {
    let last = front.chars().last();
    let first = piece.chars().next();
    if let (Some(a), Some(b)) = (last, first) {
        let vowel = |c: char| "aeiouy".contains(c.to_ascii_lowercase());
        if a.eq_ignore_ascii_case(&b) && (vowel(a) || front.ends_with(&format!("{a}{a}"))) {
            front.push_str(&piece[b.len_utf8()..]);
            return;
        }
        // Two vowels meeting: the front one goes ("Zuga" + "og" is
        // "Zugog"), unless it is all the front has after its first letter.
        if vowel(a) && vowel(b) && front.len() > 2 {
            front.pop();
        }
    }
    front.push_str(piece);
}

/// One name in `voice`: a start, sometimes a middle, and an end.
pub fn generate(voice: Voice, rng: &mut Rng) -> String {
    let s = syllables(voice);
    let mut name = pick(rng, s.starts).to_string();
    // GUESS: a third of names get a middle syllable.
    if rng.percent(33) {
        join(&mut name, pick(rng, s.middles));
    }
    join(&mut name, pick(rng, s.ends));
    no_triples(&name)
}

/// "Ysssa" to "Yssa": no letter three times running.
fn no_triples(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        let mut tail = out.chars().rev();
        if tail.next().is_some_and(|a| a.eq_ignore_ascii_case(&c))
            && tail.next().is_some_and(|b| b.eq_ignore_ascii_case(&c))
        {
            continue;
        }
        out.push(c);
    }
    out
}

/// The name of a swarm guardian, from one name in its voice: "Grishak's pack".
/// GUESS: the word for each voice.
pub fn pack_name(voice: Voice, name: &str) -> String {
    let word = match voice {
        Voice::Beast => "pack",
        Voice::Serpent => "brood",
        Voice::Bug => "swarm",
        Voice::Bird => "flock",
        Voice::Dead => "host",
        Voice::Lofty => "circle",
        Voice::Alien => "cast",
    };
    format!("{name}'s {word}")
}

/// The random stream for name number `slot` in the run seeded `seed`.
/// Slots come from the floor and the creature's place on it, not its id,
/// so a floor's names are the same however the player got there.
pub fn stream(seed: u64, slot: u32) -> Rng {
    Rng::new(seed ^ (u64::from(slot) + 1).wrapping_mul(0xA24B_AED4_963E_E407))
}

/// A name for name slot `slot` that none of `taken` already has (tries
/// a few times, then accepts a repeat).
pub fn unique(voice: Voice, seed: u64, slot: u32, taken: &[&str]) -> String {
    let mut rng = stream(seed, slot);
    let mut name = generate(voice, &mut rng);
    for _ in 0..8 {
        if !taken.contains(&name.as_str()) {
            break;
        }
        name = generate(voice, &mut rng);
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voices_fit_the_species() {
        assert_eq!(voice(Species::Rat, false), Voice::Beast);
        assert_eq!(voice(Species::Snake, false), Voice::Serpent);
        assert_eq!(voice(Species::SpittingCobra, false), Voice::Serpent);
        assert_eq!(voice(Species::GiantAnt, false), Voice::Bug);
        assert_eq!(voice(Species::Eagle, false), Voice::Bird);
        assert_eq!(voice(Species::Roc, false), Voice::Bird);
        assert_eq!(voice(Species::StymphalianBird, false), Voice::Bird);
        assert_eq!(voice(Species::Zombie, false), Voice::Dead);
        assert_eq!(voice(Species::Lich, true), Voice::Dead);
        assert_eq!(voice(Species::Sphinx, true), Voice::Lofty);
        assert_eq!(voice(Species::Rat, true), Voice::Lofty);
        assert_eq!(voice(Species::Fafnir, false), Voice::Serpent);
        assert_eq!(voice(Species::KomodoDragon, false), Voice::Serpent);
        assert_eq!(voice(Species::Raven, false), Voice::Bird);
        assert_eq!(voice(Species::PeregrineFalcon, false), Voice::Bird);
        assert_eq!(voice(Species::BoneCrow, false), Voice::Dead);
        assert_eq!(voice(Species::Nuckelavee, false), Voice::Dead);
        assert_eq!(voice(Species::SacredScarab, false), Voice::Bug);
        assert_eq!(voice(Species::GiantFlytrap, false), Voice::Beast);
    }

    /// Every word in the lists belongs to some species: a typo or a renamed
    /// creature shows up here.
    #[test]
    fn every_voice_word_names_a_species() {
        for w in SERPENT_WORDS.iter().chain(BIRD_WORDS).chain(DEAD_WORDS) {
            let used = |s: &Species| s.name() == *w || s.name().split([' ', '-']).any(|x| x == *w);
            assert!(Species::ALL.iter().any(used), "no species is called {w}");
        }
    }

    #[test]
    fn names_are_capitalised_short_and_tidy() {
        for v in [Voice::Beast, Voice::Serpent, Voice::Bug, Voice::Bird, Voice::Dead, Voice::Lofty] {
            for seed in 0..300 {
                let n = generate(v, &mut Rng::new(seed));
                assert!(n.chars().next().unwrap().is_ascii_uppercase(), "{n}");
                assert!(n.chars().all(|c| c.is_ascii_alphabetic()), "{n}");
                assert!((3..=12).contains(&n.len()), "{n}");
                let lower = n.to_ascii_lowercase();
                let b = lower.as_bytes();
                assert!(!b.windows(3).any(|w| w[0] == w[1] && w[1] == w[2]), "triple letter in {n}");
            }
        }
    }

    #[test]
    fn same_seed_and_id_give_the_same_name() {
        assert_eq!(unique(Voice::Beast, 7, 12, &[]), unique(Voice::Beast, 7, 12, &[]));
        let names: std::collections::HashSet<String> = (0..40).map(|id| unique(Voice::Beast, 7, id, &[])).collect();
        assert!(names.len() > 25, "too many repeats: {names:?}");
    }

    #[test]
    fn unique_avoids_names_already_taken() {
        let first = unique(Voice::Bug, 3, 5, &[]);
        assert_ne!(unique(Voice::Bug, 3, 5, &[first.as_str()]), first);
    }
}
#[cfg(test)]
mod sample {
    #[test]
    #[ignore]
    fn print_samples() {
        use super::*;
        for v in [Voice::Beast, Voice::Serpent, Voice::Bug, Voice::Bird, Voice::Dead, Voice::Lofty] {
            let names: Vec<String> = (0..14).map(|s| generate(v, &mut Rng::new(s))).collect();
            println!("{v:?}: {}", names.join(", "));
        }
    }
}
