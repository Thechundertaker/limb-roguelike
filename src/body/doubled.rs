//! A copy of a body with everything it wears and holds, for whoever has to
//! fight themselves (`game::trial::core`).

use super::*;

impl Body {
    /// A copy with ids of its own for every part and piece of gear, at full HP.
    pub fn doubled(&self, ids: &mut IdGen) -> Body {
        let mut copy = self.reissued(ids);
        let mut again = |g: &Gear| Gear { id: ids.next(), ..g.clone() };
        for (p, was) in copy.parts.iter_mut().zip(&self.parts) {
            p.armour = was.armour.as_ref().map(&mut again);
            p.ring = was.ring.as_ref().map(&mut again);
            p.hp = p.max_hp();
        }
        // (Parts keep their order in a copy.)
        let place = |id: &PartId| self.parts.iter().position(|p| p.id == *id);
        copy.grips = self
            .grips
            .iter()
            .map(|g| Grip {
                gear: again(&g.gear),
                hands: g.hands.iter().filter_map(place).map(|i| copy.parts[i].id).collect(),
            })
            .collect();
        copy.prowess = self.prowess;
        copy.refresh_alien_parts();
        copy
    }
}
