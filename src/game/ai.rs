//! Enemy minds (enemy AI handoff, 2026-12-15): intelligence tiers,
//! temperaments, who fights whom, and what the UI can ask about them.
//! The turn logic itself is in `ai_act`. Numbers marked GUESS are
//! proposals Chig has not confirmed.

pub use super::diet::Diet;
use super::*;

/// How a creature behaves towards others until something provokes it.
/// Rolled once per species at the start of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Temperament {
    /// Runs from the player and from aggressive creatures; fights back
    /// only when hit or cornered.
    Skittish,
    /// Wanders the map; engages anything hostile within `ROAMING_RADIUS`.
    Roaming,
    /// Guards the room it spawned in (`ROOM_AGGRO`, `ROOM_LEASH`) and
    /// engages anything that comes into it. Without a room (the arena, a
    /// follower from the floor above) it guards a circle round where it
    /// spawned (`TERRITORY_AGGRO`, `TERRITORY_LEASH`).
    Territorial,
    /// Hunts the player and other species on sight.
    Aggressive,
}

impl Temperament {
    pub const ALL: [Temperament; 4] =
        [Temperament::Skittish, Temperament::Roaming, Temperament::Territorial, Temperament::Aggressive];

    pub fn name(self) -> &'static str {
        match self {
            Temperament::Skittish => "skittish",
            Temperament::Roaming => "passive, roaming",
            Temperament::Territorial => "passive, territorial",
            Temperament::Aggressive => "aggressive",
        }
    }

    /// One line for the hover panel.
    pub fn describe(self) -> &'static str {
        match self {
            Temperament::Skittish => "runs away; fights only when hit or cornered",
            Temperament::Roaming => "wanders; attacks what comes within 3 tiles",
            Temperament::Territorial => "guards its room; attacks what comes in",
            Temperament::Aggressive => "hunts you and other species on sight",
        }
    }
}

/// Temperament weights (skittish, roaming, territorial, aggressive) by
/// species type. GUESS.
pub fn temperament_weights(diet: Diet) -> [i32; 4] {
    match diet {
        Diet::Prey => [60, 25, 10, 5],
        Diet::Neutral => [20, 35, 30, 15],
        Diet::Predator => [5, 20, 25, 50],
    }
}

/// A roaming creature engages the player or an aggressive creature this
/// close (Chig).
pub const ROAMING_RADIUS: i32 = 3;
/// A territorial creature without a room engages anyone this close.
/// GUESS.
pub const TERRITORY_AGGRO: i32 = 6;
/// A territorial creature without a room only fights while this close
/// to where it spawned; past that it walks back. GUESS.
pub const TERRITORY_LEASH: i32 = 8;
/// A territorial creature with a room engages anyone hostile inside the
/// room or within this many tiles of it (1: someone standing in a
/// doorway counts). GUESS.
pub const ROOM_AGGRO: i32 = 1;
/// A territorial creature with a room chases only while it is itself
/// within this many tiles of the room; past that it walks back in. GUESS.
pub const ROOM_LEASH: i32 = 4;
/// A roaming creature whose way is blocked by another creature, with no
/// short way round, picks somewhere else to go after this many of its
/// turns (so two that meet in a crowded doorway don't wait for ever). GUESS.
pub const ROAM_PATIENCE: u8 = 3;
/// A roaming creature walks round whoever stands in its way if that
/// adds at most this many steps; otherwise it waits. GUESS.
pub const ROAM_DETOUR: usize = 6;
/// A skittish creature that was hit fights back until this many of its
/// turns pass without it being hit again (Chig).
pub const SKITTISH_FIGHT_TURNS: u32 = 3;
/// A tier 2 launcher comes with this many shots. GUESS.
pub const ENEMY_AMMO: (i32, i32) = (4, 8);
/// Tier 3 fires past a creature in the way only if that creature has
/// under this share of its own total effectiveness. GUESS.
pub const T3_IGNORE_RATIO: f32 = 0.5;
/// Line of fire: percent added to a blocker's roll per size step it is
/// bigger than the target, and per size step bigger than the shooter
/// (taken off when smaller). GUESS.
pub const LOF_SIZE_STEP: i32 = 10;

/// What an enemy carries and remembers between turns.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Mind {
    /// Set for creatures whose temperament is fixed (arena and test
    /// creatures are aggressive); otherwise its species' roll is used.
    pub fixed: Option<Temperament>,
    /// Where it spawned (a territorial creature's ground).
    pub home: (i32, i32),
    /// Who it is fighting because they hit it, by actor id.
    pub foe: Option<u32>,
    /// Who it attacked or chased on its last turn, by actor id.
    pub target: Option<u32>,
    /// Its own turns since it was last hit (a skittish creature calms
    /// down after `SKITTISH_FIGHT_TURNS`).
    pub since_hit: u32,
    /// Where it is wandering to.
    pub goal: Option<(i32, i32)>,
    /// Gear it carries but does not hold or wear (ammo, tier 3 spares).
    pub pack: Vec<Gear>,
    /// Mulch it has gathered (tier 3 heals with it).
    pub mulch: u32,
    /// Extra energy its last action cost beyond one turn (a 5-turn swap).
    pub extra_cost: i32,
    /// The room it spawned in (index into `Game::rooms`): a territorial
    /// creature's ground.
    pub room: Option<usize>,
    /// It never leaves `room` (the backfill creature).
    pub bound: bool,
    /// The steps left to `goal` for a roaming creature, the next one
    /// last. Remembered so that wandering does not search the whole
    /// floor for a path every turn.
    pub route: Vec<(i32, i32)>,
    /// Turns in a row a roaming creature found its next step taken.
    pub blocked: u8,
    /// Its voice was heard when it first came for the player (`cues`).
    #[serde(default)]
    pub called: bool,
}

/// One ranged attack an enemy has, for the sidebar and hover panel.
#[derive(Clone, Debug, PartialEq)]
pub struct RangedInfo {
    /// "spit", "web", "throw knife", "shortbow (5 arrows)".
    pub label: String,
    pub min: i32,
    pub max: i32,
    /// Turns until it can be used (0 = ready). A natural part recharging,
    /// or 1 for a launcher that still needs loading.
    pub ready_in: u32,
    /// It is ready, the player is in range and in sight: it can hit the
    /// player right now.
    pub can_hit_now: bool,
}

impl Game {
    /// An actor's intelligence tier, 1 to 4, from the heads it has now.
    pub fn tier_of(&self, a: &Actor) -> u32 {
        a.body.intelligence_tier()
    }

    /// The temperament a species rolled for this run.
    pub fn species_temperament(&self, species: Species) -> Temperament {
        let i = Species::ALL.iter().position(|s| *s == species).unwrap_or(0);
        self.temperaments.get(i).copied().unwrap_or(Temperament::Aggressive)
    }

    /// How an actor behaves right now: its species' roll (or its fixed
    /// temperament), adjusted for its tier. Tier 3 hunts (aggressive), but
    /// picks its fights: one much weaker than the player avoids it
    /// (`tier3_ai`). A tier 2 creature is never skittish (GUESS: it roams
    /// instead). A creature rallied by a tier 3 is aggressive while the
    /// rally lasts.
    pub fn temperament_of(&self, a: &Actor) -> Temperament {
        let Some(species) = a.species else { return Temperament::Aggressive };
        if let Some(t) = Game::t3ai_temperament(a) {
            return t;
        }
        let base = a.mind.fixed.unwrap_or_else(|| self.species_temperament(species));
        match (self.tier_of(a), base) {
            (3.., _) => Temperament::Aggressive,
            (2, Temperament::Skittish) => Temperament::Roaming,
            (_, t) => t,
        }
    }

    /// Roll every species' temperament for the run from its type's
    /// weights. A species that is tier 2 never rolls skittish, and a tier
    /// 3 one rolls nothing: it hunts and picks its fights (`tier3_ai`),
    /// so it counts as aggressive. Uses its own random stream, so adding
    /// species doesn't change the rest of a seed's run.
    pub(super) fn roll_temperaments(&mut self) {
        let mut rng = Rng::new(self.seed ^ 0x7E3A_9E1D_55AA_10C3);
        let mut ids = IdGen::default();
        self.temperaments = Species::ALL
            .iter()
            .map(|s| {
                let tier = s.body(&mut ids).intelligence_tier();
                if tier >= 3 {
                    return Temperament::Aggressive;
                }
                let mut weights = temperament_weights(s.diet());
                if tier == 2 {
                    weights[0] = 0;
                }
                let mut roll = rng.range(1, weights.iter().sum());
                for (t, w) in Temperament::ALL.iter().zip(weights) {
                    roll -= w;
                    if roll <= 0 {
                        return *t;
                    }
                }
                Temperament::Aggressive
            })
            .collect();
    }

    // ---- Names in the log ----

    /// "You" or "The wolf".
    pub(super) fn subject(&self, idx: usize) -> String {
        let a = &self.actors[idx];
        if a.is_player() {
            "You".to_string()
        } else {
            format!("The {}", a.name())
        }
    }

    /// "you" or "the wolf".
    pub(super) fn object(&self, idx: usize) -> String {
        let a = &self.actors[idx];
        if a.is_player() {
            "you".to_string()
        } else {
            format!("the {}", a.name())
        }
    }

    /// "your" or "the wolf's".
    pub(super) fn owner(&self, idx: usize) -> String {
        let a = &self.actors[idx];
        if a.is_player() {
            "your".to_string()
        } else {
            format!("the {}'s", a.name())
        }
    }

    // ---- Who fights whom ----

    /// Whether two actors are enemies right now: the player's side (the
    /// player and allies) and any creature, or two creatures of which one
    /// is fighting the other. The player and allies never are, and nobody is
    /// an enemy of a calm creature (`paradise`) or a prisoner (`prison`).
    pub fn hostile(&self, a: &Actor, b: &Actor) -> bool {
        if a.id == b.id || a.is_at_peace() || b.is_at_peace() {
            return false;
        }
        let ours = |x: &Actor| x.is_player() || x.allied();
        if ours(a) || ours(b) {
            return ours(a) != ours(b);
        }
        let fights = |x: &Actor, y: &Actor| x.mind.target == Some(y.id) || x.mind.foe == Some(y.id);
        fights(a, b) || fights(b, a)
    }

    /// Whether the actor at `a` can see the tile `pos`.
    pub(crate) fn sees(&self, a: usize, pos: (i32, i32)) -> bool {
        if a == 0 {
            return self.player_sees(pos);
        }
        self.sees_within(a, self.actor_vision(&self.actors[a]), pos)
    }

    /// `sees` for a caller that already has the actor's sight range
    /// (`Body::vision` walks the whole body, which adds up when one
    /// creature looks at every other creature on the floor). Pass
    /// `actor_vision` (blinding counts).
    pub(super) fn sees_within(&self, a: usize, vision: i32, pos: (i32, i32)) -> bool {
        if a == 0 {
            return self.player_sees(pos);
        }
        let me = self.actors[a].pos;
        let d = distance(me, pos);
        // Extras pass: a conspicuous body there is seen from further.
        // Item generation: Conspicuous and Hushed gear (never below 1).
        let reach = vision + self.notice_range_at(a, pos) + self.notice_shift_from_gear(a, pos);
        d <= reach.max(vision.min(1)) && self.map.line_of_sight(me, pos)
    }

    /// The creature `victim` was hit by `attacker`: it fights whoever hit
    /// it (GUESS), except that a creature already fighting the player is
    /// not drawn off by another creature's shot (`shot`: a ranged attack;
    /// Chig). A melee hit always turns it on its attacker.
    pub(super) fn provoke(&mut self, victim: u32, attacker: u32, shot: bool) {
        if victim == attacker || victim == PLAYER_ID || self.both_for_boss(victim, attacker) {
            return;
        }
        let Some(v) = self.index_of(victim) else { return };
        if let Some(room) = self.actor(attacker).and_then(|by| self.calm_room(by, &self.actors[v])) {
            self.turn_room(room);
        }
        if self.actors[v].rules.statue {
            self.wake_statues(self.actors[v].pos);
        }
        let mind = &mut self.actors[v].mind;
        mind.since_hit = 0;
        if shot && attacker != PLAYER_ID && mind.target == Some(PLAYER_ID) {
            return;
        }
        mind.foe = Some(attacker);
    }

    // ---- Line of fire ----

    /// Indices of the creatures standing strictly between two actors on
    /// the line a shot takes, nearest the shooter first. Swallowed and
    /// hidden ones (dug in, a mimic passing for gear) are not in the way.
    pub(super) fn blockers(&self, att: usize, def: usize) -> Vec<usize> {
        crate::map::line_between(self.actors[att].pos, self.actors[def].pos)
            .into_iter()
            .filter_map(|t| self.actors.iter().position(|a| a.pos == t && !a.swallowed() && !self.is_hidden(a)))
            .filter(|i| *i != att && *i != def)
            .collect()
    }

    /// The chance a shot from `att` meant for `def` hits the creature at
    /// `b` standing in the way: the normal hit chance against it with the
    /// range falloff at its distance, plus `LOF_SIZE_STEP` percent per
    /// size step it is bigger than the target and per size step it is
    /// bigger than the shooter (less when smaller). GUESS numbers.
    pub fn blocker_chance(&self, att: usize, def: usize, b: usize, atk: &Attack) -> i32 {
        let (shooter, target, blocker) = (&self.actors[att], &self.actors[def], &self.actors[b]);
        let base = self.enemy_shot_chance(att, b, atk);
        let size = blocker.body.size_class();
        let steps = (size - target.body.size_class()) + (size - shooter.body.size_class());
        (base + LOF_SIZE_STEP * steps).clamp(0, 100)
    }

    /// Roll line of fire for a shot from `att` at `def`: each creature in
    /// the way, from the shooter outward, rolls to take the shot. Returns
    /// the first that does, with its chance.
    pub(super) fn intercept(&mut self, att: usize, def: usize, atk: &Attack) -> Option<(usize, i32)> {
        for b in self.blockers(att, def) {
            let chance = self.blocker_chance(att, def, b, atk);
            if self.rng.percent(chance) {
                return Some((b, chance));
            }
        }
        None
    }

    /// Log that the creature at `b` got in the way of a shot. When it is
    /// the player, the rest of the shot is logged even if the shooter and
    /// its target are both out of sight: the player is never hit in
    /// silence.
    pub(super) fn note_in_the_way(&mut self, b: usize) {
        let line = if self.actors[b].is_player() {
            self.mute = false;
            "You are in the way!".to_string()
        } else {
            format!("The {} is in the way!", self.actors[b].name())
        };
        self.message(line);
    }

    /// Resolve a ranged attack from `att` at `def` through line of fire.
    /// Returns the id of the creature the shot was rolled against last
    /// (the blocker that took it, else the target) and the damage dealt,
    /// None on a miss.
    pub(super) fn fly_at(&mut self, att: usize, def: usize, atk: &Attack, chance: i32) -> (u32, Option<i32>) {
        // t3ai: a tier 3 shooter's called shot (lost if a blocker takes it).
        let (aim, chance) = self.t3ai_ranged_call(att, def, atk, chance);
        self.cue_shot(att, atk);
        if let Some((b, c)) = self.intercept(att, def, atk) {
            self.note_in_the_way(b);
            let id = self.actors[b].id;
            return (id, self.strike_with(att, b, atk, None, c, Some(true)));
        }
        (self.actors[def].id, self.strike(att, def, atk, aim, chance))
    }

    /// Names of the creatures standing on the line between the player and
    /// the creature `target`, nearest the player first: each may take a
    /// shot meant for the target.
    pub fn in_the_way(&self, target: u32) -> Vec<&'static str> {
        let Some(def) = self.index_of(target) else { return Vec::new() };
        self.blockers(0, def).into_iter().map(|b| self.actors[b].name()).collect()
    }

    // ---- For the UI ----

    /// Every ranged attack an enemy could make at the player: natural
    /// ranged parts, a held launcher it can fire (tier 2 and up) and the
    /// things its tier lets it throw.
    pub fn enemy_ranged(&self, a: &Actor) -> Vec<RangedInfo> {
        let player = self.player();
        let d = distance(a.pos, player.pos);
        let in_sight = d <= self.actor_vision(a) && self.map.line_of_sight(a.pos, player.pos);
        let info = |label: String, r: RangeDef, ready_in: u32| RangedInfo {
            label,
            min: r.min,
            max: r.max,
            ready_in,
            can_hit_now: ready_in == 0 && in_sight && r.contains(d),
        };
        let mut out = Vec::new();
        for p in &a.body.parts {
            let Some(r) = &p.def.ranged else { continue };
            let (ammo, cooldown) = a.status.charge(p.id, r.charges);
            let label = format!(
                "{} ({})",
                p.as_read(r.verb),
                p.name().strip_prefix(a.type_name()).map_or(p.name(), str::trim_start)
            );
            out.push(info(label, r.range, if ammo == 0 { cooldown.max(1) } else { 0 }));
        }
        let tier = self.tier_of(a);
        for g in &a.body.grips {
            match g.gear.launcher() {
                Some(l) if tier >= 2 && (g.gear.loaded.is_some() || self.ammo_for(a, &g.gear).is_some()) => {
                    let mut range = l.range;
                    range.falloff += items::AMMO_FALLOFF_PER_SIZE;
                    let shots = g.gear.loaded.as_ref().map_or(0, |x| x.count)
                        + self.ammo_for(a, &g.gear).map_or(0, |i| a.mind.pack[i].count);
                    let label = format!("{} ({shots} shot{})", g.gear.name(), if shots == 1 { "" } else { "s" });
                    out.push(info(label, range, if g.gear.loaded.is_some() { 0 } else { 1 }));
                }
                _ if self.will_throw(a, &g.gear) => {
                    out.push(info(format!("throw {}", g.gear.name()), g.gear.throw_range(), 0))
                }
                _ => {}
            }
        }
        out
    }

    /// Index in the actor's pack of ammo that fits `launcher`.
    pub(super) fn ammo_for(&self, a: &Actor, launcher: &Gear) -> Option<usize> {
        let l = launcher.launcher()?;
        a.mind.pack.iter().position(|g| super::item_ranged::fits_launcher(g, l.ammo))
    }

    /// Whether an enemy would throw this thing it holds (`would_throw`).
    pub(super) fn will_throw(&self, a: &Actor, g: &Gear) -> bool {
        crate::game::would_throw(&a.body, &a.mind.pack, g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperament_weights_follow_the_species_type() {
        assert_eq!(temperament_weights(Diet::Prey), [60, 25, 10, 5]);
        assert_eq!(temperament_weights(Diet::Neutral), [20, 35, 30, 15]);
        assert_eq!(temperament_weights(Diet::Predator), [5, 20, 25, 50]);
        // In the order of `Temperament::ALL`.
        assert_eq!(Temperament::ALL[0], Temperament::Skittish);
        assert_eq!(Temperament::ALL[3], Temperament::Aggressive);
    }

    #[test]
    fn rolls_follow_the_weights_over_many_runs() {
        // Over 150 runs a tier 1 species rolls each temperament roughly
        // as often as its type's weights say.
        let species = Species::Wolf;
        let weights = temperament_weights(species.diet());
        let runs = 150;
        let mut seen = [0; 4];
        let mut g = Game::arena(1);
        for seed in 0..runs {
            g.seed = seed;
            g.roll_temperaments();
            let t = g.species_temperament(species);
            seen[Temperament::ALL.iter().position(|x| *x == t).unwrap()] += 1;
        }
        for i in 0..4 {
            let want = runs as i32 * weights[i] / 100;
            assert!(
                (seen[i] - want).abs() <= runs as i32 / 8,
                "{:?}: {} rolls, about {want} expected",
                Temperament::ALL[i],
                seen[i]
            );
        }
    }

    #[test]
    fn a_missing_species_roll_counts_as_aggressive() {
        let mut g = Game::arena(1);
        g.temperaments.clear();
        assert_eq!(g.species_temperament(Species::Rabbit), Temperament::Aggressive);
    }
}
