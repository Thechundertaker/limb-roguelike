//! Consumables in play (handoff/consumables-build-handoff.md): using,
//! throwing, learning, spawning and dropping potions and organs. Data,
//! looks and traits: `crate::consumables`.

use super::status_fx::capitalised;
use super::*;
use crate::body::PartDef;
use crate::consumables::{self as cons, Consumable, Item, OrganTrait, PotionKind};
use crate::element::Element;
use crate::status::{Inflict, StatusKind, STATIC_POWER, STATIC_TURNS};

/// Drinking a potion or applying an organ takes one turn.
pub const USE_COST: i32 = TURN;

impl Game {
    /// Consumables on a tile, in the order `ConsumableSource::Floor`
    /// indexes them.
    pub fn consumables_at(&self, pos: (i32, i32)) -> Vec<&Consumable> {
        self.floor_consumables.iter().filter(|(p, _)| *p == pos).map(|(_, c)| c).collect()
    }

    /// The consumable a source points at, without taking it.
    pub fn peek_consumable(&self, source: ConsumableSource) -> Option<&Consumable> {
        match source {
            ConsumableSource::Inventory(i) => self.consumables.get(i),
            ConsumableSource::Floor(i) => self.consumables_at(self.player().pos).into_iter().nth(i),
        }
    }

    /// Take ONE consumable from a stack (the rest of the stack stays).
    pub(super) fn take_one_consumable(&mut self, source: ConsumableSource) -> Result<Consumable, String> {
        let slot = match source {
            ConsumableSource::Inventory(i) => self.consumables.get_mut(i).ok_or("You don't have that.")?,
            ConsumableSource::Floor(i) => {
                let idx = nth_at(&self.floor_consumables, self.player().pos, i).ok_or("That isn't here.")?;
                &mut self.floor_consumables[idx].1
            }
        };
        let one = Consumable { count: 1, ..*slot };
        slot.count -= 1;
        self.consumables.retain(|c| c.count > 0);
        self.floor_consumables.retain(|(_, c)| c.count > 0);
        Ok(one)
    }

    /// Put a consumable stack into the pack: first topping up carried
    /// stacks of the same kind, then the rest into a free carry slot.
    /// Returns what didn't fit (a partial fit keeps what did).
    pub(super) fn stash_consumable(&mut self, mut c: Consumable) -> Result<(), Consumable> {
        for stack in self.consumables.iter_mut() {
            if c.count == 0 {
                break;
            }
            stack.top_up(&mut c);
        }
        if c.count == 0 {
            return Ok(());
        }
        if self.carried() < self.capacity() && self.player().body.can_carry() {
            self.consumables.push(c);
            return Ok(());
        }
        Err(c)
    }

    /// Put a consumable on a tile: topping up stacks of the same kind
    /// there, the rest as a new stack.
    pub(crate) fn drop_consumable_at(&mut self, pos: (i32, i32), mut c: Consumable) {
        for (_, stack) in self.floor_consumables.iter_mut().filter(|(p, _)| *p == pos) {
            if c.count == 0 {
                return;
            }
            stack.top_up(&mut c);
        }
        if c.count > 0 {
            self.floor_consumables.push((pos, c));
        }
    }

    /// `Action::Use`: drink a potion, or apply an organ to the player's
    /// part `part` (organs need one). From the pack or straight off the
    /// floor, no hands needed; the action costs `USE_COST`.
    pub(super) fn use_consumable(&mut self, source: ConsumableSource, part: Option<PartId>) -> Result<(), String> {
        let c = *self.peek_consumable(source).ok_or("That isn't here.")?;
        match c.item {
            Item::Potion(_) => {
                let one = self.take_one_consumable(source)?;
                let name = self.lore.name(&one);
                self.message(format!("You drink the {name}."));
                self.cue_own(Sound::Handling(Handling::Drink));
                self.drink(0, one);
                Ok(())
            }
            Item::Organ { .. } => {
                let part = part.ok_or("Choose a part to use it on.")?;
                if self.player().body.part(part).is_none() {
                    return Err("You don't have that part.".to_string());
                }
                let one = self.take_one_consumable(source)?;
                self.apply_organ(part, one)
            }
        }
    }

    /// Drink one potion: its effect on the actor at `idx` (the player
    /// learns the kind). An organ does nothing here.
    pub(crate) fn drink(&mut self, idx: usize, c: Consumable) {
        let Item::Potion(kind) = c.item else { return };
        let one = Consumable { count: 1, ..c };
        let was = self.lore.name(&one);
        if idx != 0 && !self.unseen(idx) {
            let line = format!("{} drinks {}.", self.subject(idx), super::floors::with_article(&was));
            self.message(line);
            self.cue_at(idx, Sound::Handling(Handling::Drink));
        }
        let source = if idx == 0 { "you" } else { self.actors[idx].name() };
        self.potion_effect(idx, kind, c.potency, source, &format!("the {was}"));
        if idx == 0 {
            self.learn_potion(kind, &was);
        }
    }

    /// A thrown potion shatters at `at` (on a hit or where it lands):
    /// its effect on whoever is there (gas: everyone within
    /// `GAS_RADIUS`), with no chance roll; mulch splashes onto the tile
    /// instead. The player learns the kind if they see it affect
    /// something: a creature in view (or themselves) in its reach, or a
    /// mulch splash on a tile in view. A thrown organ just lands there.
    /// `thrower` is an actor index.
    pub(crate) fn shatter(&mut self, thrower: usize, at: (i32, i32), c: Consumable) {
        let one = Consumable { count: 1, ..c };
        let Item::Potion(kind) = c.item else {
            self.drop_consumable_at(at, one);
            return;
        };
        let was = self.lore.name(&one);
        let tile_seen = self.player_sees(at);
        if tile_seen {
            self.message(format!("The {was} shatters."));
            self.cue_shatter(at);
        }
        let source = match self.actors.get(thrower) {
            Some(a) if a.is_player() => "you",
            Some(a) => a.name(),
            None => "a potion",
        };
        let cause = format!("the {was}");
        let mut seen = false;
        if kind == PotionKind::Mulch {
            self.add_mulch(at, cons::MULCH_POTION * c.potency.max(0) as u32);
            if tile_seen {
                self.message("Mulch splashes across the floor.".to_string());
                seen = true;
            }
        } else {
            let reach = if kind.gas() { cons::GAS_RADIUS } else { 0 };
            let hit: Vec<u32> =
                self.actors.iter().filter(|a| !a.swallowed() && distance(a.pos, at) <= reach).map(|a| a.id).collect();
            for id in hit {
                let Some(v) = self.index_of(id) else { continue };
                if self.state != RunState::Playing {
                    break;
                }
                seen |= !self.unseen(v);
                let by = self.actors.get(thrower).filter(|_| !kind.good());
                if let Some(room) = by.and_then(|by| self.calm_room(by, &self.actors[v])) {
                    self.turn_room(room);
                }
                self.potion_effect(v, kind, c.potency, source, &cause);
            }
        }
        if seen {
            self.learn_potion(kind, &was);
        }
    }

    /// The player learns a potion kind; logs "The murky green potion was
    /// a mending potion." the first time. `was` is the name it had.
    fn learn_potion(&mut self, kind: PotionKind, was: &str) {
        if self.lore.learn_potion(kind) {
            let name = kind.name();
            self.message(format!("The {was} was {}.", super::floors::with_article(&name)));
        }
    }

    /// Log a line about the actor at `idx`, if the player can see it.
    fn say_about(&mut self, idx: usize, line: String) {
        if !self.unseen(idx) {
            self.message(line);
        }
    }

    /// "Your arm" or "The wolf's arm".
    fn whose_part(&self, idx: usize, part: PartId) -> String {
        let name = self.actors[idx].body.part(part).map_or("", |p| p.name());
        capitalised(&format!("{} {name}", self.owner(idx)))
    }

    /// What a potion of `kind` at potency `p` does to the actor at `idx`,
    /// drunk or shattered on it. `source` is who it came from (named as
    /// the killer), `cause` the potion ("the murky green potion").
    fn potion_effect(&mut self, idx: usize, kind: PotionKind, p: i32, source: &'static str, cause: &str) {
        use PotionKind::*;
        let turns = cons::POTION_TURNS;
        match kind {
            Mending => self.mend_parts(idx, p),
            Mulch => {
                // A creature keeps it with the mulch it gathered (dropped
                // when it dies).
                let n = cons::MULCH_POTION * p.max(0) as u32;
                if idx == 0 {
                    self.mulch += n;
                    self.message(format!("You gain {n} mulch."));
                } else {
                    self.actors[idx].mind.mulch += n;
                }
            }
            Binding => self.shift_acceptance(idx, cons::BINDING_ACCEPTANCE * p as f32),
            Rejection => self.shift_acceptance(idx, -cons::REJECTION_ACCEPTANCE),
            Regrowth => {
                // One at a time: a second while one is pending is wasted.
                let b2 = &mut self.actors[idx].rules.b2;
                if b2.regrowth.is_some() {
                    let line = if idx == 0 {
                        "You already feel a limb ready to grow back: nothing more happens.".to_string()
                    } else {
                        format!(
                            "The {} is already ready to regrow a limb: nothing more happens.",
                            self.actors[idx].name()
                        )
                    };
                    self.say_about(idx, line);
                    return;
                }
                b2.regrowth = Some(natural_rules::Regrowth::Waiting);
                let line = if idx == 0 {
                    "You feel that a lost limb would grow back.".to_string()
                } else {
                    format!("The {} looks ready to regrow a lost limb.", self.actors[idx].name())
                };
                self.say_about(idx, line);
            }
            Clarity => {
                let gone: Vec<StatusKind> =
                    self.actors[idx].status.list.iter().filter(|s| s.kind.harmful()).map(|s| s.kind).collect();
                for k in &gone {
                    self.actors[idx].status.remove(*k);
                }
                self.sync_numbed_part(idx);
                let what = if gone.is_empty() {
                    "nothing to clear".to_string()
                } else {
                    format!("no longer {}", gone.iter().map(|k| k.adjective()).collect::<Vec<_>>().join(", "))
                };
                let line = format!("{} clear{} ({what}).", self.subject(idx), if idx == 0 { "" } else { "s" });
                self.say_about(idx, line);
            }
            Budding => self.bud_part(idx),
            Tonic(e) => {
                // Scaled by the holder's affinity for the tonic's element
                // as its bad status is (`scale_by_affinity`).
                let i = match e {
                    Element::Lightning => Inflict::new(StatusKind::StaticCharge, STATIC_POWER * p, STATIC_TURNS),
                    _ => Inflict::new(StatusKind::good_of(e), p, turns),
                };
                self.inflict(idx, i, source, cause, None);
            }
            Rot => self.rot_parts(idx, source),
            Venom => {
                self.inflict(idx, Inflict::new(StatusKind::Poison, p, turns), source, cause, None);
            }
            ElemPoison(e) => {
                self.inflict(idx, Inflict::new(StatusKind::Poison, p, turns).with_element(e), source, cause, None);
            }
            Curse(e) => {
                // Numbed has no power: potency does nothing for it.
                let power = if e == Element::Lightning { 0 } else { p };
                self.inflict(
                    idx,
                    Inflict::new(StatusKind::bad_of(e), power, cons::curse_turns(e)),
                    source,
                    cause,
                    None,
                );
            }
            Ink => {
                self.inflict(idx, Inflict::new(StatusKind::Blinded, p, turns), source, cause, None);
            }
            Fear => {
                self.inflict(
                    idx,
                    Inflict::new(StatusKind::Frightened, (cons::FEAR_POWER * p).min(100), turns),
                    source,
                    cause,
                    None,
                );
            }
            Sleep => {
                self.inflict(idx, Inflict::new(StatusKind::Sleep, 0, turns), source, cause, None);
            }
            // Item generation: Clarity doesn't lift curses, this does.
            Blessed => self.bless_gear(idx),
        }
    }

    /// Mending: the `p` most hurt parts (ties: the biggest) heal to full.
    pub(super) fn mend_parts(&mut self, idx: usize, p: i32) {
        let mut hurt: Vec<(PartId, i32, i32)> = self.actors[idx]
            .body
            .parts
            .iter()
            .filter(|q| q.hp < q.max_hp())
            .map(|q| (q.id, q.max_hp() - q.hp, q.max_hp()))
            .collect();
        hurt.sort_by_key(|(_, missing, max)| (-missing, -max));
        let mut names = Vec::new();
        for (id, _, _) in hurt.into_iter().take(p.max(0) as usize) {
            let Some(q) = self.actors[idx].body.part_mut(id) else { continue };
            q.hp = q.max_hp();
            names.push(q.name());
        }
        let line = if names.is_empty() {
            format!("{} {} already whole.", self.subject(idx), if idx == 0 { "are" } else { "is" })
        } else {
            format!("{} heal{} to full: {}.", self.subject(idx), if idx == 0 { "" } else { "s" }, names.join(", "))
        };
        self.say_about(idx, line);
    }

    /// Binding (`gain` > 0) or rejection (< 0): every part's acceptance
    /// moves by `gain`, kept within 0 to 100%. Gains go through the usual
    /// meter (max HP rises, 50% grows the acceptance slot); a loss takes
    /// the acceptance HP bonus with it.
    fn shift_acceptance(&mut self, idx: usize, gain: f32) {
        let ids: Vec<PartId> = self.actors[idx].body.parts.iter().map(|q| q.id).collect();
        let had: Vec<PartId> = self.actors[idx].body.parts.iter().filter(|q| q.accepted_slot).map(|q| q.id).collect();
        for id in ids {
            if gain >= 0.0 {
                self.actors[idx].body.add_acceptance(id, gain);
            } else if let Some(q) = self.actors[idx].body.part_mut(id) {
                q.acceptance = (q.acceptance + gain).clamp(0.0, 1.0);
                q.hp = q.hp.min(q.max_hp());
            }
        }
        let pct = (gain * 100.0).round() as i32;
        let line = if idx == 0 {
            format!("Your body {} your parts ({pct:+}% acceptance).", if gain >= 0.0 { "binds to" } else { "rejects" })
        } else {
            format!(
                "The {}'s body {} its parts ({pct:+}% acceptance).",
                self.actors[idx].name(),
                if gain >= 0.0 { "binds to" } else { "rejects" }
            )
        };
        self.say_about(idx, line);
        if idx == 0 {
            let grew: Vec<&'static str> = self.actors[0]
                .body
                .parts
                .iter()
                .filter(|q| q.accepted_slot && !had.contains(&q.id))
                .map(|q| q.name())
                .collect();
            for name in grew {
                self.message(format!("Your {name} is half accepted: it grows an extra slot."));
                self.cue_own(Sound::Change(Change::HalfAccepted));
            }
        }
    }

    /// Budding: one free empty slot of a random kind on a random part that
    /// can grow slots: every (part, slot kind) pair in random order until
    /// one takes. Free: not a bought slot, so it doesn't raise the price of
    /// bought slots.
    fn bud_part(&mut self, idx: usize) {
        let mut pairs: Vec<(PartId, Category)> = self.actors[idx]
            .body
            .parts
            .iter()
            .filter(|q| !q.never_drops())
            .flat_map(|q| body::BUYABLE_SLOTS.iter().map(move |k| (q.id, *k)))
            .collect();
        // Shuffle (Fisher-Yates).
        for i in (1..pairs.len()).rev() {
            let j = self.rng.index(i + 1);
            pairs.swap(i, j);
        }
        let grown = pairs.into_iter().find(|(part, kind)| self.actors[idx].body.bud_slot(*part, *kind).is_ok());
        if grown.is_some() && idx == 0 {
            self.cue_own(Sound::Change(Change::Grow));
        }
        let line = match grown {
            Some((part, kind)) => format!("{} buds a new {} slot.", self.whose_part(idx, part), kind.name()),
            None => format!(
                "{} {} for a moment, but nothing buds.",
                self.subject(idx),
                if idx == 0 { "tingle" } else { "tingles" }
            ),
        };
        self.say_about(idx, line);
    }

    /// Rot: the most hurt limb, appendage or extra (ties: the biggest)
    /// drops off whole, to be grafted again. GUESS: heads and torsos are
    /// spared, so a potion can't behead.
    fn rot_parts(&mut self, idx: usize, source: &'static str) {
        let pick = self.actors[idx]
            .body
            .parts
            .iter()
            .filter(|q| {
                matches!(q.category(), Category::Limb | Category::Appendage | Category::Extra) && !q.left_alone()
            })
            .max_by_key(|q| (q.max_hp() - q.hp, q.max_hp()))
            .map(|q| q.id);
        let Some(part) = pick else {
            let line =
                format!("{} shudder{}, but nothing rots off.", self.subject(idx), if idx == 0 { "" } else { "s" });
            self.say_about(idx, line);
            return;
        };
        let line = format!("{} rots loose!", self.whose_part(idx, part));
        self.say_about(idx, line);
        let was = self.mute;
        self.mute = was || self.unseen(idx);
        self.cut(idx, part, source, Cut::Sever);
        self.mute = was;
    }

    /// Apply one organ to part `part` of the player: its kind's trait
    /// (handoff section 7) changes the part for good, and the kind is
    /// learned (even when nothing changed). An organ of a species with a
    /// mind tier 3 body also reveals one unknown potion kind.
    pub(crate) fn apply_organ(&mut self, part: PartId, c: Consumable) -> Result<(), String> {
        let Item::Organ { kind, species, extra, element } = c.item else {
            return Err("That isn't an organ.".to_string());
        };
        let pname = self.player().body.part(part).ok_or("You don't have that part.")?.name();
        let organ = self.lore.name(&Consumable { count: 1, ..c });
        self.message(format!("You use the {organ} on your {pname}."));
        self.cue_own(Sound::Handling(Handling::Eat));
        let t = self.lore.organ_trait(kind);
        let src = species.body(&mut IdGen::default());
        let line = self.grant_organ_trait(part, t, species, &src, extra.map(|e| e.0), element, c.potency);
        self.message(line.unwrap_or_else(|| "Nothing changes.".to_string()));
        if self.lore.learn_organ(kind) {
            let text = cons::trait_text(t, species, c.potency);
            self.message(format!("You learn what {} organs do: {text}", kind.name()));
        }
        if src.intelligence_tier() >= 3 {
            let unknown = self.lore.unknown_potions();
            if !unknown.is_empty() {
                let k = unknown[self.rng.index(unknown.len())];
                let look = self.lore.look(k).name();
                self.lore.learn_potion(k);
                let name = k.name();
                self.message(format!(
                    "The {}'s memories come with it: the {look} potion is {}.",
                    species.name(),
                    super::floors::with_article(&name)
                ));
            }
        }
        Ok(())
    }

    /// One organ trait on the player's part `part`, from a `species` whose
    /// fresh body is `src`, at potency `p`. `extra`: the strongest extra
    /// recorded on an organ from a kill (else `src`'s); `element`: the
    /// strongest element recorded on the organ. The log line, or None if
    /// nothing changed.
    #[allow(clippy::too_many_arguments)]
    fn grant_organ_trait(
        &mut self,
        part: PartId,
        t: OrganTrait,
        species: Species,
        src: &Body,
        extra: Option<&'static PartDef>,
        element: Option<Element>,
        p: i32,
    ) -> Option<String> {
        let tier = species.tier() as i32;
        let had: Vec<PartId> = self.actors[0].body.parts.iter().filter(|q| q.accepted_slot).map(|q| q.id).collect();
        let q = self.actors[0].body.part_mut(part)?;
        let pname = q.name();
        let line = match t {
            OrganTrait::Affinity => {
                let e = element?;
                let to = if q.def.element == Some(e) { None } else { Some(e) };
                let old = q.def;
                q.def = body::organ_variant(old, to, old.size);
                q.organ.value_def.get_or_insert(old);
                match to {
                    Some(_) => format!("Your {pname} gains {} affinity.", e.name()),
                    None => format!("Your {pname} loses its {} affinity: it is neutral now.", e.name()),
                }
            }
            OrganTrait::Size => {
                let want = src.size_class();
                let old = q.def;
                if old.size == want {
                    return None;
                }
                let size = old.size + (want - old.size).signum();
                q.def = body::organ_variant(old, old.element, size);
                q.organ.value_def.get_or_insert(old);
                q.hp = q.hp.min(q.max_hp());
                let how = if size > old.size { "grows" } else { "shrinks" };
                format!("Your {pname} {how} (size {} to {size}).", old.size)
            }
            OrganTrait::StrongestExtra => {
                let best = extra.or_else(|| cons::strongest_extra(&src.parts))?;
                let has = std::ptr::eq(q.def, best)
                    || q.def.name == best.name
                    || q.organ.extras.iter().any(|x| x.name == best.name);
                if has {
                    return None;
                }
                q.organ.extras.push(best);
                format!("Your {pname} gains the {}: {}.", best.name, best.upside_text())
            }
            OrganTrait::Toughness => {
                let add = tier * cons::TOUGHNESS_PER_TIER * p;
                if add <= 0 {
                    return None;
                }
                let before = q.max_hp();
                q.organ.hp += add;
                q.hp += q.max_hp() - before;
                format!("Your {pname} toughens (+{} max HP).", q.max_hp() - before)
            }
            OrganTrait::Kinship => {
                if q.acceptance >= 1.0 || q.category() == Category::Extra {
                    return None;
                }
                let gain = tier as f32 * cons::KINSHIP_PER_TIER * p as f32;
                let before = q.acceptance;
                self.actors[0].body.add_acceptance(part, gain);
                let now = self.actors[0].body.part(part).map_or(before, |q| q.acceptance);
                let mut line = format!(
                    "Your {pname} takes better (+{}% acceptance, now {}%).",
                    ((now - before) * 100.0).round() as i32,
                    (now * 100.0).round() as i32
                );
                if self.actors[0].body.part(part).is_some_and(|q| q.accepted_slot) && !had.contains(&part) {
                    line += &format!(" Your {pname} is half accepted: it grows an extra slot.");
                    self.cue_own(Sound::Change(Change::HalfAccepted));
                }
                line
            }
            OrganTrait::Hide => {
                if q.organ.armour >= cons::HIDE_MAX {
                    return None;
                }
                q.organ.armour += 1;
                format!("Your {pname} grows a tougher hide (+1 armour).")
            }
        };
        Some(line)
    }
}
