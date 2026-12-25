//! Tier 3 batch (handoff/tier3-creatures-behaviours-handoff.md): the
//! five species' own rules (lich stitching, dullahan head-taking,
//! rakshasa disguise, ogre tier drop). The behaviours every tier 3
//! creature shares are in `tier3_ai`. Numbers marked GUESS are proposals
//! Chig has not confirmed.

use super::*;

/// A lich stitches loose parts lying within this many tiles of one spot
/// (the spot is a loose head). GUESS.
pub const STITCH_RANGE: i32 = 3;
/// A lich (or dullahan) in a fight goes after loose parts while its target
/// is at least this many tiles away. GUESS.
pub const ERRAND_DISTANCE: i32 = 3;
/// A lich keeps at most this many stitched horrors alive. GUESS.
pub const MAX_HORRORS: usize = 2;
/// Stitching takes this many turns (the swap time).
pub const STITCH_TURNS: i32 = 5;
/// Percent of hits on a dullahan's head-holding hand that land on the
/// head it carries. GUESS.
pub const HELD_HEAD_HIT: i32 = 50;
/// What a stitched horror is called.
pub const HORROR_NAME: &str = "stitched horror";

/// What a disguised rakshasa looks like (`T3State::disguise`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Disguise {
    /// The species it passes for.
    pub species: Species,
    /// The body shown on hover and in the close-up: the fake species'
    /// body with one limb a tiger leg (the giveaway).
    pub body: Body,
    /// Its real threat colour, back on reveal (green while disguised).
    pub threat: f32,
}

/// Per-actor state, kept on `Actor::t3`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct T3State {
    // ---- t3species ----
    /// A rakshasa's disguise while it lasts.
    pub disguise: Option<Box<Disguise>>,
    /// A stitched horror: the id of the lich that made it.
    pub stitched_by: Option<u32>,
    /// A three-headed ogre that dropped below tier 3 (logged once).
    pub confused: bool,
    /// Where a lich or dullahan is walking to for loose parts, remembered
    /// so a step that loses sight of them (a doorway) does not stop it.
    pub errand_goal: Option<(i32, i32)>,
    // ---- end t3species ----
    // ---- t3ai: tier 3 behaviours (src/game/tier3_ai.rs) ----
    /// The player's head it took aim at this turn (a 2-turn head shot).
    pub t3ai_aim: Option<crate::body::PartId>,
    /// Last turn's aim, ready to strike this turn.
    pub t3ai_ready: Option<crate::body::PartId>,
    /// The player's part called for this turn's first strike.
    pub t3ai_call: Option<crate::body::PartId>,
    /// It has seen the player (and rallied its room, if strong enough).
    pub t3ai_seen: bool,
    /// Own turns left rallied by a tier 3 creature (any creature).
    pub t3ai_rallied: u32,
    /// Breaking off to heal with its mulch.
    pub t3ai_retreat: bool,
    /// Too weak to take the player on (picks its fights).
    pub t3ai_weak: bool,
    /// Own turns until it re-checks `t3ai_weak` (0: now).
    pub t3ai_recheck: u32,
    // ---- end t3ai ----
}

/// Whether two creatures are on the same side through stitching: a horror
/// and its lich, or two horrors of the same lich. Allies never pick each
/// other as targets.
#[cfg(test)]
pub fn stitched_allies(a: &Actor, b: &Actor) -> bool {
    stitched_allies_by_id((a.id, a.rules.t3.stitched_by), b)
}

/// `stitched_allies` for an actor given as (id, stitched_by), so a caller
/// can hold it without borrowing the actor.
pub fn stitched_allies_by_id((id, by): (u32, Option<u32>), b: &Actor) -> bool {
    id != b.id
        && (by == Some(b.id) || b.rules.t3.stitched_by == Some(id) || (by.is_some() && by == b.rules.t3.stitched_by))
}

/// Whether a creature given as (id, stitched_by, species) treats `b` as
/// its own kind and never targets it: the same species, except that a
/// stitched horror's only kin are its lich and that lich's other horrors
/// (horrors of two liches fight each other, and other liches).
pub fn treats_as_kin((id, by, species): (u32, Option<u32>, Option<Species>), b: &Actor) -> bool {
    if by.is_some() || b.rules.t3.stitched_by.is_some() {
        return stitched_allies_by_id((id, by), b);
    }
    id != b.id && species == b.species
}

impl Actor {
    /// Its name under any disguise (`Actor::name` gives the disguise's).
    #[cfg(test)]
    pub fn real_name(&self) -> &'static str {
        self.label.unwrap_or_else(|| self.species.map_or("you", Species::name))
    }

    /// Whether it is a rakshasa still in disguise.
    pub fn disguised(&self) -> bool {
        self.rules.t3.disguise.is_some()
    }

    /// The body the player is shown: a disguise's fake body, else its own.
    pub fn shown_body(&self) -> &Body {
        self.rules.t3.disguise.as_ref().map_or(&self.body, |d| &d.body)
    }

    /// The actor as the player is shown it (hover panel): a disguise's
    /// fake species and body, with nothing held, worn or carried; else
    /// itself.
    pub fn shown_actor(&self) -> std::borrow::Cow<'_, Actor> {
        let Some(d) = &self.rules.t3.disguise else { return std::borrow::Cow::Borrowed(self) };
        let mut a = self.clone();
        a.species = Some(d.species);
        a.label = None;
        a.body = d.body.clone();
        a.mind.pack.clear();
        std::borrow::Cow::Owned(a)
    }

    /// The points shown: a disguise's fake body's, else its own.
    pub fn shown_points(&self) -> f32 {
        self.rules.t3.disguise.as_ref().map_or(self.points, |d| d.body.total_points())
    }
}

impl Game {
    // ---- Spawning ----

    /// A creature was just added (`add_creature`): an ogre takes up its
    /// maul, a shapeshifter puts on its disguise.
    pub(super) fn tier3_on_add(&mut self, id: u32) {
        let Some(idx) = self.index_of(id) else { return };
        if self.actors[idx].species == Some(Species::ThreeHeadedOgre) {
            self.arm_ogre(idx);
        }
        if self.actors[idx].body.parts.iter().any(|p| p.has_extra(ExtraEffect::Shapeshifter)) {
            self.put_on_disguise(idx);
        }
    }

    /// An ogre spawns holding a maul in both hands (its "club"); whatever
    /// it was given to hold goes in its pack. The maul is its own
    /// (`Body::given_gear`): it never drops it for its bare hands.
    fn arm_ogre(&mut self, idx: usize) {
        let maul = Gear::new(self.ids.next(), &items::MAUL);
        let a = &mut self.actors[idx];
        a.body.given_gear = Some(maul.id);
        // Item generation: a cursed item stays in its hands.
        let held: Vec<GearId> = a.body.grips.iter().filter(|g| !g.gear.roll.cursed).map(|g| g.gear.id).collect();
        for g in held {
            if let Some(g) = a.body.release(g) {
                a.mind.pack.push(g);
            }
        }
        let body = &a.body;
        let Some(hand) = body
            .hands()
            .into_iter()
            .find(|h| body.hands_for(*h, maul.size()).is_ok_and(|hs| hs.iter().all(|x| body.grip_of(*x).is_none())))
        else {
            return;
        };
        if let Ok(back) = a.body.hold(hand, maul) {
            a.mind.pack.extend(back);
        }
    }

    /// The species a shapeshifter passes for: the floor's weakest type
    /// (lowest total effectiveness), else a rat.
    pub(super) fn weakest_lookalike(&self) -> Species {
        self.kinds
            .iter()
            .filter(|k| !k.proto.parts.iter().any(|p| p.def.extra.contains(&ExtraEffect::Shapeshifter)))
            .min_by(|a, b| a.proto.total_effectiveness().total_cmp(&b.proto.total_effectiveness()))
            .map_or(Species::Rat, |k| k.species)
    }

    /// Put on a disguise: the weakest species' name, glyph and body, with
    /// one random limb shown as the shapeshifter's own first limb (a
    /// rakshasa's tiger leg, a pooka's horse leg; a tiger leg if it has
    /// none), and a green threat colour.
    pub fn put_on_disguise(&mut self, idx: usize) {
        let species = self.weakest_lookalike();
        let mut body = species.body(&mut self.ids);
        let limbs: Vec<PartId> = body.parts.iter().filter(|p| p.category() == Category::Limb).map(|p| p.id).collect();
        if !limbs.is_empty() {
            let pick = self.pick(&limbs);
            let own = self.actors[idx].body.parts.iter().find(|p| p.category() == Category::Limb).map(|p| p.def);
            body.replace_def(pick, own.unwrap_or(&crate::creatures::humanoids_t3::RAKSHASA_LEG));
        }
        let a = &mut self.actors[idx];
        a.rules.t3.disguise = Some(Box::new(Disguise { species, body, threat: a.threat }));
        a.threat = 0.0;
    }

    // ---- Revealing ----

    /// Drop the disguise of the actor with this id, if it has one, for
    /// good: "The rat was a rakshasa!"
    pub(super) fn reveal_disguise(&mut self, id: u32) {
        let Some(idx) = self.index_of(id) else { return };
        let Some(d) = self.actors[idx].rules.t3.disguise.take() else { return };
        self.actors[idx].threat = d.threat;
        let line = format!("The {} was a {}!", d.species.name(), self.actors[idx].name());
        // The player is always told when it happens next to them.
        let near = distance(self.actors[idx].pos, self.player().pos) <= 1;
        let was = if near { std::mem::replace(&mut self.mute, false) } else { self.mute };
        self.message(line);
        self.mute = was;
    }

    /// Every disguised creature next to the player shows itself.
    pub(super) fn reveal_disguises_near_player(&mut self) {
        let me = self.player().pos;
        let ids: Vec<u32> = self
            .actors
            .iter()
            .filter(|a| !a.is_player() && a.disguised() && distance(a.pos, me) <= 1)
            .map(|a| a.id)
            .collect();
        for id in ids {
            self.reveal_disguise(id);
        }
    }

    // ---- The dullahan's carried head ----

    /// A hit landing on a dullahan's head-holding hand lands on the head
    /// it carries instead, half the time (GUESS). Returns the part hit.
    pub(crate) fn hit_held_head(&mut self, def: usize, target: PartId) -> PartId {
        use crate::creatures::undead_t3::{DULLAHAN_HEAD, DULLAHAN_HEAD_HAND};
        let body = &self.actors[def].body;
        if !body.part(target).is_some_and(|p| std::ptr::eq(p.def, &DULLAHAN_HEAD_HAND)) {
            return target;
        }
        let Some(head) = body.parts.iter().find(|p| std::ptr::eq(p.def, &DULLAHAN_HEAD)).map(|p| p.id) else {
            return target;
        };
        if self.rng.percent(HELD_HEAD_HIT) {
            head
        } else {
            target
        }
    }

    // ---- After a cut ----

    /// A three-headed ogre that lost enough heads to drop below tier 3
    /// says so, once.
    pub(super) fn ogre_lost_heads(&mut self, idx: usize) {
        let a = &self.actors[idx];
        if a.species != Some(Species::ThreeHeadedOgre) || a.rules.t3.confused || a.body.intelligence_tier() >= 3 {
            return;
        }
        self.actors[idx].rules.t3.confused = true;
        let line = format!("The {} looks confused.", self.actors[idx].name());
        self.message(line);
    }

    // ---- Errands: stitching and head-taking ----

    /// What a creature with a stitching kit or a head-taker does instead
    /// of prowling, or of closing in on a target `ERRAND_DISTANCE`+
    /// tiles away. True if it used its turn.
    pub(super) fn special_errand(&mut self, idx: usize) -> bool {
        let body = &self.actors[idx].body;
        let has = |e: ExtraEffect| body.parts.iter().any(|p| p.has_extra(e));
        let (heads, stitch) = (has(ExtraEffect::HeadTaker), has(ExtraEffect::StitchingKit));
        (heads && self.take_loose_heads(idx)) || (stitch && self.go_and_stitch(idx))
    }

    /// One step along the path to `to`, if the next tile is free.
    fn step_along_path(&mut self, idx: usize, to: (i32, i32)) -> bool {
        let Some(next) = self.next_step(idx, to) else { return false };
        if !self.may_enter(idx, next) {
            return false;
        }
        self.actors[idx].pos = next;
        true
    }

    /// The open head slot a head-taker fills next: its neck (a torso's
    /// head slot) first, then any other.
    fn open_head_slot(body: &Body) -> Option<(PartId, usize)> {
        let free = |p: &Part| p.free_slot(Category::Head).map(|i| (p.id, i));
        body.parts
            .iter()
            .filter(|p| p.category() == Category::Structural)
            .find_map(free)
            .or_else(|| body.parts.iter().find_map(free))
    }

    /// A head-taker with an open head slot grafts a loose head lying under
    /// it (1 turn), or walks to the nearest loose head it can see.
    fn take_loose_heads(&mut self, idx: usize) -> bool {
        let Some((holder, slot)) = Self::open_head_slot(&self.actors[idx].body) else { return false };
        let me = self.actors[idx].pos;
        if let Some(i) =
            self.floor.iter().position(|(p, part)| *p == me && part.category() == Category::Head && !part.is_alien())
        {
            let (_, part) = self.floor.remove(i);
            let part_name = part.name();
            let body = &self.actors[idx].body;
            let onto = match body.part(holder) {
                Some(h) if h.category() == Category::Structural => "its neck".to_string(),
                Some(h) => format!("its {}", h.name()),
                None => "itself".to_string(),
            };
            match self.actors[idx].body.attach(holder, slot, part.clone()) {
                Ok(()) => {
                    let line = format!("The {} grafts the {part_name} onto {onto}.", self.actors[idx].name());
                    self.message(line);
                    return true;
                }
                Err(_) => {
                    self.floor.push((me, part));
                    return false;
                }
            }
        }
        let remembered = self.actors[idx].rules.t3.errand_goal;
        let goal = self
            .floor
            .iter()
            .filter(|(p, part)| {
                part.category() == Category::Head
                    && !part.is_alien()
                    && !self.occupied(*p)
                    && (Some(*p) == remembered || self.sees(idx, *p))
            })
            .map(|(p, _)| *p)
            .min_by_key(|p| (Some(*p) != remembered, distance(me, *p)));
        self.actors[idx].rules.t3.errand_goal = goal;
        goal.is_some_and(|g| self.step_along_path(idx, g))
    }

    /// The spot a lich would stitch at: a loose head it can see with a
    /// loose torso within `STITCH_RANGE`, the nearest first.
    fn stitch_spot(&self, idx: usize) -> Option<(i32, i32)> {
        let me = self.actors[idx].pos;
        let torso_near = |spot: (i32, i32)| {
            self.floor.iter().any(|(q, p)| {
                p.category() == Category::Structural && !p.is_alien() && distance(*q, spot) <= STITCH_RANGE
            })
        };
        let goal = self.actors[idx].rules.t3.errand_goal;
        self.floor
            .iter()
            .filter(|(p, part)| {
                part.category() == Category::Head
                    && !part.is_alien()
                    && (Some(*p) == goal || self.sees(idx, *p))
                    && torso_near(*p)
            })
            .map(|(p, _)| *p)
            .min_by_key(|p| (Some(*p) != goal, distance(me, *p)))
    }

    /// How many stitched horrors of this lich are alive.
    pub fn count_horrors_of(&self, lich: u32) -> usize {
        self.actors.iter().filter(|a| a.rules.t3.stitched_by == Some(lich)).count()
    }

    /// A lich with fewer than `MAX_HORRORS` horrors walks to a stitching
    /// spot it can see, and next to it stitches a horror (5 turns).
    fn go_and_stitch(&mut self, idx: usize) -> bool {
        let spot = if self.count_horrors_of(self.actors[idx].id) >= MAX_HORRORS { None } else { self.stitch_spot(idx) };
        self.actors[idx].rules.t3.errand_goal = spot;
        let Some(spot) = spot else { return false };
        if distance(self.actors[idx].pos, spot) > 1 {
            return self.step_along_path(idx, spot);
        }
        self.make_horror(idx, spot).is_some()
    }

    /// A free floor tile for a new horror: the spot itself, else the
    /// nearest free one within `STITCH_RANGE` of it.
    fn tile_for_horror(&self, spot: (i32, i32)) -> Option<(i32, i32)> {
        let free = |p: (i32, i32)| self.map.is_walkable(p.0, p.1) && !self.occupied(p);
        let r = STITCH_RANGE;
        (-r..=r)
            .flat_map(|dy| (-r..=r).map(move |dx| (spot.0 + dx, spot.1 + dy)))
            .filter(|p| free(*p))
            .min_by_key(|p| (distance(*p, spot), p.1, p.0))
    }

    /// Stitch the loose parts within `STITCH_RANGE` of `spot` into a new
    /// stitched horror next to the lich at `idx`: the smartest head, the
    /// toughest torso, and the limbs and appendages that fit its open
    /// slots. Each keeps its HP and acceptance. Returns the horror's id.
    pub fn make_horror(&mut self, idx: usize, spot: (i32, i32)) -> Option<u32> {
        let tile = self.tile_for_horror(spot)?;
        let near: Vec<usize> = (0..self.floor.len())
            .filter(|i| distance(self.floor[*i].0, spot) <= STITCH_RANGE && !self.floor[*i].1.is_alien())
            .collect();
        let best = |kind: Category, key: &dyn Fn(&Part) -> f32| {
            near.iter()
                .copied()
                .filter(|i| self.floor[*i].1.category() == kind)
                .max_by(|a, b| key(&self.floor[*a].1).total_cmp(&key(&self.floor[*b].1)))
        };
        let head = best(Category::Head, &|p| p.def.intel() * 100.0 + p.hp as f32)?;
        let torso = best(Category::Structural, &|p| p.hp as f32)?;
        // Rebuild the head and torso with their template slots (a loose
        // part keeps only its own slots), keeping HP, acceptance, armour
        // and organ changes.
        let rebuilt = |id: PartId, p: &Part| {
            let mut fresh = Part::new(id, p.def, p.pos);
            fresh.acceptance = p.acceptance;
            fresh.armour = p.armour.clone();
            fresh.ring = p.ring.clone();
            fresh.organ = p.organ.clone();
            fresh.hp = p.hp.min(fresh.max_hp()).max(1);
            fresh
        };
        let mut used = vec![head, torso];
        let mut body = Body::default();
        let t = rebuilt(self.ids.next(), &self.floor[torso].1);
        let tid = body.add(t, None);
        let h = rebuilt(self.ids.next(), &self.floor[head].1);
        let hid = body.add(h, Some(tid));
        // Limbs onto the torso's open limb slots, then appendages onto the
        // limbs' open end slots, the most effective first.
        for kind in [Category::Limb, Category::Appendage] {
            let mut list: Vec<usize> = near.iter().copied().filter(|i| self.floor[*i].1.category() == kind).collect();
            list.sort_by(|a, b| self.floor[*b].1.effectiveness().total_cmp(&self.floor[*a].1.effectiveness()));
            for i in list {
                let Some((holder, slot)) = body.parts.iter().find_map(|p| p.free_slot(kind).map(|s| (p.id, s))) else {
                    break;
                };
                let part = rebuilt(self.ids.next(), &self.floor[i].1);
                if body.attach(holder, slot, part).is_ok() {
                    used.push(i);
                }
            }
        }
        // The head first, as on every creature.
        if let Some(i) = body.parts.iter().position(|p| p.id == hid) {
            let h = body.parts.remove(i);
            body.parts.insert(0, h);
        }
        used.sort_unstable();
        for i in used.into_iter().rev() {
            self.floor.remove(i);
        }
        // A plain creature with no gear (`add_creature` without its gear
        // roll), then made into a horror.
        let chance = std::mem::replace(&mut self.enemy_gear_chance, 0);
        let id = self.add_creature(Species::Rat, body, tile);
        self.enemy_gear_chance = chance;
        let lich_id = self.actors[idx].id;
        let lich_name = self.actors[idx].name();
        let h = self.actors.last_mut().expect("just added");
        let size = h.body.size_class();
        h.species = None;
        h.label = Some(crate::mutate::intern(HORROR_NAME));
        h.look = Some((if size >= 4 { 'H' } else { 'h' }, size >= 5));
        h.mind.fixed = Some(Temperament::Aggressive);
        h.rules.t3.stitched_by = Some(lich_id);
        // The player's stitching takes its turns as the action's cost
        // (`allies`).
        if lich_id == PLAYER_ID {
            self.message(format!("You stitch a {HORROR_NAME} together."));
            return Some(id);
        }
        self.actors[idx].mind.extra_cost = STITCH_TURNS * TURN - TURN;
        self.message(format!("The {lich_name} stitches a {HORROR_NAME} together."));
        Some(id)
    }

    // ---- For the UI ----

    /// Hover lines for this module's states: "stitched by the lich".
    pub fn tier3_hover_lines(&self, a: &Actor) -> Vec<String> {
        let lich = |by| self.actor(by).map_or("lich", |l| l.name());
        a.rules
            .t3
            .stitched_by
            .iter()
            .map(|by| {
                if *by == PLAYER_ID {
                    "stitched by you".to_string()
                } else {
                    format!("stitched by the {}", lich(*by))
                }
            })
            .collect()
    }

    /// The intelligence tier and temperament the player is shown: a
    /// disguise's fake species', else the real ones.
    pub fn shown_mind(&self, a: &Actor) -> (u32, Temperament) {
        match &a.rules.t3.disguise {
            Some(d) => {
                let t = self.species_temperament(d.species);
                let tier = d.body.intelligence_tier();
                (tier, if tier == 2 && t == Temperament::Skittish { Temperament::Roaming } else { t })
            }
            None => (self.tier_of(a), self.temperament_of(a)),
        }
    }
}

/// Hooks for `t3_species_tests`, which sits outside `game`.
#[cfg(test)]
impl Game {
    /// Give the creature with this id one turn of its mind.
    pub fn test_mind_act(&mut self, id: u32) {
        if let Some(idx) = self.index_of(id) {
            self.enemy_act(idx);
            self.mute = false;
        }
    }
}
