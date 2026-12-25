//! Player versions of stealth and graft rules (build handoff section 3): dig in, disguise,
//! hungry stitches, neck stump, thieving crop.
//!
//! - Dig in (Burrow parts): the player is `b2.buried` like a dug-in
//!   creature, so the AI already overlooks them (`overlooks`) and
//!   `reveal_hidden_near` bursts them out when anything comes next to them, with
//!   the creatures' +2 first-strike bonus (`b2.surfaced`). Keyed: 2 turns.
//!   Automatic: after `DIG_IDLE_TURNS` waits with nothing hostile in sight,
//!   at once (the waiting was the digging).
//! - Disguise (gilded veneer, shapeshifter's skin): creatures not already
//!   fighting the player (`mind.foe`) overlook them. Ends next to a
//!   creature, on attacking or on being hit; the veneer also on moving,
//!   the skin after `SKIN_TURNS`. The cooldown counts from when it ends.
//! - Hungry stitches / neck stump: a fitting loose part on the player's
//!   tile grafts free into an open slot (Automatic: on the step; Key: 1
//!   turn, the best fit).
//! - Thieving crop: each crop part on the player is one more inventory
//!   slot (`Game::capacity`).

use super::abilities::AbilityRow;
use super::*;

/// Turns the keyed "Dig in" takes.
pub const DIG_TURNS: i32 = 2;
/// Waits in a row, nothing hostile in sight, before an Automatic dig in.
pub const DIG_IDLE_TURNS: u32 = 3;
/// Turns between the end of a disguise and the next.
pub const DISGUISE_COOLDOWN: u32 = 20;
/// The most turns a shapeshifter's skin disguise lasts.
pub const SKIN_TURNS: u32 = 30;
/// Inventory slots each thieving crop on the player adds.
pub const CROP_SLOTS: usize = 1;

/// The player's stealth state, kept on `Game::stealth`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Stealth {
    /// The player's last action was a wait (set in `dug_in_refuses_player`).
    pub waited: bool,
    /// Waits in a row with nothing hostile in sight.
    pub idle: u32,
    /// The disguise on now, if any.
    pub disguise: Option<PlayerDisguise>,
    /// Turns until a disguise can start again.
    pub cooldown: u32,
    /// Where the player stood at the last tick (stitches graft on a step).
    pub last_pos: Option<(i32, i32)>,
    /// Creatures the player saw at the last tick (an Automatic disguise
    /// starts when a new one comes into view).
    pub seen: Vec<u32>,
}

/// A disguise the player wears.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PlayerDisguise {
    /// What the player passes for: a gear name or a species name.
    pub thing: String,
    /// The shapeshifter's skin (lasts while moving) rather than the veneer.
    pub skin: bool,
    /// Skin: turns left. Veneer: unused.
    pub turns: u32,
    /// Where it started: the veneer drops once the player leaves it.
    pub pos: (i32, i32),
}

impl Game {
    /// Turns until this row can be used again (None: ready or no wait).
    pub(super) fn stealth_ability_wait(&self, row: &AbilityRow) -> Option<u32> {
        match row.kind {
            AbilityKind::Disguise if self.stealth.cooldown > 0 => Some(self.stealth.cooldown),
            _ => None,
        }
    }

    /// Why this row can't be used now (None: usable).
    pub(super) fn stealth_ability_blocked(&self, row: &AbilityRow) -> Option<String> {
        match row.kind {
            AbilityKind::DigIn => self.dig_in_blocked(),
            AbilityKind::Disguise => self.disguise_blocked(),
            AbilityKind::HungryStitches | AbilityKind::NeckStump => {
                self.best_graft_here(row).is_none().then(|| format!("Nothing here fits your {}.", row.label))
            }
            _ => None,
        }
    }

    /// Use this keyed row now; the turn cost like `player_action_cost`.
    pub(super) fn use_stealth_ability(&mut self, row: &AbilityRow) -> Result<Option<i32>, String> {
        match row.kind {
            AbilityKind::DigIn => {
                if let Some(why) = self.dig_in_blocked() {
                    return Err(why);
                }
                self.dig_in();
                Ok(Some(DIG_TURNS * TURN))
            }
            AbilityKind::Disguise => {
                if let Some(why) = self.disguise_blocked() {
                    return Err(why);
                }
                self.start_player_disguise(row);
                Ok(Some(TURN))
            }
            AbilityKind::HungryStitches | AbilityKind::NeckStump => {
                if self.graft_best_fit(row) {
                    Ok(Some(TURN))
                } else {
                    Err(format!("Nothing here fits your {}.", row.label))
                }
            }
            _ => Err(format!("You can't {} yet.", row.kind.name())),
        }
    }

    /// Once per player turn: this file's Automatic abilities (only with
    /// `on`: not on a lost turn, swallowed, cocooned or held), and the
    /// disguise's upkeep (whatever the setting).
    pub(super) fn tick_player_stealth(&mut self, on: bool) {
        let me = self.actors[0].pos;
        // The disguise: the veneer drops on a move, the skin runs out;
        // the cooldown runs while none is on.
        if let Some(d) = self.stealth.disguise.as_mut() {
            if d.skin {
                d.turns = d.turns.saturating_sub(1);
            }
            if (!d.skin && d.pos != me) || (d.skin && d.turns == 0) {
                self.drop_player_disguise();
            }
        } else {
            self.stealth.cooldown = self.stealth.cooldown.saturating_sub(1);
        }
        if self.stealth.disguise.is_some() && !self.has_disguise_part() {
            self.drop_player_disguise();
        }
        let rows: Vec<AbilityRow> = if on {
            self.ability_rows().into_iter().filter(|r| r.mode == AbilityMode::Auto).collect()
        } else {
            Vec::new()
        };
        let auto = |k: AbilityKind| rows.iter().find(|r| r.kind == k).copied();
        // Dig in after a few quiet waits.
        let foe = self.foe_in_sight();
        if on && self.stealth.waited && !foe && !self.actors[0].rules.b2.buried {
            self.stealth.idle += 1;
        } else {
            self.stealth.idle = 0;
        }
        if auto(AbilityKind::DigIn).is_some() && self.stealth.idle >= DIG_IDLE_TURNS && self.dig_in_blocked().is_none()
        {
            self.dig_in();
        }
        // Disguise when a creature comes into view and none fights you.
        let seen = self.creatures_player_sees();
        let new = seen.iter().any(|id| !self.stealth.seen.contains(id));
        self.stealth.seen = seen;
        if let Some(row) = auto(AbilityKind::Disguise) {
            let fought = self.actors.iter().any(|a| a.mind.foe == Some(PLAYER_ID));
            if new && !fought && self.disguise_blocked().is_none() {
                self.start_player_disguise(&row);
            }
        }
        // Free grafts on a step.
        if self.stealth.last_pos.is_some_and(|p| p != me) {
            for kind in [AbilityKind::NeckStump, AbilityKind::HungryStitches] {
                if let Some(row) = auto(kind) {
                    while self.graft_best_fit(&row) {}
                }
            }
        }
        self.stealth.last_pos = Some(self.actors[0].pos);
    }

    // ---- Hooks in shared code ----

    /// Hook at the top of `player_action_cost` (after the grab check):
    /// Some(result) when being dug in changes the action. Any action but a
    /// wait (or digging in, or moving a limb) bursts the player out; a step
    /// or leap spends the turn bursting out and goes nowhere. Also notes
    /// whether the action was a wait (Automatic dig in).
    pub(super) fn dug_in_refuses_player(&mut self, action: &Action) -> Option<Result<Option<i32>, String>> {
        self.stealth.waited = matches!(action, Action::Wait);
        self.stealth.last_pos = Some(self.actors[0].pos);
        if !self.actors[0].rules.b2.buried {
            return None;
        }
        match *action {
            Action::Wait | Action::SetLimbPos { .. } => None,
            Action::Ability { kind: AbilityKind::DigIn, .. } => None,
            _ => {
                self.burst_out_of_ground();
                matches!(action, Action::Move(..) | Action::Leap { .. } | Action::WallStep { .. })
                    .then_some(Ok(Some(TURN)))
            }
        }
    }

    /// The line when the player bursts out of the ground (also used by
    /// `reveal_hidden_near`).
    pub(super) fn burst_out_line(&self) -> String {
        "You burst out!".to_string()
    }

    /// Hook at the end of `reveal_hidden_near`: the player's disguise drops when a
    /// creature (not an ally) is next to them.
    pub(super) fn player_revealed(&mut self) {
        if self.stealth.disguise.is_some() && self.creature_next_to_player() {
            self.drop_player_disguise();
        }
    }

    /// Hook in `strike_with` after a strike rolls: attacking drops the
    /// player's disguise, and so does being hit.
    pub(super) fn stealth_after_strike(&mut self, att: u32, def: u32, hit: bool) {
        if self.stealth.disguise.is_some() && (att == PLAYER_ID || (def == PLAYER_ID && hit)) {
            self.drop_player_disguise();
        }
    }

    /// Hook in `overlooks`: the creature at `idx` is fooled by the
    /// player's disguise (it isn't already fighting them).
    pub(super) fn player_disguise_fools(&self, idx: usize) -> bool {
        self.stealth.disguise.is_some() && self.actors[idx].mind.foe != Some(PLAYER_ID)
    }

    /// Inventory slots the player's thieving crops add (`Game::capacity`).
    pub fn thieving_crop_slots(&self) -> usize {
        let n = self.actors[0].body.parts.iter().filter(|p| p.has_extra(ExtraEffect::ThievingCrop)).count();
        n * CROP_SLOTS
    }

    /// Whether the player is drawn dimmed: dug in.
    pub fn player_drawn_dimmed(&self) -> bool {
        self.actors[0].rules.b2.buried
    }

    /// Status lines for the sidebar and the player's hover.
    pub fn stealth_status_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        let b2 = &self.actors[0].rules.b2;
        if b2.buried {
            out.push(format!("Dug in: +{} first strike", natural_rules::BURROW_ACCURACY));
        } else if b2.surfaced {
            out.push(format!("Out of the ground: +{} next strike", natural_rules::BURROW_ACCURACY));
        }
        if let Some(d) = &self.stealth.disguise {
            let what = floors::with_article(&d.thing);
            if d.skin {
                out.push(format!("Disguised ({}): {what}", d.turns));
            } else {
                out.push(format!("Disguised: {what} (stay still)"));
            }
        }
        out
    }

    // ---- Dig in ----

    /// A creature (not an ally) the player can see now: not hidden or
    /// swallowed, hostile.
    fn foe_in_sight(&self) -> bool {
        let me = &self.actors[0];
        self.actors[1..].iter().any(|a| {
            !a.allied() && !a.swallowed() && !self.out_of_sight(a) && self.hostile(a, me) && self.player_sees(a.pos)
        })
    }

    /// A creature other than an ally next to the player.
    fn creature_next_to_player(&self) -> bool {
        let me = self.actors[0].pos;
        self.actors[1..].iter().any(|a| !a.allied() && !a.swallowed() && distance(a.pos, me) <= 1)
    }

    fn dig_in_blocked(&self) -> Option<String> {
        let me = &self.actors[0];
        if me.rules.b2.buried {
            return Some("You are already dug in.".to_string());
        }
        if !me.rules.grab.held.is_empty() || me.swallowed() {
            return Some("You can't dig in while held.".to_string());
        }
        if !self.is_dry(me.pos) {
            return Some("You can only dig into dry ground.".to_string());
        }
        if self.foe_in_sight() {
            return Some("Not with a foe in sight.".to_string());
        }
        if self.creature_next_to_player() {
            return Some("Not with something next to you.".to_string());
        }
        None
    }

    fn dig_in(&mut self) {
        let b2 = &mut self.actors[0].rules.b2;
        b2.buried = true;
        b2.surfaced = false;
        self.stealth.idle = 0;
        self.message("You dig in.".to_string());
    }

    fn burst_out_of_ground(&mut self) {
        let b2 = &mut self.actors[0].rules.b2;
        b2.buried = false;
        b2.surfaced = true;
        self.message(self.burst_out_line());
    }

    // ---- Disguise ----

    /// Whether the body still has a disguise part.
    fn has_disguise_part(&self) -> bool {
        self.actors[0]
            .body
            .parts
            .iter()
            .any(|p| p.extras().any(|e| matches!(e, ExtraEffect::Mimicry | ExtraEffect::Shapeshifter)))
    }

    fn disguise_blocked(&self) -> Option<String> {
        if self.stealth.disguise.is_some() {
            return Some("You are already disguised.".to_string());
        }
        if self.stealth.cooldown > 0 {
            return Some(format!("Your disguise needs {} more turns.", self.stealth.cooldown));
        }
        if self.creature_next_to_player() {
            return Some("Not with a creature next to you.".to_string());
        }
        None
    }

    /// Put on the row's disguise: the skin passes for the floor's weakest
    /// species, the veneer for a piece of gear.
    fn start_player_disguise(&mut self, row: &AbilityRow) {
        let skin = row.effect == Some(ExtraEffect::Shapeshifter);
        let thing = if skin {
            self.weakest_lookalike().name().to_string()
        } else {
            // Its own stream, so the run's other rolls don't shift.
            let mut rng = Rng::new(self.seed ^ 0x5EA1_0000_0000_0000 ^ self.player_turns.wrapping_mul(0x9E37_79B9));
            items::ALL_GEAR[rng.index(items::ALL_GEAR.len())].name.to_string()
        };
        self.message(format!("You pass for {}.", floors::with_article(&thing)));
        let pos = self.actors[0].pos;
        self.stealth.disguise = Some(PlayerDisguise { thing, skin, turns: SKIN_TURNS, pos });
    }

    pub(super) fn drop_player_disguise(&mut self) {
        if self.stealth.disguise.take().is_some() {
            self.stealth.cooldown = DISGUISE_COOLDOWN;
            self.message("Your disguise drops.".to_string());
        }
    }

    /// Creatures (not allies) the player sees now, by id.
    fn creatures_player_sees(&self) -> Vec<u32> {
        self.actors[1..]
            .iter()
            .filter(|a| !a.allied() && !a.swallowed() && !self.out_of_sight(a) && self.player_sees(a.pos))
            .map(|a| a.id)
            .collect()
    }

    // ---- Hungry stitches, neck stump ----

    /// The best loose part on the player's tile this row grafts, with
    /// where it goes: (index into `floor`, holder, slot). Hungry stitches
    /// take limbs, appendages and extras into any open slot; the neck
    /// stump takes heads into the torso carrying it.
    fn best_graft_here(&self, row: &AbilityRow) -> Option<(usize, PartId, usize)> {
        let body = &self.actors[0].body;
        let me = self.actors[0].pos;
        let stump_torso = body.holder_of(row.part).map(|(h, _)| h);
        let place = |p: &Part| -> Option<(PartId, usize)> {
            let kind = p.category();
            // An alien part goes on for good, so only by the player's hand.
            if p.left_alone() {
                return None;
            }
            match row.kind {
                AbilityKind::HungryStitches if !matches!(kind, Category::Head | Category::Structural) => {
                    body.parts.iter().find_map(|h| h.free_slot(kind).map(|s| (h.id, s)))
                }
                AbilityKind::NeckStump if kind == Category::Head => {
                    let torso = body.part(stump_torso?)?;
                    torso.free_slot(Category::Head).map(|s| (torso.id, s))
                }
                _ => None,
            }
        };
        self.floor
            .iter()
            .enumerate()
            .filter(|(_, (p, _))| *p == me)
            .filter_map(|(i, (_, part))| place(part).map(|(h, s)| (i, h, s, part.effectiveness())))
            .max_by(|a, b| a.3.total_cmp(&b.3))
            .map(|(i, h, s, _)| (i, h, s))
    }

    /// Graft the row's best fit lying here, free. True if it did.
    fn graft_best_fit(&mut self, row: &AbilityRow) -> bool {
        let Some((i, holder, slot)) = self.best_graft_here(row) else { return false };
        let (pos, part) = self.floor.remove(i);
        let name = part.name();
        if self.actors[0].body.attach(holder, slot, part.clone()).is_err() {
            self.floor.push((pos, part));
            return false;
        }
        let holder_name = self.player().body.part(holder).map_or("", |p| p.name());
        let what = if row.kind == AbilityKind::NeckStump { "neck stump grafts" } else { "hungry stitches graft" };
        self.message(format!("Your {what} the {name} onto your {holder_name}."));
        true
    }
}
