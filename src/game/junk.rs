//! Junk: broken pieces of the dungeon's machinery that lie about in place of
//! a few rocks, and the chips under the aliens' skin (Chig, 2026-12-26). A
//! piece throws like a rock and does nothing else. What the player makes of
//! it depends on their mind: junk below tier 3, some purpose at tier 3, what
//! it really is at tier 4.
//!
//! `Game::read_junk` writes the reader's tier on every piece, so that each
//! line and screen that asks one for its name gets it as the player knows it.

use super::*;
use crate::creatures::alien_builder::aliens_of_run;
use crate::creatures::conqueror_builder::Conqueror;
use crate::items::GearDef;
use crate::names::Name;
use crate::subject_code::{code, scrambled};

/// One rock in this many is junk instead. GUESS.
const JUNK_ONE_IN: usize = 40;
/// Sets the dice for junk apart from the run's own, so floors, creatures and
/// gear are as they would be without it.
const JUNK_SEED: u64 = 0x1055_EC1A_C0B0_0CA1;
/// The same for the order its kinds come up in.
const ORDER_SEED: u64 = 0x5EA1_9E55_0DD5_C047;
/// The same for the aliens' crimes.
const CRIME_SEED: u64 = 0xDEAD_0C41_3E5C_819B;
/// The same for the condemned conqueror's.
const CONQUEROR_CRIME_SEED: u64 = 0xBAD0_0A7E_5B10_0D1E;
/// Sets the dice for the codes on subject tags apart.
const TAG_SEED: u64 = 0x7A65_0FF1_5E1F_0C0D;
/// The truth of a subject tag, before the code itself.
const OTHER_CODE: &str = "It has somebody else's code on it.";
/// The fewest and the most crimes on a chip. GUESS.
const CRIMES: (usize, usize) = (2, 3);
/// The intelligence tier that sees a purpose, and the one that sees it all.
const SEES_PURPOSE: u32 = 3;
const SEES_ALL: u32 = 4;

/// A kind of junk: the item, called what a dull mind calls it, and what
/// better minds make of it.
pub struct Piece {
    pub def: GearDef,
    purpose: &'static str,
    /// What it is called by a mind that sees it all.
    real_name: &'static str,
    truth: &'static str,
}

const fn piece(name: &'static str, purpose: &'static str, real_name: &'static str, truth: &'static str) -> Piece {
    Piece { def: items::like_a_rock(name), purpose, real_name, truth }
}

/// What lies about in place of rocks.
pub static PIECES: [Piece; 12] = [
    piece(
        "round junk",
        "An eye, but a made one. It was meant to watch.",
        "loose camera",
        "Number two, reported missing. Still sending.",
    ),
    piece("looped junk", "A stamped band meant to strap around a limb.", "subject tag", OTHER_CODE),
    piece(
        "bristly junk",
        "A squat disc that scrubbed floors in circles.",
        "floor cleaner",
        "It swept one corner until its wheels wore off.",
    ),
    piece(
        "heavy junk",
        "A tool for joining flesh to flesh.",
        "stapler head",
        "From an automatic surgeon. Good for 10,000 joins. It has done 10,412.",
    ),
    piece(
        "cold junk",
        "A sealed box built to keep flesh cold.",
        "storage capsule",
        "\"One arm, good. Return by conveyor.\"",
    ),
    piece(
        "toothed junk",
        "A grate that caught the big scraps and let the rest through.",
        "mulch filter",
        "Blocked with teeth. Replacement ordered 212 years ago.",
    ),
    piece(
        "stamped junk",
        "A heavy die made to stamp the same seal again and again.",
        "seal press",
        "It makes one for every guardian.",
    ),
    piece("hollow junk", "A box built to play recorded noise.", "cave speaker", "Plays dripping water, loop 4 of 9."),
    piece("glassy junk", "A dimmed lamp made to hang overhead.", "ceiling lamp", "The bored voted for \"gloomy\"."),
    piece(
        "ticking junk",
        "A dialled counter that stopped mid-tally.",
        "odds counter",
        "It works out your chances after every wound.",
    ),
    piece(
        "pointed junk",
        "It measured whoever it touched.",
        "conqueror's probe",
        "It grades subjects for the empire. Last grade: \"not yet\".",
    ),
    piece("gritty junk", "A hopper built to drop things at set intervals.", "rock dispenser", "Set to two a room."),
];

/// What an alien leaves behind. Its truth is what is `Written` on it.
static CHIP: Piece = piece("thin junk", "A chip. It was under the alien's skin.", "criminal chip", "");

/// What the compass on the conquerors' ship looks like until the player has it
/// (`ship`, Chig): one more piece of junk to any mind.
static SHUT_CASE: Piece =
    piece("dented junk", "A small round case, shut tight.", "instrument case", "A small round case, shut tight.");

/// What the condemned prisoner may have done (Chig: a conqueror is judged by
/// honour only, and by what it owes its equals).
const CRIMES_OF_CONQUERORS: [&str; 12] = [
    "breaking an oath sworn to another conqueror",
    "attacking under a truce",
    "denying a debt of blood",
    "killing a rival before the duel began",
    "poisoning a rival's crew",
    "refusing a challenge from an equal",
    "claiming a world another had taken",
    "killing those who had surrendered to another",
    "taking credit for another's victory",
    "giving a rival's battle plans to the enemy",
    "leaving an ally to die in a siege",
    "plotting with the bored against a conqueror",
];

/// The serious crimes of those who want for nothing (Chig: every alien in
/// The proof and Freedom is one of the bored, and only aliens count as
/// people to them). Eight each against minds, bodies, everyone and history.
const CRIMES_OF_THE_BORED: [&str; 32] = [
    "permanent murder, all backups destroyed",
    "copying a mind without consent",
    "torture of a copied mind",
    "rewriting another's memories",
    "enslaving a thinking machine",
    "trapping a mind in a single moment",
    "removing a mind's ability to refuse",
    "trading in stolen memories",
    "theft of a living body",
    "living as somebody they had killed",
    "breeding thinking beings for slavery",
    "releasing a designed plague",
    "growing people for their organs",
    "remaking a body against its owner's will",
    "keeping the dying alive for display",
    "sterilising a population",
    "engineering a famine",
    "seizing a city's fabricators",
    "sabotage of a habitat's air",
    "releasing machines that copy themselves",
    "addicting a whole population",
    "destroying an inhabited world for sport",
    "putting out a star",
    "cutting a world off from all others",
    "erasing the last record of a people",
    "burning an archive world",
    "forging the history of a world",
    "killing the last speaker of a language",
    "levelling the ruins of a dead civilisation",
    "altering the testimony of the dead",
    "hiding a genocide from the record",
    "melting down the relics of an extinct species",
];

fn all_pieces() -> impl Iterator<Item = &'static Piece> {
    PIECES.iter().chain([&CHIP, &SHUT_CASE])
}

/// Every kind of junk there is, for the save file to look up by name.
pub fn all_defs() -> impl Iterator<Item = &'static GearDef> {
    all_pieces().map(|p| &p.def)
}

/// What one piece says that others of its kind don't.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Written {
    /// Whose chip it is and what they did.
    Chip {
        #[serde(with = "crate::save::by_name")]
        name: Name,
        #[serde(with = "crate::save::by_name")]
        crimes: Vec<Name>,
    },
    /// Whose tag it is: a seed that is not the run's (`subject_code`).
    Tag(u64),
}

impl Written {
    fn text(&self) -> String {
        match self {
            Written::Chip { name, crimes } => {
                let what = if crimes.len() == 1 { "Crime" } else { "Crimes" };
                format!("Name: {name}. {what}: {}. Punishment: death.", crimes.join("; "))
            }
            Written::Tag(other) => format!("It has somebody else's code on it: {}.", code(*other)),
        }
    }
}

/// What a piece of junk holds besides its kind. Empty on all other gear.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct JunkState {
    /// The player's intelligence tier when they last looked (`read_junk`).
    reader: u32,
    /// Boxed, since every item carries this and few have any.
    written: Option<Box<Written>>,
}

impl Gear {
    fn junk_piece(&self) -> Option<&'static Piece> {
        all_pieces().find(|p| std::ptr::eq(&p.def, self.def))
    }

    pub fn is_junk(&self) -> bool {
        self.junk_piece().is_some()
    }

    /// Whether it is the compass, before the player has it (`ship`).
    pub fn is_compass(&self) -> bool {
        std::ptr::eq(self.def, &SHUT_CASE.def)
    }

    /// Whether it is what lies in every room: a rock, or junk in its place.
    pub fn is_litter(&self) -> bool {
        std::ptr::eq(self.def, &items::ROCK) || self.is_junk()
    }

    /// What the kind of item is called: junk by what the player knows of it.
    pub fn base_name(&self) -> &'static str {
        self.junk_piece().filter(|_| self.junk.reader >= SEES_ALL).map_or(self.def.name, |p| p.real_name)
    }

    /// What the player makes of a piece of junk. None for all other gear.
    pub fn junk_note(&self) -> Option<String> {
        let piece = self.junk_piece()?;
        Some(match (self.junk.reader, &self.junk.written) {
            (SEES_ALL.., Some(written)) => written.text(),
            (SEES_ALL.., None) => piece.truth.to_string(),
            (SEES_PURPOSE, _) => piece.purpose.to_string(),
            _ => "Junk. You can throw it.".to_string(),
        })
    }
}

/// Dice of their own for one purpose (`salt`) and one use of it.
fn dice(seed: u64, salt: u64, which: u64) -> Rng {
    let mut rng = Rng::new((seed ^ salt).wrapping_add(which.wrapping_mul(0x4000_0007)));
    // `Rng`'s first rolls follow its seed closely (see `theme::on_offer`).
    for _ in 0..8 {
        rng.next_u64();
    }
    rng
}

fn shuffle<T>(list: &mut [T], rng: &mut Rng) {
    for i in (1..list.len()).rev() {
        list.swap(i, rng.index(i + 1));
    }
}

/// The run's junk number `nth`: all twelve kinds in some order, then all
/// twelve again in another.
fn nth_piece(seed: u64, nth: u32) -> &'static Piece {
    let mut order: Vec<&Piece> = PIECES.iter().collect();
    let round = nth as usize / order.len();
    shuffle(&mut order, &mut dice(seed, ORDER_SEED, round as u64));
    order[nth as usize % PIECES.len()]
}

/// The seed of another subject than the run's own, for its tag number `which`.
fn other_subject(seed: u64, which: u32) -> u64 {
    let mut rng = dice(seed, TAG_SEED, u64::from(which));
    let other = scrambled(rng.next_u64());
    if other == seed {
        scrambled(rng.next_u64())
    } else {
        other
    }
}

/// What the run's alien number `which` did. No two of a run share a crime.
fn crimes_of(seed: u64, which: usize) -> Vec<Name> {
    let mut rng = dice(seed, CRIME_SEED, 0);
    let mut all = CRIMES_OF_THE_BORED;
    shuffle(&mut all, &mut rng);
    let count = CRIMES.0 + dice(seed, CRIME_SEED, 1 + which as u64).index(CRIMES.1 - CRIMES.0 + 1);
    all.into_iter().skip(which * CRIMES.1).take(count).collect()
}

/// What the run's condemned conqueror did: one thing (Chig).
fn crime_of_the_prisoner(seed: u64) -> Name {
    CRIMES_OF_CONQUERORS[dice(seed, CONQUEROR_CRIME_SEED, 0).index(CRIMES_OF_CONQUERORS.len())]
}

impl Game {
    /// The dice that turn this floor's rocks into junk.
    pub(super) fn junk_dice(&self) -> Rng {
        dice(self.seed, JUNK_SEED, u64::from(self.depth))
    }

    /// Something to lie on a floor: a rock, or now and then junk.
    pub(super) fn rock_or_junk(&mut self, dice: &mut Rng) -> Gear {
        let id = self.ids.next();
        if dice.index(JUNK_ONE_IN) != 0 {
            return Gear::new(id, &items::ROCK);
        }
        let piece = nth_piece(self.seed, self.junk_placed);
        self.junk_placed += 1;
        self.new_junk(id, piece, None)
    }

    fn new_junk(&self, id: PartId, piece: &'static Piece, written: Option<Written>) -> Gear {
        let tag = || (piece.truth == OTHER_CODE).then(|| Written::Tag(other_subject(self.seed, self.junk_placed)));
        let written = written.or_else(tag);
        let mut g = Gear::new(id, &piece.def);
        g.junk = JunkState { reader: self.player().body.intelligence_tier(), written: written.map(Box::new) };
        g
    }

    /// A piece of any kind, picked by `dice` (`ship`).
    pub(super) fn junk_on_the_ship(&mut self, dice: &mut Rng) -> Gear {
        let id = self.ids.next();
        self.new_junk(id, &PIECES[dice.index(PIECES.len())], None)
    }

    /// The compass, looking like junk (`ship`).
    pub(super) fn disguised_compass(&mut self) -> Gear {
        let id = self.ids.next();
        self.new_junk(id, &SHUT_CASE, None)
    }

    /// Hook in `dissolve_alien_parts`: a dead alien leaves the chip from
    /// under its skin where it died.
    pub(super) fn drop_chip(&mut self, idx: usize) {
        let Some(name) = self.actors[idx].rules.alien.own_name else { return };
        if name == Conqueror::Sergeant.of_run(self.seed).name {
            return; // he was no criminal
        }
        let crimes = if name == Conqueror::Prisoner.of_run(self.seed).name {
            vec![crime_of_the_prisoner(self.seed)]
        } else {
            let which = aliens_of_run(self.seed).iter().position(|a| a.name == name).unwrap_or(0);
            crimes_of(self.seed, which)
        };
        let written = Written::Chip { name, crimes };
        let id = self.ids.next();
        let chip = self.new_junk(id, &CHIP, Some(written));
        self.message(format!("It leaves something behind: {}.", chip.name()));
        self.floor_gear.push((self.actors[idx].pos, chip));
    }

    /// Let the player see all junk they could be shown as their mind is now:
    /// lying about, remembered or carried.
    pub(super) fn read_junk(&mut self) {
        let tier = self.player().body.intelligence_tier();
        let lying = self.floor_gear.iter_mut().map(|(_, g)| g);
        let seen = self.last_seen.iter_mut().flat_map(|m| m.gear_mut());
        lying.chain(&mut self.gear).chain(seen).filter(|g| g.is_junk()).for_each(|g| g.junk.reader = tier);
    }
}

#[cfg(test)]
impl Game {
    /// Junk of the kind a dull mind calls `name`, for tests outside `game`.
    pub fn test_junk(&mut self, name: &str) -> Gear {
        let piece = PIECES.iter().find(|p| p.def.name == name).expect("a kind of junk");
        let id = self.ids.next();
        self.new_junk(id, piece, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_subject_tag_never_shows_the_players_own_code() {
        for seed in (0..200).map(scrambled) {
            let other = other_subject(seed, 0);
            assert_ne!(other, seed);
            assert_eq!(code(other).len(), 7);
        }
        let mut g = Game::new(3);
        let mut tag = g.test_junk("looped junk");
        tag.junk.reader = SEES_ALL;
        let note = tag.junk_note().expect("junk has a note");
        assert!(note.starts_with("It has somebody else's code on it: ") && !note.contains(&code(3)), "{note}");
    }

    #[test]
    fn all_twelve_kinds_come_up_before_one_comes_twice() {
        for seed in 0..50 {
            for round in 0..3 {
                let mut names: Vec<&str> = (0..12).map(|i| nth_piece(seed, round * 12 + i).def.name).collect();
                names.sort_unstable();
                names.dedup();
                assert_eq!(names.len(), 12, "seed {seed}, round {round}");
            }
        }
        let first: std::collections::HashSet<&str> = (0..200).map(|s| nth_piece(s, 0).def.name).collect();
        assert_eq!(first.len(), 12, "any kind can come first");
    }

    #[test]
    fn every_alien_has_two_or_three_crimes_of_its_own() {
        let mut counts = [0; 4];
        for seed in 0..200 {
            let all: Vec<Name> = (0..5).flat_map(|i| crimes_of(seed, i)).collect();
            (0..5).for_each(|i| counts[crimes_of(seed, i).len()] += 1);
            let different: std::collections::HashSet<&Name> = all.iter().collect();
            assert_eq!(different.len(), all.len(), "seed {seed}: {all:?}");
        }
        assert!(counts[2] > 300 && counts[3] > 300, "{counts:?}");
        assert_eq!(counts[0] + counts[1], 0);
    }

    #[test]
    fn a_condemned_conqueror_did_one_of_twelve_things() {
        let did: std::collections::HashSet<Name> = (0..300).map(crime_of_the_prisoner).collect();
        assert_eq!(did.len(), CRIMES_OF_CONQUERORS.len());
        assert_eq!(crime_of_the_prisoner(5), crime_of_the_prisoner(5));
        let chip = Written::Chip { name: "Xo", crimes: vec![crime_of_the_prisoner(5)] };
        assert_eq!(chip.text(), format!("Name: Xo. Crime: {}. Punishment: death.", crime_of_the_prisoner(5)));
    }

    #[test]
    fn no_two_kinds_of_junk_share_a_name() {
        let names: std::collections::HashSet<&str> = all_pieces().flat_map(|p| [p.def.name, p.real_name]).collect();
        assert_eq!(names.len(), 28);
        assert!(all_pieces().all(|p| p.def.name.ends_with(" junk")));
    }
}
