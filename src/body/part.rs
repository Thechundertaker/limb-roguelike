//! `Part`: one part of a body, its slots, HP and acceptance.

use super::*;

/// Extra bonus a fully accepted appendage gets instead of a slot.
pub const ACCEPTED_APPENDAGE_BONUS: f32 = 0.1;
/// A hit aimed at (or landing on) a head is this many times as likely to be
/// redirected onto the head's own torso (Chig, 2026-12-11).
pub const HEAD_REDIRECT_MULT: i32 = 2;
/// A player's limb or appendage is destroyed only once its HP is this many
/// times its max HP below 0 (Chig, 2026-12-21); under 1 HP it is disabled.
pub const LIMB_DESTROYED_AT: i32 = 2;
/// A part needs this much acceptance before the player can evolve it
/// (Chig, 2026-12-21). Extras never gain any, so it doesn't bind them.
pub const EVOLVE_MIN_ACCEPTANCE: f32 = 0.10;
/// The most a doubled head redirect chance can reach, in percent.
pub const HEAD_REDIRECT_CAP: i32 = 95;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Part {
    pub id: PartId,
    #[serde(with = "crate::save::by_name")]
    pub def: &'static PartDef,
    pub hp: i32,
    pub slots: Vec<Option<PartId>>,
    /// The category each slot takes, parallel to `slots`.
    pub slot_kinds: Vec<Category>,
    pub pos: LimbPos,
    /// Acceptance meter, 0.0 to 1.0 (design doc: replaces limb XP). Resets
    /// to 0 when the part comes loose (`Part::loose`). GUESS: every part, including
    /// the starting body, starts at 0.
    pub acceptance: f32,
    /// Where each slot came from, parallel to `slots`.
    pub slot_origins: Vec<SlotOrigin>,
    /// Each slot's place on the part, parallel to `slots`: the step a
    /// position takes into it (see `Part::slot_step`).
    pub(super) slot_steps: Vec<Step>,
    /// Whether each slot was bought with mulch, parallel to `slots`. Kept
    /// on the slot (not only in `Body::memory`) so it survives positions
    /// shifting when the display head changes.
    pub(super) slot_bought: Vec<bool>,
    /// Slots bought with mulch (`Body::grow_slot`), including remembered
    /// bought slots that reappeared on this part. Sets the price of the
    /// next one; slots granted by acceptance or grown while building a body
    /// do not count.
    pub bought_slots: u32,
    /// Armour worn on this part. It stays on the part when the part comes
    /// off (severed, swapped out, dropped) and is lost when the part is
    /// destroyed.
    pub armour: Option<Gear>,
    /// A ring worn under the armour (item generation: an appendage can
    /// wear a ring and a gauntlet at once). It goes wherever `armour` goes.
    pub ring: Option<Gear>,
    /// The part has grown its one acceptance slot (at 50% acceptance). It
    /// keeps the flag through an evolve, so it never gets a second; a loose
    /// part loses the slot and the flag (Chig 2026-12-15).
    pub accepted_slot: bool,
    /// Extras pass: turns left that this part's `ElementBane` extra is off
    /// (0: working). Set and counted down by the game
    /// (`src/game/extras_pass.rs`), so body stat sums can see it.
    pub fire_doused: u32,
    /// Permanent changes organs made to this part (consumables, handoff
    /// section 7). They travel with the part wherever it goes.
    pub organ: OrganMods,
    /// Creature batch 3 (corroding bite): protection this part has lost
    /// to corroding bites, for good (`Body::protection`).
    pub corroded: i32,
    /// The part does nothing right now: a limb or appendage of the
    /// player's under 1 HP (`Body::limbs_hold`), or something growing on
    /// one. It keeps its HP, gear and place, but gives no stats, attacks or
    /// effects and bumps pass it by. Kept up to date by
    /// `Body::refresh_disabled`; always false on a loose part.
    pub disabled: bool,
    /// Numbed by lightning: the part makes no attack, uses no ability and
    /// adds nothing to speed or accuracy, but keeps its passive effects,
    /// gear and place, and what grows on it works on. Mirrors the owner's
    /// Numbed status (`Game::sync_numbed_part`); always false on a loose part.
    #[serde(default)]
    pub numbed: bool,
    /// Max HP a boss's head has on top of its own (`game::boss_floor`). It
    /// is the boss's, not the head's: a loose part has none (Chig).
    #[serde(default)]
    pub fortified: i32,
    /// A conqueror's special part that ran out of HP: it stays at 0 for good
    /// and its rule has turned on its owner (`Body::conqueror_part`).
    #[serde(default)]
    pub broken: bool,
    /// An alien part's name and effects as the player reads them
    /// (`Game::read_alien_parts`). Worked out again on loading.
    #[serde(skip)]
    pub read_as: Option<&'static AlienText>,
}

/// What organs have done to one part (consumables, handoff section 7).
/// Element and size changes swap `Part::def` for a copy
/// (`organ_variant`); `value_def` keeps the template the part's mulch
/// value comes from, so organ changes never change it (only HP does).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OrganMods {
    /// Max HP added (toughness).
    pub hp: i32,
    /// Armour added (hide), at most `consumables::HIDE_MAX`.
    pub armour: i32,
    /// Extras gained (strongest extra): their effects work as the part's own.
    #[serde(with = "crate::save::by_name")]
    pub extras: Vec<&'static PartDef>,
    /// The template before an organ changed the element or size.
    #[serde(with = "crate::save::by_name")]
    pub value_def: Option<&'static PartDef>,
}

/// Where a slot came from. Decides what happens to it when its part
/// leaves the body (Chig 2026-12-15: own / layout / acceptance).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SlotOrigin {
    /// One of the part's own slots (`PartDef::own_slot`): a head's or
    /// torso's natural extra slots, every natural slot of a limb. They
    /// travel with the part.
    Own,
    /// A slot of the body, not the part: on the player the starting
    /// layout, bought slots and remembered slots coming back (all kept by
    /// position in `Body::memory`); on creatures their template's other
    /// natural slots and slots grown by `Body::add`. Never travels.
    Layout,
    /// The extra slot granted at 50% acceptance. Stays on the part while
    /// it is attached, lost when it comes off.
    Accepted,
    /// A head slot a regrowing torso grew for a regrown head on the player
    /// (`Body::add_regrown`). It belongs to that head: it is never empty,
    /// never remembered and never bought, and it goes when the head comes
    /// off for any reason (`Body::drop_regrown_slots`; Chig 2026-12-15
    /// 22:38: regrown-head slots are not permanent).
    Regrown,
}

/// One step of a position in the body tree, walking out from the body's
/// display head (see `Body::positions`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Step {
    /// From a head to the torso it hangs from or holds in its first
    /// structural slot, whichever way round the tree is built, so a torso
    /// attached to a head has the same position as the one lost there.
    Core,
    /// Into the slot of this origin numbered n on the current part (an id,
    /// not an index: numbers can have gaps).
    Down(SlotOrigin, usize),
    /// To the part holding the current part.
    Up,
}

/// A position in the body tree.
pub type Position = Vec<Step>;

/// Round to 2 decimal places, then to a whole number (design doc: mulch).
pub(super) fn mulch_round(x: f32) -> u32 {
    let two_dp = (x * 100.0).round() / 100.0;
    two_dp.round().max(0.0) as u32
}

impl Part {
    /// Whether the lists kept per slot are all the same length (a save
    /// from another version might not be: `crate::save`).
    pub fn slots_agree(&self) -> bool {
        let n = self.slots.len();
        [self.slot_kinds.len(), self.slot_origins.len(), self.slot_steps.len(), self.slot_bought.len()]
            .iter()
            .all(|l| *l == n)
    }

    /// A guardian seal (`SEAL`).
    pub fn is_seal(&self) -> bool {
        self.def.extra.contains(&ExtraEffect::Seal)
    }

    /// A part that belongs to one creature only, a seal or a boss's mind: it
    /// is gone once it comes off, and nobody can take or graft it.
    pub fn never_drops(&self) -> bool {
        self.is_seal() || self.def.extra.contains(&ExtraEffect::BossMind)
    }

    /// Every extra effect the part has: its template's, then those organs
    /// gave it (consumables, `OrganMods::extras`), which work as its own.
    /// Not filtered for dousing (`working_effects` is).
    /// A disabled part has none, a numbed one no abilities.
    pub fn extras(&self) -> impl Iterator<Item = ExtraEffect> + '_ {
        self.all_extras().filter(|e| !self.disabled && !(self.numbed && e.facts().ability.is_some()))
    }

    /// Whether the part can act: neither disabled nor numbed.
    pub fn works(&self) -> bool {
        !self.disabled && !self.numbed
    }

    /// "broken", "disabled" or "numb", for a part that can't act.
    pub fn off_word(&self) -> Option<&'static str> {
        if self.broken {
            Some("broken")
        } else if self.disabled {
            Some("disabled")
        } else {
            self.numbed.then_some("numb")
        }
    }

    /// `extras`, even while the part is disabled.
    pub(crate) fn all_extras(&self) -> impl Iterator<Item = ExtraEffect> + '_ {
        self.def
            .extra
            .iter()
            .chain(self.organ.extras.iter().flat_map(|d| d.extra.iter()))
            .copied()
            .chain(self.worn_extras())
    }

    /// Whether the part has the extra effect `e` (`Part::extras`).
    pub fn has_extra(&self, e: ExtraEffect) -> bool {
        self.extras().any(|x| x == e)
    }

    /// A living head, or (creature batch 3) a living part that carries
    /// `ExtraEffect::Hollow`: what keeps a body alive and which group of
    /// parts a cut keeps (`Body::prune`).
    pub fn keeps_alive(&self) -> bool {
        self.hp > 0 && (self.category() == Category::Head || self.has_extra(ExtraEffect::Hollow))
    }

    pub fn new(id: PartId, def: &'static PartDef, pos: LimbPos) -> Part {
        Part {
            id,
            def,
            hp: def.max_hp,
            slots: vec![None; def.slots.len()],
            slot_kinds: def.slots.to_vec(),
            slot_origins: Vec::new(),
            slot_steps: Vec::new(),
            slot_bought: Vec::new(),
            pos,
            acceptance: 0.0,
            bought_slots: 0,
            armour: None,
            ring: None,
            accepted_slot: false,
            fire_doused: 0,
            organ: OrganMods::default(),
            corroded: 0,
            disabled: false,
            numbed: false,
            fortified: 0,
            broken: false,
            read_as: None,
        }
        .with_template_steps()
    }

    /// Own slots first marked `Own`, the rest `Layout`, each numbered in
    /// template order within its origin, so the template's layout slots
    /// are `Down(Layout, 0..n)` (see `replace_def`).
    pub(super) fn with_template_steps(mut self) -> Part {
        let (mut own, mut layout) = (0, 0);
        for i in 0..self.def.slots.len() {
            let (origin, n) =
                if self.def.own_slot(i) { (SlotOrigin::Own, &mut own) } else { (SlotOrigin::Layout, &mut layout) };
            self.slot_origins.push(origin);
            self.slot_steps.push(Step::Down(origin, *n));
            self.slot_bought.push(false);
            *n += 1;
        }
        self
    }

    /// Efficiency bonus from acceptance: 0.2 x acceptance, so 0.0 to 0.2,
    /// and 0.3 for a fully accepted appendage. Extras never gain any.
    pub fn acceptance_bonus(&self) -> f32 {
        if self.category() == Category::Extra {
            return 0.0;
        }
        let mut bonus = ACCEPTANCE_MAX_BONUS * self.acceptance.clamp(0.0, 1.0);
        if self.category() == Category::Appendage && self.acceptance >= 1.0 {
            bonus += ACCEPTED_APPENDAGE_BONUS;
        }
        bonus
    }

    /// A stat raised by this part's acceptance (Chig, 2026-12-11:
    /// acceptance multiplies every stat except size).
    pub fn accepted(&self, base: f32) -> f32 {
        base * (1.0 + self.acceptance_bonus())
    }

    /// A stat that may be a penalty: a bonus grows with acceptance
    /// (x (1 + bonus)) and a penalty shrinks (/ (1 + bonus)) (Chig,
    /// 2026-12-11).
    pub fn accepted_signed(&self, base: f32) -> f32 {
        if base >= 0.0 {
            self.accepted(base)
        } else {
            base / (1.0 + self.acceptance_bonus())
        }
    }

    /// Max HP after the acceptance bonus, rounded, plus what organs added
    /// (toughness: exactly the number its text shows, not scaled).
    pub fn max_hp(&self) -> i32 {
        self.accepted(self.def.max_hp as f32).round() as i32 + self.organ.hp + self.fortified + self.worn_hp()
    }

    /// Effectiveness of the part when healthy. A human part is 30.
    /// GUESS: 30 x point value. An organ's element or size change leaves
    /// it as it was (`OrganMods::value_def`), and so does a mutation's
    /// element (`unelemented`): mulch, heal and upgrade costs aren't
    /// raised by it (balance fixes 2026-12-19).
    pub fn effectiveness(&self) -> f32 {
        BASE_EFFECTIVENESS * whole_part(self.organ.value_def.unwrap_or_else(|| unelemented(self.def))).point_value()
    }

    /// Mulch this part gives when mulched: effectiveness x (hp / max hp),
    /// to 2dp, rounded to a whole number. 0 at 0 HP or less, and for an
    /// alien part, which can't be mulched.
    pub fn mulch_value(&self) -> u32 {
        if self.is_alien() {
            return 0;
        }
        let hp = self.hp.clamp(0, self.max_hp());
        mulch_round(self.effectiveness() * hp as f32 / self.max_hp() as f32)
    }

    /// Mulch this part gives when the player mulches it on demand as a
    /// spare part (from the inventory or the floor): always its full
    /// effectiveness, whatever its HP (playtest notes 2026-12-11).
    pub fn spare_mulch_value(&self) -> u32 {
        if self.is_alien() {
            return 0;
        }
        mulch_round(self.effectiveness())
    }

    /// Mulch it costs to heal this part to full right now. GUESS: what the
    /// missing HP would be worth as mulch, round(eff x missing / max hp).
    /// HP below 0 counts as missing too, so a part at -max costs twice one
    /// at 0.
    pub fn heal_cost(&self) -> u32 {
        let missing = (self.max_hp() - self.hp).max(0);
        mulch_round(self.effectiveness() * missing as f32 / self.max_hp() as f32)
    }

    /// Mulch it costs to upgrade this part into `to`: 15 x the difference
    /// in full-HP mulch value x `upgrade_cost_share(acceptance)` (Chig
    /// 2026-12-15: 100% at 0% acceptance, 20% at 50%, 2% at 100%).
    pub fn upgrade_cost(&self, to: &PartDef) -> u32 {
        let diff = to
            .full_mulch_value()
            .saturating_sub(self.organ.value_def.unwrap_or_else(|| unelemented(self.def)).full_mulch_value())
            as f32;
        mulch_round(UPGRADE_COST_MULT * diff * upgrade_cost_share(self.acceptance))
    }

    /// Mulch it costs to upgrade this part into a random one of its
    /// `upgrade_options()` (they all share a mulch value, so one price);
    /// None at the top.
    pub fn upgrade_price(&self) -> Option<u32> {
        self.def.upgrade_options().first().map(|d| self.upgrade_cost(d))
    }

    /// Why the part isn't accepted enough to evolve yet ("needs 10%
    /// acceptance (now 4%)"), or None if it is. Extras can't gain
    /// acceptance, so they are never held back.
    pub fn evolve_refusal(&self) -> Option<String> {
        // Allow for float drift after many small steps, as `add_acceptance`.
        if self.category() == Category::Extra || self.acceptance >= EVOLVE_MIN_ACCEPTANCE - 1e-4 {
            return None;
        }
        let now = (self.acceptance.max(0.0) * 100.0).floor();
        Some(format!("needs {:.0}% acceptance (now {now:.0}%)", EVOLVE_MIN_ACCEPTANCE * 100.0))
    }

    /// A freshly grown part, as if it had just come off a body: full HP,
    /// 0% acceptance, only the slots a loose part of its kind keeps.
    pub fn grown(id: PartId, def: &'static PartDef) -> Part {
        Part::new(id, def, def.natural).loose()
    }

    pub fn category(&self) -> Category {
        self.def.category
    }

    /// A part keeps its own name wherever it goes: an arm in a lower slot
    /// is still an arm, just working as a leg. An alien part's reads as the
    /// player's mind allows, so what looks a part up by name uses
    /// `def.name`.
    pub fn name(&self) -> &'static str {
        if !self.is_alien() {
            return self.def.name;
        }
        self.read_as.map_or("strange part", |t| t.name)
    }

    /// Short list of what the part is good for, shown in the UI.
    pub fn tags(&self) -> Vec<&'static str> {
        let d = self.def;
        let mut tags = Vec::new();
        if !self.is_readable() {
            return tags;
        }
        if d.category == Category::Head {
            tags.push("sensing");
        }
        if d.category == Category::Limb && self.pos == LimbPos::Lower && d.lower_speed > 0.0 {
            tags.push("walking");
        }
        if d.category == Category::Structural && d.lower_speed > 0.0 {
            tags.push("slithering"); // group D2: serpent bodies
        }
        if d.grasping {
            tags.push("grasping");
        }
        if d.armored {
            tags.push("armored");
        }
        if self.corroded > 0 {
            tags.push("corroded"); // creature batch 3: corroding bite
        }
        if d.extra.contains(&ExtraEffect::WeakSpot) {
            tags.push("weak spot"); // creature batch 3 oddities
        }
        tags
    }

    /// The first empty slot that takes `kind`.
    pub fn free_slot(&self, kind: Category) -> Option<usize> {
        (0..self.slots.len()).find(|&i| self.slots[i].is_none() && self.slot_kinds[i] == kind)
    }

    /// Add a slot of the given category and origin at the end.
    pub(super) fn push_slot(&mut self, kind: Category, origin: SlotOrigin, occupant: Option<PartId>) -> Step {
        let step = self.next_step(origin);
        self.push_slot_at(kind, origin, step, occupant);
        step
    }

    /// The step of the next new slot of this origin.
    pub(super) fn next_step(&self, origin: SlotOrigin) -> Step {
        let taken = self.slot_steps.iter().filter_map(|s| match s {
            Step::Down(o, n) if *o == origin => Some(n + 1),
            _ => None,
        });
        Step::Down(origin, taken.max().unwrap_or(0))
    }

    /// Add a slot with a given place on the part (a remembered slot coming
    /// back keeps the place it had).
    pub(super) fn push_slot_at(&mut self, kind: Category, origin: SlotOrigin, step: Step, occupant: Option<PartId>) {
        self.slots.push(occupant);
        self.slot_kinds.push(kind);
        self.slot_origins.push(origin);
        self.slot_steps.push(step);
        self.slot_bought.push(false);
    }

    /// The step into slot `i`: the origin it was first made with and its
    /// number among the slots of that origin on the part (see `Step::Down`).
    pub fn slot_step(&self, i: usize) -> Step {
        self.slot_steps[i]
    }

    /// The step a position takes through slot `i`: a head's first structural
    /// slot is its core, every other slot its own step.
    pub(super) fn position_step(&self, i: usize) -> Step {
        let core = self.category() == Category::Head
            && self.slot_kinds.iter().position(|k| *k == Category::Structural) == Some(i);
        if core {
            Step::Core
        } else {
            self.slot_step(i)
        }
    }

    /// Give this part the remembered layout slots it lacks, in their old
    /// places, as `Layout`. Bought ones count towards the part's slot price
    /// again (`bought_slots`).
    pub(super) fn restore_slots(&mut self, remembered: &[RememberedSlot]) {
        for r in remembered {
            if self.slot_for_step(r.step).is_some() {
                continue;
            }
            self.push_slot_at(r.kind, SlotOrigin::Layout, r.step, None);
            if r.bought {
                self.bought_slots += 1;
                *self.slot_bought.last_mut().unwrap() = true;
            }
        }
    }

    /// Remove slot `i` of the part, whatever it holds.
    pub(super) fn remove_slot(&mut self, i: usize) {
        self.slots.remove(i);
        self.slot_kinds.remove(i);
        self.slot_origins.remove(i);
        self.slot_steps.remove(i);
        self.slot_bought.remove(i);
    }

    /// The slot index for a step, if this part has that slot.
    pub(super) fn slot_for_step(&self, step: Step) -> Option<usize> {
        self.slot_steps.iter().position(|s| *s == step)
    }

    /// Where a child of category `kind` that sat at `step` on the part this
    /// one replaces goes: the same place if this part has it free and of
    /// that kind (so the child keeps its position), otherwise the first
    /// free slot of its kind.
    pub(super) fn slot_for_child(&self, step: Option<Step>, kind: Category) -> Option<usize> {
        step.and_then(|s| self.slot_for_step(s))
            .filter(|&i| self.slots[i].is_none() && self.slot_kinds[i] == kind)
            .or_else(|| self.free_slot(kind))
    }

    /// Clear slot contents, keeping the slots (used for a part coming into
    /// a body).
    pub(super) fn emptied(mut self) -> Part {
        self.slots.fill(None);
        self
    }

    /// The part as it is once it leaves a body: only its own slots
    /// (`SlotOrigin::Own`: a cat head its whiskers slot, a beetle shell its
    /// wings slot, a limb its natural appendage slot), so layout and
    /// accepted slots never travel. Acceptance resets to 0. See
    /// `PartDef::travelling_slots`.
    pub(super) fn loose(self) -> Part {
        let mut p = self.emptied();
        for i in (0..p.slots.len()).rev() {
            if p.slot_origins[i] != SlotOrigin::Own {
                p.remove_slot(i);
            }
        }
        p.acceptance = 0.0;
        p.bought_slots = 0;
        p.accepted_slot = false;
        p.fire_doused = 0;
        p.disabled = false;
        p.numbed = false;
        p.fortified = 0;
        // Nobody wears it, so nothing holds it back.
        p.def = whole_part(p.def);
        // Its acceptance HP bonus goes with the acceptance.
        p.hp = p.hp.min(p.max_hp());
        p
    }
}
