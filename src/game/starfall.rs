//! Starfall (`ExtraEffect::Starfall`): every `STAR_TURNS` turns its owner can
//! mark a tile, and `STAR_FALL_TURNS` of the player's turns later a star
//! lands there. It does `STAR_DAMAGE` to a random part of whoever stands on
//! the tile and half that to everyone on the 8 tiles round it, less the
//! part's armour. The part's element is the star's. It spares only its
//! owner, and falls even if the owner has died.
//!
//! A creature marks the tile of whoever it is fighting, as part of its turn.
//! The player calls one down with `Action::CallStar`, a turn's work, on any
//! open tile in sight.
//!
//! Hooks: `rules_tick` (creatures call), `tick_floor` (stars land), `enter_floor`
//! (a new floor has none).

use super::*;

/// The owner's turns between two stars. GUESS.
pub const STAR_TURNS: u64 = 8;
/// The player's turns from the mark to the star. GUESS.
pub const STAR_FALL_TURNS: u64 = 2;
/// Damage on the marked tile. GUESS.
pub const STAR_DAMAGE: (i32, i32) = (4, 8);

/// A star on its way down (`WorldRules::stars`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Star {
    pub at: (i32, i32),
    /// The player turn at whose end it lands.
    lands: u64,
    owner: u32,
    /// Who gets the blame, also when the owner is gone.
    #[serde(with = "crate::save::by_name")]
    source: crate::names::Name,
    element: Option<Element>,
}

/// The part that calls stars down, if one works.
fn star_part(body: &Body) -> Option<&Part> {
    body.active_effects().find(|(_, e)| *e == ExtraEffect::Starfall).map(|(p, _)| p)
}

impl Game {
    /// Turns until the actor can call the next star, if it has called one.
    pub(super) fn star_wait(&self, a: &Actor) -> u64 {
        a.rules.last_star.map_or(0, |t| (t + STAR_TURNS).saturating_sub(self.turns_of(a)))
    }

    /// Turns until a star lands on `pos`, or next to it (the bool is
    /// whether it is the tile itself), for one the player can know of.
    pub fn star_over(&self, pos: (i32, i32)) -> Option<(u64, bool)> {
        self.marked_tiles()
            .filter(|(at, _)| distance(*at, pos) <= 1)
            .map(|(at, turns)| (turns, at == pos))
            .min_by_key(|(turns, here)| (*turns, !here))
    }

    /// The marked tiles the player sees, with the turns left.
    pub fn marked_tiles(&self) -> impl Iterator<Item = ((i32, i32), u64)> + '_ {
        let left = |s: &Star| s.lands.saturating_sub(self.player_turns).max(1);
        self.rules.stars.iter().filter(|s| self.in_view(s.at)).map(move |s| (s.at, left(s)))
    }

    /// Mark `at` for a star of the actor at `idx`.
    fn mark_star(&mut self, idx: usize, at: (i32, i32)) {
        let a = &self.actors[idx];
        let Some(part) = star_part(&a.body) else { return };
        let (element, what) = (part.def.attack_element(), part.name());
        let now = self.player_turns.max(self.turn_under_way);
        let source = if a.is_player() { "you" } else { a.name() };
        let star = Star { at, lands: now + STAR_FALL_TURNS, owner: a.id, source, element };
        self.rules.stars.push(star);
        self.actors[idx].rules.last_star = Some(self.turns_of(&self.actors[idx]));
        if idx != 0 && !self.sees(0, at) && self.unseen(idx) {
            return;
        }
        let whose = status_fx::capitalised(&self.cause(idx, what));
        let mut whom = match self.actor_at(at).filter(|b| !self.is_hidden(b)) {
            Some(b) if b.is_player() => "your tile".to_string(),
            Some(b) => format!("the {}'s tile", b.name()),
            None => "a tile".to_string(),
        };
        if idx != 0 && !self.sees(0, at) {
            whom = "a tile out of sight".to_string();
        }
        self.message(format!("{whose} marks {whom}: a star falls there in {STAR_FALL_TURNS} turns."));
        self.cue_at(idx, Sound::Shot(cues::Release::Throw));
    }

    /// Hook at the end of each of an actor's own turns: a creature that is
    /// fighting someone it sees calls a star down on them.
    pub(super) fn call_star(&mut self, idx: usize) {
        let a = &self.actors[idx];
        if a.is_player()
            || self.state != RunState::Playing
            || star_part(&a.body).is_none()
            || self.star_wait(a) > 0
            || a.swallowed()
            || a.reactive.cocoon > 0
            || a.status.list.iter().any(|s| s.kind.loses_turns())
        {
            return;
        }
        let Some(t) = a.mind.target.and_then(|id| self.index_of(id)) else { return };
        // Someone it only senses through a wall can't be aimed at.
        let at = self.actors[t].pos;
        if self.sees(idx, at) && self.can_target(idx, t) {
            self.mark_star(idx, at);
        }
    }

    /// Hook once per player turn: the stars whose time has come land.
    pub(super) fn land_stars(&mut self) {
        let now = self.player_turns;
        let (due, falling) = std::mem::take(&mut self.rules.stars).into_iter().partition(|s| s.lands <= now);
        self.rules.stars = falling;
        for star in due {
            if self.state == RunState::Playing {
                self.land_star(&star);
            }
        }
    }

    fn land_star(&mut self, star: &Star) {
        if self.in_view(star.at) {
            self.message("A star falls!".to_string());
        }
        // By id: a victim may die, and everyone after it moves up. The tile
        // itself first.
        let mut hit: Vec<(i32, u32)> = self
            .actors
            .iter()
            .filter(|a| a.id != star.owner && !a.swallowed() && distance(a.pos, star.at) <= 1)
            .map(|a| (distance(a.pos, star.at), a.id))
            .collect();
        hit.sort_unstable();
        for (away, id) in hit {
            let Some(v) = self.index_of(id).filter(|_| self.state == RunState::Playing) else { continue };
            let Some(target) = self.random_part_by_size(v) else { continue };
            let roll = self.rng.range(STAR_DAMAGE.0, STAR_DAMAGE.1);
            let roll = if away == 0 { roll } else { roll / 2 };
            self.hit_from_outside(v, target, roll, star.element, (star.owner, star.source), "The star hits");
        }
    }

    /// Something that is no attack of anyone's body hits a part for `roll`,
    /// less its armour. `by`: whose doing it is, as id and name.
    pub(super) fn hit_from_outside(
        &mut self,
        v: usize,
        target: PartId,
        roll: i32,
        element: Option<Element>,
        by: (u32, &'static str),
        what: &str,
    ) {
        let roll = self.actor(by.0).map_or(roll, |owner| self.fed_damage(owner, &self.actors[v], roll));
        let dmg = (roll - self.actors[v].body.protection(target)).max(self.least_damage());
        self.provoke(self.actors[v].id, by.0, true);
        let blow = Sound::Blow {
            contact: Some(cues::Contact::Blow),
            element,
            outcome: if dmg > 0 { cues::Outcome::Landed } else { cues::Outcome::Armour },
            loss: None,
        };
        self.cue_at(v, blow);
        let quiet = self.unseen(v);
        self.harm_part(v, target, element, dmg, by.1, what, quiet);
    }

    // ---- The player's ----

    /// Whether the player has a part that calls stars and it isn't Disabled.
    fn player_star_part(&self) -> Option<&Part> {
        star_part(&self.player().body)
            .filter(|p| self.ability_mode_of(p.def.name, AbilityKind::Starfall) != AbilityMode::Off)
    }

    /// The name of the part the player can call a star down with, for the
    /// menu of shots, and the turns to wait for it.
    pub fn star_offer(&self) -> Option<(&'static str, u64)> {
        let part = self.player_star_part()?;
        Some((part.name(), self.star_wait(self.player())))
    }

    /// Why the player can't call a star down now, wherever it is aimed.
    pub(super) fn star_blocked(&self) -> Option<String> {
        if let Some(why) = self.player_stuck_reason() {
            return Some(why);
        }
        if self.player_star_part().is_none() {
            return Some("You have nothing to call a star down with.".to_string());
        }
        match self.star_wait(self.player()) {
            0 => None,
            wait => Some(format!("Ready in {}.", turns_text(wait))),
        }
    }

    /// Why the player can't call a star down on `at`, if so.
    pub fn star_refusal(&self, at: (i32, i32)) -> Option<String> {
        if let Some(why) = self.star_blocked() {
            return Some(why);
        }
        if !self.player_sees(at) {
            return Some("Not in sight.".to_string());
        }
        self.map.is_solid(at).then(|| "Nothing can land there.".to_string())
    }

    /// `Action::CallStar`.
    pub(super) fn player_calls_star(&mut self, at: (i32, i32)) -> Result<(), String> {
        if let Some(why) = self.star_refusal(at) {
            return Err(why);
        }
        self.mark_star(0, at);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Tile;
    use crate::save::{decode, encode};
    use crate::status::StatusKind;
    use crate::test_util::*;

    const MID: (i32, i32) = (25, 7);

    /// The tough player at `MID` with a part that calls stars.
    fn caller() -> Game {
        let gland = extra_with(ExtraEffect::Starfall);
        let mut g = with_part(1, MID, gland, AbilityKind::Starfall, AbilityMode::Key(1));
        g.log.clear();
        g
    }

    /// The tough player at `MID` and a still wolf 5 tiles east that calls
    /// stars and is fighting them.
    fn wolf_caller() -> (Game, usize) {
        let mut g = bare_arena(1, MID);
        toughen(&mut g);
        let w = sturdy(&mut g, Species::Wolf, (MID.0 + 5, MID.1));
        graft(&mut g, w, extra_with(ExtraEffect::Starfall), None);
        g.actors[w].mind.target = Some(PLAYER_ID);
        g.log.clear();
        (g, w)
    }

    fn total_hp(g: &Game, idx: usize) -> i32 {
        g.actors[idx].body.parts.iter().map(|p| p.hp).sum()
    }

    fn call(g: &mut Game, at: (i32, i32)) -> bool {
        g.player_act(Action::CallStar { at })
    }

    // ---- Creatures ----

    #[test]
    fn a_creature_marks_its_target_and_the_star_lands_two_turns_later() {
        let (mut g, w) = wolf_caller();
        let before = total_hp(&g, 0);
        g.call_star(w);
        assert!(logged(&g, "The wolf's test gland marks your tile: a star falls there in 2 turns."), "{:?}", g.log);
        assert_eq!(g.star_over(MID), Some((2, true)));
        assert_eq!(g.star_over((MID.0 + 1, MID.1)), Some((2, false)));
        assert_eq!(g.star_over((MID.0 + 2, MID.1)), None);

        assert!(g.player_act(Action::Wait));
        assert_eq!(total_hp(&g, 0), before);
        assert_eq!(g.star_over(MID), Some((1, true)));
        assert!(g.player_act(Action::Wait));
        let lost = before - total_hp(&g, 0);
        assert!((1..=STAR_DAMAGE.1).contains(&lost), "lost {lost}");
        assert!(logged(&g, "A star falls!"));
        assert_eq!(g.star_over(MID), None);
    }

    #[test]
    fn two_steps_away_is_safe() {
        let (mut g, w) = wolf_caller();
        let before = total_hp(&g, 0);
        g.call_star(w);
        assert!(g.player_act(Action::Move(-1, 0)));
        assert!(g.player_act(Action::Move(-1, 0)));
        assert!(logged(&g, "A star falls!"));
        assert_eq!(total_hp(&g, 0), before);
    }

    /// A fed boss with an antenna once bombed the player from its arena
    /// before they came through the gate.
    #[test]
    fn a_creature_that_only_senses_its_target_calls_no_star() {
        let (mut g, w) = wolf_caller();
        graft(&mut g, w, extra_with(ExtraEffect::SensesAll), None);
        for y in 0..g.map.height {
            g.map.set(MID.0 + 2, y, Tile::Wall);
        }
        assert!(g.can_target(w, 0) && !g.sees(w, MID));
        g.call_star(w);
        assert!(g.rules.stars.is_empty());
        g.map.set(MID.0 + 2, MID.1, Tile::Floor);
        g.call_star(w);
        assert_eq!(g.rules.stars.len(), 1);
    }

    #[test]
    fn a_creature_waits_between_stars_and_needs_a_target_in_sight() {
        let (mut g, w) = wolf_caller();
        g.call_star(w);
        g.call_star(w);
        assert_eq!(g.rules.stars.len(), 1);
        g.actors[w].turns += STAR_TURNS - 1;
        g.call_star(w);
        assert_eq!(g.rules.stars.len(), 1);
        g.actors[w].turns += 1;
        g.call_star(w);
        assert_eq!(g.rules.stars.len(), 2);

        let (mut g, w) = wolf_caller();
        g.actors[w].mind.target = None;
        g.call_star(w);
        assert!(g.rules.stars.is_empty(), "nobody to fight");
        g.actors[w].mind.target = Some(PLAYER_ID);
        g.actors[0].pos = (3, 4);
        g.update_fov();
        g.call_star(w);
        assert!(g.rules.stars.is_empty(), "behind a wall");
    }

    #[test]
    fn a_star_outlives_its_owner_and_spares_nobody_else() {
        let (mut g, w) = wolf_caller();
        let other = sturdy(&mut g, Species::Wolf, (MID.0 + 1, MID.1));
        let near = total_hp(&g, other);
        g.call_star(w);
        g.actors.swap_remove(w);
        let other = w; // it moved into the gap
        for _ in 0..STAR_FALL_TURNS {
            assert!(g.player_act(Action::Wait));
        }
        assert!(logged(&g, "A star falls!"));
        let lost = near - total_hp(&g, other);
        assert!(lost <= STAR_DAMAGE.1 / 2, "half next to it, not {lost}");
    }

    // ---- The player ----

    #[test]
    fn the_players_star_hits_the_tile_and_half_as_hard_around_it() {
        let (mut on, mut beside) = (0, 0);
        for _ in 0..20 {
            let mut g = caller();
            let at = (MID.0 + 4, MID.1);
            let a = sturdy(&mut g, Species::Rat, at);
            let b = sturdy(&mut g, Species::Rat, (at.0 + 1, at.1));
            let c = sturdy(&mut g, Species::Rat, (at.0 + 2, at.1));
            let before = [a, b, c].map(|i| total_hp(&g, i));
            assert!(call(&mut g, at), "{:?}", g.log);
            assert_eq!(total_hp(&g, a), before[0]);
            for _ in 0..STAR_FALL_TURNS {
                assert!(g.player_act(Action::Wait));
            }
            let lost: Vec<i32> = [a, b, c].iter().zip(before).map(|(i, hp)| hp - total_hp(&g, *i)).collect();
            assert!(lost[0] <= STAR_DAMAGE.1 && lost[1] <= STAR_DAMAGE.1 / 2, "{lost:?}");
            assert_eq!(lost[2], 0);
            assert_eq!(g.actors[a].mind.foe, Some(PLAYER_ID), "it knows who did it");
            on += lost[0];
            beside += lost[1];
        }
        assert!(on > beside && beside > 0, "{on} on the tile, {beside} beside it");
    }

    #[test]
    fn the_caller_is_not_hurt_by_their_own_star() {
        let mut g = caller();
        let before = total_hp(&g, 0);
        assert!(call(&mut g, MID));
        for _ in 0..STAR_FALL_TURNS {
            assert!(g.player_act(Action::Wait));
        }
        assert!(logged(&g, "A star falls!"));
        assert_eq!(total_hp(&g, 0), before);
    }

    #[test]
    fn calls_that_cannot_work_cost_nothing_and_say_why() {
        let mut g = caller();
        let refused = |g: &mut Game, at, why: &str| {
            let turns = g.player_turns;
            assert!(!call(g, at));
            assert_eq!(g.player_turns, turns);
            assert!(logged(g, why), "{why}: {:?}", g.log);
        };
        refused(&mut g, (3, 4), "Not in sight.");
        let wall = (MID.0, 0);
        assert!(g.map.is_solid(wall) && g.player_sees(wall));
        refused(&mut g, wall, "Nothing can land there.");
        assert!(call(&mut g, (MID.0 + 3, MID.1)));
        refused(&mut g, (MID.0 + 3, MID.1), "Ready in 7 turns.");
        assert!(g.set_ability_mode("test gland", AbilityKind::Starfall, AbilityMode::Off));
        refused(&mut g, (MID.0 + 3, MID.1), "You have nothing to call a star down with.");
        assert_eq!(g.star_offer(), None);
    }

    #[test]
    fn the_part_gives_the_star_its_element() {
        let mut g = bare_arena(1, MID);
        let gland = elemented(extra_with(ExtraEffect::Starfall), Element::Fire, 1);
        graft(&mut g, 0, gland, None);
        g.sync_abilities();
        assert!(call(&mut g, (MID.0 + 3, MID.1)));
        assert_eq!(g.rules.stars[0].element, Some(Element::Fire));
    }

    #[test]
    fn a_star_lands_while_the_player_loses_a_turn() {
        let (mut g, w) = wolf_caller();
        g.call_star(w);
        let before = total_hp(&g, 0);
        give(&mut g, 0, StatusKind::Stun, 0, 1);
        for _ in 0..STAR_FALL_TURNS {
            g.player_act(Action::Wait);
        }
        assert!(logged(&g, "A star falls!"), "{:?}", g.log);
        assert!(total_hp(&g, 0) < before);
    }

    #[test]
    fn falling_stars_are_saved_and_do_not_follow_downstairs() {
        let (mut g, w) = wolf_caller();
        g.call_star(w);
        g.actors.truncate(1); // the gland is in no part list
        let mut g = decode(&encode(&g).expect("saves")).expect("loads");
        assert_eq!(g.star_over(MID), Some((2, true)));
        g.enter_floor(2);
        assert!(g.rules.stars.is_empty());
    }
}
