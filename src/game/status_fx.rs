//! Group C rules (roster batch 2): status effects on actors, auras,
//! on-hit statuses, bursts and natural ranged attacks with cooldowns. The
//! status data and stacking live in `crate::status`; the shared game code
//! only calls the hooks here (scheduler, `chance`, `strike`, enemy AI,
//! shooting).
//!
//! Hostility is the player against every enemy, plus any two creatures
//! that are fighting each other (`Game::hostile`, enemy AI handoff).

mod inflict;
mod turn_effects;
mod natural_shots;

use super::element_fx::inflict_with_element;
use super::*;
use crate::body::{ExtraEffect, NaturalRanged};
use crate::element::Element;
use crate::status::{
    Inflict, Status, StatusKind, FLOWING_SPEED, FREEZE_POWER, FREEZING_SPEED, MUDDY_SPEED, STATIC_HITS,
    STATIC_JUMP_DAMAGE,
};

/// Slowing never takes a creature below this speed (unless its body is
/// already slower). GUESS.
pub const MIN_SPEED: i32 = 10;

/// An aura's power on `who` after `who`'s affinity for the aura's element
/// (handoff section 5): 0 at a multiplier of 0 or below. Auras are read
/// on every tick and by the UI, so they round to the nearest whole
/// number instead of rolling. GUESS.
fn aura_scaled(who: &Actor, i: Inflict) -> i32 {
    let Some(e) = i.element() else { return i.power };
    let m = who.body.net_affinity().status_multiplier(e);
    if m <= 0.0 {
        0
    } else {
        (i.power as f32 * m).round() as i32
    }
}

/// One status on a creature, for the UI: "Slowed: -50 speed (3 turns)".
#[derive(Clone, Debug, PartialEq)]
pub struct StatusLine {
    pub text: String,
    /// Bad for its owner (`StatusKind::harmful`: all but the six good
    /// statuses of consumables).
    pub harmful: bool,
}

/// Every effect of every extra on a body, with the part holding it (an
/// extra doused by fire gives none, extras pass).
fn effects(body: &Body) -> Vec<(PartId, &'static str, ExtraEffect)> {
    body.parts.iter().flat_map(|p| p.working_effects().map(move |e| (p.id, p.name(), e))).collect()
}

/// "web" for a natural ranged part, by id.
fn natural_def(body: &Body, part: PartId) -> Option<&'static NaturalRanged> {
    body.part(part).and_then(|p| p.def.ranged.as_ref())
}

/// "3 turns" or "1 turn".
pub(crate) fn turns_text<T: std::fmt::Display + PartialEq + From<u8>>(n: T) -> String {
    let s = if n == T::from(1) { "" } else { "s" };
    format!("{n} turn{s}")
}

/// "-50 speed, 3 turns" or "3 turns".
fn detail_and_turns(detail: Option<String>, turns: i32) -> String {
    let t = turns_text(turns);
    match detail {
        Some(d) => format!("{d}, {t}"),
        None => t,
    }
}

pub(crate) fn capitalised(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// "your web" or "the giant spider's web" (a part named after its owner,
/// "giant spider web", loses the repeat).
pub(super) fn owned_text(by_player: bool, who: &str, what: &str) -> String {
    if by_player {
        format!("your {what}")
    } else {
        let short = what.strip_prefix(who).map_or(what, str::trim_start);
        format!("the {who}'s {short}")
    }
}

/// What a creature "lets out" when a part of this name bursts
/// (`ExtraEffect::Burst`), with its article. Parts named for the noise
/// say their last word ("grave howl": "a howl"); parts named for the
/// organ are listed here, or the wendigo would let out a skull.
fn burst_noise(part: &str) -> String {
    match part {
        "wendigo skull" => "a howl".to_string(),
        "roaring larynx" => "a roar".to_string(),
        "ink gland" => "a cloud of ink".to_string(),
        "tube crest" => "a booming call".to_string(),
        "diplodocus whip tail" => "a whip-crack".to_string(),
        "hollow helmet crest" => "a honk".to_string(),
        // Creature batch 3, mythic beasts.
        "toxic flesh" => "a cloud of poison".to_string(),
        "squonk warts" => "a flood of tears".to_string(),
        // creature batch 3 oddities
        "puffball spores" | "drowsy spores" | "spore puff" | "blight burst" => "a cloud of spores".to_string(),
        "static charge" | "ball discharge" => "a crackle of sparks".to_string(),
        "burning fingertips" => "a flicker of witch-light".to_string(),
        "cinder flare" => "a flare of cinders".to_string(),
        // batch 4 oddities
        "fruiting caps" => "a cloud of spores".to_string(),
        "plague bloat" => "a cloud of plague".to_string(),
        _ => super::floors::with_article(part.rsplit(' ').next().unwrap_or(part)),
    }
}

/// The name of what gives `p` its burst: the part itself, or the extra an
/// organ gave it.
fn burst_source(p: &Part) -> &'static str {
    let bursts = |d: &crate::body::PartDef| d.extra.iter().any(|e| matches!(e, ExtraEffect::Burst(..)));
    p.organ.extras.iter().copied().find(|d| bursts(d) && !bursts(p.def)).map_or(p.name(), |d| d.name)
}

impl Game {
    /// Indices of the creatures hostile to the actor at `idx`.
    pub(super) fn hostiles_of(&self, idx: usize) -> Vec<usize> {
        (0..self.actors.len()).filter(|i| self.hostile(&self.actors[idx], &self.actors[*i])).collect()
    }

    /// "the giant spider's web" or "your web".
    pub(super) fn cause(&self, src: usize, what: &str) -> String {
        let a = &self.actors[src];
        owned_text(a.is_player(), a.name(), what)
    }

    /// Every working aura that reaches `who` from a hostile creature, with
    /// the creature and the part giving it. Walked in place, nothing
    /// listed first: this runs for every creature on every tick of the
    /// clock.
    fn auras<'a>(&'a self, who: &'a Actor) -> impl Iterator<Item = (&'a Actor, &'a Part, Inflict)> + 'a {
        self.actors.iter().filter(move |a| self.hostile(a, who)).flat_map(move |a| {
            let d = distance(a.pos, who.pos);
            a.body.parts.iter().flat_map(move |p| {
                p.working_effects().filter_map(move |e| match e {
                    ExtraEffect::Aura(r, i) if d <= r => Some((a, p, inflict_with_element(i, p.def))),
                    _ => None,
                })
            })
        })
    }

    /// Aura statuses on `who` from hostile creatures near it: kind, power
    /// and where it comes from ("lion's mane").
    pub fn auras_on(&self, who: &Actor) -> Vec<(StatusKind, i32, String)> {
        self.auras(who)
            .filter_map(|(a, p, i)| {
                let name = p.name();
                let from = if a.is_player() { format!("your {name}") } else { format!("{}'s {name}", a.name()) };
                let power = aura_scaled(who, i);
                (power > 0 || i.element().is_none()).then_some((i.kind, power, from))
            })
            .collect()
    }

    /// The strongest aura of a kind on `who`, 0 if none, after `who`'s
    /// affinity for the aura's element (`aura_scaled`).
    fn aura_power(&self, who: &Actor, kind: StatusKind) -> i32 {
        if super::rule_hooks::rules_status_immune(who, kind) {
            return 0; // creature rules: fear-proof, hollow
        }
        self.auras(who).filter(|(_, _, i)| i.kind == kind).map(|(_, _, i)| aura_scaled(who, i)).max().unwrap_or(0)
    }

    /// The power of a status on `who`: the strongest of its timed status
    /// and any aura on it.
    pub fn status_power(&self, who: &Actor, kind: StatusKind) -> i32 {
        who.status.power(kind).max(self.aura_power(who, kind))
    }

    /// Speed after slowing, mud, freezing and wading (never below `MIN_SPEED`
    /// from those alone).
    pub fn actor_speed(&self, who: &Actor) -> i32 {
        // Creature batch 3: raised dead are slow. A raging boss is fast.
        let base = who.body.speed() - super::undead_rules::raised_slowdown(who) + self.fury_speed(who);
        let [slowed, muddy, freezing, flowing] =
            self.status_powers(who, [StatusKind::Slow, StatusKind::Muddy, StatusKind::Freezing, StatusKind::Flowing]);
        let slow = slowed + MUDDY_SPEED * muddy + FREEZING_SPEED * freezing + self.wading(who);
        // Consumables: Flowing adds speed on top (never slowed below the floor).
        let flow = FLOWING_SPEED * flowing;
        if slow == 0 {
            base + flow
        } else {
            (base - slow).max(MIN_SPEED.min(base)) + flow
        }
    }

    /// `status_power` for several kinds in one walk of the auras: speed is
    /// asked for every creature on every tick of the clock.
    fn status_powers<const N: usize>(&self, who: &Actor, kinds: [StatusKind; N]) -> [i32; N] {
        let mut aura: [Option<i32>; N] = [None; N];
        for (_, _, i) in self.auras(who) {
            if let Some(at) = kinds.iter().position(|k| *k == i.kind) {
                let power = aura_scaled(who, i);
                aura[at] = Some(aura[at].map_or(power, |best| best.max(power)));
            }
        }
        std::array::from_fn(|at| who.status.power(kinds[at]).max(aura[at].unwrap_or(0)))
    }

    /// Accuracy taken off every attack `who` makes: all of distracted,
    /// plus the smaller loss from being blinded (finding 46).
    /// Grounded (consumables) takes its power off, so the result may be a
    /// bonus (below 0).
    pub fn accuracy_penalty(&self, who: &Actor) -> i32 {
        self.status_power(who, StatusKind::AccuracyDown)
            + crate::status::blinded_accuracy_loss(self.status_power(who, StatusKind::Blinded))
            - self.status_power(who, StatusKind::Grounded)
    }

    /// Every status on `who` in plain words, timed ones first, then auras
    /// ("while near").
    pub fn status_lines(&self, who: &Actor) -> Vec<StatusLine> {
        let mut out: Vec<StatusLine> = who
            .status
            .list
            .iter()
            .map(|s| StatusLine {
                text: {
                    // Which part is numb.
                    let numb = s
                        .part
                        .filter(|_| s.kind == StatusKind::Numbed)
                        .and_then(|p| who.body.part(p))
                        .map(|p| p.name().to_string());
                    format!(
                        "{} ({})",
                        capitalised(s.kind.adjective()),
                        detail_and_turns(numb.or_else(|| s.detail()), s.turns)
                    )
                },
                harmful: s.kind.harmful(),
            })
            .collect();
        for (kind, power, from) in self.auras_on(who) {
            // Auras never freeze (`loses_turn` goes by timed Freezing only).
            let d = kind.aura_detail(power).map_or(String::new(), |d| format!("{d}, "));
            out.push(StatusLine {
                text: format!("{} ({d}{from}, while near)", capitalised(kind.adjective())),
                harmful: kind.harmful(),
            });
        }
        out
    }

    /// Hook at the top of `strike`: a melee attack on a body with eyespots
    /// may be lost as the attacker hesitates. True if it was.
    pub(super) fn hesitates(&mut self, att: usize, def: usize, atk: &Attack) -> bool {
        if atk.range.is_some() {
            return false;
        }
        let found = self.actors[def].body.parts.iter().find_map(|p| {
            p.working_effects().find_map(|e| if let ExtraEffect::Hesitate(x) = e { Some((x, p.name())) } else { None })
        });
        let Some((pct, name)) = found else { return false };
        if !self.rng.percent(pct) {
            return false;
        }
        let line = if self.actors[att].is_player() {
            format!("You hesitate at the {}'s {name} and lose your attack.", self.actors[def].name())
        } else {
            format!("The {} hesitates at {} {name} and loses its attack.", self.actors[att].name(), self.owner(def))
        };
        self.message(line);
        true
    }

    /// Damage wakes a sleeper.
    fn wake_sleeper(&mut self, idx: usize) {
        if self.actors[idx].status.remove(StatusKind::Sleep) {
            let line = if self.actors[idx].is_player() {
                "You wake up!".to_string()
            } else {
                format!("The {} wakes up!", self.actors[idx].name())
            };
            self.message(line);
        }
    }
}

// ---- Extras pass: frightened, blinded, weakened, burning, exposed ----

/// An aura can't make a creature panic more often than this, in percent,
/// so a fear aura never takes every turn for as long as it is near (a
/// timed status runs out, so it may go to 100). GUESS.
pub const MAX_AURA_FEAR: i32 = 95;

/// How many tiles less far everyone sees in a Haunt (Chig).
pub const HAUNT_DARK: i32 = 2;

impl Game {
    /// Vision after blinding (`power` less) and in the dark of a Haunt
    /// (`HAUNT_DARK` less), never below 1 (a body that sees nothing at all
    /// stays at 0). Every sight check goes through here.
    pub fn actor_vision(&self, who: &Actor) -> i32 {
        let base = who.body.vision();
        let dark = if self.theme == Theme::Haunt { HAUNT_DARK } else { self.outage_dark(who.pos) };
        let less = dark + self.status_power(who, StatusKind::Blinded);
        if less == 0 {
            base
        } else {
            (base - less).max(1.min(base))
        }
    }

    /// Damage of a landed hit by `att` on `def`, once armour is off:
    /// weakened takes `power` off (never below 1, and only for a hit that
    /// was dealing 1 or more), then exposed adds `power` (GUESS: even to a
    /// hit armour stopped, as if its armour were thinner), but not to an
    /// attack that deals no damage at all (a squirt, a wail or a hex with
    /// damage 0-0, review 3). Hook in `resolve_strike`, which melee, bump,
    /// ranged and thrown hits all use.
    ///
    /// Consumables' good statuses mirror these: kindled (and a static
    /// charge, for as many hits as it has) adds `power` to
    /// every hit the attacker lands (like exposed, not to a 0-0 attack),
    /// and ironclad takes `power` off every hit the defender takes, last
    /// (never below 1, and only for a hit dealing 1 or more, like weakened).
    pub fn damage_after_statuses(&self, att: usize, def: usize, atk: &Attack, dmg: i32) -> i32 {
        let weak = self.status_power(&self.actors[att], StatusKind::Weakened);
        let dmg = if weak > 0 && dmg >= 1 { (dmg - weak).max(1) } else { dmg };
        if atk.damage.1 <= 0 {
            return dmg;
        }
        let dmg = dmg
            + self.status_power(&self.actors[def], StatusKind::Exposed)
            + self.status_power(&self.actors[att], StatusKind::Kindled)
            + self.actors[att].status.power(StatusKind::StaticCharge)
            + super::hex_and_swell::swell_damage_bonus(&self.actors[att].body) // creature batch 3 humanoids: swell
            + self.choir_damage(&self.actors[att]);
        let iron = self.status_power(&self.actors[def], StatusKind::Ironclad);
        if iron > 0 && dmg >= 1 {
            (dmg - iron).max(1)
        } else {
            dmg
        }
    }

    /// Percent chance the actor panics this turn: its timed fright, or an
    /// aura's (at most `MAX_AURA_FEAR`).
    fn panic_chance(&self, who: &Actor) -> i32 {
        let aura = self.aura_power(who, StatusKind::Frightened);
        who.status.power(StatusKind::Frightened).max(aura.min(MAX_AURA_FEAR))
    }

    /// Hook at the start of an actor's turn: a frightened actor may spend
    /// it stepping one tile away from the nearest hostile it can see (GUESS:
    /// that one stands in for whoever frightened it), or cowering if no
    /// step gets further. Logged. True if the turn went this way; the
    /// caller still spends the turn's energy. The player's step is an
    /// ordinary move (mulch, "Here:" notes).
    pub(super) fn take_frightened_turn(&mut self, idx: usize) -> bool {
        let chance = self.panic_chance(&self.actors[idx]);
        if chance <= 0 {
            return false;
        }
        let me = self.actors[idx].pos;
        let threat = self
            .hostiles_of(idx)
            .into_iter()
            .filter(|h| self.sees(idx, self.actors[*h].pos))
            .min_by_key(|h| distance(self.actors[*h].pos, me));
        let Some(threat) = threat else { return false };
        if !self.rng.percent(chance) {
            return false;
        }
        let from = self.actors[threat].pos;
        // Furthest from the threat as the king walks, then as the crow
        // flies; it must end up further than it stands. GUESS.
        let far = |p: (i32, i32)| (distance(p, from), (p.0 - from.0).pow(2) + (p.1 - from.1).pow(2));
        let step = self.free_steps(idx).filter(|p| far(*p) > far(me)).max_by_key(|p| far(*p));
        let player = self.actors[idx].is_player();
        let them = self.object(threat);
        let line = match (step, player) {
            (Some(_), true) => format!("You panic and back away from {them}."),
            (Some(_), false) => format!("The {} panics and backs away from {them}.", self.actors[idx].name()),
            (None, true) => {
                format!("You panic, but there is nowhere to back away from {them}: you cower and lose a turn.")
            }
            (None, false) => format!("The {} cowers before {them}.", self.actors[idx].name()),
        };
        if !self.unseen(idx) {
            self.message(line);
        }
        if let Some(p) = step {
            if player {
                let _ = self.player_action_cost(Action::Move(p.0 - me.0, p.1 - me.1));
                self.update_fov();
            } else {
                self.actors[idx].pos = p;
            }
        }
        true
    }

    /// Hook in the scheduler, once the player is up and not stunned: a
    /// frightened player may panic, and the turn passes by itself. Returns
    /// true if it did.
    pub(super) fn player_panics(&mut self) -> bool {
        if self.state != RunState::Playing || self.actors[0].energy < ACT_THRESHOLD {
            return false;
        }
        let before = self.actors[0].pos;
        self.acting = Some(PLAYER_ID);
        if !self.take_frightened_turn(0) {
            self.acting = None;
            return false;
        }
        self.track_motion(0, before);
        self.strike_leavers(PLAYER_ID, before);
        self.pass_player_turn();
        true
    }

    /// Burning at the end of the actor's turn: if it stood still this turn
    /// (no step and no attack or shot: a wait, a rest or a lost turn,
    /// review 3) the flames go out (logged, no damage, GUESS); else `power`
    /// damage to a random part, armour no help, like poison. Burning put on
    /// during this very turn (`Status::fresh`) neither burns nor goes out
    /// yet. A burning aura can't be put out: it burns while near, still or
    /// not.
    fn burn_for_a_turn(&mut self, idx: usize) {
        let a = &self.actors[idx];
        let mut timed = a.status.get(StatusKind::Burning).filter(|s| !s.fresh).map(|s| (s.power, s.source));
        // The strongest burning aura on it, with the species giving it.
        // Through `auras`, like every other aura check, so an aura on a
        // part doused by fire does not burn (consistency audit, finding 45).
        // Scaled by the victim's fire affinity, like any aura.
        let aura = self
            .auras(a)
            .filter(|(_, _, i)| i.kind == StatusKind::Burning)
            .map(|(o, _, i)| (aura_scaled(a, i), o.name()))
            .filter(|(p, _)| *p > 0)
            .max_by_key(|(p, _)| *p);
        if timed.is_none() && aura.is_none() {
            return;
        }
        // (Not on embers, or waiting there would be the safe choice.)
        if timed.is_some() && a.reactive.still && !a.fought_last_turn() && !self.on_embers(idx) {
            self.actors[idx].status.remove(StatusKind::Burning);
            timed = None;
            if !self.unseen(idx) {
                let a = &self.actors[idx];
                let line = if a.is_player() {
                    "You stand still and put out the flames.".to_string()
                } else {
                    format!("The {} stands still and puts out the flames.", a.name())
                };
                self.message(line);
            }
        }
        let Some((power, source)) = timed.into_iter().chain(aura).max_by_key(|(p, _)| *p) else { return };
        let a = &self.actors[idx];
        if power <= 0 || a.body.parts.is_empty() {
            return;
        }
        let n = a.body.parts.len() as i32;
        let roll = self.rng.range(0, n - 1) as usize;
        let target = self.actors[idx].body.parts[roll].id;
        let quiet = source != "you" && self.unseen(idx);
        self.rules.rl3.blow = Some(Element::Fire); // creature batch 3: burning is a fire blow
        self.wear_down(idx, target, power, source, "Flames lick at", quiet);
        self.rules.rl3.blow = None;
    }
}

impl Game {
    /// Bring `Part::numbed` in line with the Numbed status of the actor at
    /// `idx`, if there is one there. The status ends when its part is gone.
    /// Called wherever the status or the body may have changed.
    pub(crate) fn sync_numbed_part(&mut self, idx: usize) {
        let Some(a) = self.actors.get_mut(idx) else { return };
        let numb = a.status.get(StatusKind::Numbed).and_then(|s| s.part).filter(|p| a.body.part(*p).is_some());
        if numb.is_none() {
            a.status.remove(StatusKind::Numbed);
        }
        for p in a.body.parts.iter_mut() {
            p.numbed = Some(p.id) == numb;
        }
    }

    /// Hook at the end of `strike_with`, after a landed hit by actor `att`
    /// on `def`, which stood at `at`: a Static charge spends one hit and
    /// jumps to one random other enemy of the attacker next to the target,
    /// if there is one. The jump is lightning damage to a random part
    /// (weighted by size), armour no help; it numbs nothing and doesn't
    /// jump on. GUESS.
    pub(super) fn spend_static_charge(&mut self, att: u32, def: u32, at: (i32, i32)) {
        let Some(a) = self.index_of(att) else { return };
        let status = &mut self.actors[a].status;
        let Some(s) = status.list.iter_mut().find(|s| s.kind == StatusKind::StaticCharge) else { return };
        s.uses = s.uses.saturating_sub(1);
        if s.uses == 0 {
            status.remove(StatusKind::StaticCharge);
            if !self.unseen(a) {
                let line = if a == 0 {
                    "Your static charge is spent.".to_string()
                } else {
                    format!("The {}'s static charge is spent.", self.actors[a].name())
                };
                self.message(line);
            }
        }
        if self.state != RunState::Playing {
            return;
        }
        let near: Vec<usize> = self
            .hostiles_of(a)
            .into_iter()
            .filter(|i| {
                let o = &self.actors[*i];
                o.id != def && o.id != att && !o.swallowed() && distance(o.pos, at) == 1 && !self.is_hidden(o)
            })
            .collect();
        if near.is_empty() {
            return;
        }
        let v = near[self.rng.index(near.len())];
        let Some(target) = self.random_part_by_size(v) else { return };
        let victim = self.actors[v].id;
        let source = if a == 0 { "you" } else { self.actors[a].name() };
        self.provoke(victim, att, true);
        let quiet = a != 0 && self.unseen(v);
        let e = Some(Element::Lightning);
        self.harm_part(v, target, e, STATIC_JUMP_DAMAGE, source, "Lightning jumps to", quiet);
    }

    /// Damage from something that is no blow (a jumping charge, a falling
    /// star) to one part, after the body's affinity for its element: at a
    /// multiplier of 0 or below it mends instead. Wakes a sleeper. Logged as
    /// "`what` your arm (2)." unless `quiet`.
    #[allow(clippy::too_many_arguments)] // as `wear_down`, which it feeds
    pub(super) fn harm_part(
        &mut self,
        idx: usize,
        target: PartId,
        element: Option<Element>,
        dmg: i32,
        source: &'static str,
        what: &str,
        quiet: bool,
    ) {
        let dmg = self.conqueror_damage(None, idx, target, dmg);
        let hit = self.elem_hit_damage(idx, element, dmg);
        let (dmg, mends) = self.at_least(hit);
        if let (Some(e), Some(mends)) = (element, mends) {
            let whose = format!("{} {}", self.owner(idx), self.actors[idx].body.part(target).map_or("", |p| p.name()));
            let line = self.elem_mend(idx, target, e, mends, &whose);
            if !quiet {
                self.message(line);
            }
        } else if dmg > 0 {
            if !quiet {
                self.wake_sleeper(idx);
            } else {
                self.actors[idx].status.remove(StatusKind::Sleep);
            }
            self.rules.rl3.blow = element; // creature batch 3: rise again
            self.wear_down(idx, target, dmg, source, what, quiet);
            self.rules.rl3.blow = None;
        }
    }

    /// Element `e` touched the actor at `idx`: remove its statuses whose
    /// element `e` beats (Water clears Burning, Fire clears Bleeding, Metal
    /// clears Rotting, Wood clears Muddy, Earth clears Freezing; an
    /// elemental poison goes the same way). Logged unless out of sight.
    pub(crate) fn clear_statuses_beaten_by(&mut self, idx: usize, e: Element) {
        let Some(beaten) = e.beats() else { return };
        let Some(a) = self.actors.get(idx) else { return };
        let poison = a.status.poison_element;
        let gone: Vec<StatusKind> = a
            .status
            .list
            .iter()
            .map(|s| s.kind)
            .filter(|k| k.element().or(if *k == StatusKind::Poison { poison } else { None }) == Some(beaten))
            .collect();
        for kind in gone {
            self.actors[idx].status.remove(kind);
            if self.unseen(idx) {
                continue;
            }
            let a = &self.actors[idx];
            let line = if a.is_player() {
                format!("The {} clears it: you are no longer {}.", e.name(), kind.adjective())
            } else {
                format!("The {} clears it: the {} is no longer {}.", e.name(), a.name(), kind.adjective())
            };
            self.message(line);
        }
    }

    /// The extra damage a hit on `part` of the actor at `idx` takes from
    /// Rotting: its power if `part` is the rotting part, else 0. Added with
    /// Exposed in `resolve_strike`.
    // Called from game.rs (resolve_strike, mulch heals) once merged.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn rot_damage_bonus(&self, idx: usize, part: PartId) -> i32 {
        self.actors[idx].status.get(StatusKind::Rotting).filter(|s| s.part == Some(part)).map_or(0, |s| s.power)
    }

    /// True when `part` of the actor at `idx` is rotting, so mulch can't
    /// heal it (handoff section 5). The mulch heals (`Action::HealPart`,
    /// `Action::HealAll`, tier 3 `t3_heal`) check this.
    pub(crate) fn rot_blocks_mulch(&self, idx: usize, part: PartId) -> bool {
        self.actors[idx].status.get(StatusKind::Rotting).is_some_and(|s| s.part == Some(part))
    }

    /// The player's hurt parts that `Action::HealAll` heals: every damaged
    /// part but a rotting one (`rot_blocks_mulch`).
    pub fn heal_all_parts(&self) -> Vec<PartId> {
        self.player().body.damaged_parts().into_iter().filter(|p| !self.rot_blocks_mulch(0, *p)).collect()
    }

    /// Mulch `Action::HealAll` costs right now: the heal costs of
    /// `heal_all_parts` (rotting parts left out), for the body screen.
    pub fn heal_all_cost_now(&self) -> u32 {
        let body = &self.player().body;
        self.heal_all_parts().iter().filter_map(|p| body.part(*p)).map(Part::heal_cost).sum()
    }
}

#[cfg(test)]
mod tests;
