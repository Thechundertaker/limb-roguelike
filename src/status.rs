//! Status effects (roster batch 2, group C): poison, bleeding, slowing,
//! stuns, sleep and lowered accuracy, the data they carry and how they
//! stack. The rules that apply and tick them live in `game::status_fx`.
//!
//! Every status shows on its owner with the turns left (sidebar for the
//! player, the hover panel for creatures) and logs a line when it lands
//! and when it wears off (Chig, 2026-12-15).
//!
//! Stacking (GUESS from the brief): a status of a kind the owner already
//! has refreshes the duration (the longer of the two) and keeps the
//! stronger power. Statuses tick on their owner's turn.

use crate::body::PartId;
use crate::element::Element;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StatusKind {
    /// `power` damage a turn to the most hurt part.
    Poison,
    /// `power` damage a turn to the wounded part (else the most hurt one).
    Bleed,
    /// `power` less speed.
    Slow,
    /// Loses its turns.
    Stun,
    /// Loses its turns until it takes damage or the status runs out.
    Sleep,
    /// `power` less accuracy on every attack.
    AccuracyDown,
    // Extras pass (handoff/extras-pass-handoff.md, section 2).
    /// `power` percent chance each of its turns that the owner spends the
    /// turn stepping away from the nearest hostile it can see (players too).
    Frightened,
    /// `power` less vision (never below 1), and its attacks lose
    /// `blinded_accuracy_loss(power)` accuracy (consistency audit, finding
    /// 46: it has to matter to an attacker standing next to its target).
    Blinded,
    /// Every attack deals `power` less damage (never below 1 a hit).
    Weakened,
    /// `power` damage a turn to a random part; a turn spent standing still
    /// puts it out. Counts as fire (see `body::ExtraEffect::Fire`).
    Burning,
    /// Every hit taken deals `power` more damage.
    Exposed,
    // Elemental damage (handoff/elemental-damage-build-handoff.md, section 5).
    /// Earth: `MUDDY_SPEED` less speed and `MUDDY_EVASION` less evasion a
    /// power point.
    Muddy,
    /// Water: `FREEZING_SPEED` less speed a power point; reapplying adds
    /// power, and at `FREEZE_POWER` the owner is frozen: it loses its next
    /// turn, then Freezing ends.
    Freezing,
    /// Wood: the struck part (`Status::part`) takes `power` more damage
    /// from every hit and can't be healed with mulch.
    Rotting,
    // Consumables (handoff/consumables-build-handoff.md, section 6): the
    // first good statuses, one per element, scaled by the holder's
    // affinity for that element like the element's bad status.
    /// Wood: heals `power` HP a turn on the most hurt part.
    Flourishing,
    /// Fire: every attack deals `power` more damage.
    Kindled,
    /// Earth: `power` more accuracy.
    Grounded,
    /// Metal: every hit taken deals `power` less (never below 1).
    Ironclad,
    /// Water: `power` x `FLOWING_SPEED` more speed.
    Flowing,
    // Item generation: the Pinning affix.
    /// Can't step, leap or take the stairs (it still fights and shoots).
    Pinned,
    // Lightning's pair (handoff/lightning-statuses-build-handoff.md; Chig,
    // 2026-12-21).
    /// Lightning, bad: one part (`Status::part`) goes dead (`Part::numbed`):
    /// no attack, no ability, nothing added to speed or accuracy. The rest
    /// of the body works on. Has no power. Ends with the part.
    Numbed,
    /// Lightning, good: the next hits (`Status::uses`) each deal `power`
    /// more damage and jump to one more enemy next to the target.
    StaticCharge,
}

/// Damage a point of potency adds to a Static charge's hits. GUESS.
pub const STATIC_POWER: i32 = 2;
/// Landed hits a Static charge lasts (Chig, 2026-12-21).
pub const STATIC_HITS: u32 = 2;
/// Turns after which an unused Static charge fades. GUESS.
pub const STATIC_TURNS: i32 = 10;
/// Lightning damage the jump of a Static charge deals.
pub const STATIC_JUMP_DAMAGE: i32 = 1;

/// Speed a point of Flowing adds (mirrors `FREEZING_SPEED`). GUESS.
pub const FLOWING_SPEED: i32 = 10;

/// Speed a point of Muddy takes off. GUESS (earthshake's old Slow 20 is
/// Muddy 2).
pub const MUDDY_SPEED: i32 = 10;
/// Evasion a point of Muddy takes off, on top of what the lost speed
/// costs. GUESS.
pub const MUDDY_EVASION: i32 = 1;
/// Speed a point of Freezing takes off. GUESS.
pub const FREEZING_SPEED: i32 = 10;
/// Freezing power at which the owner is frozen solid and loses its next
/// turn (handoff section 5).
pub const FREEZE_POWER: i32 = 3;

/// The most accuracy blinding takes off (a wholly blind creature still
/// swings at what is next to it). GUESS.
pub const BLINDED_MAX_ACCURACY_LOSS: i32 = 4;

/// Accuracy a blinded creature's attacks lose: half the power, rounded up
/// (so half as much as the same power of distracted), at most
/// `BLINDED_MAX_ACCURACY_LOSS`. GUESS.
pub fn blinded_accuracy_loss(power: i32) -> i32 {
    ((power.max(0) + 1) / 2).min(BLINDED_MAX_ACCURACY_LOSS)
}

impl StatusKind {
    /// Every status kind, in declaration order (the encyclopedia lists
    /// them). The test `all_lists_every_kind` fails to compile when a kind
    /// is added and not listed here.
    pub const ALL: [StatusKind; 22] = [
        StatusKind::Poison,
        StatusKind::Bleed,
        StatusKind::Slow,
        StatusKind::Stun,
        StatusKind::Sleep,
        StatusKind::AccuracyDown,
        StatusKind::Frightened,
        StatusKind::Blinded,
        StatusKind::Weakened,
        StatusKind::Burning,
        StatusKind::Exposed,
        StatusKind::Muddy,
        StatusKind::Freezing,
        StatusKind::Rotting,
        StatusKind::Flourishing,
        StatusKind::Kindled,
        StatusKind::Grounded,
        StatusKind::Ironclad,
        StatusKind::Flowing,
        StatusKind::Pinned,
        StatusKind::Numbed,
        StatusKind::StaticCharge,
    ];

    /// "slowed", for log lines and the sidebar.
    pub fn adjective(self) -> &'static str {
        match self {
            StatusKind::Poison => "poisoned",
            StatusKind::Bleed => "bleeding",
            StatusKind::Slow => "slowed",
            StatusKind::Stun => "stunned",
            StatusKind::Sleep => "asleep",
            StatusKind::AccuracyDown => "distracted",
            StatusKind::Frightened => "frightened",
            StatusKind::Blinded => "blinded",
            StatusKind::Weakened => "weakened",
            StatusKind::Burning => "burning",
            StatusKind::Exposed => "exposed",
            StatusKind::Muddy => "muddy",
            StatusKind::Freezing => "freezing",
            StatusKind::Rotting => "rotting",
            StatusKind::Flourishing => "flourishing",
            StatusKind::Kindled => "kindled",
            StatusKind::Grounded => "grounded",
            StatusKind::Ironclad => "ironclad",
            StatusKind::Flowing => "flowing",
            StatusKind::Pinned => "pinned",
            StatusKind::Numbed => "numbed",
            StatusKind::StaticCharge => "static-charged",
        }
    }

    /// "put to sleep", for "You are put to sleep by the pixie's fairy dust".
    pub fn passive(self) -> &'static str {
        match self {
            StatusKind::Bleed => "set bleeding",
            StatusKind::Sleep => "put to sleep",
            StatusKind::Burning => "set burning",
            StatusKind::Muddy => "muddied",
            StatusKind::Freezing => "chilled",
            StatusKind::Rotting => "set rotting",
            StatusKind::Flourishing => "made to flourish",
            StatusKind::Flowing => "set flowing",
            k => k.adjective(),
        }
    }

    /// What `power` does, in plain words ("-50 speed"), if anything.
    pub fn detail(self, power: i32) -> Option<String> {
        match self {
            StatusKind::Poison | StatusKind::Bleed => Some(format!("{power} damage a turn")),
            StatusKind::Slow => Some(format!("-{power} speed")),
            StatusKind::AccuracyDown => Some(format!("-{power} accuracy")),
            StatusKind::Frightened => Some(format!("{power}% chance a turn to flee a step")),
            StatusKind::Blinded => Some(format!("-{power} vision, -{} accuracy", blinded_accuracy_loss(power))),
            StatusKind::Weakened => Some(format!("-{power} damage a hit")),
            StatusKind::Burning => Some(format!("{power} damage a turn, stand still to put out")),
            StatusKind::Exposed => Some(format!("+{power} damage from every hit")),
            StatusKind::Muddy => Some(format!("-{} speed, -{} evasion", power * MUDDY_SPEED, power * MUDDY_EVASION)),
            StatusKind::Freezing if power >= FREEZE_POWER => Some(format!("-{} speed, frozen", power * FREEZING_SPEED)),
            StatusKind::Freezing => Some(format!("-{} speed, frozen at {FREEZE_POWER}", power * FREEZING_SPEED)),
            StatusKind::Rotting => Some(format!("+{power} damage to the rotting part, no mulch healing")),
            StatusKind::Flourishing => Some(format!("heals {power} HP a turn")),
            StatusKind::Kindled => Some(format!("+{power} damage a hit")),
            StatusKind::Grounded => Some(format!("+{power} accuracy")),
            StatusKind::Ironclad => Some(format!("-{power} damage from every hit")),
            StatusKind::Flowing => Some(format!("+{} speed", power * FLOWING_SPEED)),
            StatusKind::Pinned => Some("can't move".to_string()),
            StatusKind::StaticCharge => Some(format!("+{power} damage a hit, jumps to 1 more enemy")),
            StatusKind::Stun | StatusKind::Sleep | StatusKind::Numbed => None,
        }
    }

    /// `detail` for a status an aura keeps on its owner: auras never
    /// freeze (only a timed Freezing at `FREEZE_POWER` loses a turn), so
    /// aura Freezing is only the slow.
    pub fn aura_detail(self, power: i32) -> Option<String> {
        match self {
            StatusKind::Freezing => Some(format!("-{} speed", power * FREEZING_SPEED)),
            k => k.detail(power),
        }
    }

    /// The element whose status this is (handoff section 5): only that
    /// element's sources may inflict it, its affinity scales it, and the
    /// element that beats it clears it. Bleed is Metal's status.
    pub fn element(self) -> Option<Element> {
        match self {
            StatusKind::Burning => Some(Element::Fire),
            StatusKind::Bleed => Some(Element::Metal),
            StatusKind::Muddy => Some(Element::Earth),
            StatusKind::Freezing => Some(Element::Water),
            StatusKind::Rotting => Some(Element::Wood),
            StatusKind::Numbed => Some(Element::Lightning),
            _ => None,
        }
    }

    /// Bad for its owner. The six good statuses aren't: they show in
    /// their own colour and clarity doesn't clear them.
    pub fn harmful(self) -> bool {
        !matches!(
            self,
            StatusKind::Flourishing
                | StatusKind::Kindled
                | StatusKind::Grounded
                | StatusKind::Ironclad
                | StatusKind::Flowing
                | StatusKind::StaticCharge
        )
    }

    /// The good status of an element.
    pub fn good_of(e: Element) -> StatusKind {
        match e {
            Element::Wood => StatusKind::Flourishing,
            Element::Fire => StatusKind::Kindled,
            Element::Earth => StatusKind::Grounded,
            Element::Metal => StatusKind::Ironclad,
            Element::Water => StatusKind::Flowing,
            Element::Lightning => StatusKind::StaticCharge,
        }
    }

    /// The bad status of an element.
    pub fn bad_of(e: Element) -> StatusKind {
        match e {
            Element::Wood => StatusKind::Rotting,
            Element::Fire => StatusKind::Burning,
            Element::Earth => StatusKind::Muddy,
            Element::Metal => StatusKind::Bleed,
            Element::Water => StatusKind::Freezing,
            Element::Lightning => StatusKind::Numbed,
        }
    }

    /// The element whose affinity scales a good status (it isn't that
    /// element's status for clearing or contact: `element` stays None).
    pub fn good_element(self) -> Option<Element> {
        Element::ALL.into_iter().find(|&e| StatusKind::good_of(e) == self)
    }

    /// Stunned and sleeping creatures lose their turns.
    pub fn loses_turns(self) -> bool {
        matches!(self, StatusKind::Stun | StatusKind::Sleep)
    }
}

/// A status some effect puts on a creature: kind, power, turns and the
/// percent chance it takes hold. Carried by extras' effects and natural
/// ranged attacks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inflict {
    pub kind: StatusKind,
    pub power: i32,
    pub turns: i32,
    pub chance: i32,
    /// The element of a status with none of its own (an elemental poison,
    /// handoff section 6). Elemental kinds (Burning, Bleed, Muddy,
    /// Freezing, Rotting, Numbed) always take their kind's element.
    pub element: Option<Element>,
}

impl Inflict {
    pub const fn new(kind: StatusKind, power: i32, turns: i32) -> Inflict {
        Inflict { kind, power, turns, chance: 100, element: None }
    }

    /// The same status with only `chance` percent to take hold.
    pub const fn with_chance(self, chance: i32) -> Inflict {
        Inflict { chance, ..self }
    }

    /// The same status carrying element `e` (a Wood poison).
    pub const fn with_element(self, e: Element) -> Inflict {
        Inflict { element: Some(e), ..self }
    }

    /// The element this status is of: its kind's, else its own (poison).
    pub fn element(self) -> Option<Element> {
        self.kind.element().or(self.element)
    }

    /// "-50 speed" or "stunned": the effect without its duration.
    pub fn effect(self) -> String {
        match self.kind.detail(self.power) {
            Some(d) if matches!(self.kind, StatusKind::Poison | StatusKind::Bleed | StatusKind::Burning) => {
                format!("{} ({d})", self.kind.adjective())
            }
            Some(d) => d,
            None => self.kind.adjective().to_string(),
        }
    }

    /// `effect` for an aura: Freezing without the freeze
    /// (`StatusKind::aura_detail`).
    pub fn aura_effect(self) -> String {
        match self.kind {
            StatusKind::Freezing => self.kind.aura_detail(self.power).unwrap_or_default(),
            _ => self.effect(),
        }
    }

    /// "-50 speed for 3 turns", "25%: stunned for 1 turn".
    pub fn describe(self) -> String {
        let s = if self.turns == 1 { "" } else { "s" };
        let base = format!("{} for {} turn{s}", self.effect(), self.turns);
        if self.chance < 100 {
            format!("{}%: {base}", self.chance)
        } else {
            base
        }
    }
}

/// One status on a creature.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Status {
    pub kind: StatusKind,
    pub power: i32,
    /// Owner turns left.
    pub turns: i32,
    /// The species that caused it ("giant mosquito"), or "you"; named as
    /// the killer if it finishes the player.
    #[serde(with = "crate::save::by_name")]
    pub source: crate::names::Name,
    /// The wounded part, for bleeding; the rotting or numbed one.
    pub part: Option<PartId>,
    /// Put on during its owner's own turn (review 3): the end of that turn
    /// doesn't count against it (no turn lost, no damage, not put out by
    /// standing still), so a status of N turns costs its owner exactly N
    /// of its own turns whoever's turn it landed in. A status put on
    /// during anyone else's turn is not fresh: the owner's next turn end
    /// is already its first. Cleared by `StatusSet::tick`.
    pub fresh: bool,
    /// Landed hits left, for a Static charge (0 for every other kind).
    #[serde(default)]
    pub uses: u32,
}

impl Status {
    /// `StatusKind::detail` with the hits left.
    pub fn detail(&self) -> Option<String> {
        let d = self.kind.detail(self.power)?;
        Some(match self.uses {
            0 => d,
            1 => format!("{d}, 1 hit left"),
            n => format!("{d}, {n} hits left"),
        })
    }
}

/// Shots left and recharge turns for a part's natural ranged attack or a
/// burst (a shriek), by part.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Charge {
    pub part: PartId,
    pub ammo: u32,
    /// Owner turns until the ammo refills.
    pub cooldown: u32,
}

/// Everything group C keeps on an actor.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct StatusSet {
    pub list: Vec<Status>,
    /// Natural ranged attacks and bursts that have been used. A part with
    /// no entry is ready, with full ammo.
    pub charges: Vec<Charge>,
    /// Parts whose once-only effect (a mandrake's root scream) has gone off.
    pub spent: Vec<PartId>,
    /// The element of the poison on the owner, if it has one (handoff
    /// section 6): set by the poison whose power is kept.
    pub poison_element: Option<Element>,
    /// The owner lost a turn (stunned, asleep or frozen solid) and has not
    /// had a turn of its own since. Until it has, no new Stun or Sleep
    /// takes and none is lengthened, and Freezing can't build up to
    /// `FREEZE_POWER` again (`Game::loses_turn`, `inflict_on_part`): a lost
    /// turn always runs its course and is then followed by a turn of the
    /// owner's own. Without it a creature with many chilling or stunning
    /// hits (a barbegazi's frosty hands, a mantis shrimp club on a
    /// many-armed gaki) refroze or restunned its target on every one of
    /// its turns, and the target never acted again (floor fuzz test).
    pub recovering: bool,
}

impl StatusSet {
    pub fn get(&self, kind: StatusKind) -> Option<&Status> {
        self.list.iter().find(|s| s.kind == kind)
    }

    /// The power of a status kind, 0 if absent.
    pub fn power(&self, kind: StatusKind) -> i32 {
        self.get(kind).map_or(0, |s| s.power)
    }

    /// Whether a status of this kind is on.
    pub fn has(&self, kind: StatusKind) -> bool {
        self.get(kind).is_some()
    }

    /// Add a status: a kind already there takes the longer duration and
    /// the stronger power (Freezing adds the powers, handoff section 5).
    /// Durations compare in owner turn ends left (a fresh status has one
    /// more than its `turns`).
    pub fn add(&mut self, s: Status) {
        match self.list.iter_mut().find(|o| o.kind == s.kind) {
            Some(o) => {
                if s.turns + s.fresh as i32 > o.turns + o.fresh as i32 {
                    o.turns = s.turns;
                    o.fresh = s.fresh;
                }
                if s.kind == StatusKind::Freezing {
                    o.power += s.power;
                } else if s.power > o.power {
                    o.power = s.power;
                    o.source = s.source;
                }
                if s.part.is_some() {
                    o.part = s.part;
                }
                o.uses = o.uses.max(s.uses);
            }
            None => self.list.push(s),
        }
    }

    /// Remove a status kind; true if it was there.
    pub fn remove(&mut self, kind: StatusKind) -> bool {
        let before = self.list.len();
        self.list.retain(|s| s.kind != kind);
        self.forget_poison_element();
        before != self.list.len()
    }

    /// A poison's element goes with the poison.
    fn forget_poison_element(&mut self) {
        if !self.has(StatusKind::Poison) {
            self.poison_element = None;
        }
    }

    /// One owner turn passes: every status loses a turn, except a fresh
    /// one (put on during this very turn), which only stops being fresh.
    /// Returns the kinds that ran out.
    pub fn tick(&mut self) -> Vec<StatusKind> {
        for s in &mut self.list {
            if s.fresh {
                s.fresh = false;
            } else {
                s.turns -= 1;
            }
        }
        let gone = self.list.iter().filter(|s| s.turns <= 0).map(|s| s.kind).collect();
        self.list.retain(|s| s.turns > 0);
        self.forget_poison_element();
        gone
    }

    /// Shots left and turns to recharge for a part, given its full ammo.
    pub fn charge(&self, part: PartId, full: u32) -> (u32, u32) {
        self.charges.iter().find(|c| c.part == part).map_or((full, 0), |c| (c.ammo, c.cooldown))
    }

    /// Use one shot of a part with `full` ammo that refills `recharge`
    /// turns after the last shot is used.
    pub fn use_charge(&mut self, part: PartId, full: u32, recharge: u32) {
        let (ammo, _) = self.charge(part, full);
        let ammo = ammo.saturating_sub(1);
        let cooldown = if ammo == 0 { recharge } else { 0 };
        self.charges.retain(|c| c.part != part);
        self.charges.push(Charge { part, ammo, cooldown });
    }

    /// One owner turn passes for recharging parts; a part whose cooldown
    /// ends is ready again (its entry goes).
    pub fn tick_charges(&mut self) {
        for c in &mut self.charges {
            if c.ammo == 0 && c.cooldown > 0 {
                c.cooldown -= 1;
            }
        }
        self.charges.retain(|c| c.ammo > 0 || c.cooldown > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(kind: StatusKind, power: i32, turns: i32) -> Status {
        Status { kind, power, turns, source: "test", part: None, fresh: false, uses: 0 }
    }

    #[test]
    fn same_kind_refreshes_and_keeps_the_stronger() {
        let mut s = StatusSet::default();
        s.add(st(StatusKind::Slow, 10, 3));
        s.add(st(StatusKind::Slow, 50, 1));
        assert_eq!(s.list.len(), 1);
        assert_eq!((s.power(StatusKind::Slow), s.get(StatusKind::Slow).unwrap().turns), (50, 3));
        s.add(st(StatusKind::Slow, 5, 6));
        assert_eq!((s.power(StatusKind::Slow), s.get(StatusKind::Slow).unwrap().turns), (50, 6));
        s.add(st(StatusKind::Poison, 1, 2));
        assert_eq!(s.list.len(), 2);
    }

    #[test]
    fn ticking_runs_statuses_out() {
        let mut s = StatusSet::default();
        s.add(st(StatusKind::Stun, 0, 1));
        s.add(st(StatusKind::Poison, 1, 2));
        assert_eq!(s.tick(), vec![StatusKind::Stun]);
        assert!(s.has(StatusKind::Poison));
        assert_eq!(s.tick(), vec![StatusKind::Poison]);
        assert!(s.list.is_empty());
    }

    #[test]
    fn a_fresh_status_skips_its_first_tick() {
        let mut s = StatusSet::default();
        s.add(Status { fresh: true, ..st(StatusKind::Slow, 20, 1) });
        assert!(s.tick().is_empty(), "the turn it landed in doesn't count");
        assert!(!s.get(StatusKind::Slow).unwrap().fresh);
        assert_eq!(s.tick(), vec![StatusKind::Slow]);
        // Refreshing compares turn ends left: fresh 1 (2 ends) beats 1.
        s.add(st(StatusKind::Stun, 0, 1));
        s.add(Status { fresh: true, ..st(StatusKind::Stun, 0, 1) });
        assert!(s.get(StatusKind::Stun).unwrap().fresh);
        // ... and 3 beats fresh 1.
        s.add(st(StatusKind::Stun, 0, 3));
        assert_eq!((s.get(StatusKind::Stun).unwrap().turns, s.get(StatusKind::Stun).unwrap().fresh), (3, false));
    }

    #[test]
    fn charges_run_out_and_refill() {
        let mut s = StatusSet::default();
        assert_eq!(s.charge(7, 3), (3, 0));
        s.use_charge(7, 3, 10);
        s.use_charge(7, 3, 10);
        assert_eq!(s.charge(7, 3), (1, 0));
        s.tick_charges();
        assert_eq!(s.charge(7, 3), (1, 0), "no regrowth while shots are left");
        s.use_charge(7, 3, 10);
        assert_eq!(s.charge(7, 3), (0, 10));
        for _ in 0..9 {
            s.tick_charges();
        }
        assert_eq!(s.charge(7, 3), (0, 1));
        s.tick_charges();
        assert_eq!(s.charge(7, 3), (3, 0));
    }

    #[test]
    fn all_lists_every_kind() {
        // Exhaustive on purpose: a new kind breaks this match until it is
        // given a position here and added to `ALL` at that position.
        fn position(k: StatusKind) -> usize {
            match k {
                StatusKind::Poison => 0,
                StatusKind::Bleed => 1,
                StatusKind::Slow => 2,
                StatusKind::Stun => 3,
                StatusKind::Sleep => 4,
                StatusKind::AccuracyDown => 5,
                StatusKind::Frightened => 6,
                StatusKind::Blinded => 7,
                StatusKind::Weakened => 8,
                StatusKind::Burning => 9,
                StatusKind::Exposed => 10,
                StatusKind::Muddy => 11,
                StatusKind::Freezing => 12,
                StatusKind::Rotting => 13,
                StatusKind::Flourishing => 14,
                StatusKind::Kindled => 15,
                StatusKind::Grounded => 16,
                StatusKind::Ironclad => 17,
                StatusKind::Flowing => 18,
                StatusKind::Pinned => 19,
                StatusKind::Numbed => 20,
                StatusKind::StaticCharge => 21,
            }
        }
        for (i, k) in StatusKind::ALL.into_iter().enumerate() {
            assert_eq!(position(k), i, "{k:?} is out of place in StatusKind::ALL");
        }
    }

    #[test]
    fn inflicts_read_in_plain_words() {
        let web = Inflict::new(StatusKind::Slow, 50, 3);
        assert_eq!(web.describe(), "-50 speed for 3 turns");
        let gaze = Inflict::new(StatusKind::Stun, 0, 1).with_chance(25);
        assert_eq!(gaze.describe(), "25%: stunned for 1 turn");
        assert_eq!(Inflict::new(StatusKind::Bleed, 1, 3).describe(), "bleeding (1 damage a turn) for 3 turns");
    }
}
