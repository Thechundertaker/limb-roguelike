//! Humanoids: weapon racks round a gladiator arena. The boss takes a launcher
//! off one when the player keeps away and a weapon when they come close, and
//! hangs up what its hands let go of. The player can take a rack's weapon by
//! walking into it, so that the boss can't.
//!
//! Hooks: `rules_ai_act` (`boss_goes_its_way`), `step_or_bump`.

use super::super::item_ranged::ammo_base;
use super::*;
use crate::item_roll::Make;
use crate::items::GearDef;

/// Turns of the fight from one change of weapon to the next. GUESS.
pub const CHANGE_EVERY: u32 = 5;
/// It wants a launcher from this far off, and a weapon from this near. GUESS.
const FAR: i32 = 4;
const NEAR: i32 = 2;
/// How far it goes for a rack, for a launcher and for a weapon. GUESS.
const FAR_WALK: i32 = 7;
const NEAR_WALK: i32 = 5;
/// Rolls for a weapon that suits the boss before any will do.
const ROLLS: usize = 40;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Rack {
    pub at: (i32, i32),
    /// A weapon, or a launcher and its ammo. Empty once taken.
    pub holds: Vec<Gear>,
    /// Whether the boss is better off with it than with its bare hands.
    pub suits: bool,
}

impl Rack {
    fn is_launcher(&self) -> bool {
        self.holds.first().is_some_and(|g| g.launcher().is_some())
    }
}

/// The hand that does best with this weapon, or None if none can hold it or
/// they all do better bare. A launcher only has to fit.
fn best_hand(body: &Body, g: &Gear) -> Option<PartId> {
    let hands = body.hands().into_iter().filter(|h| body.hands_for(*h, g.size()).is_ok());
    if g.launcher().is_some() {
        return hands.into_iter().next();
    }
    let worth = |h: &PartId| worth_in_hand(body, *h, g).filter(|(armed, bare)| armed > bare).map(|w| w.0);
    hands.filter_map(|h| worth(&h).map(|w| (h, w))).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(h, _)| h)
}

impl Game {
    /// Hang a weapon or a launcher, turn about, on each rack of the arena.
    pub(super) fn stock_racks(&mut self, boss: u32) -> Gimmick {
        let mut racks = Vec::new();
        for (i, at) in self.map.tiles_of(Tile::Rack).into_iter().enumerate() {
            let (weapon, suits) = self.roll_for_rack(boss, i % 2 == 1);
            let mut holds = vec![self.feed_gear(weapon)];
            if let Some(def) = holds[0].launcher().and_then(|l| ammo_base(l.ammo)) {
                let mut ammo = Gear::new(self.ids.next(), def);
                ammo.count = self.rng.range(ai::ENEMY_AMMO.0, ai::ENEMY_AMMO.1) as u32;
                holds.push(ammo);
            }
            self.map.set(at.0, at.1, Tile::StockedRack);
            racks.push(Rack { at, holds, suits });
        }
        Gimmick::Racks { racks, ready: 0 }
    }

    /// A weapon made on this floor, and whether it suits the boss.
    fn roll_for_rack(&mut self, boss: u32, launcher: bool) -> (Gear, bool) {
        let fits = |d: &&&'static GearDef| {
            d.holdable() && d.rolled && d.shield.is_none() && d.launcher.is_some() == launcher && d.melee.is_some()
        };
        let defs: Vec<&'static GearDef> = items::ALL_GEAR.iter().filter(fits).copied().collect();
        let roll = |g: &mut Game| {
            let def = g.pick(&defs);
            g.roll_gear(def, Make::Worked, None)
        };
        for _ in 0..ROLLS {
            let weapon = roll(self);
            let suits = self.actor(boss).is_some_and(|a| best_hand(&a.body, &weapon).is_some());
            if suits && !weapon.roll.cursed {
                return (weapon, true);
            }
        }
        (roll(self), false)
    }

    /// What the rack on this tile holds, for whoever points at it.
    pub(in crate::game) fn rack_note(&self, at: (i32, i32)) -> Option<String> {
        let Some(Gimmick::Racks { racks, .. }) = self.boss.as_ref().map(|b| &b.gimmick) else { return None };
        let rack = racks.iter().find(|r| r.at == at && !r.holds.is_empty())?;
        let names: Vec<String> = rack.holds.iter().map(Gear::label).collect();
        Some(format!("It holds: {}. Walk into it to take that.", names.join(", ")))
    }

    /// Take everything off a rack.
    fn empty_rack(&mut self, at: (i32, i32)) -> Vec<Gear> {
        let Some(Gimmick::Racks { racks, .. }) = self.boss.as_mut().map(|b| &mut b.gimmick) else { return Vec::new() };
        let Some(rack) = racks.iter_mut().find(|r| r.at == at) else { return Vec::new() };
        let holds = std::mem::take(&mut rack.holds);
        self.map.set(at.0, at.1, Tile::Rack);
        holds
    }

    /// The player takes what a rack holds: into the pack, or at their feet if
    /// they can't carry it.
    pub(super) fn take_off_rack(&mut self, at: (i32, i32)) {
        let holds = self.empty_rack(at);
        let names: Vec<String> = holds.iter().map(Gear::label).collect();
        let me = self.actors[0].pos;
        self.floor_gear.extend(holds.into_iter().map(|g| (me, g)));
        self.message(format!("You clear the rack: {}.", names.join(", ")));
        if let Err(why) = self.pick_up() {
            self.message(format!("It falls at your feet. {why}"));
        }
    }

    /// The boss goes for another weapon, or takes it: true if that was its turn.
    pub(super) fn change_weapon(&mut self, idx: usize) -> bool {
        let Some(at) = self.wanted_rack(idx) else { return false };
        let me = self.actors[idx].pos;
        if distance(me, at) == 1 {
            self.boss_takes_weapon(idx, at);
            return true;
        }
        let beside = |d: &(i32, i32)| (at.0 + d.0, at.1 + d.1);
        let mut by_it: Vec<(i32, i32)> = DIRECTIONS.iter().map(beside).collect();
        by_it.retain(|t| self.can_stand(idx, *t) && !self.occupied(*t));
        by_it.sort_by_key(|t| (distance(me, *t), *t));
        by_it.into_iter().any(|t| self.step_toward(idx, t))
    }

    /// The nearest rack with what the distance to the player calls for.
    fn wanted_rack(&self, idx: usize) -> Option<(i32, i32)> {
        let fight = self.boss.as_ref()?;
        let Gimmick::Racks { racks, ready } = &fight.gimmick else { return None };
        if fight.turns < *ready || self.actors[0].swallowed() {
            return None;
        }
        let a = &self.actors[idx];
        let away = distance(a.pos, self.actors[0].pos);
        let shoots = |g: &Gear| g.launcher().is_some() && (g.loaded.is_some() || self.ammo_for(a, g).is_some());
        let (launcher, walk) = if away >= FAR && !a.body.grips.iter().any(|g| shoots(&g.gear)) {
            (true, FAR_WALK)
        } else if away <= NEAR && !a.body.grips.iter().any(|g| g.gear.melee().is_some() && g.gear.launcher().is_none())
        {
            (false, NEAR_WALK)
        } else {
            return None;
        };
        let fits = racks.iter().filter(|r| r.suits && !r.holds.is_empty() && r.is_launcher() == launcher);
        fits.map(|r| (distance(a.pos, r.at), r.at)).filter(|(d, _)| *d <= walk).min().map(|(_, at)| at)
    }

    /// It takes what the rack holds and hangs up what its hands let go of.
    fn boss_takes_weapon(&mut self, idx: usize, at: (i32, i32)) {
        let mut holds = self.empty_rack(at);
        if holds.is_empty() {
            return;
        }
        let weapon = holds.remove(0);
        let label = weapon.label();
        let pos = self.actors[idx].pos;
        let a = &mut self.actors[idx];
        a.mind.pack.extend(holds);
        // (Its hands may have changed since the rack was stocked.)
        let hand = best_hand(&a.body, &weapon);
        let held = match hand {
            Some(h) => a.body.hold(h, weapon).map_err(|(g, _)| g),
            None => Err(weapon),
        };
        let mut back = match held {
            Ok(back) => {
                self.message(format!("{} takes the {label} off the rack!", self.subject(idx)));
                back
            }
            Err(g) => {
                self.message(format!("{} knocks the {label} off the rack.", self.subject(idx)));
                self.floor_gear.push((pos, g));
                Vec::new()
            }
        };
        let hung = (!back.is_empty()).then(|| back.remove(0));
        self.floor_gear.extend(back.into_iter().map(|g| (pos, g)));
        let Some(fight) = self.boss.as_mut() else { return };
        let Gimmick::Racks { racks, ready } = &mut fight.gimmick else { return };
        *ready = fight.turns + CHANGE_EVERY;
        if let (Some(g), Some(rack)) = (hung, racks.iter_mut().find(|r| r.at == at)) {
            rack.holds = vec![g];
            self.map.set(at.0, at.1, Tile::StockedRack);
        }
    }
}
