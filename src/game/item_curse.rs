//! Identification, curses, the Cut off action and the Blessed potion
//! (handoff/item-generation-build-handoff.md, Chig 9 and 25).
//!
//! - Identification: an item's affixes (and curse) show once the player
//!   has worn or held it. Every player path that puts gear on the body
//!   (equip, graft a part wearing armour, swaps, the starting helmet) ends
//!   in `settle_player`, which calls `learn_equipped`.
//! - Curses: a cursed item on the player's body can't leave it by any
//!   player action (`curse_refusal` guards them all). It comes off only when
//!   the part holding or wearing it is severed or destroyed (it drops
//!   still cursed, GUESS), or when a Blessed potion lifts the curse.
//!   Creatures never shed a cursed item (`weapons_to_shed`, `would_throw`,
//!   tier 3 swaps check `Gear::roll.cursed`).
//! - Cut off: the player destroys one of their own parts, as if it were
//!   destroyed in combat.
//!
//! Every place that walks the gear on a body goes through `body_gear` /
//! `body_gear_mut`, so a later armour slot (a ring under a gauntlet) only
//! needs adding there.

use super::*;

/// Cutting off one of your own parts takes 1 turn (GUESS, handoff
/// "Self-amputation").
pub const CUT_OFF_COST: i32 = TURN;

/// Every piece of gear on a body that counts as equipped: held gear and
/// worn armour (loaded ammo is plain and never cursed).
pub(crate) fn body_gear(body: &Body) -> Vec<&Gear> {
    let mut out: Vec<&Gear> = body.grips.iter().map(|g| &g.gear).collect();
    out.extend(body.parts.iter().flat_map(|p| p.armour.iter().chain(p.ring.iter())));
    out
}

/// `body_gear`, mutable.
pub(crate) fn body_gear_mut(body: &mut Body) -> Vec<&mut Gear> {
    let mut out: Vec<&mut Gear> = body.grips.iter_mut().map(|g| &mut g.gear).collect();
    for p in body.parts.iter_mut() {
        out.extend(p.armour.as_mut());
        out.extend(p.ring.as_mut());
    }
    out
}

/// Take the cursed armour and ring off a part.
fn take_cursed(p: &mut Part) -> Vec<Gear> {
    let mut out = Vec::new();
    for slot in [&mut p.armour, &mut p.ring] {
        if slot.as_ref().is_some_and(|a| a.roll.cursed) {
            out.extend(slot.take());
        }
    }
    out
}

/// The cursed gear on a body, by id.
pub(crate) fn cursed_ids(body: &Body) -> Vec<GearId> {
    body_gear(body).into_iter().filter(|g| g.roll.cursed).map(|g| g.id).collect()
}

/// The first cursed item on `before` that `after` (the same body after a
/// change, its grips already checked) no longer has.
fn shed_curse<'a>(before: &'a Body, after: &Body) -> Option<&'a Gear> {
    let kept = cursed_ids(after);
    body_gear(before).into_iter().find(|g| g.roll.cursed && !kept.contains(&g.id))
}

/// "Keen (Clumsy), Serrated (Loud)": an item's affixes with their
/// downsides, for the identification line.
fn affix_list(g: &Gear) -> String {
    g.roll
        .affixes
        .iter()
        .map(|a| {
            let name = a.affix.name(g.def, g.roll.source);
            match a.downside {
                Some(d) => format!("{name} ({})", d.name()),
                None => name,
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn stuck(g: &Gear) -> String {
    format!("The {} is cursed: it won't come off.", g.label())
}

impl Game {
    /// Identify every item on the player's body not known yet (Chig 9),
    /// with a log line naming its affixes, and "It is cursed!" if so.
    pub(crate) fn learn_equipped(&mut self) {
        let mut lines = Vec::new();
        for g in body_gear_mut(&mut self.actors[0].body) {
            if g.roll.known {
                continue;
            }
            let was = g.label();
            g.roll.known = true;
            if g.roll.affixes.is_empty() && !g.roll.cursed {
                continue;
            }
            let mut line = format!("You get to know the {was}: it is the {}", g.label());
            if g.roll.affixes.is_empty() {
                line.push('.');
            } else {
                line.push_str(&format!(" ({}).", affix_list(g)));
            }
            if g.roll.cursed {
                line.push_str(" It is cursed!");
            }
            lines.push(line);
        }
        for l in lines {
            self.message(l);
        }
    }

    /// Whether a player action would take a cursed item off the player's
    /// body (Chig 25), and the refusal if so. Checked before any action.
    pub(crate) fn curse_refusal(&self, action: &Action) -> Option<String> {
        let body = &self.player().body;
        let cursed = |id: GearId| body_gear(body).into_iter().find(|g| g.id == id && g.roll.cursed);
        match *action {
            Action::Unequip { gear } | Action::Drop { thing: Thing::Equipped(gear) } => cursed(gear).map(stuck),
            Action::Shoot { shot: Shot::Throw(Thing::Equipped(gear)), .. } => {
                cursed(gear).map(|g| format!("The {} is cursed: it won't leave your grip.", g.label()))
            }
            Action::Equip { source, on } => {
                let g = self.peek_gear(source)?;
                if g.def.holdable() {
                    // The hands it would take let go of what they hold.
                    let hands = body.hands_for(on, g.size()).ok()?;
                    let held = body
                        .grips
                        .iter()
                        .find(|grip| grip.gear.roll.cursed && grip.hands.iter().any(|h| hands.contains(h)))?;
                    Some(format!("The {} is cursed: your hand won't let go of it.", held.gear.label()))
                } else if g.armour().is_some() {
                    // A ring goes under other armour (`Part::ring`).
                    let p = body.part(on)?;
                    let slot = if g.def.armour.is_some_and(|a| a.ring) { &p.ring } else { &p.armour };
                    let worn = slot.as_ref().filter(|a| a.roll.cursed)?;
                    Some(format!("The {} is cursed: nothing else will go on over it.", worn.label()))
                } else {
                    None
                }
            }
            Action::Replace { part, source } => {
                self.swap_curse_refusal(body.preview_swap(part, self.peek_part(source)?)?)
            }
            Action::Operate(Operation::CarefulGraft { part, source }) => {
                self.swap_curse_refusal(body.preview_careful_swap(part, self.peek_part(source)?)?)
            }
            Action::Detach { part } => {
                let mut after = body.clone();
                after.sever(part);
                self.swap_curse_refusal(after)
            }
            Action::Operate(Operation::TakeOff { part }) => {
                let mut after = body.clone();
                after.take_off_alien(part).ok()?;
                after.check_grips();
                shed_curse(body, &after).map(stuck)
            }
            Action::UpgradePart { part } => {
                let options = body.part(part)?.def.upgrade_options();
                options.into_iter().find_map(|to| self.evolve_curse_refusal(part, to))
            }
            Action::Operate(Operation::GuidedEvolve { part, into }) => {
                self.evolve_curse_refusal(part, body.part(part)?.def.upgrade_option(into)?)
            }
            Action::SetLimbPos { part, pos } => {
                let mut trial = body.clone();
                trial.part_mut(part)?.pos = pos;
                trial.check_grips();
                shed_curse(body, &trial).map(stuck)
            }
            _ => None,
        }
    }

    /// The refusal if the player's body would shed a cursed item by
    /// becoming `after`, with one of its parts swapped or detached.
    fn swap_curse_refusal(&self, mut after: Body) -> Option<String> {
        after.check_grips();
        shed_curse(&self.player().body, &after).map(|g| format!("{} Cut the part off instead.", stuck(g)))
    }

    /// The refusal if evolving `part` into `to` would shed a cursed item.
    fn evolve_curse_refusal(&self, part: PartId, to: &'static body::PartDef) -> Option<String> {
        let body = &self.player().body;
        let mut after = body.clone();
        after.upgrade(part, to).ok()?;
        after.check_grips();
        shed_curse(body, &after).map(|g| format!("{} Reshaping that part could shake it loose.", stuck(g)))
    }

    /// Cursed armour on a part that is about to be destroyed drops to the
    /// floor, still cursed (GUESS), instead of going with the part.
    pub(crate) fn salvage_cursed_armour(&mut self, idx: usize, part: PartId) {
        let pos = self.actors[idx].pos;
        let Some(p) = self.actors[idx].body.part_mut(part) else { return };
        for a in take_cursed(p) {
            self.floor_gear.push((pos, a));
        }
    }

    /// `salvage_cursed_armour` for loose parts destroyed along with a cut (`spent`: a
    /// blunt hit can take two at once): their cursed armour drops to the floor.
    pub(crate) fn salvage_loose_cursed_armour(&mut self, pos: (i32, i32), loose: &mut [Part], spent: &[PartId]) {
        for p in loose.iter_mut().filter(|p| spent.contains(&p.id)) {
            for a in take_cursed(p) {
                self.floor_gear.push((pos, a));
            }
        }
    }

    /// Whether cutting off `part` would leave the player alive (it is
    /// refused for the last head, or a part everything hangs from).
    pub fn can_cut_off(&self, part: PartId) -> Result<(), String> {
        let body = &self.player().body;
        let p = body.part(part).ok_or("That part is gone.")?;
        let name = p.name();
        if p.is_alien() {
            return Err(format!("You can't cut off your {name}: {}.", body::ALIEN_HOLDS));
        }
        let mut trial = body.clone();
        trial.destroy(part);
        if !trial.is_alive() {
            return Err(format!("You can't cut off your {name}: it is your last head."));
        }
        Ok(())
    }

    /// `Action::CutOff`: destroy one of your own parts as if it were
    /// destroyed in combat (Chig 25). What hangs from it drops loose by
    /// the usual rules (GUESS), its armour and anything its hand held
    /// drop to the floor.
    pub(crate) fn cut_off_own_part(&mut self, part: PartId) -> Result<Option<i32>, String> {
        self.can_cut_off(part)?;
        let pos = self.player().pos;
        let name = self.player().body.part(part).map_or("", |p| p.name());
        self.message(format!("You cut off your {name}."));
        if let Some(a) = self.actors[0].body.part_mut(part).and_then(|p| p.armour.take()) {
            self.message(format!("The {} falls to the floor.", a.label()));
            self.floor_gear.push((pos, a));
        }
        self.cut(0, part, halo::OWN_HAND, Cut::Destroy);
        Ok(Some(CUT_OFF_COST))
    }

    /// A Blessed potion (Chig 25), drunk or thrown: every curse on the
    /// gear of the actor at `idx` lifts. The items stay on.
    pub(crate) fn bless_gear(&mut self, idx: usize) {
        let mut freed = Vec::new();
        for g in body_gear_mut(&mut self.actors[idx].body) {
            if g.roll.cursed {
                g.roll.cursed = false;
                freed.push(g.label());
            }
        }
        // A creature's pack, too: it carries those, not wears them.
        for g in self.actors[idx].mind.pack.iter_mut() {
            g.roll.cursed = false;
        }
        let line = match (idx == 0, freed.is_empty()) {
            (true, true) => "You feel blessed, but nothing you wear is cursed.".to_string(),
            (true, false) => format!("A warmth runs through your gear: the curse lifts from the {}.", freed.join(", ")),
            (false, true) => format!("{} glows briefly.", self.subject(idx)),
            (false, false) => format!("{} glows: the curse lifts from its {}.", self.subject(idx), freed.join(", ")),
        };
        if !self.unseen(idx) {
            self.message(line);
        }
    }

    /// Whether the actor at `idx` wears or holds cursed gear (enemies
    /// drink a Blessed potion then).
    pub(crate) fn has_cursed_gear(&self, idx: usize) -> bool {
        !cursed_ids(&self.actors[idx].body).is_empty()
    }
}
