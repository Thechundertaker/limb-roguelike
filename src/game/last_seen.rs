//! What the player last saw lying on each tile of the floor. A remembered
//! tile (seen before, out of view now) shows this rather than what is
//! there now, so nothing that happens out of sight shows on the map.
//!
//! `Game::update_fov` keeps it up to date (`note_last_seen`). The screens
//! read it through the `known_*` lists, which join what is in view right
//! now with what is remembered elsewhere. The rules never read it.

use super::natural_rules::Disguise;
use super::*;
use crate::consumables::Consumable;

type Pos = (i32, i32);

/// Everything lying on the floor that the map draws, tile by tile, each
/// list in the order of the real one (the last thing on a tile is on top).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct LastSeen {
    parts: Vec<(Pos, Part)>,
    gear: Vec<(Pos, Gear)>,
    consumables: Vec<(Pos, Consumable)>,
    mulch: Vec<(Pos, u32)>,
    /// Corpses that will rise again, by their glyph.
    corpses: Vec<(Pos, char)>,
    /// Mimics, as the gear they passed for.
    mimics: Vec<(Pos, Disguise)>,
    /// Tiles that have changed out of sight, as they were.
    tiles: Vec<(Pos, Tile)>,
}

impl LastSeen {
    fn forget(&mut self, gone: impl Fn(Pos) -> bool) {
        self.parts.retain(|(p, _)| !gone(*p));
        self.gear.retain(|(p, _)| !gone(*p));
        self.consumables.retain(|(p, _)| !gone(*p));
        self.mulch.retain(|(p, _)| !gone(*p));
        self.corpses.retain(|(p, _)| !gone(*p));
        self.mimics.retain(|(p, _)| !gone(*p));
        self.tiles.retain(|(p, _)| !gone(*p));
    }
}

/// Copies of what lies on the tiles `tiles` picks.
fn on<T: Clone>(list: &[(Pos, T)], tiles: impl Fn(Pos) -> bool) -> Vec<(Pos, T)> {
    list.iter().filter(|(p, _)| tiles(*p)).cloned().collect()
}

impl LastSeen {
    pub(super) fn parts_mut(&mut self) -> impl Iterator<Item = &mut Part> {
        self.parts.iter_mut().map(|(_, p)| p)
    }

    pub(super) fn gear_mut(&mut self) -> impl Iterator<Item = &mut Gear> {
        self.gear.iter_mut().map(|(_, g)| g)
    }
}

impl Game {
    /// Remember what lies on every tile in view. A save from before this
    /// was kept starts from what is on the explored tiles now. The arena
    /// is all in plain sight and keeps nothing.
    pub(super) fn note_last_seen(&mut self) {
        if self.arena {
            return;
        }
        let (mut memory, fresh) = match self.last_seen.take() {
            Some(m) => (m, false),
            None => (LastSeen::default(), true),
        };
        let look = |p: Pos| self.in_view(p) || (fresh && self.has_explored(p));
        memory.forget(look);
        memory.parts.extend(on(&self.floor, look));
        memory.gear.extend(on(&self.floor_gear, look));
        memory.consumables.extend(on(&self.floor_consumables, look));
        memory.mulch.extend(on(&self.mulch_piles, look));
        memory.corpses.extend(self.rules.rl3.risers.iter().filter(|r| look(r.pos)).map(|r| (r.pos, r.actor.glyph())));
        memory.mimics.extend(
            self.actors.iter().filter(|a| look(a.pos)).filter_map(|a| Some((a.pos, a.rules.b2.disguise.clone()?))),
        );
        self.last_seen = Some(memory);
    }

    /// Change a tile. If the player knows it but doesn't see it now, they go
    /// on taking it for what it was. Every tile that changes during play goes
    /// through here or `change_known_tile`, never `Map::set`.
    pub(super) fn change_tile(&mut self, pos: Pos, tile: Tile) {
        let was = self.map.tile(pos.0, pos.1);
        let unseen = self.has_explored(pos) && !self.in_view(pos);
        if let Some(memory) = self.last_seen.as_mut().filter(|_| unseen) {
            if !memory.tiles.iter().any(|(p, _)| *p == pos) {
                memory.tiles.push((pos, was));
            }
        }
        self.map.set(pos.0, pos.1, tile);
    }

    /// Change a tile the player is told about, so they know what it is now
    /// even if they don't see it.
    pub(super) fn change_known_tile(&mut self, pos: Pos, tile: Tile) {
        if let Some(memory) = self.last_seen.as_mut() {
            memory.tiles.retain(|(p, _)| *p != pos);
        }
        self.map.set(pos.0, pos.1, tile);
    }

    /// What the player takes a tile for: what is there if they see it, else
    /// what they last saw. Clouds don't stay, so they remember the floor
    /// under one.
    pub fn known_tile(&self, pos: Pos) -> Tile {
        let now = self.map.tile(pos.0, pos.1);
        if self.in_view(pos) {
            return now;
        }
        let then = self.last_seen.as_ref().and_then(|m| m.tiles.iter().find(|(p, _)| *p == pos)).map(|(_, t)| *t);
        match then.unwrap_or(now) {
            Tile::Cloud => Tile::Floor,
            tile => tile,
        }
    }

    /// `live` where the player can see, `kept` on remembered tiles.
    fn known<'a, T>(
        &'a self,
        live: &'a [(Pos, T)],
        kept: impl Fn(&'a LastSeen) -> &'a [(Pos, T)],
    ) -> Vec<(Pos, &'a T)> {
        let memory = self.last_seen.as_ref();
        let now = live.iter().filter(|(p, _)| self.in_view(*p) || (memory.is_none() && self.has_explored(*p)));
        let then = memory.map(kept).unwrap_or_default().iter().filter(|(p, _)| !self.in_view(*p));
        now.chain(then).map(|(p, t)| (*p, t)).collect()
    }

    /// The loose parts the player knows of on this floor.
    pub fn known_parts(&self) -> Vec<(Pos, &Part)> {
        self.known(&self.floor, |m| &m.parts)
    }

    /// The gear lying about that the player knows of.
    pub fn known_gear(&self) -> Vec<(Pos, &Gear)> {
        self.known(&self.floor_gear, |m| &m.gear)
    }

    /// The potions and organs lying about that the player knows of.
    pub fn known_consumables(&self) -> Vec<(Pos, &Consumable)> {
        self.known(&self.floor_consumables, |m| &m.consumables)
    }

    /// The mulch piles the player knows of.
    pub fn known_mulch(&self) -> Vec<(Pos, u32)> {
        self.known(&self.mulch_piles, |m| &m.mulch).into_iter().map(|(p, n)| (p, *n)).collect()
    }

    /// The corpses that will rise again the player knows of, and the glyph
    /// each is drawn as.
    pub fn known_corpses(&self) -> Vec<(Pos, char)> {
        let live: Vec<(Pos, char)> = self.rules.rl3.risers.iter().map(|r| (r.pos, r.actor.glyph())).collect();
        let memory = self.last_seen.as_ref();
        let now = live.into_iter().filter(|(p, _)| self.in_view(*p) || (memory.is_none() && self.has_explored(*p)));
        let then =
            memory.map(|m| &m.corpses[..]).unwrap_or_default().iter().copied().filter(|(p, _)| !self.in_view(*p));
        now.chain(then).collect()
    }

    /// The mimics the player takes for gear, and what each passes for. One
    /// that has moved or shown itself out of sight still lies where it was
    /// last seen, like any gear.
    pub fn known_mimics(&self) -> Vec<(Pos, &Disguise)> {
        let memory = self.last_seen.as_ref();
        let live = self.actors.iter().filter_map(|a| Some((a.pos, a.rules.b2.disguise.as_ref()?)));
        let now = live.filter(|(p, _)| self.in_view(*p) || (memory.is_none() && self.has_explored(*p)));
        let then = memory.map(|m| &m.mimics[..]).unwrap_or_default().iter().filter(|(p, _)| !self.in_view(*p));
        now.chain(then.map(|(p, d)| (*p, d))).collect()
    }
}
