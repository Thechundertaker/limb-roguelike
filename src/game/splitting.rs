//! Creature batch 3, elementals, constructs and oddities: the two rules
//! of the category.
//!
//! - Split (`ExtraEffect::Split`: quicksilver ooze, devouring blob): a
//!   sharp hit that lands (melee or ranged, damage through) while the
//!   body is above half its health splits it into two copies that share
//!   the health it has left: each part keeps half its HP, rounded up, and
//!   the copy gets the other half, rounded down (at least 1). Both halves
//!   are then at or under half health, so neither splits again. The copy
//!   steps onto a free tile next to it (no free tile: no split), carries
//!   none of the original's gear, loot, potion, name or seal, and each
//!   half is worth half the points. The player never splits (a grafted
//!   part does nothing on you). Hook: `Game::strike_with`, after a hit's
//!   own effects (so a knocked-back target splits where it lands).
//! - Weak spot (`ExtraEffect::WeakSpot`: the talos's heel vein): a small
//!   marked part that can be aimed at like any other (the attack menu
//!   lists every part, tagged "weak spot"); when it is destroyed or
//!   severed, its owner dies outright (its root part is destroyed). Hook:
//!   `Game::cut`.

use super::*;

/// Whether a body splits: a live `Split` extra (a doused fire bane's part
/// does not count).
pub fn body_splits(body: &Body) -> bool {
    body.parts.iter().flat_map(|p| p.working_effects()).any(|e| e == ExtraEffect::Split)
}

/// Whether a part is a weak spot.
pub fn is_weak_spot(part: &Part) -> bool {
    part.def.extra.contains(&ExtraEffect::WeakSpot)
}

impl Game {
    /// A hit of `atk` dealt `dealt` to the creature `def_id`: if it is a
    /// sharp hit on a splitting body above half health, it splits in two.
    /// Returns the copy's id.
    pub(super) fn split_creature(&mut self, def_id: u32, atk: &Attack, dealt: i32) -> Option<u32> {
        if atk.damage_type != DamageType::Sharp || dealt <= 0 {
            return None;
        }
        let d = self.index_of(def_id)?;
        let a = &self.actors[d];
        if a.is_player() || a.swallowed() || !a.body.is_alive() || !body_splits(&a.body) {
            return None;
        }
        let (hp, max) = a.body.total_hp();
        if hp * 2 <= max {
            return None; // never at or below half health
        }
        let pos = a.pos;
        let tile = DIRECTIONS
            .iter()
            .map(|(dx, dy)| (pos.0 + dx, pos.1 + dy))
            .find(|p| self.can_stand(d, *p) && !self.occupied(*p))?;
        let mut copy = self.actors[d].clone();
        copy.body = self.actors[d].body.reissued(&mut self.ids);
        // `reissued` keeps the parts in order: share each part's HP.
        for (o, c) in self.actors[d].body.parts.iter_mut().zip(copy.body.parts.iter_mut()) {
            let h = o.hp;
            o.hp = (h + 1) / 2;
            c.hp = (h / 2).max(1);
        }
        // So a status on one part (a wound, a numb arm) is on the same part.
        for s in copy.status.list.iter_mut() {
            let at = s.part.and_then(|id| self.actors[d].body.parts.iter().position(|p| p.id == id));
            s.part = at.map(|i| copy.body.parts[i].id);
        }
        // A seal stays with the original, and so does all that makes a boss.
        if self.is_floor_boss(copy.id) {
            copy.role = None;
            for p in &mut copy.body.parts {
                p.fortified = 0;
                p.hp = p.hp.min(p.max_hp());
            }
        }
        let seals: Vec<PartId> = copy.body.parts.iter().filter(|p| p.never_drops()).map(|p| p.id).collect();
        for s in seals {
            copy.body.destroy(s);
        }
        // An alien part that was knocked out has 1 HP in the copy, so it works there.
        copy.body.refresh_disabled();
        copy.id = self.next_actor_id;
        self.next_actor_id += 1;
        copy.pos = tile;
        copy.energy = 0;
        copy.motion = Motion::default();
        copy.rules.grab = GrabState::default();
        copy.rules.d3 = D3State::default();
        copy.potion = None;
        copy.given = None;
        copy.mind.pack.clear();
        copy.mind.mulch = 0;
        copy.mind.home = tile;
        let half = self.actors[d].points / 2.0;
        self.actors[d].points = half;
        copy.points = half;
        let id = copy.id;
        let name = self.actors[d].name();
        self.actors.push(copy);
        self.message(format!("The {name} splits in two!"));
        Some(id)
    }

    /// The part `part` of the actor at `idx` is about to be cut: whether
    /// it is a weak spot, with the owner's id (`weak_spot_kill` after
    /// the cut).
    pub(super) fn weak_spot_hit(&self, idx: usize, part: PartId) -> Option<u32> {
        let a = &self.actors[idx];
        a.body.part(part).filter(|p| is_weak_spot(p)).map(|_| a.id)
    }

    /// A weak spot of the actor `id` was cut off: if it still lives, it
    /// dies outright (its root part is destroyed).
    pub(super) fn weak_spot_kill(&mut self, id: u32, killer: &str) {
        let Some(idx) = self.index_of(id) else { return };
        let a = &self.actors[idx];
        if !a.body.is_alive() {
            return;
        }
        let Some(root) = a.body.parts.iter().find(|p| a.body.holder_of(p.id).is_none()).map(|p| p.id) else { return };
        let line = if a.is_player() {
            "Your weak spot is gone, and you with it!".to_string()
        } else {
            format!("The {}'s weak spot is gone: it falls!", a.name())
        };
        self.message(line);
        self.cut(idx, root, killer, Cut::Destroy);
    }
}
