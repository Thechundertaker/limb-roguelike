//! The run's two conquerors (Chig): the condemned prisoner and the Sergeant.
//! They are built like the other aliens (`alien_builder`), each round special
//! parts that nobody else has (`conqueror_parts`).

use super::alien_builder::{aliens_of_run, grow, Alien, NAME_SLOTS};
use super::conqueror_parts::CONQUEROR_PARTS;
use crate::body::*;
use crate::names::{self, Voice};
use crate::rng::Rng;

/// Sets the conquerors' dice apart from the run's own and from the five
/// aliens', so that these stay as they are for a given seed.
const CONQUEROR_SEED: u64 = 0xC09E_4A7D_15F3_82B7;

/// How much more damage they do than their parts would, as a share. GUESS.
const MORE_DAMAGE: f32 = 1.0;
/// The speed they gain a floor, past the first few. GUESS.
const SPEED_A_FLOOR: i32 = 21;
const SLOW_FLOORS: u32 = 7;
/// The Sergeant's speed over the prisoner's. GUESS.
const SERGEANT_FASTER: i32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conqueror {
    Prisoner,
    Sergeant,
}

impl Conqueror {
    pub const ALL: [Conqueror; 2] = [Conqueror::Prisoner, Conqueror::Sergeant];

    /// How many special parts they have (Chig).
    pub fn special_parts(self) -> usize {
        match self {
            Conqueror::Prisoner => 1,
            Conqueror::Sergeant => 2,
        }
    }

    /// What makes them a match for a player on floor `depth`, who outgrows
    /// anything a budget buys. GUESS, from `sim_aliens`
    /// (docs/balance/aliens.md).
    pub fn prowess(self, depth: u32) -> Prowess {
        let faster = match self {
            Conqueror::Prisoner => 0,
            Conqueror::Sergeant => SERGEANT_FASTER,
        };
        let speed = SPEED_A_FLOOR * depth.saturating_sub(SLOW_FLOORS) as i32 + faster;
        Prowess { damage: MORE_DAMAGE, accuracy: depth as i32, speed }
    }

    /// The same one whenever it is asked for in a run.
    pub fn of_run(self, seed: u64) -> Alien {
        let [prisoner, sergeant] = conquerors_of_run(seed);
        match self {
            Conqueror::Prisoner => prisoner,
            Conqueror::Sergeant => sergeant,
        }
    }
}

/// Both conquerors, with no special part in common.
fn conquerors_of_run(seed: u64) -> [Alien; 2] {
    let mut rng = Rng::new(seed ^ CONQUEROR_SEED);
    // `Rng`'s first rolls follow its seed closely (see `theme::on_offer`).
    for _ in 0..8 {
        rng.next_u64();
    }
    let mut parts = CONQUEROR_PARTS.to_vec();
    let mut names: Vec<&'static str> = aliens_of_run(seed).iter().map(|a| a.name).collect();
    Conqueror::ALL.map(|who| {
        let special: Vec<_> = (0..who.special_parts()).map(|_| parts.swap_remove(rng.index(parts.len()))).collect();
        let name = names::unique(Voice::Alien, seed, NAME_SLOTS + names.len() as u32, &names);
        let name = crate::mutate::intern(&name);
        names.push(name);
        Alien { name, grown: grow(core_for(&special, &mut rng), &special, &mut rng) }
    })
}

/// A kind of core that isn't one of the special parts' own: a torso among them
/// becomes the body's only one.
fn core_for(special: &[&'static PartDef], rng: &mut Rng) -> Category {
    let torso = special.iter().any(|d| d.category == Category::Structural);
    let cores: Vec<Category> = Category::ALL.into_iter().filter(|c| !(torso && *c == Category::Structural)).collect();
    cores[rng.index(cores.len())]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::alien_builder::ALIEN_PARTS_WORN;
    use crate::creatures::alien_parts::ALIEN_PARTS;
    use crate::test_util::par_seeds;

    fn special(body: &Body) -> Vec<&Part> {
        body.parts.iter().filter(|p| p.conqueror_rule().is_some()).collect()
    }

    #[test]
    fn a_run_has_the_same_two_conquerors_with_special_parts_of_their_own() {
        par_seeds(0..300, |seed| {
            let mut rules = Vec::new();
            let mut names: Vec<_> = aliens_of_run(seed).iter().map(|a| a.name).collect();
            for who in Conqueror::ALL {
                let alien = who.of_run(seed);
                assert!(!names.contains(&alien.name), "seed {seed}");
                names.push(alien.name);
                for budget in [1.0, 60.0, 900.0] {
                    let (body, _) = alien.body(budget);
                    let look = |b: &Body| b.parts.iter().map(|p| (p.id, p.def.name, p.max_hp())).collect::<Vec<_>>();
                    assert_eq!(look(&body), look(&who.of_run(seed).body(budget).0));
                    assert!((ALIEN_PARTS_WORN.0..=ALIEN_PARTS_WORN.1).contains(&body.parts.len()));
                    let has = special(&body);
                    assert_eq!(has.len(), who.special_parts(), "seed {seed}, {who:?} at {budget}");
                    let core = body.core.expect("a core");
                    assert!(has.iter().all(|p| p.id != core && !p.broken && p.hp == p.max_hp()));
                    assert!(body.is_alive() && body.intelligence_tier() == 4);
                    assert!(body.attacks().iter().any(|a| a.range.is_none()) && body.speed() > 40);
                    if budget == 1.0 {
                        rules.extend(has.iter().filter_map(|p| p.conqueror_rule()));
                    }
                }
            }
            for (i, r) in rules.iter().enumerate() {
                assert!(!rules[..i].contains(r), "seed {seed}: {r:?} twice");
            }
        });
    }

    #[test]
    fn they_grow_with_the_floor_in_what_no_budget_buys() {
        let (body, _) = Conqueror::Prisoner.of_run(3).body(60.0);
        let mut deep = body.clone();
        deep.prowess = Conqueror::Prisoner.prowess(20);
        assert_eq!(deep.speed(), body.speed() + 13 * SPEED_A_FLOOR);
        for (plain, better) in body.attacks().iter().zip(deep.attacks()) {
            assert_eq!(better.accuracy, plain.accuracy + 20);
            assert!(better.damage.1 >= plain.damage.1);
        }
        assert!(Conqueror::ALL.iter().all(|c| c.prowess(1).speed >= 0));
        assert!(Conqueror::Sergeant.prowess(20).speed > Conqueror::Prisoner.prowess(20).speed);
    }

    #[test]
    fn special_parts_sit_where_they_belong() {
        let seen = par_seeds(0..300, |seed| {
            let mut seen = Vec::new();
            for who in Conqueror::ALL {
                let (body, _) = who.of_run(seed).body(60.0);
                for p in special(&body) {
                    let holder = body.parent(p.id).expect("held");
                    let rule = p.conqueror_rule().expect("special");
                    match rule {
                        ConquerorRule::Claims => assert_eq!(holder.category(), Category::Limb),
                        ConquerorRule::BindsByOath => assert_eq!(holder.category(), Category::Head),
                        ConquerorRule::Shields => assert_eq!(body.core, Some(holder.id)),
                        _ => assert_eq!(holder.category(), Category::Structural, "{}", p.def.name),
                    }
                    seen.push(rule);
                }
            }
            seen
        });
        for rule in ConquerorRule::ALL {
            assert!(seen.iter().flatten().any(|r| *r == rule), "{rule:?} never comes up");
        }
    }

    /// Nobody can win one (Chig): the lists that feed picks, bosses, growth
    /// and the other aliens don't have them.
    #[test]
    fn special_parts_are_in_no_other_list() {
        for def in CONQUEROR_PARTS {
            assert!(!ALIEN_PARTS.iter().chain(ALL_PARTS).any(|d| std::ptr::eq(*d, *def) || d.name == def.name));
        }
        let rules: Vec<_> = CONQUEROR_PARTS.iter().map(|d| Part::new(1, d, d.natural).conqueror_rule()).collect();
        assert_eq!(rules, ConquerorRule::ALL.map(Some));
    }
}
