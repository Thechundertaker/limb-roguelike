//! Feeding the floor (Chig, 2026-12-25): at the stairs down to a boss floor
//! the player may pour mulch into it. What lives there and on the four floors
//! after it then hits harder, and pays better: more score, better gear and
//! picks from the boss's body (`boss_picks`). The strength is the floor's,
//! never a creature's or a part's, so nothing here touches a body.

use super::boss_floor::BOSS_FLOOR_EVERY;
use super::*;

/// The most a floor can be fed (Chig).
pub const MAX_FED: u32 = 3;
/// What a level costs, times the boss floor's number (Chig).
pub const FEED_PRICE: u32 = 300;
/// Accuracy its creatures gain a level (Chig).
pub const FED_ACCURACY: i32 = 4;
/// Percent of damage their blows, shots and called stars gain a level (Chig).
pub const FED_DAMAGE: i32 = 80;
/// What kills score on a floor fed to each level (Chig).
pub const FED_SCORE: [f32; MAX_FED as usize + 1] = [1.0, 1.25, 1.5, 2.0];
/// How far a level moves a creature's threat colour toward red, where 1.0 is
/// all the way from green. GUESS: a level makes a creature about one and a
/// half times as strong, and twice is half the scale.
pub const FED_THREAT: f32 = 0.25;

/// The mulch it takes to feed the boss floor `depth` to `level`.
pub fn feed_price(depth: u32, level: u32) -> u32 {
    FEED_PRICE * depth * level
}

/// What a level does to creatures: "+4 accuracy, +80% damage".
pub fn fed_text(level: u32) -> String {
    format!("+{} accuracy, +{}% damage", FED_ACCURACY * level as i32, FED_DAMAGE * level as i32)
}

/// What the kills on a floor fed to `level` score, times their points.
pub fn fed_score(level: u32) -> f32 {
    FED_SCORE[level.min(MAX_FED) as usize]
}

/// The last floor that a meal at the boss floor `depth` lasts for.
pub fn fed_until(depth: u32) -> u32 {
    depth + BOSS_FLOOR_EVERY - 1
}

impl Game {
    // ---- At the stairs ----

    /// The player takes the way down `way` and feeds the floor there to
    /// `level`: pay for it. Gives how far the floor below is fed, since a meal
    /// lasts until the next boss floor (Chig).
    pub(super) fn feed_below(&mut self, way: Way, level: u32) -> Result<u32, String> {
        match way {
            Way::Floor(_) | Way::Stop(_) if level == 0 => return Ok(self.fed),
            Way::Boss(_) | Way::Trial(_) if level == 0 => return Ok(0),
            Way::Boss(_) if level <= MAX_FED => {}
            _ => return Err("There is nothing here to feed.".to_string()),
        }
        let price = feed_price(self.depth + 1, level);
        if self.mulch < price {
            return Err(format!("Feeding it that much takes {price} mulch, and you have {}.", self.mulch));
        }
        self.mulch -= price;
        self.message(format!("The dark below drinks {price} mulch. Something stirs."));
        self.cue_own(Sound::Handling(Handling::Mulch));
        Ok(level)
    }

    // ---- On the floor ----

    /// The level that strengthens a blow of `att` at `def`: only what belongs
    /// to the floor is fed, and only against the player and their allies.
    fn fed_against(&self, att: &Actor, def: &Actor) -> i32 {
        let yours = |a: &Actor| a.is_player() || a.allied();
        if yours(att) || att.unfed || !yours(def) {
            0
        } else {
            self.fed as i32
        }
    }

    /// Accuracy feeding adds to an attack.
    pub(super) fn fed_accuracy(&self, att: &Actor, def: &Actor) -> i32 {
        FED_ACCURACY * self.fed_against(att, def)
    }

    /// Damage `roll` of an attack, before armour, with what feeding adds.
    pub(super) fn fed_damage(&self, att: &Actor, def: &Actor, roll: i32) -> i32 {
        roll + (roll * FED_DAMAGE * self.fed_against(att, def) + 50) / 100
    }

    /// A creature's threat as it is shown: redder on a fed floor.
    pub fn shown_threat(&self, a: &Actor) -> f32 {
        a.threat + FED_THREAT * self.fed_against(a, self.player()) as f32
    }

    /// An item made on this floor: one quality step better on a fed one,
    /// whatever the level (Chig). It is the item the seed gives anyway with an
    /// affix more, rolled on a stream of its own so that nothing else on the
    /// floor moves.
    pub(super) fn feed_gear(&self, mut g: Gear) -> Gear {
        if self.fed > 0 {
            let mut own = Rng::new(self.rng.clone().next_u64() ^ g.id as u64);
            item_roll::one_step_better(&mut own, g.def, &mut g.roll);
            g.durability = g.max_durability();
        }
        g
    }

    /// The same for all a new creature holds, wears and carries. Only once it
    /// has them: what it can use doesn't depend on the feeding.
    pub(super) fn feed_creature_gear(&self, body: &mut Body, pack: &mut [Gear]) {
        let held = body.grips.iter_mut().map(|grip| &mut grip.gear);
        let worn = body.parts.iter_mut().flat_map(|p| p.armour.iter_mut().chain(p.ring.iter_mut()));
        for g in held.chain(worn).chain(pack) {
            *g = self.feed_gear(g.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Gear;
    use crate::save::{decode, encode};
    use crate::test_util::*;

    const MID: (i32, i32) = (25, 7);

    /// On the open stairs of floor `depth`, alone, with `mulch`.
    fn on_stairs(seed: u64, depth: u32, mulch: u32) -> Game {
        let mut g = Game::new(seed);
        g.enter_floor(depth);
        clear_the_way(&mut g);
        g.mulch = mulch;
        g
    }

    /// Nobody left on the floor, no loose parts, and the player on the stairs.
    fn clear_the_way(g: &mut Game) {
        g.actors.truncate(1);
        g.rules.rl3.risers.clear();
        g.floor.clear();
        g.followers.clear();
        if let Some(b) = g.boss.as_mut() {
            b.phase = boss_floor::Phase::Over;
        }
        g.actors[0].pos = g.stairs.expect("stairs");
    }

    fn feed(level: u32) -> Action {
        Action::DescendFed { boss: 0, level }
    }

    // ---- At the stairs ----

    #[test]
    fn a_level_costs_300_mulch_times_the_floor_and_too_little_buys_nothing() {
        assert_eq!([1, 2, 3].map(|level| feed_price(5, level)), [1500, 3000, 4500]);
        assert_eq!(feed_price(10, 3), 9000);
        for level in 1..=MAX_FED {
            let price = feed_price(5, level);
            let mut g = on_stairs(3, 4, price - 1);
            assert!(!g.player_act(feed(level)));
            assert_eq!((g.depth, g.mulch, g.fed), (4, price - 1, 0));
            g.mulch = price;
            assert!(g.player_act(feed(level)), "{:?}", g.log.last());
            assert_eq!((g.depth, g.fed), (5, level));
            assert!(g.mulch < 200, "only what rotted on the way: {}", g.mulch);
        }
    }

    #[test]
    fn only_a_boss_floor_eats_and_only_up_to_three_levels() {
        let mut g = on_stairs(3, 3, 100_000);
        assert!(!g.player_act(feed(1)), "floor 4 has no boss");
        let mut g = on_stairs(3, 4, 100_000);
        assert!(!g.player_act(feed(MAX_FED + 1)));
        assert_eq!((g.depth, g.mulch), (4, 100_000));
    }

    /// Chig: that floor and the four after, then you choose again.
    #[test]
    fn a_meal_lasts_until_the_next_boss_floor() {
        let mut g = on_stairs(5, 4, 100_000);
        assert!(g.player_act(feed(2)));
        assert_eq!(fed_until(5), 9);
        for depth in 6..=9 {
            clear_the_way(&mut g);
            assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
            assert_eq!((g.depth, g.fed), (depth, 2));
            g = decode(&encode(&g).expect("saves")).expect("loads");
        }
        clear_the_way(&mut g);
        assert!(g.player_act(Action::Descend));
        assert_eq!((g.depth, g.fed), (10, 0));
        assert_eq!(g.picks_left(), 0);
    }

    // ---- On the floor ----

    #[test]
    fn what_lives_there_hits_you_and_your_allies_harder_and_nobody_else() {
        let mut g = bare_arena(1, MID);
        let foe = sturdy(&mut g, Species::Wolf, (26, 7));
        let ally = sturdy(&mut g, Species::Ape, (26, 8));
        g.actors[ally].rules.b2.parent = Some(PLAYER_ID);
        let other = sturdy(&mut g, Species::Ape, (27, 8));
        assert!(g.actors[ally].allied());
        for level in 0..=MAX_FED {
            g.fed = level;
            let of = |a: usize, d: usize| {
                let (a, d) = (&g.actors[a], &g.actors[d]);
                (g.fed_accuracy(a, d), g.fed_damage(a, d, 10))
            };
            let fed = (4 * level as i32, 10 + 8 * level as i32);
            assert_eq!(of(foe, 0), fed);
            assert_eq!(of(foe, ally), fed);
            for (a, d) in [(foe, other), (0, foe), (ally, foe), (ally, 0)] {
                assert_eq!(of(a, d), (0, 10), "{a} at {d}, level {level}");
            }
        }
        g.actors[foe].unfed = true;
        assert_eq!(g.fed_against(&g.actors[foe], g.player()), 0, "it came down after you");
    }

    /// The bonus reaches real blows.
    #[test]
    fn a_fed_floor_costs_the_player_more_health() {
        let lost = |level: u32| -> i32 {
            let one = |seed| {
                let mut g = bare_arena(seed, MID);
                g.fed = level;
                sturdy_player(&mut g);
                let foe = sturdy(&mut g, Species::Wolf, (26, 7));
                g.actors[foe].energy = 0;
                g.actors[foe].mind.fixed = Some(Temperament::Aggressive);
                let hp = |g: &Game| g.player().body.parts.iter().map(|p| p.hp).sum::<i32>();
                let before = hp(&g);
                for _ in 0..20 {
                    g.player_act(Action::Wait);
                }
                before - hp(&g)
            };
            par_seeds(0..24, one).into_iter().sum()
        };
        let (plain, fed) = (lost(0), lost(3));
        assert!(plain > 0 && fed > 3 * plain, "{plain} unfed, {fed} fed");
    }

    #[test]
    fn a_follower_is_not_fed() {
        let mut g = bare_arena(1, MID);
        let foe = sturdy(&mut g, Species::Wolf, (26, 7));
        let actor = g.actors.remove(foe);
        let id = actor.id;
        assert!(!actor.unfed);
        g.fed = 3;
        g.arrive(actor);
        assert!(g.actor(id).expect("arrived").unfed);
    }

    #[test]
    fn an_alien_is_not_fed() {
        let mut g = bare_arena(1, MID);
        g.fed = 3;
        let id = g.add_alien(0, 60.0, (26, 7)).expect("one of five");
        assert!(g.actor(id).expect("there").unfed);
    }

    /// A star or a boss's marked blow is its owner's.
    #[test]
    fn what_falls_on_you_is_fed_by_whose_it_is() {
        let mut g = bare_arena(1, MID);
        sturdy_player(&mut g);
        let foe = sturdy(&mut g, Species::Wolf, (26, 7));
        let foe = g.actors[foe].id;
        g.fed = 2;
        let head = g.player().body.parts[0].id;
        let mut lost = |by: u32| {
            let before = g.player().body.part(head).expect("there").hp;
            g.hit_from_outside(0, head, 100, None, (by, "wolf"), "It hits");
            before - g.player().body.part(head).expect("there").hp
        };
        let (fed, plain) = (lost(foe), lost(9_999));
        assert!(plain > 0 && fed == plain + 160, "{fed} fed, {plain} plain");
    }

    #[test]
    fn kills_on_a_fed_floor_score_more_and_a_boss_twice_that() {
        for (level, times) in [(0, 1.0), (1, 1.25), (2, 1.5), (3, 2.0)] {
            let mut g = on_stairs(3, 4, 100_000);
            let way = if level == 0 { Action::Descend } else { feed(level) };
            assert!(g.player_act(way));
            let boss = g.actors[1].clone();
            assert!(g.is_floor_boss(boss.id));
            assert!((g.kill_score(&boss) - 2.0 * times * boss.points).abs() < 0.01);
            let other = Actor { id: 9_999, ..boss };
            assert!((g.kill_score(&other) - times * other.points).abs() < 0.01);
        }
    }

    #[test]
    fn a_fed_creature_looks_more_dangerous() {
        let mut g = bare_arena(1, MID);
        let foe = sturdy(&mut g, Species::Wolf, (26, 7));
        g.actors[foe].threat = 0.1;
        g.fed = 2;
        assert!((g.shown_threat(&g.actors[foe]) - 0.6).abs() < 1e-4);
        g.actors[foe].unfed = true;
        assert!((g.shown_threat(&g.actors[foe]) - 0.1).abs() < 1e-4);
    }

    // ---- What the floor holds ----

    fn all_gear(g: &Game) -> Vec<Gear> {
        let held = g.actors.iter().skip(1).flat_map(|a| {
            let worn = a.body.parts.iter().filter_map(|p| p.armour.clone());
            a.body.grips.iter().map(|x| x.gear.clone()).chain(worn).chain(a.mind.pack.clone()).collect::<Vec<_>>()
        });
        let racks = match g.boss.as_ref().map(|b| &b.gimmick) {
            Some(boss_gimmicks::Gimmick::Racks { racks, .. }) => racks.iter().flat_map(|r| r.holds.clone()).collect(),
            _ => Vec::new(),
        };
        let mut all: Vec<Gear> = g.floor_gear.iter().map(|x| x.1.clone()).chain(held).chain(racks).collect();
        all.sort_by_key(|x| x.id);
        all
    }

    /// Chig: feeding changes neither rooms nor creatures, and gear is one
    /// quality step better, whatever the level.
    #[test]
    fn a_fed_floor_is_the_same_floor_with_better_gear() {
        let steps: Vec<usize> = par_seeds(0..40, |seed| {
            let floor = |fed| {
                let mut g = Game::new(seed);
                g.fed = fed;
                g.enter_floor(5 + (seed % 5) as u32);
                g
            };
            let plain = floor(0);
            let base = all_gear(&plain);
            let mut better = 0;
            for level in 1..=MAX_FED {
                let fed = floor(level);
                assert_eq!(fed.rng_state(), plain.rng_state(), "seed {seed}");
                assert_eq!(fed.stairs, plain.stairs);
                let who = |g: &Game| g.actors.iter().map(|a| (a.id, a.species, a.pos)).collect::<Vec<_>>();
                assert_eq!(who(&fed), who(&plain));
                let gear = all_gear(&fed);
                assert_eq!(gear.len(), base.len(), "seed {seed}");
                better = 0;
                for (a, b) in base.iter().zip(&gear) {
                    // Not their ids: the boss's alien parts take some.
                    assert_eq!((a.def.name, a.roll.material), (b.def.name, b.roll.material));
                    assert!(b.roll.affixes.starts_with(&a.roll.affixes), "seed {seed}: {} to {}", a.name(), b.name());
                    let step = b.roll.affixes.len() - a.roll.affixes.len();
                    // Weapons a species is born with (floor 0) stay plain.
                    let can = a.def.rolled && a.roll.floor > 0 && a.roll.quality() < 3 && a.roll.unique.is_none();
                    assert_eq!(step, usize::from(can), "seed {seed}: {} to {}", a.name(), b.name());
                    better += step;
                }
            }
            better
        });
        assert!(steps.into_iter().sum::<usize>() > 200);
    }
}
