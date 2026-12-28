//! Drawn-out fights: a boss's arena and the aliens' places have no way out,
//! so a fight there that neither side can win would never end. Once one
//! drags on, every hit does a little damage whatever armour or element it
//! meets, and more the longer it lasts (Chig, 2026-12-26). Everywhere else
//! armour may still stop a hit completely (Chig, 2026-12-23).
//!
//! The dungeon is the bored aliens' blood sport, so it is they who lose
//! patience: they boo for five turns, then let a red mist in (Chig). Nobody
//! watches on the conquerors' bridge or under the trial, so there the place
//! itself gives warning.
//!
//! Hooks: `tick_floor` (`drawn_out_tick`), `resolve_strike`, `harm_part` and
//! `tick_grips` (`least_damage`), `damage_vs`.

use super::alien_sounds::Strange;
use super::boss_floor::Phase;
use super::*;

/// Turns in which neither side gets worse off before armour gives way (Chig).
pub const STANDOFF_TURNS: u32 = 50;
/// Turns after which it does in any case: two sides that heal as fast as
/// they are hurt can go on for ever. GUESS.
pub const LONGEST_FIGHT: u32 = 500;
/// Turns until every hit does 1 damage more (Chig).
pub const WORSE_EVERY: u32 = 10;
/// Turns of booing before armour gives way (Chig).
pub const JEERING_TURNS: u32 = 5;
/// The mind it takes to tell that the crowd sits behind glass (Chig).
const KNOWS_GLASS_TIER: u32 = 3;

/// One turn of booing.
struct Jeer {
    /// What a dull mind makes of it: something far off, or behind a wall.
    heard: &'static str,
    /// The same to a mind that can tell there is glass, where that differs.
    through_glass: Option<&'static str>,
    /// What they shout, in their own script.
    shout: &'static str,
}

const fn jeer(heard: &'static str, shout: &'static str) -> Jeer {
    Jeer { heard, through_glass: None, shout }
}

const fn glass_jeer(heard: &'static str, through_glass: &'static str, shout: &'static str) -> Jeer {
    Jeer { heard, through_glass: Some(through_glass), shout }
}

/// They all sit behind one-way glass (Chig): heard, never seen, and nothing
/// of theirs gets through.
const JEERS: [Jeer; 10] = [
    glass_jeer(
        "Booing breaks out somewhere far away",
        "Booing breaks out behind the dark glass above you",
        "Boo! Are they fighting or dancing?",
    ),
    glass_jeer(
        "A chorus of jeers comes muffled through the wall",
        "A chorus of jeers comes muffled through the glass",
        "Hit it! Hit it! It has a face, hit that!",
    ),
    glass_jeer(
        "Something wet splats behind the wall, and a voice howls",
        "Something wet splats against the far side of the glass, and a voice howls",
        "I gave up a feeding for this!",
    ),
    jeer("Hundreds of feet start to stamp", "Blood! Blood! Blood!"),
    jeer("A shrill voice cuts through the booing", "Mist! Give them the mist!"),
    jeer("Slow, mocking applause comes from every side", "Wake me when a limb comes off!"),
    glass_jeer(
        "Someone far away blows a very long raspberry",
        "Someone behind the glass blows a very long raspberry",
        "My larva hits harder than that!",
    ),
    jeer("The booing swells until the walls hum", "Refund! Refund!"),
    jeer("A bored voice carries over all the others", "The last subject at least had the manners to die."),
    jeer("The crowd takes up a chant", "Soften them up! Soften them up!"),
];
/// What a place without a crowd does instead.
struct NoCrowd {
    /// Turn by turn. GUESS.
    warnings: [&'static str; JEERING_TURNS as usize],
    calms: &'static str,
    mist: &'static str,
}

const ON_THE_BRIDGE: NoCrowd = NoCrowd {
    warnings: [
        "Somewhere in the ship a pump starts.",
        "Vents slide open along the walls.",
        "A red light begins to turn above the great window.",
        "The air tastes of metal.",
        "Something hisses behind the consoles.",
    ],
    calms: "The vents slide shut again.",
    mist: "A thick red mist fills the bridge, everything feels softer.",
};
const AT_THE_CORE: NoCrowd = NoCrowd {
    warnings: [
        "Something under the floor starts to pump.",
        "Slits open along the white walls.",
        "The light in the room turns red.",
        "The air tastes of metal.",
        "Something hisses inside the walls.",
    ],
    calms: "The slits close again.",
    mist: "A thick red mist fills the chamber, everything feels softer.",
};
const JEERS_STOP: &str = "The booing dies down. They like that better.";
/// Chig's words.
const RED_MIST: &str = "A thick red mist fills the arena, everything feels softer.";
/// A side that gains this much HP in a turn healed on purpose, grew a part or
/// rose again, and is measured afresh. GUESS.
const FRESH_START_HP: i32 = 10;

/// One side's total HP over the fight.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Side {
    last: i32,
    lowest: i32,
}

impl Side {
    fn new(hp: i32) -> Side {
        Side { last: hp, lowest: hp }
    }

    /// Take in its HP now: whether it is worse off than ever, or starts afresh.
    fn note(&mut self, hp: i32) -> bool {
        let fresh = hp >= self.last + FRESH_START_HP;
        let news = fresh || hp < self.lowest;
        if news {
            self.lowest = hp;
        }
        self.last = hp;
        news
    }
}

/// How long the fight under way has gone on, and how long without progress.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DrawnOut {
    player: Side,
    foes: Side,
    turns: u32,
    quiet: u32,
    booing: bool,
    /// The turns they booed in this fight.
    booed: u32,
    /// Turns since armour gave way.
    given_way: Option<u32>,
}

impl Game {
    /// Who has to die before there is a way out, while the player is shut in
    /// with them.
    fn locked_in_with(&self) -> Vec<u32> {
        if let Some(fight) = self.alien_fights.now.as_ref().filter(|f| !f.over) {
            return fight.aliens.clone();
        }
        let boss = self.boss.iter().filter(|b| b.phase == Phase::Fighting).map(|b| b.id);
        boss.chain(self.the_copy()).collect()
    }

    /// Where nobody watches the fight.
    fn no_crowd(&self) -> Option<&'static NoCrowd> {
        if self.at_final_offer() {
            return Some(&ON_THE_BRIDGE);
        }
        self.copy_lives().then_some(&AT_THE_CORE)
    }

    /// Once per player turn.
    pub(super) fn drawn_out_tick(&mut self) {
        let foes = self.locked_in_with();
        if foes.is_empty() {
            self.drawn_out = None;
            return;
        }
        let total = |b: &Body| b.parts.iter().map(|p| p.hp).sum::<i32>();
        let me = total(&self.player().body);
        // A boss that lies dead until it rises again counts as 0.
        let them = foes.iter().filter_map(|id| self.actor(*id)).map(|a| total(&a.body)).sum();
        let fight = self.drawn_out.get_or_insert_with(|| DrawnOut {
            player: Side::new(me),
            foes: Side::new(them),
            turns: 0,
            quiet: 0,
            booing: false,
            booed: 0,
            given_way: None,
        });
        if let Some(turns) = &mut fight.given_way {
            *turns += 1;
            return;
        }
        fight.turns += 1;
        // Both sides take the turn in, so no `||` between the calls.
        let news = [fight.player.note(me), fight.foes.note(them)];
        fight.quiet = if news.contains(&true) { 0 } else { fight.quiet + 1 };
        let left = STANDOFF_TURNS.saturating_sub(fight.quiet).min(LONGEST_FIGHT.saturating_sub(fight.turns));
        let was_booing = fight.booing;
        fight.booing = (1..=JEERING_TURNS).contains(&left);
        if left == 0 {
            fight.given_way = Some(0);
            let mist = self.no_crowd().map_or(RED_MIST, |p| p.mist);
            self.tell_always(mist.to_string());
        } else if fight.booing {
            let which = fight.booed;
            fight.booed += 1;
            self.jeer(which);
        } else if was_booing {
            let calm = self.no_crowd().map_or(JEERS_STOP, |p| p.calms);
            self.tell_always(calm.to_string());
        }
    }

    /// The crowd's shout number `which` of this fight, or the place's warning.
    /// Each floor starts somewhere else in the crowd's list.
    fn jeer(&mut self, which: u32) {
        if let Some(place) = self.no_crowd() {
            return self.tell_always(place.warnings[which as usize % place.warnings.len()].to_string());
        }
        let from = self.seed.wrapping_add(self.depth as u64) % JEERS.len() as u64;
        let jeer = &JEERS[(from as usize + which as usize) % JEERS.len()];
        let knows = self.player().body.intelligence_tier() >= KNOWS_GLASS_TIER;
        let who = jeer.through_glass.filter(|_| knows).unwrap_or(jeer.heard);
        let shout = self.in_alien_script(jeer.shout);
        self.tell_always(format!("{who}: \"{shout}\""));
        self.cue_own(Sound::Alien(Strange::Speaks));
    }

    /// A line of the log that is never left out: it warns of what every hit
    /// is about to do.
    fn tell_always(&mut self, line: String) {
        let was = std::mem::replace(&mut self.mute, false);
        self.message(line);
        self.mute = was;
    }

    /// What every hit does at least, whatever stops it: 0 but in a fight that
    /// has dragged on.
    pub fn least_damage(&self) -> i32 {
        let turns = self.drawn_out.as_ref().and_then(|d| d.given_way);
        turns.map_or(0, |t| 1 + (t / WORSE_EVERY) as i32)
    }

    /// A hit's damage and what it mends instead, once that is taken in.
    pub(super) fn at_least(&self, (dmg, mends): (i32, Option<i32>)) -> (i32, Option<i32>) {
        match self.least_damage() {
            0 => (dmg, mends),
            least => (dmg.max(least), None),
        }
    }
}

/// For tests outside `game`.
#[cfg(test)]
impl Game {
    /// A turn of the fight in which nobody acts.
    pub fn test_drawn_out_turn(&mut self) {
        self.drawn_out_tick();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{bare_arena, graft, sturdy, sturdy_player};

    const MID: (i32, i32) = (20, 7);

    /// In red mist that does `least` damage a hit, next to a wolf.
    fn in_the_mist(least: u32) -> (Game, u32) {
        let mut g = bare_arena(1, MID);
        sturdy_player(&mut g);
        let wolf = sturdy(&mut g, Species::Wolf, (21, 7));
        let side = Side::new(0);
        let given_way = Some((least - 1) * WORSE_EVERY);
        g.drawn_out =
            Some(DrawnOut { player: side, foes: side, turns: 0, quiet: 0, booing: false, booed: 0, given_way });
        let id = g.actors[wolf].id;
        (g, id)
    }

    fn total(g: &Game) -> i32 {
        g.player().body.parts.iter().map(|p| p.hp).sum()
    }

    /// Stars and a boss's marked blows.
    #[test]
    fn what_falls_on_armour_gets_through_too() {
        let (mut g, wolf) = in_the_mist(4);
        g.actors[0].body.parts[0].organ.armour = 1000;
        let (head, before) = (g.player().body.parts[0].id, total(&g));
        g.hit_from_outside(0, head, 2, Some(Element::Fire), (wolf, "wolf"), "It hits");
        assert_eq!(total(&g), before - 4);
    }

    /// Someone who heals as fast as they are crushed or digested doesn't for long.
    #[test]
    fn a_grip_crushes_harder_in_the_mist() {
        for (least, lost) in [(1, 2), (5, 5)] {
            let (mut g, wolf) = in_the_mist(least);
            let part = g.actor(wolf).expect("there").body.parts[0].id;
            let grip = grab::Grip { by: wolf, part, damage: 2, who: "wolf", part_name: "wolf head", by_player: false };
            g.actors[0].rules.grab.held.push(grip);
            let before = total(&g);
            g.tick_grips(PLAYER_ID);
            assert_eq!(before - total(&g), lost);
        }
    }

    #[test]
    fn only_a_tier_three_mind_or_better_knows_of_the_glass() {
        let mut g = bare_arena(1, MID);
        let mut tiers = Vec::new();
        while !tiers.contains(&KNOWS_GLASS_TIER) {
            let tier = g.player().body.intelligence_tier();
            tiers.push(tier);
            g.log.clear();
            (0..JEERS.len() as u32).for_each(|i| g.jeer(i));
            let of_glass = g.log.iter().filter(|l| l.contains("glass")).count();
            let differ = JEERS.iter().filter(|j| j.through_glass.is_some()).count();
            assert_eq!(of_glass, if tier >= KNOWS_GLASS_TIER { differ } else { 0 }, "tier {tier}: {:?}", g.log);
            graft(&mut g, 0, &body::HUMAN_HEAD, None);
        }
        assert!(tiers.iter().any(|t| *t < KNOWS_GLASS_TIER));
    }
}
