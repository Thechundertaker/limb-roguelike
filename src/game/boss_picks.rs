//! What a fed boss gives on top of its drops (Chig, 2026-12-25): one pick per
//! feeding level from its body as it was at its best. The picks come before
//! the natural drops, so the corpse holds together until the last one is
//! taken: a part you picked doesn't also roll to rot or drop (GUESS). They
//! wait on the floor while the player does something else, but not past the
//! stairs (GUESS). The screen is `ui::boss_picks`.

use super::boss_floor::{BossFight, Phase};
use super::cutting::Rot;
use super::*;

/// The picks from a floor's boss.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Picks {
    pub left: u32,
    /// The boss as it was at its best, with the heads anyone else would
    /// have, and no gear.
    pub best: Box<Actor>,
    /// Which of its parts were taken.
    pub taken: Vec<PartId>,
    corpse: Option<Corpse>,
}

/// What was left of the boss when it died, waiting for the last pick.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Corpse {
    pos: (i32, i32),
    parts: Vec<Part>,
    /// Those that drop for sure.
    intact: Vec<PartId>,
    /// An organ takes the place of the first part that rots.
    organ: bool,
    /// Mulch it gives, in percent (a Harvesting weapon and greedy parts give more).
    mulch: u32,
}

/// The boss without what only a boss has, whole and without its gear.
fn at_its_best(boss: &Actor) -> Box<Actor> {
    let mut best = boss.clone();
    let minds: Vec<PartId> = best.body.parts.iter().filter(|p| p.never_drops()).map(|p| p.id).collect();
    for id in minds {
        best.body.destroy(id);
    }
    best.body.strip_gear();
    for p in &mut best.body.parts {
        p.fortified = 0;
        p.hp = p.max_hp();
        // As in the pack: nothing holds an alien part back until it is worn.
        p.def = body::whole_part(p.def);
    }
    best.potion = None;
    best.mind = Mind::default();
    Box::new(best)
}

impl Game {
    /// Keep what the picks are made from, as a fed floor's boss spawns.
    pub(super) fn plan_picks(&self, boss: u32) -> Option<Picks> {
        let best = self.actor(boss).filter(|_| self.fed > 0).map(at_its_best)?;
        Some(Picks { left: self.fed, best, taken: Vec::new(), corpse: None })
    }

    /// The picks the player can make now: the boss is dead and some are left.
    pub fn picks(&self) -> Option<&Picks> {
        let over = self.boss.as_ref().filter(|b| b.phase == Phase::Over)?;
        over.picks.as_ref().filter(|p| p.left > 0)
    }

    /// How many picks the player can make now.
    pub fn picks_left(&self) -> u32 {
        self.picks().map_or(0, |p| p.left)
    }

    /// Hook in `cut_inner` for the loose parts of a creature that died for good:
    /// a boss with picks to give holds together, and none come back.
    pub(super) fn hold_corpse(
        &mut self,
        idx: usize,
        killer: &str,
        parts: Vec<Part>,
        intact: &[PartId],
        organ: bool,
    ) -> Vec<Part> {
        let mulch = self.greedy_mulch(killer, self.harvested_mulch(idx, false, 100));
        let (id, pos) = (self.actors[idx].id, self.actors[idx].pos);
        match self.boss.as_mut() {
            Some(BossFight { id: boss, picks: Some(p), .. }) if *boss == id => {
                p.corpse = Some(Corpse { pos, parts, intact: intact.to_vec(), organ, mulch });
                Vec::new()
            }
            _ => parts,
        }
    }

    /// Whether the corpse of the creature `id` waits for the picks.
    pub(super) fn corpse_held(&self, id: u32) -> bool {
        let boss = self.boss.as_ref().filter(|b| b.id == id);
        boss.and_then(|b| b.picks.as_ref()).is_some_and(|p| p.corpse.is_some())
    }

    /// `Action::TakePick`: a fresh copy of the boss's part `part`, at full HP,
    /// for the pack, or the player's tile if it is full.
    pub(super) fn take_pick(&mut self, part: PartId) -> Result<(), String> {
        let picks = self.picks().ok_or("There is nothing to pick from.")?;
        if picks.taken.contains(&part) {
            return Err("You have taken that one already.".to_string());
        }
        let picked = picks.best.body.part(part).ok_or("The boss had no such part.")?;
        let (def, read_as) = (picked.def, picked.read_as);
        let mut fresh = Part::grown(self.ids.next(), def);
        fresh.read_as = read_as;
        let place = if self.carried() < self.capacity() { "" } else { " Your pack is full: it lies at your feet." };
        self.message(format!("You take the {}, as good as new.{place}", fresh.name()));
        self.cue_own(Sound::Handling(Handling::Handle));
        self.stash(fresh);
        if let Some(picks) = self.boss.as_mut().and_then(|b| b.picks.as_mut()) {
            picks.left -= 1;
            picks.taken.push(part);
            if let Some(corpse) = &mut picks.corpse {
                corpse.parts.retain(|p| p.id != part);
            }
        }
        if self.picks_left() == 0 {
            self.settle_corpse();
        }
        Ok(())
    }

    /// The boss's corpse falls apart as any other does: each part left of it
    /// rots or drops where it died.
    pub(super) fn settle_corpse(&mut self) {
        let picks = self.boss.as_mut().and_then(|b| b.picks.as_mut());
        let Some(corpse) = picks.and_then(|p| p.corpse.take()) else { return };
        let Corpse { pos, parts, intact, organ, mulch } = corpse;
        let Rot { mulched, amount, dropped, .. } = self.rot_or_drop(pos, parts, &intact, false, organ);
        let amount = (amount * mulch + 50) / 100;
        self.add_mulch(pos, amount);
        self.message(format!("The boss's body falls apart. {}", cutting::remains(mulched, amount, dropped)));
        self.gather_mulch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Category;
    use crate::mutate::{Kind, Role};
    use crate::save::{decode, encode};
    use crate::test_util::*;

    /// On floor 5, fed to `level`, with nothing done yet.
    fn fed_floor(seed: u64, level: u32) -> Game {
        let mut g = Game::new(seed);
        g.fed = level;
        g.enter_floor(5);
        g
    }

    fn boss_id(g: &Game) -> u32 {
        g.boss.as_ref().expect("a boss floor").id
    }

    /// The same with the boss dead.
    fn boss_dead(seed: u64, level: u32) -> Game {
        let mut g = fed_floor(seed, level);
        let id = boss_id(&g);
        g.test_kill(id, "you");
        assert!(!g.boss_lives());
        g
    }

    fn best_parts(g: &Game) -> Vec<PartId> {
        g.picks().expect("picks").best.body.parts.iter().map(|p| p.id).collect()
    }

    fn alien_parts(body: &Body) -> Vec<PartId> {
        body.parts.iter().filter(|p| p.is_alien()).map(|p| p.id).collect()
    }

    /// Chig: one alien part a level, which its tier 4 mind makes work whole.
    #[test]
    fn a_fed_boss_wears_an_alien_part_a_level() {
        par_seeds(0..60, |seed| {
            let level = seed as u32 % 4;
            let mut g = fed_floor(seed, level);
            let boss = g.actor(boss_id(&g)).expect("there");
            let worn = alien_parts(&boss.body);
            assert_eq!(worn.len(), level as usize, "seed {seed}");
            let part = |id: &PartId| boss.body.part(*id).expect("there");
            assert_eq!(boss.body.intelligence_tier(), 4, "seed {seed}");
            assert!(worn.iter().all(|id| part(id).def.alien == Some(body::Share::Full)), "seed {seed}");
            assert!(worn.iter().all(|id| part(id).read_as.is_some()), "seed {seed}");
            let extras: Vec<_> = worn.iter().filter(|id| part(id).category() == Category::Extra).collect();
            let plain = |id: &PartId| body::without_affixes(part(id).def).name;
            for (i, a) in extras.iter().enumerate() {
                assert!(extras[..i].iter().all(|b| plain(a) != plain(b)), "seed {seed}: twice the same extra");
            }
            // The gate says so.
            let arena = g.rooms[crate::mapgen::colosseum::ARENA];
            g.actors[0].pos = arena.center();
            g.boss_gate_step();
            assert_eq!(logged(&g, "Something grows on it that was never its own."), level > 0);
        });
    }

    /// The rest of the floor is the one the player would have met unfed.
    #[test]
    fn the_alien_parts_change_nothing_else_on_the_boss() {
        for seed in 0..10 {
            let own = |level| {
                let g = fed_floor(seed, level);
                let body = &g.actor(boss_id(&g)).expect("there").body;
                body.parts.iter().filter(|p| !p.left_alone()).map(|p| p.def.name).collect::<Vec<_>>()
            };
            assert_eq!(own(0), own(3), "seed {seed}");
        }
    }

    #[test]
    fn an_alien_part_dissolves_but_can_still_be_picked() {
        for seed in 0..10 {
            let mut g = fed_floor(seed, 2);
            let id = boss_id(&g);
            g.test_kill(id, "you");
            assert!(g.floor.iter().all(|x| !x.1.is_alien()), "it leaves none by itself");
            let best = &g.picks().expect("picks").best.body;
            let part = alien_parts(best)[0];
            let (def, name) = (best.part(part).expect("there").def, best.part(part).expect("there").name());
            assert_eq!(def.alien, Some(body::Share::Full), "shown whole");
            assert_ne!(name, "strange part");
            assert_ne!(name, def.name, "the player can't read it");
            assert!(g.player_act(Action::TakePick { part }));
            let got = g.inventory.last().expect("in the pack");
            assert!(std::ptr::eq(got.def, def), "affixes and all");
            assert_eq!((got.name(), got.hp), (name, got.max_hp()));
            assert!(logged(&g, &format!("You take the {name}, as good as new.")));
        }
    }

    #[test]
    fn the_picks_can_be_read_once_the_player_can_read() {
        let mut g = decode(&encode(&boss_dead(4, 3)).expect("saves")).expect("loads");
        let names = |g: &Game| {
            let best = &g.picks().expect("picks").best.body;
            best.parts.iter().filter(|p| p.is_alien()).map(|p| (p.name(), p.def.name)).collect::<Vec<_>>()
        };
        assert!(names(&g).iter().all(|(read, real)| read != real && *read != "strange part"));
        graft(&mut g, 0, &crate::creatures::alien_parts::BULB_SKULL, None);
        g.read_alien_parts();
        assert!(names(&g).len() == 3 && names(&g).iter().all(|(read, real)| read == real));
    }

    /// Any boss may die twice: an undead one always does.
    #[test]
    fn a_boss_that_rises_again_still_wears_its_alien_parts() {
        let undead = |g: &Game| {
            let species = g.actor(boss_id(g)).and_then(|a| a.species);
            species.is_some_and(|s| s.group() == crate::creatures::roster::Group::Undead)
        };
        let mut g = find_seed(0..200, |seed| Some(fed_floor(seed, 3)).filter(undead));
        let id = boss_id(&g);
        let head = |g: &Game| g.actor(id).and_then(|a| a.body.parts.iter().find(|p| p.keeps_alive()).map(|p| p.id));
        while let Some(part) = head(&g) {
            g.test_cut(id, part, "you", Cut::Destroy);
        }
        let riser = g.rules.rl3.risers.iter().find(|r| r.actor.id == id).expect("it rises again");
        let worn: Vec<&Part> = riser.actor.body.parts.iter().filter(|p| p.is_alien()).collect();
        assert!(worn.len() == 3 && worn.iter().all(|p| p.name() != "strange part"));
        assert!(worn.iter().all(|p| p.def.alien == Some(body::Share::Full)));
    }

    #[test]
    fn a_level_gives_a_pick_and_an_unfed_boss_none() {
        for level in 0..=3 {
            let mut g = fed_floor(4, level);
            assert_eq!(g.picks_left(), 0, "the boss is alive");
            assert!(!g.player_act(Action::TakePick { part: 1 }));
            let id = boss_id(&g);
            g.test_kill(id, "you");
            assert_eq!(g.picks_left(), level);
            let turn = g.player_turns;
            for n in 0..level {
                let part = best_parts(&g)[n as usize];
                assert!(g.player_act(Action::TakePick { part }), "{:?}", g.log.last());
            }
            assert_eq!((g.picks_left(), g.player_turns), (0, turn));
            assert!(!g.player_act(Action::TakePick { part: 1 }));
        }
    }

    /// Chig: from its body at peak condition, whatever the fight did to it.
    #[test]
    fn a_pick_is_whole_even_if_the_fight_destroyed_the_part() {
        let mut g = fed_floor(4, 2);
        let id = boss_id(&g);
        let idx = index(&g, id);
        let limb = g.actors[idx].body.parts.iter().find(|p| p.category() == Category::Limb).expect("a limb");
        let (limb, def) = (limb.id, limb.def);
        g.test_cut(id, limb, "you", Cut::Destroy);
        g.test_kill(id, "you");
        let had = g.inventory.len();
        assert!(g.player_act(Action::TakePick { part: limb }));
        let got = g.inventory.last().expect("in the pack");
        assert_eq!((g.inventory.len(), got.def.name, got.hp), (had + 1, def.name, got.max_hp()));
        assert_ne!(got.id, limb, "a copy");
        assert!(!g.player_act(Action::TakePick { part: limb }), "each part once");
        assert_eq!(g.picks_left(), 1);
    }

    /// Chig: a picked head has no extra health, and the mind is not on offer.
    #[test]
    fn a_bosss_head_is_an_ordinary_one_and_its_mind_is_not_there() {
        par_seeds(0..40, |seed| {
            let mut g = boss_dead(seed, 3);
            let best = &g.picks().expect("picks").best;
            assert!(best.body.parts.iter().all(|p| !p.never_drops() && p.fortified == 0 && p.armour.is_none()));
            assert!(best.body.parts.iter().all(|p| p.hp == p.max_hp()) && best.body.grips.is_empty());
            let head = best.body.parts.iter().find(|p| p.category() == Category::Head).expect("a head").id;
            assert!(g.player_act(Action::TakePick { part: head }));
            let mut all = g.inventory.iter().chain(g.floor.iter().map(|x| &x.1));
            assert!(all.all(|p| p.fortified == 0 && !p.never_drops()), "seed {seed}");
        });
    }

    #[test]
    fn the_corpse_falls_apart_after_the_last_pick() {
        par_seeds(0..30, |seed| {
            let mut g = fed_floor(seed, 1);
            let id = boss_id(&g);
            g.test_kill(id, "you");
            assert!(logged(&g, "Its body holds together until you have picked from it."));
            // Parts it lost before it died.
            let before: Vec<PartId> = g.floor.iter().map(|x| x.1.id).collect();
            let picked = g.boss.as_ref().and_then(|b| b.picks.as_ref()).and_then(|p| p.corpse.as_ref());
            let waiting: Vec<PartId> = picked.expect("a corpse").parts.iter().map(|p| p.id).collect();
            let Some(first) = waiting.iter().copied().find(|id| best_parts(&g).contains(id)) else { return };
            assert!(g.player_act(Action::TakePick { part: first }));
            assert!(logged(&g, "The boss's body falls apart."));
            assert!(waiting.iter().all(|id| !before.contains(id)), "seed {seed}: it fell apart too early");
            assert!(g.floor.iter().all(|x| x.1.id != first), "a picked part doesn't drop as well");
            assert!(g.floor.iter().all(|x| before.contains(&x.1.id) || waiting.contains(&x.1.id)));
        });
    }

    /// A held corpse gives as much mulch as one that rots at once.
    #[test]
    fn a_greedy_part_still_counts_for_a_corpse_that_waits() {
        use crate::body::{affixed, AlienAffix, AlienAffixes};
        use crate::creatures::alien_parts::{BULB_SKULL, GREY_TRUNK};
        let corpse_mulch = |killer: &str| {
            let mut g = fed_floor(4, 1);
            graft(&mut g, 0, &BULB_SKULL, None);
            let mut greedy = AlienAffixes::default();
            greedy[0] = Some(AlienAffix::Greedy);
            graft(&mut g, 0, affixed(&GREY_TRUNK, greedy), None);
            let id = boss_id(&g);
            g.test_kill(id, killer);
            let picks = g.boss.as_ref().and_then(|b| b.picks.as_ref()).expect("picks");
            picks.corpse.as_ref().expect("a corpse").mulch
        };
        assert!(corpse_mulch("your fist") > 100);
        assert_eq!(corpse_mulch("hound"), 100);
    }

    #[test]
    fn a_full_pack_leaves_the_pick_at_your_feet() {
        let mut g = boss_dead(4, 1);
        while g.carried() < g.capacity() {
            let id = g.ids.next();
            g.inventory.push(Part::grown(id, &crate::body::RAT_HEAD));
        }
        let part = best_parts(&g)[0];
        let name = g.picks().expect("picks").best.body.part(part).expect("there").def.name;
        assert!(g.player_act(Action::TakePick { part }));
        assert!(g.items_at(g.player().pos).iter().any(|p| p.def.name == name));
        assert!(logged(&g, "Your pack is full: it lies at your feet."));
    }

    #[test]
    fn picks_wait_through_a_save_but_not_past_the_stairs() {
        let mut g = boss_dead(4, 2);
        let part = best_parts(&g)[1];
        assert!(g.player_act(Action::TakePick { part }));
        let mut g = decode(&encode(&g).expect("saves")).expect("loads");
        assert_eq!(g.picks_left(), 1);
        g.actors.truncate(1);
        g.actors[0].pos = g.stairs.expect("stairs");
        assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
        assert_eq!((g.depth, g.fed, g.picks_left()), (6, 2, 0));
        assert!(logged(&g, "The boss's body falls apart."));
    }

    /// The picks and the held corpse come only when it stays down.
    #[test]
    fn a_boss_that_will_rise_again_gives_nothing_yet() {
        let phoenix = Species::ALL.into_iter().find(|s| {
            let k = Kind::plain(*s, Role::FloorBoss);
            k.proto.ash_heart().is_some()
        });
        let mut g = fed_floor(1, 2);
        let at = g.actors[1].pos;
        g.actors.truncate(1);
        let kind = Kind::plain(phoenix.expect("one has an ash heart"), Role::FloorBoss);
        let id = g.spawn_kind(&kind, at, Some(crate::mapgen::colosseum::ARENA));
        let picks = g.plan_picks(id);
        let boss = g.boss.as_mut().expect("a boss floor");
        (boss.id, boss.picks) = (id, picks);
        while !g.actors[index(&g, id)].rules.d3.risen {
            let i = index(&g, id);
            let head = g.actors[i].body.parts.iter().find(|p| p.keeps_alive()).expect("alive").id;
            g.test_cut(id, head, "you", Cut::Destroy);
        }
        assert!(g.boss_lives() && g.picks_left() == 0 && !g.corpse_held(id));
        g.test_kill(id, "you");
        assert_eq!(g.picks_left(), 2);
        assert!(g.corpse_held(id));
    }
}
