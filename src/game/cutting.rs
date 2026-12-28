//! Parts coming off a body, and what a death leaves behind.

use super::*;
use crate::body::PartDef;

/// What a cut took off a body.
struct Fallen {
    /// Parts that would drop intact.
    intact: Vec<PartId>,
    loose: Vec<Part>,
    /// A seal came off and crumbled.
    crumbled: bool,
    /// Parts out of HP that went with it.
    also_destroyed: usize,
    /// The cut was made at a seal.
    seal_cut: bool,
}

/// What became of the parts that fell off.
#[derive(Default)]
pub(super) struct Rot {
    /// Parts that rolled to rot or drop.
    rolled: usize,
    pub(super) mulched: usize,
    /// Mulch they gave.
    pub(super) amount: u32,
    pub(super) dropped: usize,
}

/// Whether a body dies of this cut.
pub(super) fn would_kill(body: &Body, part: PartId, how: Cut) -> bool {
    let mut after = body.clone();
    match how {
        Cut::Sever => drop(after.sever(part)),
        Cut::Destroy => drop(after.destroy(part)),
    }
    !after.is_alive()
}

impl Game {
    /// Sever a part (a sharp hit's clean cut): it drops intact along with
    /// everything beyond it.
    #[cfg(test)]
    pub(super) fn sever(&mut self, idx: usize, part: PartId, killer: &str) {
        self.cut(idx, part, killer, Cut::Sever);
    }

    /// Take a part off an actor, drop the loose parts and handle death.
    /// `Cut::Sever` (a sharp hit's sever roll) drops the part and
    /// everything beyond it intact. `Cut::Destroy` (0 HP) removes the part
    /// for good. Every other part that falls off, whether beyond a
    /// destroyed part or the rest of a corpse, rolls `mulch_chance` to rot
    /// into mulch (one pile on the tile); the rest drop intact (Chig,
    /// 2026-12-11).
    pub(super) fn cut(&mut self, idx: usize, part: PartId, killer: &str, how: Cut) {
        // Nothing cuts an alien part off (`alien_parts`).
        if how == Cut::Sever && self.actors[idx].body.part(part).is_some_and(Part::is_alien) {
            return;
        }
        let sealed = self.seals();
        let boss_at = self.boss_pos();
        let weak = self.weak_spot_hit(idx, part); // creature batch 3 oddities: weak spot
        self.cut_inner(idx, part, killer, how);
        if let Some(id) = weak {
            self.weak_spot_kill(id, killer);
        }
        self.check_boss_dead(boss_at);
        self.sync_numbed_part(idx);
        self.note_limbs(idx);
        self.refresh_grips(); // creature batch 2 (rulesa): a cut claw or segment lets go
        if sealed > 0 && self.seals() == 0 && self.state == RunState::Playing {
            // The player is always told, even when the last seal went in
            // a fight between creatures out of sight (GUESS).
            let was = std::mem::replace(&mut self.mute, false);
            self.message("The last seal is gone: the stairs are open.".to_string());
            self.cue_own(Sound::Place(Place::StairsOpen));
            self.mute = was;
        }
    }

    pub(super) fn cut_inner(&mut self, idx: usize, part: PartId, killer: &str, how: Cut) {
        let pos = self.actors[idx].pos;
        let is_player = self.actors[idx].is_player();
        let name = self.actors[idx].name();
        let Some(part_name) = self.actors[idx].body.part(part).map(|p| p.name()) else { return };
        let what = self.actors[idx].owned(part_name);
        let alien = self.actors[idx].body.part(part).is_some_and(Part::is_alien);
        // creature rules: heads, bone knit, moult
        let notes = self.rules_before_cut(idx, part, killer);
        // Creature rules: an ash heart or rise again saves the player.
        if self.rules_player_rises(idx, part, how) {
            return;
        }
        let heart = self.actors[idx].body.ash_heart();
        let seals = self.actors[idx].body.parts.iter().filter(|p| p.is_seal()).count();
        let rise = self.plan_rise(idx, heart);
        // Consumables: the strongest extra of its body as it was when the
        // blow fell (mutations included), for an organ it may drop.
        let best_extra = crate::consumables::strongest_extra(&self.actors[idx].body.parts);
        let best_element = self.actors[idx].body.base_net_affinity().strongest();
        let Fallen { intact, loose, crumbled, also_destroyed, seal_cut } = self.take_off(idx, part, how);
        // Nothing destroys an alien part, even the head a body dies with.
        let line = if alien {
            format!("{what} goes dark")
        } else {
            cut_line(&what, part, how, &intact, &loose, also_destroyed)
        };
        self.message(format!("{line}!"));
        self.cue_loss(idx, how);
        if seal_cut || (crumbled && self.actors[idx].body.is_alive()) {
            self.message("The seal crumbles to dust.".to_string());
            self.cue_at(idx, Sound::Place(Place::SealBreaks));
        }

        let alive = self.actors[idx].body.is_alive();
        if !alive {
            self.cue_voice(idx, Moment::Die);
        }
        // Creature batch 3: a creature that will rise again leaves its
        // corpse where it fell: nothing drops or rots, no score yet.
        let rise = if alive { None } else { rise.or_else(|| self.second_life(idx, killer, heart.is_some())) };
        if !alive && self.fall_to_rise_again(idx, rise) {
            return;
        }
        self.drop_gear(idx, name, alive);
        if is_player && alive {
            self.settle_inventory();
        }
        if is_player && !alive {
            for p in loose {
                self.floor.push((pos, p));
            }
            self.state = RunState::Dead;
            self.cause_of_death = Some(format!("Lost your last head to {}", floors::with_article(killer)));
            self.message("Your last head is gone. You die.".to_string());
            return;
        }
        let loose = self.dissolve_alien_parts(idx, loose);
        // A severing blow that kills (an animal's head is its root, so
        // everything hangs beyond it) drops only the cut part intact; the
        // rest is a corpse and rolls like any other.
        let intact = if alive { intact } else { intact.into_iter().filter(|id| *id == part).collect() };
        // creature batch 3: a limb thief's spoils drop back
        let intact = self.keep_stolen_parts(idx, alive, intact);
        // Item hits: a Grafter's item's cut drops everything that falls off intact.
        let intact =
            if alive && self.kills_with_grafting_item(idx) { loose.iter().map(|p| p.id).collect() } else { intact };
        // Allies: parts you cut off your own ally (brood young, your
        // horror) wither away, no mulch and no loose parts, so a brood
        // can't be farmed for mulch (sim check of this build).
        let barren = self.actors[idx].allied() && !self.is_creature_name(killer) || self.actors[idx].rules.copy;
        let organ =
            if alive || barren { None } else { self.roll_organ(idx, best_extra, best_element, heart.is_some()) };
        if let Some(c) = organ {
            self.drop_consumable_at(pos, c);
        }
        let rises = heart.is_some() && !self.actors[idx].rules.d3.risen;
        let loose = if alive || rises { loose } else { self.hold_corpse(idx, killer, loose, &intact, organ.is_some()) };
        let Rot { rolled, mulched, amount, dropped } = self.rot_or_drop(pos, loose, &intact, barren, organ.is_some());
        let amount = self.harvested_mulch(idx, alive, amount); // item hits: Harvesting
        let amount = if alive { amount } else { self.greedy_mulch(killer, amount) };
        self.add_mulch(pos, amount);
        if alive {
            self.rules_after_cut(idx, notes); // creature rules (and moulting armour)
            self.tell_rot(rolled, mulched, amount);
            return;
        }
        if self.rise_from_ashes(idx, heart, seals) {
            return;
        }
        // item hits: Hungry
        self.item_on_kill(idx);
        // Allies: their kills don't score, and nor does killing one.
        let no_score = self.ally_no_score(idx);
        self.rules_on_death(idx); // creature rules: a corpse for Raise dead
        let dead = self.actors.remove(idx);
        self.tell_death(&dead, killer, no_score, (mulched, amount, dropped));
        if let Some(c) = organ {
            let line = format!("It leaves {}.", floors::with_article(&self.lore.name(&c)));
            self.message(line);
        }
    }

    /// Take `part` and everything beyond it off the body, and sort out what
    /// is left of it.
    fn take_off(&mut self, idx: usize, part: PartId, how: Cut) -> Fallen {
        let pos = self.actors[idx].pos;
        let body = &mut self.actors[idx].body;
        let spent: Vec<PartId> = body.parts.iter().map(|p| p.id).filter(|id| body.is_spent(*id)).collect();
        let (intact, loose) = match how {
            Cut::Sever => (body.branch(part), body.sever(part)),
            Cut::Destroy => {
                // Item generation: cursed armour drops rather than vanish.
                self.salvage_cursed_armour(idx, part);
                let body = &mut self.actors[idx].body;
                (Vec::new(), body.destroy(part))
            }
        };
        // A part that fell with the cut out of HP (a blunt hit can take the
        // target and its holder down at once) is destroyed too.
        // A seal or a boss's mind never drops, and gives no mulch either.
        let (crumbled, mut loose): (Vec<Part>, Vec<Part>) = loose.into_iter().partition(|p| p.never_drops());
        let seal_cut = how == Cut::Sever && crumbled.iter().any(|p| p.id == part && p.is_seal());
        self.salvage_loose_cursed_armour(pos, &mut loose, &spent); // item generation: cursed armour drops
        let before = loose.len();
        let loose: Vec<Part> = loose.into_iter().filter(|p| !spent.contains(&p.id)).collect();
        let also_destroyed = before - loose.len();
        Fallen { intact, loose, crumbled: crumbled.iter().any(|p| p.is_seal()), also_destroyed, seal_cut }
    }

    /// Drop what a body can no longer hold, or everything if it died.
    fn drop_gear(&mut self, idx: usize, name: &str, alive: bool) {
        let pos = self.actors[idx].pos;
        let is_player = self.actors[idx].is_player();
        // Held gear drops when a holding hand goes; everything held and
        // worn drops when the creature dies. Armour on a part that fell
        // off stays on that part.
        let mut gear = if alive { self.actors[idx].body.check_grips() } else { self.actors[idx].body.strip_gear() };
        if !alive {
            // What it carried drops too (a tier 1's ammo, tier 3 spares),
            // and the mulch it had gathered.
            gear.extend(std::mem::take(&mut self.actors[idx].mind.pack));
            let carried = std::mem::take(&mut self.actors[idx].mind.mulch);
            self.add_mulch(pos, carried);
            // Consumables: a carrier's potion drops on its tile.
            if let Some(c) = self.actors[idx].potion.take() {
                self.drop_consumable_at(pos, c);
            }
        }
        if !gear.is_empty() {
            let names: Vec<String> = gear.iter().map(|g| g.label()).collect();
            let who = if is_player { "You drop".to_string() } else { format!("The {name} drops") };
            if alive {
                self.message(format!("{who} {}.", names.join(", ")));
            }
            for g in gear {
                self.floor_gear.push((pos, g));
            }
        }
    }

    /// Consumables: every kill rolls its role's chance
    /// (`floors::organ_drop_chance`) to leave an organ of its species,
    /// whatever is left of the body (Chig, 2026-12-23). The first part
    /// that rots becomes the organ instead of mulch. A phoenix about to
    /// rise isn't killed yet.
    fn roll_organ(
        &mut self,
        idx: usize,
        best_extra: Option<&'static PartDef>,
        best_element: Option<Element>,
        ash_heart: bool,
    ) -> Option<crate::consumables::Consumable> {
        let rises = ash_heart && !self.actors[idx].rules.d3.risen;
        let species = self.actors[idx].species.filter(|_| !rises)?;
        let chance = floors::organ_drop_chance(self.actors[idx].role);
        if chance <= 0 || !self.rng.percent(chance) {
            return None;
        }
        let kind = self.pick(&crate::consumables::OrganKind::ALL);
        // Its strongest extra as its body was (mutations too).
        Some(crate::consumables::Consumable::organ_from(
            kind,
            species,
            crate::consumables::potency(self.depth),
            best_extra,
            best_element,
        ))
    }

    /// Each fallen part drops intact or rots into mulch. An organ takes the
    /// place of the first part that rots (`organ_part`).
    pub(super) fn rot_or_drop(
        &mut self,
        pos: (i32, i32),
        loose: Vec<Part>,
        intact: &[PartId],
        barren: bool,
        mut organ_part: bool,
    ) -> Rot {
        let mut rot = Rot::default();
        for p in loose {
            if barren {
                let mut p = p;
                for a in p.take_worn() {
                    self.floor_gear.push((pos, a));
                }
                continue;
            }
            // Nothing rots an alien part (the player's: a creature's dissolved).
            if intact.contains(&p.id) || p.is_alien() {
                rot.dropped += 1;
                self.floor.push((pos, p));
                continue;
            }
            rot.rolled += 1;
            if self.rng.percent(self.mulch_chance) {
                if std::mem::take(&mut organ_part) {
                    let mut p = p;
                    for a in p.take_worn() {
                        self.floor_gear.push((pos, a));
                    }
                    continue;
                }
                rot.mulched += 1;
                rot.amount += p.mulch_value();
                // GUESS: armour on a part that rots into mulch drops.
                let mut p = p;
                for a in p.take_worn() {
                    self.floor_gear.push((pos, a));
                }
            } else {
                rot.dropped += 1;
                self.floor.push((pos, p));
            }
        }
        rot
    }

    fn tell_rot(&mut self, rolled: usize, mulched: usize, amount: u32) {
        if rolled > 0 {
            let intact_here = rolled - mulched;
            self.message(format!(
                "{rolled} part{} fall{} off: {mulched} rot into {amount} mulch, {intact_here} drop{} intact.",
                s(rolled),
                if rolled == 1 { "s" } else { "" },
                if intact_here == 1 { "s" } else { "" },
            ));
        }
    }

    /// Score a kill of the player's, and say what the body left.
    fn tell_death(
        &mut self,
        dead: &Actor,
        killer: &str,
        no_score: bool,
        (mulched, amount, dropped): (usize, u32, usize),
    ) {
        let left = if self.corpse_held(dead.id) {
            "Its body holds together until you have picked from it.".to_string()
        } else {
            remains(mulched, amount, dropped)
        };
        let name = dead.name();
        // Only the player's kills score and raise the threat level
        // (Chig): a creature killed by another gives parts and mulch only.
        if no_score {
            self.message(format!("The {name} dies. {left}"));
        } else if !self.is_creature_name(killer) {
            let points = self.kill_score(dead);
            self.score += points;
            self.kills += 1;
            self.note_kill(dead);
            self.message(format!("The {name} dies. +{} points. {left}", fmt_points(points)));
        } else {
            self.message(format!("The {name} is killed by the {killer}. {left}"));
        }
    }

    /// Whether a killer's name is a creature's (a species or a generated
    /// type) or the embers' or a crusher's, not the player or one of the player's effects.
    pub(super) fn is_creature_name(&self, name: &str) -> bool {
        // Never the player: loading a run interns every name in it, and
        // "you" is one (the source of a wound you dealt).
        if name == "you" {
            return false;
        }
        // Every generated type's name is interned, on this floor or an
        // earlier one (a follower's poison can outlive the follower).
        name == terrain::EMBERS
            || [trial::crushers::CRUSHER, trial::power_plant::COIL].contains(&name)
            || Species::ALL.iter().any(|s| s.name() == name)
            || crate::mutate::is_interned(name)
    }
}

/// The line that says what came off, without its "!".
fn cut_line(what: &str, part: PartId, how: Cut, intact: &[PartId], loose: &[Part], also_destroyed: usize) -> String {
    let mut line = match how {
        Cut::Sever => {
            let more = intact.iter().filter(|id| **id != part && loose.iter().any(|p| p.id == **id)).count();
            if more > 0 {
                format!("{what} is severed, taking {more} more part{} with it", s(more))
            } else {
                format!("{what} is severed")
            }
        }
        Cut::Destroy => format!("{what} is destroyed"),
    };
    if also_destroyed > 0 {
        line += &format!(" ({also_destroyed} more destroyed)");
    }
    line
}

/// What became of a corpse: "2 parts rot into 14 mulch, 3 drop intact."
pub(super) fn remains(mulched: usize, amount: u32, dropped: usize) -> String {
    format!("{mulched} part{} rot into {amount} mulch, {dropped} drop intact.", s(mulched))
}

/// "s" for any number but one.
fn s(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}
