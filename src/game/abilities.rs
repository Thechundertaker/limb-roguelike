//! Player abilities (handoff/player-creature-rules-build-handoff.md,
//! section 1): every active creature rule on the player's body gets a
//! setting the player chooses: Disabled, Automatic, or bound to a key 1-9
//! (top-row digits; numpad digits are movement). Toggle-only rules (sweep,
//! knockback, charge knockback) get Disabled or Automatic, and Leap and
//! Starfall get Disabled or a key (they have no sensible Automatic: where to?).
//!
//! Settings are kept per (part def name, rule kind), not per part
//! instance, so re-grafting the same kind of part keeps its setting
//! (O7). Rows for parts no longer on the body stay stored but hidden.
//! Settings last for the run and are saved with it.
//!
//! Creatures always behave as Automatic: `Game::ability_auto` is true for
//! every actor but the player.

use super::*;

/// One kind of active rule a part can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AbilityKind {
    /// A natural ranged attack (`PartDef::ranged`).
    Ranged,
    Leap,
    Burst,
    Cocoon,
    Grab,
    Swallow,
    OneShot,
    /// Burrow: "Dig in".
    DigIn,
    Brood,
    /// Stitching kit: "Stitch a horror".
    Stitch,
    /// Mimicry or shapeshifter's skin: "Disguise".
    Disguise,
    /// Hungry stitches: free grafts of limbs, appendages and extras.
    HungryStitches,
    /// Neck stump (`HeadTaker`): free grafts of heads.
    NeckStump,
    Sweep,
    Knockback,
    ChargeKnockback,
    /// Call a star down on a tile.
    Starfall,
    /// Step through a thin wall.
    WallStep,
}

/// How the player set an ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AbilityMode {
    Off,
    Auto,
    /// Bound to top-row digit 1-9 (the value is 1-9).
    Key(u8),
}

/// The stored setting for one (part kind, rule kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AbilitySetting {
    #[serde(with = "crate::save::by_name")]
    pub part: crate::names::Name,
    pub kind: AbilityKind,
    pub mode: AbilityMode,
}

/// The player's ability state for the run.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Abilities {
    pub settings: Vec<AbilitySetting>,
    /// Keyed grab / swallow / one-shot armed for the next landed hit, by
    /// part def name and kind.
    #[serde(with = "crate::save::by_name")]
    pub armed: Vec<(&'static str, AbilityKind)>,
}

/// One row of the abilities screen: an active rule on the player's body
/// right now.
#[derive(Clone, Copy, Debug)]
pub struct AbilityRow {
    pub part: PartId,
    /// Its template's name: what the settings go by.
    pub part_name: &'static str,
    /// Its name as the player reads it (`Part::name`).
    pub label: &'static str,
    pub kind: AbilityKind,
    pub mode: AbilityMode,
    /// The extra effect behind it (None for a natural ranged attack).
    pub effect: Option<ExtraEffect>,
}

impl AbilityKind {
    /// The ability a part's extra effect gives, if it is an active rule
    /// (`ExtraEffect::facts`). `WhenHurt` / `WhenStill` wrappers count by
    /// their inner effect.
    pub fn of(effect: ExtraEffect) -> Option<AbilityKind> {
        effect.facts().ability
    }

    /// The name the abilities screen and sidebar show.
    pub fn name(self) -> &'static str {
        match self {
            AbilityKind::Ranged => "shot",
            AbilityKind::Leap => "leap",
            AbilityKind::Burst => "burst",
            AbilityKind::Cocoon => "cocoon",
            AbilityKind::Grab => "grab",
            AbilityKind::Swallow => "swallow",
            AbilityKind::OneShot => "one-shot",
            AbilityKind::DigIn => "dig in",
            AbilityKind::Brood => "brood",
            AbilityKind::Stitch => "stitch a horror",
            AbilityKind::Disguise => "disguise",
            AbilityKind::HungryStitches => "hungry stitches",
            AbilityKind::NeckStump => "neck stump",
            AbilityKind::Sweep => "sweep",
            AbilityKind::Knockback => "knockback",
            AbilityKind::ChargeKnockback => "charge knockback",
            AbilityKind::Starfall => "starfall",
            AbilityKind::WallStep => "wall step",
        }
    }

    /// Toggle-only rules: Disabled or Automatic, never a key (O3).
    pub fn toggle_only(self) -> bool {
        matches!(self, AbilityKind::Sweep | AbilityKind::Knockback | AbilityKind::ChargeKnockback)
    }

    /// Whether Automatic is a mode this rule has (what needs a place to aim
    /// at has none).
    pub fn has_auto(self) -> bool {
        !matches!(self, AbilityKind::Leap | AbilityKind::Starfall | AbilityKind::WallStep)
    }

    /// Whether a new row of this kind starts bound to a free digit rather
    /// than on Automatic. Leap takes the first free digit; natural ranged
    /// defaults to Key (O2); the rest that already ran by themselves before
    /// this build start on Automatic.
    pub fn default_keyed(self) -> bool {
        matches!(self, AbilityKind::Leap | AbilityKind::Ranged | AbilityKind::Starfall | AbilityKind::WallStep)
    }

    /// The modes this kind cycles through, in order.
    pub fn modes(self) -> &'static [AbilityModeKind] {
        if self.toggle_only() {
            &[AbilityModeKind::Off, AbilityModeKind::Auto]
        } else if !self.has_auto() {
            &[AbilityModeKind::Off, AbilityModeKind::Key]
        } else {
            &[AbilityModeKind::Off, AbilityModeKind::Auto, AbilityModeKind::Key]
        }
    }
}

/// The mode without its digit, for cycling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityModeKind {
    Off,
    Auto,
    Key,
}

impl AbilityMode {
    pub fn kind(self) -> AbilityModeKind {
        match self {
            AbilityMode::Off => AbilityModeKind::Off,
            AbilityMode::Auto => AbilityModeKind::Auto,
            AbilityMode::Key(_) => AbilityModeKind::Key,
        }
    }

    /// The tag a part hover adds: "[Auto]", "[Key 3]", "[Off]".
    pub fn tag(self) -> String {
        match self {
            AbilityMode::Off => "[Off]".to_string(),
            AbilityMode::Auto => "[Auto]".to_string(),
            AbilityMode::Key(d) => format!("[Key {d}]"),
        }
    }
}

/// Every active rule a part carries, as abilities (in effect order; a
/// natural ranged attack first). `WhenHurt` / `WhenStill` count whether or
/// not their condition holds now, so rows don't come and go.
pub fn part_abilities(part: &Part) -> Vec<(AbilityKind, Option<ExtraEffect>)> {
    let mut out = Vec::new();
    if part.def.ranged.is_some() && part.works() {
        out.push((AbilityKind::Ranged, None));
    }
    for e in part.extras() {
        if let Some(k) = AbilityKind::of(e) {
            if !out.iter().any(|(o, _)| *o == k) {
                out.push((k, Some(e)));
            }
        }
    }
    out
}

impl Game {
    /// The stored mode for (part kind, rule kind), if any.
    fn stored_ability(&self, part: &'static str, kind: AbilityKind) -> Option<AbilityMode> {
        self.abilities.settings.iter().find(|s| s.part == part && s.kind == kind).map(|s| s.mode)
    }

    /// The player's mode for this part's rule. Unknown rows read as their
    /// default without a digit (`sync_abilities` stores them properly).
    pub fn ability_mode_of(&self, part: &'static str, kind: AbilityKind) -> AbilityMode {
        self.stored_ability(part, kind).unwrap_or(if kind.has_auto() { AbilityMode::Auto } else { AbilityMode::Off })
    }

    /// Whether `actor`'s `part` runs `kind` by itself: always for
    /// creatures, only on Automatic for the player.
    pub fn ability_auto(&self, actor: u32, part: &body::PartDef, kind: AbilityKind) -> bool {
        actor != PLAYER_ID || self.ability_mode_of(part.name, kind) == AbilityMode::Auto
    }

    /// Whether `actor`'s `part` may use `kind` at all (not Disabled): true
    /// for creatures; for the player, Automatic or keyed.
    pub fn ability_on(&self, actor: u32, part: &body::PartDef, kind: AbilityKind) -> bool {
        actor != PLAYER_ID || self.ability_mode_of(part.name, kind) != AbilityMode::Off
    }

    /// Whether a keyed grab / swallow / one-shot of this part kind is armed.
    pub fn ability_armed(&self, part: &'static str, kind: AbilityKind) -> bool {
        self.abilities.armed.contains(&(part, kind))
    }

    /// Arm or disarm a keyed grab / swallow / one-shot.
    pub fn set_ability_armed(&mut self, part: &'static str, kind: AbilityKind, on: bool) {
        self.abilities.armed.retain(|a| *a != (part, kind));
        if on {
            self.abilities.armed.push((part, kind));
        }
    }

    /// Whether `actor`'s `part` fires `kind` on this hit: creatures always;
    /// the player on Automatic, or keyed and armed.
    pub fn ability_fires(&self, actor: u32, part: &body::PartDef, kind: AbilityKind) -> bool {
        actor != PLAYER_ID
            || match self.ability_mode_of(part.name, kind) {
                AbilityMode::Auto => true,
                AbilityMode::Key(_) => self.ability_armed(part.name, kind),
                AbilityMode::Off => false,
            }
    }

    /// The player's active rules right now, one row per (part kind, rule
    /// kind), in body order.
    pub fn ability_rows(&self) -> Vec<AbilityRow> {
        let mut rows: Vec<AbilityRow> = Vec::new();
        for p in &self.actors[PLAYER_ID as usize].body.parts {
            for (kind, effect) in part_abilities(p) {
                if rows.iter().any(|r| r.part_name == p.def.name && r.kind == kind) {
                    continue;
                }
                let mode = self.ability_mode_of(p.def.name, kind);
                rows.push(AbilityRow { part: p.id, part_name: p.def.name, label: p.name(), kind, mode, effect });
            }
        }
        rows
    }

    /// The row bound to top-row digit `digit` (1-9), if any part on the
    /// body has it now.
    pub fn ability_for_key(&self, digit: u8) -> Option<AbilityRow> {
        self.ability_rows().into_iter().find(|r| r.mode == AbilityMode::Key(digit))
    }

    /// The lowest digit 1-9 no stored setting holds (hidden rows keep
    /// theirs, so a swapped-out part gets its key back).
    fn free_digit(&self) -> Option<u8> {
        (1..=9).find(|d| !self.abilities.settings.iter().any(|s| s.mode == AbilityMode::Key(*d)))
    }

    /// Store a default for every row on the player's body that has none
    /// yet. Called on every player action and at the start of a run.
    pub fn sync_abilities(&mut self) {
        let mut new: Vec<(&'static str, AbilityKind)> = Vec::new();
        for p in &self.actors[PLAYER_ID as usize].body.parts {
            for (kind, _) in part_abilities(p) {
                if self.stored_ability(p.def.name, kind).is_none() && !new.contains(&(p.def.name, kind)) {
                    new.push((p.def.name, kind));
                }
            }
        }
        for (part, kind) in new {
            let mode = if kind.default_keyed() {
                // Spec: "new keyed abilities take the next free digit, else Disabled".
                self.free_digit().map(AbilityMode::Key).unwrap_or(AbilityMode::Off)
            } else {
                AbilityMode::Auto
            };
            self.abilities.settings.push(AbilitySetting { part, kind, mode });
        }
    }

    /// Set a row's mode. A digit is taken from whichever other row held
    /// it (that row goes to Automatic if it has one, else Disabled). A
    /// mode the kind doesn't have is refused (returns false).
    pub fn set_ability_mode(&mut self, part: &'static str, kind: AbilityKind, mode: AbilityMode) -> bool {
        if !kind.modes().contains(&mode.kind()) {
            return false;
        }
        if let AbilityMode::Key(d) = mode {
            if !(1..=9).contains(&d) {
                return false;
            }
            for s in self.abilities.settings.iter_mut() {
                if s.mode == mode && !(s.part == part && s.kind == kind) {
                    s.mode = if s.kind.has_auto() { AbilityMode::Auto } else { AbilityMode::Off };
                }
            }
        }
        if !matches!(mode, AbilityMode::Key(_)) {
            self.set_ability_armed(part, kind, false);
        }
        match self.abilities.settings.iter_mut().find(|s| s.part == part && s.kind == kind) {
            Some(s) => s.mode = mode,
            None => self.abilities.settings.push(AbilitySetting { part, kind, mode }),
        }
        self.changes += 1;
        true
    }

    /// Cycle a row to its next mode (Off -> Auto -> Key -> Off, skipping
    /// modes the kind lacks). Going to Key keeps the row's old digit if it
    /// had one, else takes the first free digit; with none free it skips
    /// to the next mode.
    pub fn cycle_ability_mode(&mut self, part: &'static str, kind: AbilityKind, back: bool) {
        let modes = kind.modes();
        let cur = self.ability_mode_of(part, kind);
        let at = modes.iter().position(|m| *m == cur.kind()).unwrap_or(0);
        for step in 1..=modes.len() {
            let i = if back { (at + modes.len() * 2 - step) % modes.len() } else { (at + step) % modes.len() };
            let mode = match modes[i] {
                AbilityModeKind::Off => AbilityMode::Off,
                AbilityModeKind::Auto => AbilityMode::Auto,
                AbilityModeKind::Key => match self.free_digit() {
                    Some(d) => AbilityMode::Key(d),
                    None => continue,
                },
            };
            self.set_ability_mode(part, kind, mode);
            return;
        }
    }

    /// The sidebar line: "Abilities: 1 leap 2 shriek(4) A:grab". Empty
    /// when the body has no active rules. `cooldown` gives a row's turns
    /// left, if any (filled in by `ability_wait`).
    pub fn abilities_line(&self) -> String {
        let rows = self.ability_rows();
        if rows.is_empty() {
            return String::new();
        }
        let mut keyed: Vec<(u8, String)> = Vec::new();
        let mut auto: Vec<String> = Vec::new();
        for r in &rows {
            let wait = self.ability_wait(r);
            let label = match wait {
                Some(w) if w > 0 => format!("{}({w})", self.ability_name(r)),
                _ => self.ability_name(r),
            };
            match r.mode {
                AbilityMode::Key(d) => keyed.push((d, format!("{d} {label}"))),
                AbilityMode::Auto => auto.push(format!("A:{label}")),
                AbilityMode::Off => {}
            }
        }
        keyed.sort_by_key(|k| k.0);
        let mut parts: Vec<String> = keyed.into_iter().map(|k| k.1).collect();
        parts.extend(auto);
        if parts.is_empty() {
            return String::new();
        }
        format!("Abilities: {}", parts.join(" "))
    }

    /// Turns until a row can be used again, if it has a cooldown or
    /// recharge (None when it has none or is ready). Each rule's owner
    /// fills its arm in.
    pub fn ability_wait(&self, row: &AbilityRow) -> Option<u32> {
        match row.kind {
            AbilityKind::Ranged | AbilityKind::Leap => self.shot_or_leap_wait(row),
            AbilityKind::Burst
            | AbilityKind::Cocoon
            | AbilityKind::Grab
            | AbilityKind::Swallow
            | AbilityKind::OneShot
            | AbilityKind::Sweep
            | AbilityKind::Knockback
            | AbilityKind::ChargeKnockback => self.combat_ability_wait(row),
            AbilityKind::Starfall => u32::try_from(self.star_wait(self.player())).ok().filter(|w| *w > 0),
            AbilityKind::WallStep => {
                let wait = self.wall_step_wait(self.player())?;
                u32::try_from(wait).ok().filter(|w| *w > 0)
            }
            AbilityKind::Brood | AbilityKind::Stitch => self.ally_wait(row),
            AbilityKind::DigIn | AbilityKind::Disguise | AbilityKind::HungryStitches | AbilityKind::NeckStump => {
                self.stealth_ability_wait(row)
            }
        }
    }

    /// Why a row can't be used right now (greyed on the screen), or None
    /// when it can. Each rule's owner fills its arm in.
    pub fn ability_blocked(&self, row: &AbilityRow) -> Option<String> {
        // Inside a worm or a cocoon, nothing that acts round you works
        // (arming a hit, a toggle, or a shot or leap say their own).
        let acts = matches!(
            row.kind,
            AbilityKind::Burst
                | AbilityKind::Cocoon
                | AbilityKind::Brood
                | AbilityKind::Stitch
                | AbilityKind::DigIn
                | AbilityKind::Disguise
                | AbilityKind::HungryStitches
                | AbilityKind::NeckStump
        );
        if let Some(why) = self.player_stuck_reason().filter(|_| acts) {
            return Some(why);
        }
        match row.kind {
            AbilityKind::Ranged | AbilityKind::Leap => self.shot_or_leap_blocked(row),
            AbilityKind::Burst
            | AbilityKind::Cocoon
            | AbilityKind::Grab
            | AbilityKind::Swallow
            | AbilityKind::OneShot
            | AbilityKind::Sweep
            | AbilityKind::Knockback
            | AbilityKind::ChargeKnockback => self.combat_ability_blocked(row),
            AbilityKind::Starfall => self.star_blocked(),
            AbilityKind::WallStep => self.wall_step_refusal(),
            AbilityKind::Brood | AbilityKind::Stitch => self.ally_blocked(row),
            AbilityKind::DigIn | AbilityKind::Disguise | AbilityKind::HungryStitches | AbilityKind::NeckStump => {
                self.stealth_ability_blocked(row)
            }
        }
    }

    /// Automatic abilities that act by themselves once per player turn
    /// (brood, stitch a horror, dig in, disguise, ...). Called from
    /// `player_act` for each turn the action took, after the player's
    /// own end-of-turn effects.
    ///
    /// `auto`: false for a turn the player lost (stunned, asleep,
    /// panicking): only upkeep runs (the disguise wears, the cooldown
    /// counts), nothing fires. Returns the extra turns an Automatic ability
    /// took (stitching a horror takes 5): the caller ticks those too.
    pub(super) fn tick_player_abilities(&mut self, auto: bool) -> u64 {
        let auto = auto && !self.player_auto_stuck();
        self.tick_player_combat();
        let extra = if auto { self.ally_tick() } else { 0 };
        self.tick_player_stealth(auto);
        extra
    }

    /// Whether the player's Automatic abilities sit out this turn: dead,
    /// swallowed, in a cocoon, held, or losing turns (stunned, asleep).
    pub(super) fn player_auto_stuck(&self) -> bool {
        let me = &self.actors[PLAYER_ID as usize];
        !me.body.is_alive()
            || me.swallowed()
            || me.reactive.cocoon > 0
            || !me.rules.grab.held.is_empty()
            || me.status.list.iter().any(|s| s.kind.loses_turns())
    }

    /// `Action::Ability`: the player uses a keyed ability now. Returns
    /// the turn cost like `player_action_cost`.
    pub(super) fn use_ability(&mut self, part: &'static str, kind: AbilityKind) -> Result<Option<i32>, String> {
        let Some(row) = self.ability_rows().into_iter().find(|r| r.part_name == part && r.kind == kind) else {
            return Err("You don't have that ability any more.".to_string());
        };
        if let Some(why) = self.ability_blocked(&row) {
            return Err(why);
        }
        match kind {
            // Keyed through the UI (targeting, a direction prompt), which
            // then sends `Action::Shoot`, `Action::Leap`,
            // `Action::WallStep` or `Action::CallStar`.
            AbilityKind::Ranged | AbilityKind::Leap | AbilityKind::Starfall | AbilityKind::WallStep => {
                Err(String::new())
            }
            AbilityKind::Grab | AbilityKind::Swallow | AbilityKind::OneShot => {
                // Pressed while that part holds something: let go instead.
                if let Some(r) = self.let_go_of_held(part, kind) {
                    return r;
                }
                let on = !self.ability_armed(part, kind);
                self.set_ability_armed(part, kind, on);
                let (label, name) = (row.label, self.ability_name(&row));
                self.message(if on {
                    format!("Your {label} is ready to {name}.")
                } else {
                    format!("Your {label} stands down.")
                });
                Ok(None)
            }
            AbilityKind::Burst | AbilityKind::Cocoon => self.use_combat_ability(&row),
            AbilityKind::Brood | AbilityKind::Stitch => self.ally_use(&row),
            AbilityKind::DigIn | AbilityKind::Disguise | AbilityKind::HungryStitches | AbilityKind::NeckStump => {
                self.use_stealth_ability(&row)
            }
            // Toggle-only: never keyed.
            AbilityKind::Sweep | AbilityKind::Knockback | AbilityKind::ChargeKnockback => Err(String::new()),
        }
    }
}

/// Hooks for the review tests, which sit outside `game`.
#[cfg(test)]
impl Game {
    /// One turn's `tick_player_abilities`, as the player's turn runs it.
    pub fn tick_player_abilities_for_test(&mut self) -> u64 {
        self.tick_player_abilities(true)
    }
}
