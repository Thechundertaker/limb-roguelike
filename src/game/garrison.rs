//! The Stronghold's rule (single-type floors handoff): half of the creatures
//! that can hold gear start with some, and it drops as anywhere (Chig). Its
//! armoury holds extra gear. Species that always bring a weapon of their own
//! (`hand_out_weapon`) do so here too, so about three in five are armed in all.

use super::*;

/// Percent of the creatures with hands that start with gear here (Chig:
/// half).
pub const GARRISON_GEAR_CHANCE: i32 = 50;
/// Items tried on one of them before it goes without. Many, so that half
/// really means half: big hands, small hands and weapons worse than claws
/// rule a lot of items out. GUESS.
const GARRISON_TRIES: usize = 60;
/// Extra pieces of gear in the armoury (Chig OK).
pub const ARMOURY_GEAR: usize = 2;

impl Game {
    /// Whether a body gets its gear by the Stronghold's rule: one with hands
    /// does. (A gear chance of 0 means none for anyone: horrors, tests.)
    pub(super) fn is_garrison(&self, body: &Body) -> bool {
        self.theme == Theme::Stronghold && self.enemy_gear_chance > 0 && !body.hands().is_empty()
    }

    /// `arm_enemy` for the garrison. It never takes a weapon it fights worse
    /// with than without.
    pub(super) fn arm_garrison(&mut self, species: Species, body: &mut Body) -> Vec<Gear> {
        if self.rng.percent(GARRISON_GEAR_CHANCE) {
            for _ in 0..GARRISON_TRIES {
                let mut armed = body.clone();
                let Some(pack) = self.try_gear(species, &mut armed) else { continue };
                if weapons_to_shed(&armed, &pack, false).is_empty() {
                    *body = armed;
                    return pack;
                }
            }
        }
        Vec::new()
    }

    /// The armoury's gear, on top of the floor's.
    pub(super) fn stock_armoury(&mut self, room: usize) {
        for _ in 0..ARMOURY_GEAR {
            let tiles: Vec<(i32, i32)> = self.floor_tiles(room).filter(|t| self.gear_at(*t).is_empty()).collect();
            if tiles.is_empty() {
                return;
            }
            let pos = self.pick(&tiles);
            let g = self.random_gear();
            self.floor_gear.push((pos, g));
        }
    }
}
