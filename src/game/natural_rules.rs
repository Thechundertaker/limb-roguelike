//! Creature batch 2 (handoff/creature-batch2-handoff.md): Burrow, Brood,
//! Bone knit, Hungry stitches, Mimicry, Moult, Poison-proof (and
//! bleed-proof). The body side is in `src/creatures/shared/rules_b2.rs`.
//! Each hook here is one call from shared code: the
//! scheduler (`enemy_act`, `run_ticks`, `player_act`), `strike_with`,
//! `chance`, `cut`, `inflict`, `add_creature`, `spawn_kind`, the AI's
//! `plan`, and what the screens may show (`seen_actor_at`,
//! `visible_enemies`, the map and the hover panel).

use super::status_fx::{capitalised, turns_text};
use super::*;
use crate::creatures::rules_b2::*;
use crate::status::StatusKind;

/// Accuracy bonus on the first strike after surfacing from a burrow.
pub const BURROW_ACCURACY: i32 = 2;
/// Young that scatter from a brooding parent.
pub const BROOD_YOUNG: usize = 3;
/// How far a zombie looks for loose limbs to stitch on. GUESS.
pub const STITCH_RANGE: i32 = 6;
/// How far a cyclops looks for a rock to refill its boulder hurl. GUESS.
pub const ROCK_RANGE: i32 = 5;

/// Per-actor state, kept on `Actor::b2`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct NatureState {
    /// Dug in: hidden, waiting for something to come next to it.
    pub buried: bool,
    /// Just burst out of a burrow: its next strike gets `BURROW_ACCURACY`.
    pub surfaced: bool,
    /// A mimic still passing for a piece of gear.
    pub disguise: Option<Disguise>,
    /// It has already brooded (once per creature).
    pub brooded: bool,
    /// Its body's total max HP when it spawned (`mimic_on_spawn`): the
    /// brood threshold's measure, so lost parts don't lower it.
    pub full_hp: Option<i32>,
    /// The brooding parent of a spiderling or hatchling, by actor id.
    pub parent: Option<u32>,
    /// Limbs it lost, for moult: oldest first.
    pub lost: Vec<LostLimb>,
    /// The player's natural parts (the starting body, and limbs moult
    /// regrew), by id: moult only regrows these, never removed grafts.
    pub natural: Vec<PartId>,
    /// A drunk regrowth potion (consumables): a one-shot moult.
    pub regrowth: Option<Regrowth>,
}

/// A regrowth potion at work (consumables, handoff section 5): waiting
/// for the next lost limb, then counting down to regrow it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum Regrowth {
    Waiting,
    /// The limb, and the owner turns left until it regrows.
    Growing(LostLimb, u32),
}

/// What a hidden mimic passes for.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Disguise {
    #[serde(with = "crate::save::by_name")]
    pub def: &'static items::GearDef,
    /// The giveaway: its name, slightly wrong ("lnog sword").
    pub fake: String,
}

/// A limb an actor lost, and where it sat.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct LostLimb {
    #[serde(with = "crate::save::by_name")]
    pub def: &'static body::PartDef,
    pub pos: LimbPos,
    pub holder: Option<(PartId, usize)>,
}

/// A cut part crawling back to its body (bone knit).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Crawl {
    pub part: PartId,
    /// The actor it belongs to.
    pub owner: u32,
    /// Its old place: holder part and slot index.
    pub holder: Option<(PartId, usize)>,
    /// Owner turns until it may reattach.
    pub turns: u32,
}

/// Per-floor state, kept on `Game::b2`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct NatureWorld {
    /// Bone-knit parts lying loose and crawling back.
    pub crawling: Vec<Crawl>,
}

/// What `parts_about_to_fall` remembers of each part a cut may take.
pub(super) type B2CutInfo = Vec<(PartId, &'static body::PartDef, LimbPos, Option<(PartId, usize)>)>;

/// Where a loose part of `kind` goes on `body`: its old slot (`old`:
/// holder part and slot index) if that is still open, else any free slot
/// of the kind.
pub(super) fn place_for_part(body: &Body, old: Option<(PartId, usize)>, kind: Category) -> Option<(PartId, usize)> {
    old.filter(|(h, s)| body.part(*h).is_some_and(|hp| hp.slots.get(*s) == Some(&None) && hp.slot_kinds[*s] == kind))
        .or_else(|| body.parts.iter().find_map(|h| h.free_slot(kind).map(|s| (h.id, s))))
}

impl Game {
    /// Log a line the player sees, even from inside a muted fight.
    fn say_unmuted(&mut self, line: String) {
        let was = std::mem::replace(&mut self.mute, false);
        self.message(line);
        self.mute = was;
    }

    // ---- Hidden creatures (burrow, mimicry) ----

    /// Hidden from everyone: dug in, or a mimic still passing for gear. Not
    /// drawn, not hoverable, not a target for the player or the AI.
    pub fn is_hidden(&self, a: &Actor) -> bool {
        a.rules.b2.buried || a.rules.b2.disguise.is_some()
    }

    /// Whether the creature at `idx` overlooks the one at `other` (AI
    /// hook in `plan`): it is hidden, a statue, calm, in chains or a maze's hunter, who the
    /// other creatures let pass (GUESS: a third of them died on the way
    /// otherwise), or they are a brood and its young.
    pub(super) fn overlooks(&self, idx: usize, other: usize) -> bool {
        let (a, b) = (&self.actors[idx], &self.actors[other]);
        if self.is_hidden(b)
            || self.too_far_to_see(idx, other)
            || b.rules.statue
            || b.is_at_peace()
            || (self.is_maze_hunter(b) && !a.allied())
            || (b.is_player() && self.player_disguise_fools(idx))
        {
            return true;
        }
        if a.rules.alien.sides_with_aliens && b.rules.alien.sides_with_aliens {
            return true;
        }
        // The player's own young count as kin too (they ignore the player).
        a.rules.b2.parent == Some(b.id)
            || b.rules.b2.parent == Some(a.id)
            || (a.rules.b2.parent.is_some() && a.rules.b2.parent == b.rules.b2.parent)
    }

    /// The fake gear the player takes a mimic on `pos` for, in view or
    /// remembered: (misspelled name, kind).
    pub fn fake_gear_at(&self, pos: (i32, i32)) -> Option<(String, &'static str)> {
        self.known_mimics().into_iter().find(|(p, _)| *p == pos).map(|(_, d)| (d.fake.clone(), d.def.kind_name()))
    }

    /// Hover notes for a tile: bone-knit parts crawling back.
    pub fn crawling_part_notes(&self, pos: (i32, i32)) -> Vec<String> {
        let mut out = Vec::new();
        for c in &self.rules.b2.crawling {
            let Some((_, part)) = self.floor.iter().find(|(p, part)| *p == pos && part.id == c.part) else { continue };
            let Some(owner) = self.actor(c.owner) else { continue };
            let who = if owner.is_player() { "you".to_string() } else { format!("the {}", owner.name()) };
            out.push(format!("{}: crawling back to {who} ({})", part.name(), turns_text(c.turns)));
        }
        out
    }

    /// Lines for the hover panel about a creature (burrow bonus, moult).
    pub fn natural_rule_lines(&self, a: &Actor) -> Vec<String> {
        let mut out = Vec::new();
        if a.rules.b2.surfaced {
            out.push(format!("Fresh from its burrow: +{BURROW_ACCURACY} accuracy on its next strike"));
        }
        if let Some(t) = moult_period(&a.body) {
            if !a.rules.b2.lost.is_empty() {
                let left = t as u64 - self.turns_of(a) % t as u64;
                out.push(format!("Moulting: a lost limb regrows in {left} turns"));
            }
        }
        out
    }

    /// Hook at the end of `add_creature` (every spawn): a mimic takes on
    /// the look of a random piece of gear, picked from its own stream so
    /// the run's other rolls don't shift.
    pub fn mimic_on_spawn(&mut self, idx: usize) {
        let full: i32 = self.actors[idx].body.parts.iter().map(|p| p.max_hp()).sum();
        self.actors[idx].rules.b2.full_hp = Some(full);
        if !looks_like_gear(&self.actors[idx].body) {
            return;
        }
        let id = self.actors[idx].id as u64;
        let mut rng = Rng::new(self.seed ^ 0xB2B2_0000_0000_0000 ^ id.wrapping_mul(0x9E37_79B9));
        let def = items::ALL_GEAR[rng.index(items::ALL_GEAR.len())];
        let fake = misspell(def.name, &mut rng);
        self.actors[idx].rules.b2.disguise = Some(Disguise { def, fake });
    }

    /// Hook in `spawn_kind`: burrowers on a generated floor start dug in
    /// (GUESS).
    pub(super) fn start_dug_in(&mut self, id: u32) {
        let Some(idx) = self.index_of(id) else { return };
        if digs_in(&self.actors[idx].body) {
            self.actors[idx].rules.b2.buried = true;
        }
    }

    /// Record the player's natural parts: the body they have now.
    pub fn mark_natural_parts(&mut self) {
        self.actors[0].rules.b2.natural = self.actors[0].body.parts.iter().map(|p| p.id).collect();
    }

    /// Hook after any move or turn: whatever is hidden with anything next
    /// to it comes out. A burrower bursts from the ground (its next strike
    /// gets +2 accuracy); a mimic is unmasked.
    pub fn reveal_hidden_near(&mut self) {
        for idx in 0..self.actors.len() {
            if !self.is_hidden(&self.actors[idx]) {
                continue;
            }
            let pos = self.actors[idx].pos;
            // A dug-in player's allies next to them don't give them away.
            let player = self.actors[idx].is_player();
            if !self
                .actors
                .iter()
                .any(|o| o.id != self.actors[idx].id && distance(o.pos, pos) <= 1 && !(player && o.allied()))
            {
                continue;
            }
            let seen = self.sees(0, pos);
            let a = &mut self.actors[idx];
            let line = if let Some(d) = a.rules.b2.disguise.take() {
                format!("The {} was a mimic!", d.def.name)
            } else {
                a.rules.b2.buried = false;
                a.rules.b2.surfaced = true;
                if a.is_player() {
                    self.burst_out_line() // player stealth: dug in
                } else {
                    format!("{} bursts from the ground!", capitalised(&floors::with_article(a.name())))
                }
            };
            if seen {
                self.say_unmuted(line);
            }
        }
        self.player_revealed(); // player stealth: a creature next to you sees through your disguise
    }

    /// The accuracy bonus `chance` adds for this attacker.
    pub(super) fn burst_accuracy_bonus(&self, a: &Actor) -> i32 {
        if a.rules.b2.surfaced {
            BURROW_ACCURACY
        } else {
            0
        }
    }

    /// Hook at the top of `enemy_act`. True if the turn was used: a
    /// hidden creature waits; a burrower out of every hostile's sight
    /// digs in; a zombie goes for loose limbs.
    pub(super) fn act_by_nature(&mut self, idx: usize) -> bool {
        self.reveal_hidden_near();
        if self.is_hidden(&self.actors[idx]) {
            self.tunnel_toward_foe(idx);
            return true;
        }
        // A roaming pack never stops to lie in wait, nor does a maze's hunter.
        let on_the_move = self.in_hunting_pack(&self.actors[idx]) || self.is_maze_hunter(&self.actors[idx]);
        if !on_the_move && self.burrower_digs_in(idx) {
            return true;
        }
        self.mute = !self.sees(0, self.actors[idx].pos);
        let used = self.stitch_loose_limb(idx) || self.fetch_rock(idx);
        self.mute = false;
        used
    }

    /// A buried sandworm (`moves_buried`) moves a tile under the floor
    /// toward the foe it wants, or the nearest hostile it senses within
    /// its sight range (no line of sight needed: it feels the ground),
    /// and bursts out once next to it. Still hidden while it moves. True
    /// if it moved.
    fn tunnel_toward_foe(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        if !a.rules.b2.buried || !moves_buried(&a.body) {
            return false;
        }
        let (me, vision) = (a.pos, a.body.vision());
        let sensed = |game: &Game, i: usize| {
            let o = &game.actors[i];
            i != idx
                && !o.swallowed()
                && !game.is_hidden(o)
                && distance(o.pos, me) <= vision
                && game.hostile(&game.actors[idx], o)
        };
        let wanted = a.mind.target.and_then(|id| self.index_of(id)).filter(|t| sensed(self, *t));
        let goal = wanted.or_else(|| {
            (0..self.actors.len()).filter(|i| sensed(self, *i)).min_by_key(|i| distance(self.actors[*i].pos, me))
        });
        let Some(t) = goal else { return false };
        let to = self.actors[t].pos;
        if distance(me, to) <= 1 || !self.step_toward(idx, to) {
            return false;
        }
        self.reveal_hidden_near();
        true
    }

    /// Whether the actor at `idx` holds or is held: a grip on it, swallowed,
    /// or something held in its claws or swallowed in its gullet.
    fn in_a_grip(&self, idx: usize) -> bool {
        let a = &self.actors[idx];
        !a.rules.grab.held.is_empty()
            || a.swallowed()
            || self.actors.iter().any(|o| {
                o.rules.grab.held.iter().any(|g| g.by == a.id)
                    || o.rules.grab.swallowed.as_ref().is_some_and(|g| g.by == a.id)
            })
    }

    /// Whether a creature hostile to the actor at `idx` stands next to it.
    fn foe_next_to(&self, idx: usize) -> bool {
        let me = &self.actors[idx];
        self.actors.iter().enumerate().any(|(i, o)| i != idx && distance(o.pos, me.pos) <= 1 && self.hostile(o, me))
    }

    /// Cyclops boulder hurl: while its boulder recharges and no foe is next
    /// to it, a cyclops picks up a rock under it (the boulder is ready at
    /// once) or walks to the nearest rock it sees within `ROCK_RANGE`.
    fn fetch_rock(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        let hurl = a
            .body
            .parts
            .iter()
            .find(|p| std::ptr::eq(p.def, &crate::creatures::humanoids_b2::BOULDER_HURL))
            .map(|p| p.id);
        let Some(hurl) = hurl else { return false };
        if a.status.charges.iter().all(|c| c.part != hurl || c.ammo > 0) {
            return false;
        }
        let me = a.pos;
        if self.foe_next_to(idx) {
            return false;
        }
        let is_rock = |g: &items::Gear| std::ptr::eq(g.def, &items::ROCK);
        if let Some(i) = self.floor_gear.iter().position(|(p, g)| *p == me && is_rock(g)) {
            if self.floor_gear[i].1.count > 1 {
                self.floor_gear[i].1.count -= 1;
            } else {
                self.floor_gear.remove(i);
            }
            self.actors[idx].status.charges.retain(|c| c.part != hurl);
            let name = self.actors[idx].name();
            self.message(format!("The {name} picks up a rock."));
            return true;
        }
        let goal = self
            .floor_gear
            .iter()
            .filter(|(p, g)| is_rock(g) && distance(me, *p) <= ROCK_RANGE)
            .map(|(p, _)| *p)
            .filter(|p| !self.occupied(*p) && self.sees(idx, *p))
            .min_by_key(|p| distance(me, *p));
        goal.is_some_and(|g| self.step_toward(idx, g))
    }

    /// A burrower digs in when nothing hostile can see it and nobody is
    /// next to it, and it neither holds nor is held (a held creature can't
    /// dig; a sandworm with something in its gullet stays up). GUESS. A boss
    /// and the player's copy don't hide from their fight: they would lie in wait for good.
    fn burrower_digs_in(&mut self, idx: usize) -> bool {
        if self.is_boss_in_fight(idx)
            || self.copy_is(self.actors[idx].id)
            || !digs_in(&self.actors[idx].body)
            || self.in_a_grip(idx)
            || !self.is_dry(self.actors[idx].pos)
        {
            return false;
        }
        let a = &self.actors[idx];
        let pos = a.pos;
        if self.actors.iter().any(|o| o.id != a.id && distance(o.pos, pos) <= 1) {
            return false;
        }
        let watched = (0..self.actors.len())
            .any(|i| i != idx && self.hostile(&self.actors[i], &self.actors[idx]) && self.sees(i, pos));
        if watched {
            return false;
        }
        let a = &mut self.actors[idx];
        a.rules.b2.buried = true;
        a.rules.b2.surfaced = false;
        true
    }

    /// Hungry stitches, and any undead in a Charnel House: with no foe next to
    /// it, graft a loose limb lying under it into an open slot (the tier 3
    /// graft path, `Body::attach`), or walk to the nearest one it sees.
    fn stitch_loose_limb(&mut self, idx: usize) -> bool {
        let here = self.stitches_here(idx);
        if !here && !grafts_loose_limbs(&self.actors[idx].body) {
            return false;
        }
        let me = self.actors[idx].pos;
        if self.foe_next_to(idx) {
            return false;
        }
        let body = &self.actors[idx].body;
        // Limbs, appendages and extras: never heads or torsos.
        let slot_for = |p: &Part| -> Option<(PartId, usize)> {
            let kind = p.category();
            if matches!(kind, Category::Head | Category::Structural) || p.left_alone() {
                return None;
            }
            place_for_part(body, None, kind)
        };
        let found = self
            .floor
            .iter()
            .enumerate()
            .find_map(|(i, (p, part))| (*p == me).then(|| slot_for(part)).flatten().map(|s| (i, s)));
        if let Some((i, (holder, slot))) = found {
            let (_, part) = self.floor.remove(i);
            let (id, part_name) = (part.id, part.name());
            return match self.actors[idx].body.attach(holder, slot, part.clone()) {
                Ok(()) => {
                    if here {
                        // It drops whole again (Chig).
                        self.actors[idx].rules.ud3.stolen.push(id);
                    }
                    self.cue_at(idx, Sound::Place(Place::Stitch));
                    let name = self.actors[idx].name();
                    self.message(format!("The {name} stitches the {part_name} onto itself."));
                    true
                }
                Err(_) => {
                    self.floor.push((me, part));
                    false
                }
            };
        }
        let goal = self
            .floor
            .iter()
            .filter(|(p, part)| *p != me && distance(me, *p) <= STITCH_RANGE && slot_for(part).is_some())
            .map(|(p, _)| *p)
            .filter(|p| !self.occupied(*p) && self.sees(idx, *p))
            .min_by_key(|p| distance(me, *p));
        goal.is_some_and(|g| self.step_toward(idx, g))
    }

    // ---- Strikes and statuses ----

    /// Hook in `strike_with` after a strike rolls: the attacker's burrow
    /// bonus is spent; either side, hurt, may brood (the attacker can be
    /// hurt by thorns and the like).
    pub(super) fn brood_after_strike(&mut self, att: u32, def: u32) {
        if let Some(a) = self.index_of(att) {
            self.actors[a].rules.b2.surfaced = false;
            self.scatter_brood(a);
        }
        if let Some(d) = self.index_of(def) {
            self.scatter_brood(d);
        }
    }

    /// Hook at the top of `inflict`: a poison-proof (bleed-proof) body
    /// shrugs the status off. True if it did.
    pub(super) fn proof_against(&mut self, victim: usize, kind: StatusKind) -> bool {
        let body = &self.actors[victim].body;
        let what = match kind {
            StatusKind::Poison if is_poison_proof(body) => "poison",
            StatusKind::Bleed if is_bleed_proof(body) => "bleeding",
            _ => return false,
        };
        let a = &self.actors[victim];
        let line = if a.is_player() {
            format!("You shrug off the {what}.")
        } else {
            format!("The {} shrugs off the {what}.", a.name())
        };
        if !self.unseen(victim) {
            self.message(line);
        }
        true
    }

    /// Brood: the first time it is under its threshold, young scatter onto
    /// free tiles next to it, with its temperament.
    fn scatter_brood(&mut self, idx: usize) {
        let a = &self.actors[idx];
        // The player's brood is an ability (`allies`): Automatic broods
        // once per floor, free.
        if a.is_player() {
            self.ally_auto_brood();
            return;
        }
        // The player's allies don't brood (no more allies, nor hostile
        // young beside them).
        if a.rules.b2.brooded || a.allied() || !a.body.is_alive() {
            return;
        }
        let Some((pct, torso, species)) = brood_rule(&a.body) else { return };
        let Some((hp, max)) = brood_threshold_hp(&a.body, torso, a.rules.b2.full_hp) else { return };
        if hp * 100 >= pct * max {
            return;
        }
        self.actors[idx].rules.b2.brooded = true;
        let a = &self.actors[idx];
        // The young are the part's own (finding 21): a spider with a
        // grafted "nest mother" broods hatchlings.
        let pos = a.pos;
        let free: Vec<(i32, i32)> = DIRECTIONS
            .iter()
            .map(|(dx, dy)| (pos.0 + dx, pos.1 + dy))
            .filter(|p| self.map.is_walkable(p.0, p.1) && !self.occupied(*p))
            .take(BROOD_YOUNG)
            .collect();
        if free.is_empty() {
            return;
        }
        for p in free {
            self.add_young(idx, species, p);
        }
        if self.sees(0, pos) {
            let name = self.actors[idx].name();
            self.say_unmuted(format!("{}s scatter from the {name}!", capitalised(species.name())));
        }
    }

    /// Put a young of the actor at `parent` on the tile `pos`: the player's
    /// is an ally, a creature's shares its temperament and its room.
    pub(super) fn add_young(&mut self, parent: usize, species: Species, pos: (i32, i32)) {
        let a = &self.actors[parent];
        let (parent, room) = (a.id, a.mind.room);
        let sides_with_aliens = a.rules.alien.sides_with_aliens;
        let temper = (!a.is_player()).then(|| self.temperament_of(a));
        let id = self.add_enemy(species, pos);
        if let Some(y) = self.actors.last_mut().filter(|y| y.id == id) {
            y.rules.b2.parent = Some(parent);
            y.rules.alien.sides_with_aliens = sides_with_aliens;
            if temper.is_some() {
                y.mind.fixed = temper;
                y.mind.room = room;
            }
        }
    }

    // ---- Cuts: bone knit and moult ----

    /// Hook at the top of `cut`: each part that may come off with this
    /// cut (the part and its branch), with its kind and where it sits.
    pub(super) fn parts_about_to_fall(&self, idx: usize, part: PartId) -> B2CutInfo {
        let body = &self.actors[idx].body;
        // No alien part grows or crawls back.
        body.branch(part)
            .into_iter()
            .filter_map(|id| body.part(id).filter(|p| !p.is_alien()))
            .map(|p| (p.id, p.def, p.pos, body.holder_of(p.id)))
            .collect()
    }

    /// Hook in `cut` once the actor has survived losing parts: lost limbs
    /// are remembered for moult (the player's natural ones only), and with
    /// bone knit its cut parts lying on the floor start crawling back.
    pub(super) fn remember_lost_limbs(&mut self, idx: usize, before: B2CutInfo) {
        let owner = self.actors[idx].id;
        let knit = bone_knit_rule(&self.actors[idx].body);
        for (id, def, pos, holder) in before {
            if self.actors[idx].body.part(id).is_some() {
                continue;
            }
            // Bone knit will crawl it back on: no regrowth for this one.
            let on_floor = self.floor.iter().any(|(_, p)| p.id == id);
            let knits = knit.is_some_and(|(_, heads_only)| {
                on_floor && (!heads_only || def.category == Category::Head) && def.category != Category::Structural
            });
            // Consumables: a regrowth potion takes the next lost limb, any
            // limb, and moult doesn't get it too.
            let a = &mut self.actors[idx];
            if def.category == Category::Limb && !knits && matches!(a.rules.b2.regrowth, Some(Regrowth::Waiting)) {
                a.rules.b2.regrowth =
                    Some(Regrowth::Growing(LostLimb { def, pos, holder }, crate::consumables::REGROWTH_TURNS));
            } else if def.category == Category::Limb && (!a.is_player() || a.rules.b2.natural.contains(&id)) {
                a.rules.b2.lost.push(LostLimb { def, pos, holder });
            }
            if let Some((turns, _)) = knit.filter(|_| knits) {
                self.rules.b2.crawling.push(Crawl { part: id, owner, holder, turns });
            }
        }
    }

    // ---- Each turn ----

    /// Hook at the end of each of an actor's turns: brood (status damage),
    /// bone-knit parts crawl and reattach, moult regrows a limb.
    pub fn tick_natural_rules(&mut self, idx: usize) {
        if idx >= self.actors.len() || self.state != RunState::Playing {
            return;
        }
        self.scatter_brood(idx);
        self.crawl_parts_back(idx);
        self.moult_limb(idx);
        self.regrow_from_potion(idx);
    }

    /// A regrowth potion's limb (consumables): one owner turn closer, and
    /// at 0 it regrows at full HP in its old slot (or any free limb slot),
    /// as moult does. With nowhere to go it waits for a free slot.
    fn regrow_from_potion(&mut self, idx: usize) {
        let Some(Regrowth::Growing(lost, turns)) = &mut self.actors[idx].rules.b2.regrowth else { return };
        if *turns > 1 {
            *turns -= 1;
            return;
        }
        *turns = 0;
        let lost = lost.clone();
        let Some((holder, slot)) = place_for_part(&self.actors[idx].body, lost.holder, Category::Limb) else { return };
        let id = self.ids.next();
        let is_player = self.actors[idx].is_player();
        let mut part = if is_player { Part::grown(id, lost.def) } else { Part::new(id, lost.def, lost.pos) };
        part.pos = lost.pos;
        if self.actors[idx].body.attach(holder, slot, part).is_err() {
            return;
        }
        self.actors[idx].rules.b2.regrowth = None;
        if is_player {
            self.actors[0].rules.b2.natural.push(id);
        }
        let a = &self.actors[idx];
        let line = if is_player {
            format!("You regrow your {}!", lost.def.name)
        } else {
            format!("The {} regrows its {}!", a.name(), lost.def.name)
        };
        if !self.unseen(idx) {
            self.say_unmuted(line);
        }
    }

    /// This owner's crawling parts move a tile toward it, count down, and
    /// reattach once their time is up and they are next to it. Parts
    /// picked up, mulched or grafted by anyone stop being tracked.
    fn crawl_parts_back(&mut self, idx: usize) {
        if self.rules.b2.crawling.is_empty() {
            return;
        }
        let owner = self.actors[idx].id;
        let (floor, actors) = (&self.floor, &self.actors);
        self.rules
            .b2
            .crawling
            .retain(|c| floor.iter().any(|(_, p)| p.id == c.part) && actors.iter().any(|a| a.id == c.owner));
        let mine: Vec<usize> =
            (0..self.rules.b2.crawling.len()).filter(|i| self.rules.b2.crawling[*i].owner == owner).collect();
        if mine.is_empty() {
            return;
        }
        let target = self.actors[idx].pos;
        let still_loose: Vec<PartId> = mine.iter().map(|i| self.rules.b2.crawling[*i].part).collect();
        let mut done: Vec<PartId> = Vec::new();
        let mut attached = false;
        for i in mine {
            let Some(fi) = self.floor.iter().position(|(_, p)| p.id == self.rules.b2.crawling[i].part) else {
                continue;
            };
            let at = self.floor[fi].0;
            // One tile closer, round walls.
            let step = DIRECTIONS
                .iter()
                .map(|(dx, dy)| (at.0 + dx, at.1 + dy))
                .filter(|p| self.map.is_walkable(p.0, p.1))
                .min_by_key(|p| (distance(*p, target), (p.0 - target.0).pow(2) + (p.1 - target.1).pow(2)))
                .filter(|p| distance(*p, target) < distance(at, target));
            if let Some(p) = step {
                self.floor[fi].0 = p;
            }
            let c = &mut self.rules.b2.crawling[i];
            c.turns = c.turns.saturating_sub(1);
            // One reattaches per turn: floor indices move when it does.
            if attached || c.turns > 0 || distance(self.floor[fi].0, target) > 1 {
                continue;
            }
            // Wait for the part it hangs from to get back first.
            if c.holder.is_some_and(|(h, _)| still_loose.contains(&h) && !done.contains(&h)) {
                continue;
            }
            let c = c.clone();
            let place = place_for_part(&self.actors[idx].body, c.holder, self.floor[fi].1.category());
            done.push(c.part);
            // Nowhere to go: it stops crawling and lies there.
            let Some((holder, slot)) = place else { continue };
            let (_, part) = self.floor.remove(fi);
            let part_name = part.name();
            if self.actors[idx].body.attach(holder, slot, part.clone()).is_err() {
                self.floor.push((target, part));
                continue;
            }
            attached = true;
            let a = &self.actors[idx];
            let line = if a.is_player() {
                format!("Your {part_name} crawls back and knits onto you!")
            } else {
                format!("The {}'s {part_name} crawls back and knits on again!", a.name())
            };
            if !self.unseen(idx) {
                self.say_unmuted(line);
            }
        }
        self.rules.b2.crawling.retain(|c| !done.contains(&c.part));
    }

    /// Moult: every N of its turns, one lost limb regrows at full HP in
    /// its old slot (or any free limb slot).
    fn moult_limb(&mut self, idx: usize) {
        let a = &self.actors[idx];
        let Some(t) = moult_period(&a.body) else { return };
        let turns = self.turns_of(a);
        if a.rules.b2.lost.is_empty() || turns == 0 || !turns.is_multiple_of(t as u64) {
            return;
        }
        let pick = a
            .rules
            .b2
            .lost
            .iter()
            .enumerate()
            .find_map(|(i, l)| place_for_part(&a.body, l.holder, Category::Limb).map(|place| (i, place)));
        let Some((i, (holder, slot))) = pick else { return };
        let lost = self.actors[idx].rules.b2.lost.remove(i);
        let id = self.ids.next();
        let is_player = self.actors[idx].is_player();
        // The player's new limb brings only its own slots, like any part
        // arriving on the player; creatures keep full templates.
        let mut part = if is_player { Part::grown(id, lost.def) } else { Part::new(id, lost.def, lost.pos) };
        part.pos = lost.pos;
        if self.actors[idx].body.attach(holder, slot, part).is_err() {
            return;
        }
        if is_player {
            self.actors[0].rules.b2.natural.push(id);
        }
        let a = &self.actors[idx];
        let line = if is_player {
            format!("You moult and regrow your {}!", lost.def.name)
        } else {
            format!("The {} moults and regrows its {}!", a.name(), lost.def.name)
        };
        if !self.unseen(idx) {
            self.say_unmuted(line);
        }
    }
}

// ---- Test helpers (src/tests/b2_special_tests.rs) ----
#[cfg(test)]
impl Game {
    /// One enemy turn for the actor at `idx`, as the scheduler runs it.
    pub fn test_b2_enemy_act(&mut self, idx: usize) {
        self.enemy_act(idx);
        self.mute = false;
        self.reveal_hidden_near();
    }

    /// Who the actor at `idx` would fight this turn, if anyone.
    pub fn test_b2_fight_target(&mut self, idx: usize) -> Option<u32> {
        match self.plan(idx) {
            super::ai_act::Plan::Fight(t) => Some(self.actors[t].id),
            _ => None,
        }
    }

    /// Put a status on the actor at `idx` for sure.
    pub fn test_b2_inflict(&mut self, idx: usize, kind: StatusKind) -> bool {
        let i = crate::status::Inflict::new(kind, 1, 3);
        self.inflict(idx, i, "test", "the test", None)
    }

    /// A sure hit from `att` on `def` with its first attack.
    pub fn test_b2_strike(&mut self, att: usize, def: usize) -> Option<i32> {
        let atk = self.actors[att].body.attacks().remove(0);
        self.strike(att, def, &atk, None, 100)
    }
}
