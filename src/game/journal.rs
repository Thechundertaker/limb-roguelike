//! What the player has met this run, for the run screen (`ui::run_info`):
//! every creature type seen, the kills on each floor and the best kill.
//!
//! It only records. Nothing here rolls a die or changes how a run plays.
//! `note_sightings` runs after each of the player's turns and on arriving
//! on a floor; `note_kill` runs for every kill the player scores.

use super::*;

/// A creature type the player has seen, as it looked when it was new:
/// the body it spawned with, without gear or wounds.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Sighting {
    /// What an actor's `Seen` points at. Never used twice in a run.
    pub id: u32,
    /// The floor it was first seen on.
    pub floor: u32,
    pub species: Species,
    /// Its type's name, without a personal name ("two-headed rat").
    #[serde(with = "crate::save::by_name")]
    pub name: crate::names::Name,
    pub glyph: char,
    pub bold: bool,
    /// Its threat colour when first seen.
    pub threat: f32,
    pub points: f32,
    /// None for young, horrors and other creatures no floor was made with.
    pub role: Option<Role>,
    pub changes: Vec<String>,
    pub body: Body,
    /// How many the player killed.
    pub kills: u32,
    /// Only seen as a disguise so far: this is what it passes for.
    pub disguise: bool,
}

/// Which `Sighting` an actor is listed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Seen {
    pub sighting: u32,
    /// It was in disguise when it was listed.
    pub disguised: bool,
}

/// The kill worth the most points (the first of equals). GUESS on "best".
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BestKill {
    /// With its personal name, if it had one.
    #[serde(with = "crate::save::by_name")]
    pub name: crate::names::Name,
    pub points: f32,
    pub floor: u32,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Journal {
    /// In the order they were first seen.
    pub seen: Vec<Sighting>,
    next_id: u32,
    /// The player's kills on each floor, floor 1 first; it ends at the last
    /// floor with a kill.
    floor_kills: Vec<u32>,
    pub best: Option<BestKill>,
}

impl Journal {
    /// The player's kills on a floor.
    pub fn kills_on(&self, floor: u32) -> u32 {
        self.floor_kills.get(floor.saturating_sub(1) as usize).copied().unwrap_or(0)
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut Sighting> {
        self.seen.iter_mut().find(|s| s.id == id)
    }
}

impl Game {
    /// List every creature type in view that isn't listed yet. Hidden
    /// creatures (dug in, or passing for gear) wait until they show
    /// themselves, a disguised one is listed as what it passes for, and
    /// the player's own allies aren't listed.
    pub(crate) fn note_sightings(&mut self) {
        for i in 1..self.actors.len() {
            let a = &self.actors[i];
            if self.is_noted(a) || a.allied() || a.swallowed() || !self.in_view(a.pos) || self.out_of_sight(a) {
                continue;
            }
            let mut a = a.clone();
            self.note_actor(&mut a);
            self.actors[i].seen = a.seen;
        }
    }

    /// Already listed as what it now looks like.
    fn is_noted(&self, a: &Actor) -> bool {
        a.seen.is_some_and(|s| s.disguised == a.disguised())
    }

    /// Put a creature on the list, or find the type it belongs to there,
    /// and set its `seen`.
    fn note_actor(&mut self, a: &mut Actor) {
        if self.is_noted(a) {
            return;
        }
        // A disguise that fell: what it passed for was never there, unless
        // another creature is still listed as it.
        let fell = a.seen.take().filter(|s| s.disguised);
        let Some(new) = self.sighting_of(a) else { return };
        let same = |s: &Sighting| {
            s.floor == new.floor
                && s.name == new.name
                && s.role.is_some() == new.role.is_some()
                && (new.role.is_none() || (s.glyph == new.glyph && s.points == new.points && s.changes == new.changes))
        };
        // A disguise joins the creature it passes for, so that two entries
        // don't give it away, and a real one takes over a disguise's entry.
        let joins = |s: &Sighting| (new.disguise || s.disguise) && s.floor == new.floor && s.name == new.name;
        let at = self.journal.seen.iter().position(same).or_else(|| self.journal.seen.iter().position(joins));
        let id = match at {
            Some(i) => {
                let old = &mut self.journal.seen[i];
                let (id, kills) = (old.id, old.kills);
                if old.disguise && !new.disguise {
                    *old = Sighting { id, kills, ..new };
                }
                id
            }
            None => {
                let id = self.journal.next_id;
                self.journal.next_id += 1;
                self.journal.seen.push(Sighting { id, ..new });
                id
            }
        };
        a.seen = Some(Seen { sighting: id, disguised: a.disguised() });
        if let Some(f) = fell {
            let left = |x: &Actor| x.id != a.id && x.seen == Some(f);
            let risers = self.rules.rl3.risers.iter().map(|r| &r.actor);
            let others = self.actors.iter().chain(risers).chain(self.followers.iter().map(|f| &f.actor)).any(left);
            if !others {
                self.journal.seen.retain(|s| s.id != f.sighting || !s.disguise || s.kills > 0);
            }
        }
    }

    /// The entry for a creature's type, as the player is shown it.
    fn sighting_of(&self, a: &Actor) -> Option<Sighting> {
        let (species, name, role, changes, body) = match &a.rules.t3.disguise {
            Some(d) => (d.species, d.species.name(), None, Vec::new(), d.body.clone()),
            None => (a.species?, a.type_name(), a.role, a.changes.clone(), self.type_body(a)),
        };
        Some(Sighting {
            id: 0,
            floor: self.depth,
            species,
            name,
            glyph: a.glyph(),
            bold: a.bold(),
            threat: a.threat,
            points: a.shown_points(),
            role,
            changes,
            body,
            kills: 0,
            disguise: a.disguised(),
        })
    }

    /// The body a creature's type starts with: its floor type's, or else
    /// its own, healed and without gear or seal.
    fn type_body(&self, a: &Actor) -> Body {
        for k in
            self.kinds.iter().filter(|k| a.role.is_some() && Some(k.species) == a.species && k.changes == a.changes)
        {
            if k.name == a.type_name() && k.points == a.points {
                return k.proto.clone();
            }
            // A golem or elemental picked its element as it spawned.
            if crate::mutate::picks_random_element(k.species) {
                let made = |e| crate::mutate::kind_of_element(k.species, &k.proto, &k.history, e);
                if let Some((body, ..)) =
                    crate::element::Element::ALL.into_iter().map(made).find(|m| m.1 == a.type_name())
                {
                    return body;
                }
            }
        }
        let mut body = a.body.clone();
        let seals: Vec<PartId> = body.parts.iter().filter(|p| p.never_drops()).map(|p| p.id).collect();
        for id in seals {
            body.destroy(id);
        }
        body.grips.clear();
        for p in &mut body.parts {
            p.armour = None;
            p.ring = None;
            p.hp = p.max_hp();
        }
        body
    }

    /// A kill the player scored: `dead` has just left the map. One the
    /// player never saw (poison finished it out of sight) is listed too.
    pub(super) fn note_kill(&mut self, dead: &Actor) {
        let mut dead = dead.clone();
        self.note_actor(&mut dead);
        if let Some(s) = dead.seen.and_then(|s| self.journal.get_mut(s.sighting)) {
            s.kills += 1;
        }
        let floor = self.depth;
        let j = &mut self.journal;
        let i = floor.saturating_sub(1) as usize;
        if j.floor_kills.len() <= i {
            j.floor_kills.resize(i + 1, 0);
        }
        j.floor_kills[i] += 1;
        if j.best.as_ref().is_none_or(|b| dead.points > b.points) {
            j.best = Some(BestKill { name: dead.name(), points: dead.points, floor });
        }
    }

    /// A creature of a listed type, whole and doing nothing, for the
    /// screens that describe an actor. It is on no map.
    pub fn sighting_actor(&self, s: &Sighting) -> Actor {
        Actor {
            points: s.points,
            threat: s.threat,
            label: Some(s.name),
            look: Some((s.glyph, s.bold)),
            role: s.role,
            changes: s.changes.clone(),
            mind: Mind { fixed: s.role.and_then(floors::fixed_temperament), ..Mind::default() },
            // Far from every aura.
            ..Actor::blank(u32::MAX, Some(s.species), (-1000, -1000), s.body.clone())
        }
    }
}
