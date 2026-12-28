//! Floors (floors handoff, 2026-12-15): entering a generated floor, its
//! creature types and room encounters, the guardian and its seals, the
//! stairs, followers, the backfill creature and the player's field of
//! view. Numbers marked GUESS are proposals Chig has not confirmed.

mod budgets;
pub use budgets::*;
mod filling;

use super::alien_fights::Stop;
use super::*;
use crate::body::SEAL;
use crate::consumables::Consumable;
use crate::fov;
use crate::mapgen;
use crate::mutate;
use crate::theme::{Home, Kin};
use boss_floor::ways_on_offer;

/// Low, medium and loner budgets, in points, on floors 1 to 3. Found with
/// the sim player in `src/sim.rs` (results in
/// docs/balance/floor-budgets.md), which is a GUESS at a real player, so
/// these are starting numbers for playtesting. `sim_floors` reports on
/// whatever stands here. Chig's targets (2026-12-21): floor 1 about 50%
/// easier than the shared win bands (0.4.6), floor 2 about 25% and floor 3
/// about 12% easier than they were in 0.4.6 (0.4.8, `sim_easier_search`),
/// where "easier" is how much less often the sim player loses.
pub const FLOOR_BUDGETS: [(f32, f32, f32); 3] = [(4.0, 6.5, 10.5), (6.5, 10.0, 13.75), (9.0, 12.5, 18.0)];
/// The budgets deeper floors grow from: floor 2's as they were before
/// 0.4.8 made floors 2 and 3 easier (Chig, 2026-12-21: floors 4 and deeper
/// stay as they were).
pub const FLOOR_GROWTH_BASE: (f32, f32, f32) = (7.5, 10.5, 16.0);
/// Past the tables, every budget grows this much per floor past floor 2
/// over the growth base. GUESS, for playtesting.
pub const BUDGET_GROWTH: f32 = 0.25;
/// Guardian budgets on floors 1 to 3: (mutant, swarm). Each kind has its own,
/// because on one budget a mutant is far harder than a swarm (21% against
/// 61% won on floor 1 at 2x the loner). Tuned to the same targets as
/// `FLOOR_BUDGETS`.
pub const GUARDIAN_BUDGETS: [(f32, f32); 3] = [(12.5, 27.0), (16.5, 38.0), (22.5, 49.0)];
/// What deeper floors' guardian budgets grow from (see `FLOOR_GROWTH_BASE`).
pub const GUARDIAN_GROWTH_BASE: (f32, f32) = (20.5, 46.0);
/// The three low types' mutation budgets (Chig, 2026-12-15: three
/// different mutation budgets), as shares of what the low budget leaves
/// over each one's template: the first is its plain template, the last
/// spends it all. Less mutated types are cheaper, so they come in
/// bigger groups. GUESS on the shares.
pub const LOW_MUTATION_SHARES: [f32; 3] = [0.0, 0.5, 1.0];
/// Every room's encounter budget is this many times the floor's low
/// budget (Chig, 2026-12-15: every room on a floor has the same budget).
/// GUESS, from `sim_floors`: groups of low types land near the medium
/// band, and a medium type still comes alone.
pub const ROOM_BUDGET_MULT: f32 = 2.5;
/// From floor 3 on, the room multiplier grows this much per floor past
/// floor 2 (Chig, 2026-12-15: rooms scale as you go deeper), on top of
/// the low budget's own growth, so deeper rooms hold bigger groups.
/// Floors 1 and 2 keep the simulated 2.5x. GUESS, for playtesting.
pub const ROOM_BUDGET_GROWTH: f32 = 0.1;
/// Rocks lying in every room of a generated floor, the start room and
/// the stairs room included (Chig: "a couple of rocks per room"; 2 was
/// a guess, Chig OK).
pub const ROCKS_PER_ROOM: usize = 2;
/// How far the stairs show what is around them, all floor long, as if
/// the player had a second eye there: the player sees what guards the
/// stairs and cannot miss them (Chig OK'd 3). Walls and pillars block it
/// as they block the player's own view.
pub const STAIRS_VISION: i32 = 3;
/// The backfill type's mutation budget, as a share of its points. GUESS.
pub const BACKFILL_MUTATION: f32 = 0.10;
/// A backfill creature spawns every this many player turns (Chig).
pub const BACKFILL_TURNS: u64 = 100;
/// At most this many backfill creatures alive per room (Chig).
pub const BACKFILL_MAX_PER_ROOM: usize = 3;
/// One room in this many gets a piece of gear (Chig: a third; GUESS:
/// rounded down, at least 1).
pub const GEAR_ROOM_SHARE: usize = 3;
/// Share of a left-behind part's full mulch value the player gets on
/// taking the stairs (Chig).
pub const LEFT_BEHIND_MULCH: f32 = 0.5;
/// At least one room in this many (rounded up) gets a consumable
/// (consumables handoff, section 3).
pub const CONSUMABLE_ROOM_SHARE: usize = 3;
/// After that minimum, every other room gets one with this percent chance
/// (handoff: 1 in 4).
pub const CONSUMABLE_EXTRA_CHANCE: i32 = 25;
/// An organ's full mulch value per tier of its source species, for the
/// stairs rule (organs left behind rot like parts, at
/// `LEFT_BEHIND_MULCH`). GUESS.
pub const ORGAN_MULCH_PER_TIER: u32 = 10;
/// In a Wolf Den the low and medium types are rolled on this share of their
/// budgets, so that a pack is bigger, of weaker animals (Chig: half again as
/// big; `WOLF_DEN_ROOM_SHARE` takes some of that back, as it cost too much).
pub const WOLF_DEN_SHARE: f32 = 2.0 / 3.0;
/// The share of the room budget a pack there is bought from (Chig: groups
/// shrink on a floor that costs clearly more than others). GUESS, simmed
/// (docs/balance/themed-floors.md): at 1.0 a room cost twice as much as in
/// Halls on floor 3.
pub const WOLF_DEN_ROOM_SHARE: f32 = 0.9;
/// Pieces of gear in the guardian's room of a Dragon Hoard (Chig).
pub const HOARD_GEAR: usize = 3;
/// A follower's countdown is its path length times this over its speed,
/// in player turns: a speed 100 creature takes one turn per tile. GUESS.
pub const FOLLOW_SPEED_BASE: f32 = 100.0;

/// A tier 3 creature on its way down the stairs after the player.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Follower {
    pub actor: Actor,
    /// Player turns left until it arrives, once the countdown runs.
    pub turns: u32,
}

impl Game {
    /// The floor's own random stream, so a seed and the same choices at the
    /// stairs give the same floors whatever else the player did on the way.
    fn floor_rng(&self, depth: u32, way: Way) -> Rng {
        let seed = self.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(depth as u64 * 0x1000_0001);
        let salt = match way {
            Way::Floor(theme) => theme.salt(depth),
            Way::Boss(which) => Theme::Colosseum.salt(depth).wrapping_add(which as u64),
            Way::Stop(stop) => stop.theme().salt(depth),
            Way::Trial(floor) => Theme::Trial(floor).salt(depth),
        };
        Rng::new(seed.wrapping_add(salt))
    }

    /// The two ways to pick from, if the player could go down right now.
    /// None if there is no choice, or if `Action::Descend` would be refused
    /// or only pass a turn: do that then, and the log says why.
    pub fn look_down(&mut self) -> Option<[Way; 2]> {
        self.ways_below().filter(|_| self.can_go_down())
    }

    /// Whether `Action::Descend` would take the player down right now.
    pub fn can_go_down(&mut self) -> bool {
        let stuck = !self.on_stairs() || !self.stairs_open() || self.player_will_lose_turn();
        let go = Action::Descend;
        let held = stuck
            || self.grab_refuses_player(&go).is_some()
            || self.net_refuses_player(&go).is_some()
            || self.pin_refuses_player(&go).is_some()
            || self.web_refuses_player(&go).is_some();
        !held
    }

    /// Whether nothing on this floor keeps its stairs shut.
    pub fn stairs_open(&self) -> bool {
        self.seals() == 0
            && !self.boss_lives()
            && !self.aliens_live()
            && !self.machine_runs()
            && !self.unfinished_guardian_lives()
    }

    /// `enter_floor_as` with the first way on offer (floor 1: Halls), or
    /// the theme `--theme=` gives every floor.
    pub(crate) fn enter_floor(&mut self, depth: u32) {
        let way = match self.only_theme {
            Some(theme) => Way::to(theme),
            None if depth <= 1 => Way::Floor(Theme::Halls),
            None => ways_on_offer(self.seed, depth, self.theme, &self.themes_taken)[0],
        };
        self.enter_floor_as(depth, way);
    }

    /// Replace the map with a newly generated floor and fill it. The
    /// player keeps their body, pack and mulch.
    pub(crate) fn enter_floor_as(&mut self, depth: u32, way: Way) {
        // Everything about the floor rolls on the floor's own stream.
        let mut rng = self.floor_rng(depth, way);
        std::mem::swap(&mut self.rng, &mut rng);
        let theme = match way {
            Way::Floor(theme) => theme,
            Way::Boss(_) => Theme::Colosseum,
            Way::Stop(stop) => stop.theme(),
            Way::Trial(floor) => Theme::Trial(floor),
        };
        if matches!(way, Way::Trial(_)) {
            self.put_on_record();
        }
        self.theme = theme;
        // A stop has no number, so it isn't one of the run's floors.
        if !matches!(way, Way::Stop(_)) {
            self.themes_taken.push((depth, theme));
        }
        let layout = match way {
            Way::Floor(_) | Way::Stop(_) | Way::Trial(_) => mapgen::generate(self.theme, &mut self.rng),
            Way::Boss(which) => self.dig_boss_floor(depth, which),
        };
        self.depth = depth;
        self.map = layout.map;
        self.rooms = layout.rooms;
        self.stairs = Some(layout.stairs);
        self.stairs_room = Some(layout.stairs_room);
        self.arrival = layout.start;
        self.arrival_room = Some(layout.start_room);
        self.actors.truncate(1);
        self.actors[0].pos = layout.start;
        self.actors[0].motion = Motion::default();
        self.floor.clear();
        self.floor_gear.clear();
        self.floor_consumables.clear();
        self.mulch_piles.clear();
        self.rules.rl3.risers.clear(); // creature batch 3: the risers stay behind
        self.rules.stars.clear();
        self.rules.trails.clear();
        self.rules.room_elements.clear();
        self.rules.clouds = Default::default();
        self.rules.maze = Default::default();
        self.rules.coils = Default::default();
        self.rules.trial.floor = Default::default();
        self.left_arrival = false;
        self.floor_turns = 0;
        self.hunting_packs.clear();
        self.boss = None;
        self.alien_fights.now = None;
        self.floor_effectiveness = self.player().body.total_effectiveness();
        match way {
            Way::Floor(_) => self.fill_floor(&layout.doors, &layout.shut, layout.armoury, &layout.prisoners),
            Way::Boss(which) => self.fill_boss_floor(which),
            Way::Stop(stop) => self.fill_alien_place(stop, layout.stairs),
            Way::Trial(floor) => self.fill_trial_floor(floor),
        }
        // A creature placed over a chasm may let go of a weapon it can't hold.
        self.sweep_gaps();
        std::mem::swap(&mut self.rng, &mut rng);
        self.visible = Vec::new();
        self.own_view = Vec::new();
        self.explored = vec![false; (self.map.width * self.map.height) as usize];
        self.last_seen = Some(Default::default());
        self.update_fov();
        self.note_sightings();
    }

    /// Everything that lives and lies on a new floor with these `doors` and
    /// ways that are `shut`, where `prisoners` sit.
    fn fill_floor(
        &mut self,
        doors: &[mapgen::Door],
        shut: &[mapgen::Door],
        armoury: Option<usize>,
        prisoners: &[(i32, i32)],
    ) {
        self.charge_rooms(doors);
        self.kinds = roll_kinds(self.theme, self.depth, &mut self.rng);
        let special = self.plan_special_rooms(doors, armoury);
        self.lock_up(prisoners);
        self.populate(doors);
        if let Some(r) = armoury {
            self.stock_armoury(r);
        }
        self.fill_special_rooms(special);
        self.claim_special_goods();
        self.raise_wind();
        self.lay_coils(doors, shut);
    }

    /// Whether the player stands on the stairs.
    pub fn on_stairs(&self) -> bool {
        let p = self.player().pos;
        self.map.tile(p.0, p.1) == Tile::Stairs
    }

    // ---- Field of view ----

    /// Whether the player sees a tile right now with their own eyes. This
    /// is the one to ask before aiming or shooting at a tile, logging
    /// what happens on it, or anything else that needs the player's own
    /// line of sight. What the stairs show does not count here.
    pub fn player_sees(&self, pos: (i32, i32)) -> bool {
        if self.arena {
            // Worked out on the spot: tests move the player about freely.
            let p = self.player();
            return distance(p.pos, pos) <= self.actor_vision(p) && self.map.line_of_sight(p.pos, pos);
        }
        self.flagged(&self.own_view, pos)
    }

    /// Whether a per-tile list (`visible`, `own_view`, `explored`) has a
    /// tile set.
    fn flagged(&self, tiles: &[bool], pos: (i32, i32)) -> bool {
        self.map.index(pos).is_some_and(|i| tiles.get(i).copied().unwrap_or(false))
    }

    /// Whether a tile is shown as in view right now: the player sees it
    /// (`player_sees`) or the stairs show it (`STAIRS_VISION`). This is the
    /// one to ask before drawing a creature or telling the player about
    /// it. Never use it to decide what can be aimed at.
    pub fn in_view(&self, pos: (i32, i32)) -> bool {
        if self.arena {
            return self.player_sees(pos);
        }
        self.flagged(&self.visible, pos)
    }

    /// Whether the stairs show a tile right now: it is within
    /// `STAIRS_VISION` of them and no wall or pillar hides it from them.
    /// Never in the arena, which has no stairs. Worked out on the spot,
    /// for tests: the game reads `visible`, which already holds it.
    #[cfg(test)]
    pub fn stairs_show(&self, pos: (i32, i32)) -> bool {
        match (self.stairs, self.map.index(pos)) {
            (Some(stairs), Some(i)) if !self.arena => fov::field_of_view(&self.map, stairs, STAIRS_VISION)[i],
            _ => false,
        }
    }

    /// Whether the player has seen a tile on this floor.
    pub fn has_explored(&self, pos: (i32, i32)) -> bool {
        self.flagged(&self.explored, pos)
    }

    /// Work out what is in view, and remember it: what the player sees
    /// from where they stand (`own_view`), plus what the stairs show
    /// (`STAIRS_VISION`; together `visible`). In the arena it is plain
    /// line of sight within vision range, as before floors, with no
    /// stairs, and the whole hall counts as explored.
    pub fn update_fov(&mut self) {
        self.read_alien_parts();
        let me = self.player().pos;
        let range = self.actor_vision(self.player());
        let size = (self.map.width * self.map.height) as usize;
        if self.arena {
            let map = &self.map;
            self.visible = (0..size as i32)
                .map(|i| {
                    let pos = (i % map.width, i / map.width);
                    distance(me, pos) <= range && map.line_of_sight(me, pos)
                })
                .collect();
            self.own_view = self.visible.clone();
            self.explored = vec![true; size];
            return;
        }
        // What happened in view since the last look (a shove or a lost head
        // may be about to take it out of view).
        self.note_last_seen();
        self.own_view = fov::field_of_view(&self.map, me, range);
        self.visible = self.own_view.clone();
        if let Some(stairs) = self.stairs {
            // The stairs' view is worked out again every time, like the
            // player's, so it follows anything that changes the map.
            for (v, s) in self.visible.iter_mut().zip(fov::field_of_view(&self.map, stairs, STAIRS_VISION)) {
                *v |= s;
            }
        }
        self.show_through_walls();
        if self.explored.len() != size {
            self.explored = vec![false; size];
        }
        for (e, v) in self.explored.iter_mut().zip(&self.visible) {
            *e |= *v;
        }
        self.show_sensed();
        self.note_last_seen();
    }

    // ---- Stairs ----

    /// Take the stairs down (the caller charges the turn), the way `to`, or
    /// the first on offer, and feed a boss floor there to `level` (`feeding`).
    pub(super) fn descend(&mut self, to: Option<Way>, level: u32) -> Result<(), String> {
        if !self.on_stairs() {
            return Err("There are no stairs here.".to_string());
        }
        let seals = self.seals();
        if seals > 0 {
            return Err(format!(
                "The stairs are sealed: {seals} seal{} left on this floor.",
                if seals == 1 { " is" } else { "s are" }
            ));
        }
        if self.boss_lives() {
            return Err("The stairs stay shut until the boss is dead.".to_string());
        }
        if let Some(what) = self.running_machine() {
            return Err(format!("The stairs stay shut while the {what} runs."));
        }
        if self.unfinished_guardian_lives() {
            return Err("The stairs stay shut until the unfinished guardian is dead.".to_string());
        }
        if let Some(t) = &mut self.tutorial {
            // Its last step: there is no floor below.
            t.complete = true;
            return Ok(());
        }
        let (way, depth) = self.way_and_depth(to)?;
        let fed = self.feed_below(way, level)?;
        self.settle_corpse();
        // Every loose part left on the floor, seen or not, rots into
        // half its full mulch value for the player. Gear is destroyed.
        // GUESS: mulch piles left lying are lost.
        // Alien parts are lost for nothing (GUESS).
        self.floor.retain(|(_, p)| !p.is_alien());
        let parts = self.floor.len();
        let rot: f32 = self
            .floor
            .iter()
            .map(|(_, p)| {
                p.organ.value_def.unwrap_or_else(|| crate::body::unelemented(p.def)).full_mulch_value() as f32
                    * LEFT_BEHIND_MULCH
            })
            .sum();
        // Consumables: potions left lying are destroyed (like gear);
        // organs rot like parts, at `LEFT_BEHIND_MULCH` of their full
        // value (`organ_mulch_value`, GUESS).
        let mut organs = 0;
        let mut rot = rot;
        for (_, c) in std::mem::take(&mut self.floor_consumables) {
            if let crate::consumables::Item::Organ { species, .. } = c.item {
                organs += c.count as usize;
                rot += (organ_mulch_value(species) * c.count) as f32 * LEFT_BEHIND_MULCH;
            }
        }
        let rot = rot.round() as u32;
        self.mulch += rot;
        // Every tier 3 creature left alive follows the player down, unless it
        // is calm.
        let stairs = self.player().pos;
        let steps = mapgen::walk_distances(&self.map, stairs);
        let arrival_steps = self.map.index(self.arrival).and_then(|i| steps[i]).unwrap_or(0);
        // Nothing follows anyone under the trial.
        let alone = matches!(way, Way::Trial(_));
        if alone {
            self.followers.clear();
        }
        // Those still on their way from the floor above keep coming.
        let speeds: Vec<i32> = self.followers.iter().map(|f| self.actor_speed(&f.actor)).collect();
        for (f, speed) in self.followers.iter_mut().zip(speeds) {
            f.turns += Self::follow_turns(arrival_steps, speed);
        }
        // Allies next to the player come along; the rest are left behind.
        let allies = self.ally_take_along();
        let actors = std::mem::take(&mut self.actors);
        let mut rest = Vec::new();
        for mut a in actors {
            // Creature batch 2 (rulesa): one inside a worm, or held by a web
            // or anything but the player, can't take the stairs: it stays.
            let gripped = a.rules.grab.held.iter().any(|g| g.by != PLAYER_ID);
            let stuck = a.swallowed() || gripped || a.rules.webbed.is_some();
            if a.is_player() || a.body.intelligence_tier() < 3 || stuck || a.is_at_peace() || alone {
                rest.push(a);
                continue;
            }
            // Whatever it held or swallowed stays behind, and so does the
            // player's grip on it.
            a.rules.grab = Default::default();
            let d = self.map.index(a.pos).and_then(|i| steps[i]).unwrap_or(distance(a.pos, stairs));
            let turns = Self::follow_turns(d, self.actor_speed(&a));
            self.followers.push(Follower { actor: a, turns });
        }
        self.actors = rest;
        // Nothing on the floor above holds the player any more (it can't
        // take the stairs held, but a stale grip must not cross floors).
        self.actors[0].rules.grab = Default::default();
        self.fed = fed;
        let summons = self.take_the_summons();
        self.enter_floor_as(depth, way);
        self.message(match way {
            Way::Stop(_) => "You take the stairs down, and they end too soon.".to_string(),
            _ => format!("You take the stairs down to floor {depth}."),
        });
        self.cue_own(Sound::Place(Place::Descend));
        if matches!(way, Way::Stop(_)) {
            self.cue_own(Sound::Alien(alien_sounds::Strange::Hatch));
        }
        let arrival = self.bridge_arrival().unwrap_or_else(|| self.theme.arrival());
        self.message(arrival.to_string());
        if let Some(line) = summons {
            self.message(line);
        }
        self.ally_arrive(allies);
        if parts + organs > 0 {
            let plural = |n: usize| if n == 1 { "" } else { "s" };
            let what = match (parts, organs) {
                (_, 0) => format!("{parts} part{}", plural(parts)),
                (0, _) => format!("{organs} organ{}", plural(organs)),
                _ => format!("{parts} part{} and {organs} organ{}", plural(parts), plural(organs)),
            };
            let verb = if parts + organs == 1 { "rots" } else { "rot" };
            self.message(format!("{what} left behind {verb} into {rot} mulch."));
        }
        self.check_t3_notice();
        Ok(())
    }

    /// Where the stairs lead for a player who picked `to`, or picked nothing,
    /// and the floor number there: a stop is on no floor of its own.
    fn way_and_depth(&self, to: Option<Way>) -> Result<(Way, u32), String> {
        if let Some(below) = self.next_trial_floor() {
            return match to {
                Some(to) if to != below => Err("These stairs don't lead there.".to_string()),
                _ => Ok((below, self.depth + 1)),
            };
        }
        let back = Way::Stop(Stop::FinalOffer);
        if to == Some(back) && self.summons_works_here() {
            return Ok((back, self.depth));
        }
        if let Some(under) = self.compass_way().filter(|w| to == Some(*w)) {
            return Ok((under, self.depth + 1));
        }
        let stop = self.next_stop().map(Way::Stop);
        let refused = match (stop, self.ways_below()) {
            (Some(stop), _) => to.is_some_and(|to| to != stop),
            (None, two) => two.is_some_and(|two| to.is_some_and(|to| !two.contains(&to))),
        };
        if refused {
            return Err("These stairs don't lead there.".to_string());
        }
        if let Some(stop) = stop {
            return Ok((stop, self.depth));
        }
        let way = match self.ways_below() {
            Some(two) => to.unwrap_or(two[0]),
            None => Way::to(self.only_theme.unwrap_or_default()),
        };
        Ok((way, self.depth + 1))
    }

    /// Player turns a creature needs to walk `steps` tiles. GUESS.
    fn follow_turns(steps: i32, speed: i32) -> u32 {
        (steps.max(0) as f32 * FOLLOW_SPEED_BASE / speed.max(1) as f32).ceil() as u32
    }

    // ---- Things that happen as turns pass on a floor ----

    /// Once per player turn: called stars land, trails grow over, followers come closer, and every
    /// `BACKFILL_TURNS` a backfill creature spawns.
    pub(super) fn tick_floor(&mut self) {
        self.land_stars();
        if self.state != RunState::Playing {
            return;
        }
        self.tick_trails();
        self.tick_shelling();
        if self.state != RunState::Playing {
            return;
        }
        if self.arena || self.tutorial.is_some() {
            return;
        }
        self.floor_turns += 1;
        self.boss_gate_step();
        self.check_boss_dead(None);
        self.gimmick_tick();
        self.drawn_out_tick();
        self.look_round_the_ship();
        self.drift_clouds();
        self.coils_tick();
        self.trial_tick();
        if self.state != RunState::Playing {
            return;
        }
        self.roar_tick();
        // Followers' countdowns start once the player has been in a room
        // other than the one they arrived in (Chig: "1 room away").
        if !self.left_arrival {
            let room = self.room_at(self.player().pos);
            self.left_arrival = room.is_some() && room != self.arrival_room;
        }
        // Followers wait out a boss floor, for the one below it (Chig), and a
        // fight with the aliens (GUESS).
        let waiting = self.boss.is_some() || self.alien_fights.now.is_some();
        if self.left_arrival && !self.followers.is_empty() && !waiting {
            for f in &mut self.followers {
                f.turns = f.turns.saturating_sub(1);
            }
            let (here, coming): (Vec<Follower>, Vec<Follower>) =
                std::mem::take(&mut self.followers).into_iter().partition(|f| f.turns == 0);
            self.followers = coming;
            for f in here {
                // No free tile anywhere (it can't really happen): it
                // waits on the stairs and tries again next turn.
                if let Some(actor) = self.arrive(f.actor) {
                    self.followers.push(Follower { actor, turns: 1 });
                }
            }
        }
        if self.floor_turns.is_multiple_of(BACKFILL_TURNS) {
            self.spawn_backfill();
            self.check_t3_notice();
        }
    }

    /// A follower steps off the stairs at the arrival point, or the
    /// nearest free tile. The player is always told. Gives the creature
    /// back if the floor has no free tile at all.
    pub(super) fn arrive(&mut self, mut a: Actor) -> Option<Actor> {
        let dist = mapgen::walk_distances(&self.map, self.arrival);
        let mut tiles: Vec<((i32, i32), i32)> = (0..dist.len() as i32)
            .filter_map(|i| dist[i as usize].map(|d| ((i % self.map.width, i / self.map.width), d)))
            .filter(|(p, _)| !self.occupied(*p))
            .collect();
        tiles.sort_by_key(|(p, d)| (*d, p.1, p.0));
        let Some((pos, _)) = tiles.first().copied() else { return Some(a) };
        // A seal does not survive the stairs. The stairs only open once
        // every seal is gone, so no follower should carry one; if one
        // ever does (GUESS), it crumbles here rather than locking a floor
        // whose own guardian the player may already have dealt with.
        let seals: Vec<PartId> = a.body.parts.iter().filter(|p| p.is_seal()).map(|p| p.id).collect();
        for id in seals {
            a.body.destroy(id);
        }
        if self.has_second_lives() && a.proto.is_none() {
            // As it is now, for want of its type's body.
            let mut body = a.body.clone();
            body.strip_gear();
            a.proto = Some(std::sync::Arc::new(body));
        }
        a.pos = pos;
        a.energy = 0;
        a.motion = Motion::default();
        a.mind.home = pos;
        a.mind.room = None;
        a.mind.foe = None;
        a.mind.target = None;
        a.mind.goal = None;
        a.rules.alarmed = 0;
        a.rules.perched = false;
        a.rules.statue = false;
        a.rules.webbed = None;
        a.rules.calm = false;
        a.unfed = true;
        let name = a.name();
        self.actors.push(a);
        let was = std::mem::replace(&mut self.mute, false);
        self.message(format!("The {name} followed you down."));
        self.mute = was;
        self.check_t3_notice();
        None
    }

    /// Rooms a backfill creature may spawn in: cleared (no living
    /// main-type creature that belongs to the room), out of the player's
    /// sight, and with fewer than `BACKFILL_MAX_PER_ROOM` backfill
    /// creatures alive. GUESS: the start room, which never had an
    /// encounter, counts as cleared from the start (the handoff does not
    /// say), and so does the stairs room once every guardian creature is dead.
    /// Vaults and shrines stay empty; a cleared nest is like any room.
    /// GUESS: "belongs to" is the room a creature spawned in, wherever it
    /// has wandered since; followers from the floor above belong to none.
    pub fn backfill_rooms(&self) -> Vec<usize> {
        // One giant a room (Chig) goes for these too.
        let most = if self.theme == Theme::GiantsHall { 1 } else { BACKFILL_MAX_PER_ROOM };
        (0..self.rooms.len())
            .filter(|r| {
                let of_room = |a: &&Actor| a.mind.room == Some(*r);
                let main = self.actors.iter().filter(of_room).any(|a| a.role.is_some_and(Role::is_main));
                let backfill = self.actors.iter().filter(of_room).filter(|a| a.role == Some(Role::Backfill)).count();
                let seen = self.rooms[*r].tiles().into_iter().any(|t| self.player_sees(t));
                !self.is_quiet_room(*r) && !main && backfill < most && !seen
            })
            .collect()
    }

    /// Spawn one backfill creature in a random eligible room, if any.
    pub(crate) fn spawn_backfill(&mut self) -> Option<u32> {
        let kind = self.kinds.iter().find(|k| k.role == Role::Backfill).cloned()?;
        let rooms = self.backfill_rooms();
        if rooms.is_empty() {
            return None;
        }
        let room = self.pick(&rooms);
        // Never on a tile the stairs show: it would pop up on screen. A
        // room with no other free tile gets nothing this time.
        let mut tiles = self.free_tiles(room);
        tiles.retain(|t| !self.in_view(*t));
        if tiles.is_empty() {
            return None;
        }
        let pos = self.pick(&tiles);
        Some(self.spawn_kind(&kind, pos, Some(room)))
    }
}

/// Hooks for `floor_tests`, which sits outside `game` and so can't reach
/// its private helpers.
#[cfg(test)]
impl Game {
    /// Take a part off a creature the way a hit would (`Game::cut`),
    /// with `killer` named as whoever did it ("you" for the player).
    pub fn test_cut(&mut self, id: u32, part: PartId, killer: &str, how: Cut) {
        if let Some(idx) = self.index_of(id) {
            self.cut(idx, part, killer, how);
        }
    }

    /// Kill a creature for good by destroying what keeps it alive (heads,
    /// or a hollow part) one after another. A creature that would rise
    /// again (creature batch 3) is stood up at once and killed again until
    /// it stays down.
    pub fn test_kill(&mut self, id: u32, killer: &str) {
        for _ in 0..100 {
            if self.index_of(id).is_none() {
                let Some(r) = self.rules.rl3.risers.iter().position(|r| r.actor.id == id) else { return };
                let r = self.rules.rl3.risers.remove(r);
                self.actors.push(Actor { pos: r.pos, ..r.actor });
            }
            let idx = self.index_of(id).expect("there");
            let Some(head) =
                self.actors[idx].body.parts.iter().find(|p| self.actors[idx].body.lives_by(p)).map(|p| p.id)
            else {
                return;
            };
            self.cut(idx, head, killer, Cut::Destroy);
        }
    }

    /// A knockback of `tiles` away from the actor `from`.
    pub fn test_knock_back(&mut self, from: u32, id: u32, tiles: i32) {
        self.knock_back(from, id, tiles);
    }

    /// Silence the log, as while creatures fight out of the player's sight.
    pub fn test_set_mute(&mut self, mute: bool) {
        self.mute = mute;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_a_new_run_fills_floor_one_and_random_walking_never_panics() {
        crate::test_util::par_seeds(0..30, |seed| {
            let mut g = Game::new(seed);
            assert_eq!(g.depth, 1);
            assert!(g.seals() >= 1, "seed {seed}: the guardian has a seal");
            assert_eq!(g.actors.iter().filter(|a| a.role == Some(Role::Loner)).count(), 1);
            assert!(g.actors.iter().skip(1).all(|a| g.room_at(a.pos) != g.arrival_room));
            let mut rng = Rng::new(seed);
            for _ in 0..300 {
                let d = DIRECTIONS[rng.range(0, 7) as usize];
                g.player_act(Action::Move(d.0, d.1));
            }
        });
    }

    #[test]
    #[ignore]
    fn print_points() {
        let mut v: Vec<(f32, u32, &str)> =
            Species::ALL.iter().map(|s| (mutate::species_points(*s), s.tier(), s.name())).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (p, t, n) in v {
            println!("{p:5.1} t{t} {n}");
        }
        let g = Game::new(3);
        for a in g.actors.iter().skip(1) {
            println!("{:?} {} room {:?} pts {}", a.role, a.name(), a.mind.room, a.points);
        }
        println!("human {}", crate::body::human(&mut IdGen::default()).total_points());
    }
}
