//! Item generation, scope B: the hit and turn rules of worn and held gear.
//! Held shields and Deflecting stopping shots, Thorned pricking melee
//! attackers, status wards, Conspicuous and Hushed, and the turn affixes
//! (Regrowing, Moulting, and the Rejecting and Draining downsides). The
//! body-side numbers are in `src/item_body.rs`. All numbers GUESS unless
//! the handoff gives them.

use std::collections::HashMap;

use super::natural_rules::{place_for_part, B2CutInfo, LostLimb};
use super::*;
use crate::item_body::THORNED_CHANCE;
use crate::item_roll::{Affix, Downside};
use crate::status::StatusKind;

/// Turns between Regrowing heals (handoff: 1 HP every 6 turns).
pub const REGROW_TURNS: u64 = 6;
/// Turns between Draining's lost HP (handoff: 1 HP every 10 turns).
pub const DRAIN_TURNS: u64 = 10;
/// Acceptance a Rejecting item takes off its part each turn (handoff: 1%).
pub const REJECT_PER_TURN: f32 = 0.01;
/// Turns until a limb lost under Moulting armour regrows (handoff: 30).
pub const MOULT_TURNS: u32 = 30;

/// Moulting armour's state for one actor.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Moult {
    /// The floor it last started a regrowth on (once per floor).
    pub used_floor: Option<u32>,
    /// The limb regrowing and the owner turns left.
    pub growing: Option<(LostLimb, u32)>,
}

/// Item state kept on `Game::item_def`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ItemDefState {
    /// Moulting armour, by actor id.
    #[serde(with = "crate::save::by_name")]
    pub moult: HashMap<u32, Moult>,
}

impl Game {
    /// A ranged hit that rolled to land on `def`: its best held shield may
    /// block it outright (`ShieldDef::block`%), else Deflecting gear may
    /// turn it (10% x P). True if it was stopped (it counts as a miss).
    /// Rolls nothing for a body with neither.
    pub(super) fn gear_blocks_shot(&mut self, att: usize, def: usize, atk: &Attack) -> bool {
        if atk.range.is_none() {
            return false;
        }
        let body = &self.actors[def].body;
        let shield = body.shield_block();
        let deflect = body.deflect_chance();
        let player = self.actors[def].is_player();
        let what = if self.actors[att].is_player() { "your" } else { "the" };
        if let Some((block, name)) = shield {
            if self.rng.percent(block) {
                let who = self.subject(def);
                let (verb, owner) = if player { ("block", "your") } else { ("blocks", "its") };
                self.message(format!("{who} {verb} {what} {} with {owner} {name} ({block}%).", atk.source_name));
                return true;
            }
        }
        if deflect > 0 && self.rng.percent(deflect) {
            let whose =
                if player { "your gear".to_string() } else { format!("the {}'s gear", self.actors[def].name()) };
            self.message(format!("{} {} is deflected by {whose} ({deflect}%).", capitalised(what), atk.source_name));
            return true;
        }
        false
    }

    /// After a melee hit lands: Thorned gear on the defender hurts the
    /// attacking part on `THORNED_CHANCE` percent of hits (P each, less
    /// that part's protection).
    pub(super) fn gear_thorns(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        if atk.range.is_some() || self.state != RunState::Playing {
            return;
        }
        let (Some(att), Some(def)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
        let thorns = self.actors[def].body.thorned();
        if thorns <= 0 || !self.rng.percent(THORNED_CHANCE) {
            return;
        }
        let a = &self.actors[att];
        let Some(part) = a.body.part(atk.source) else { return };
        let dmg = (thorns - a.body.protection(atk.source)).max(0);
        let whose = a.owned(part.name());
        let owner = if self.actors[def].is_player() {
            "your".to_string()
        } else {
            format!("the {}'s", self.actors[def].name())
        };
        self.message(format!("{whose} takes {dmg} from {owner} thorned gear."));
        if dmg > 0 && self.actors[att].body.damage(atk.source, dmg) {
            let killer = self.actors[def].name();
            self.cut(att, atk.source, killer, Cut::Destroy);
        }
        self.note_limbs(att);
    }

    /// Whether worn or held gear of the actor at `victim` wards off a
    /// status of `kind` (logged when seen).
    pub(super) fn ward_blocks(&mut self, victim: usize, kind: StatusKind) -> bool {
        if !self.actors[victim].body.gear_wards(kind) {
            return false;
        }
        if !self.unseen(victim) {
            let who = self.subject(victim);
            let verb = if self.actors[victim].is_player() { "are" } else { "is" };
            self.message(format!(
                "{who} {verb} warded against {} by {} gear.",
                kind.adjective(),
                if verb == "are" { "your" } else { "its" }
            ));
        }
        true
    }

    /// Tiles further (or, negative, closer) the looker `a` notices a body
    /// standing on `pos` from: Conspicuous and Hushed gear.
    pub(super) fn notice_shift_from_gear(&self, a: usize, pos: (i32, i32)) -> i32 {
        self.actors
            .iter()
            .enumerate()
            .find(|(i, o)| *i != a && o.pos == pos)
            .map_or(0, |(_, o)| o.body.gear_notice_shift())
    }

    /// In `cut`, once the actor survived: a limb lost while it wears
    /// Moulting armour starts to regrow (once per floor).
    pub(super) fn worn_gear_after_cut(&mut self, idx: usize, info: &B2CutInfo) {
        let a = &self.actors[idx];
        if !a.body.all_gear().any(|(g, _)| g.has(Affix::Moulting)) {
            return;
        }
        let id = a.id;
        let depth = self.depth;
        let state = self.item_def.moult.entry(id).or_default();
        if state.used_floor == Some(depth) || state.growing.is_some() {
            return;
        }
        let lost = info.iter().find(|(pid, def, _, _)| def.category == Category::Limb && a.body.part(*pid).is_none());
        let Some((_, def, pos, holder)) = lost else { return };
        state.used_floor = Some(depth);
        state.growing = Some((LostLimb { def, pos: *pos, holder: *holder }, MOULT_TURNS));
        if !self.unseen(idx) {
            let line = if a.is_player() {
                format!("Your armour begins to moult: your {} will regrow.", def.name)
            } else {
                format!("The {}'s armour begins to moult.", a.name())
            };
            self.message(line);
        }
    }

    /// At the end of each of an actor's turns: Regrowing heals its part,
    /// Draining bleeds it (never below 1 HP, GUESS), Rejecting wears its
    /// acceptance down, and moulting armour counts down its limb.
    pub(super) fn worn_gear_turn_end(&mut self, id: u32) {
        let Some(idx) = self.index_of(id) else { return };
        if self.state != RunState::Playing {
            return;
        }
        let turns = self.turns_of(&self.actors[idx]);
        let effects: Vec<(PartId, usize, usize, usize)> = self.actors[idx]
            .body
            .all_gear()
            .map(|(g, p)| {
                (
                    p,
                    g.count(Affix::Regrowing),
                    g.downside_count(Downside::Draining),
                    g.downside_count(Downside::Rejecting),
                )
            })
            .filter(|(_, r, d, j)| r + d + j > 0)
            .collect();
        for (part, regrow, drain, reject) in effects {
            let Some(p) = self.actors[idx].body.part_mut(part) else { continue };
            if reject > 0 {
                p.acceptance = (p.acceptance - REJECT_PER_TURN * reject as f32).max(0.0);
                p.hp = p.hp.min(p.max_hp());
            }
            if regrow > 0 && turns > 0 && turns.is_multiple_of(REGROW_TURNS) {
                p.hp = (p.hp + regrow as i32).min(p.max_hp());
            }
            if drain > 0 && turns > 0 && turns.is_multiple_of(DRAIN_TURNS) && p.hp > 1 {
                p.hp = (p.hp - drain as i32).max(1);
                let name = p.name();
                if self.actors[idx].is_player() {
                    self.message(format!("Your gear drains your {name}."));
                }
            }
        }
        self.moult_armour_limb(idx);
    }

    /// Moulting armour's limb: one owner turn closer, and at 0 it regrows
    /// at full HP in its old slot (or any free limb slot), as moult does.
    fn moult_armour_limb(&mut self, idx: usize) {
        let id = self.actors[idx].id;
        let Some(Moult { growing: Some((lost, turns)), .. }) = self.item_def.moult.get_mut(&id) else { return };
        if *turns > 1 {
            *turns -= 1;
            return;
        }
        *turns = 0;
        let lost = lost.clone();
        let Some((holder, slot)) = place_for_part(&self.actors[idx].body, lost.holder, Category::Limb) else { return };
        let pid = self.ids.next();
        let is_player = self.actors[idx].is_player();
        let mut part = if is_player { Part::grown(pid, lost.def) } else { Part::new(pid, lost.def, lost.pos) };
        part.pos = lost.pos;
        if self.actors[idx].body.attach(holder, slot, part).is_err() {
            return;
        }
        if let Some(m) = self.item_def.moult.get_mut(&id) {
            m.growing = None;
        }
        if is_player {
            self.actors[0].rules.b2.natural.push(pid);
        }
        if !self.unseen(idx) {
            let a = &self.actors[idx];
            let line = if is_player {
                format!("You moult and regrow your {}!", lost.def.name)
            } else {
                format!("The {} moults and regrows its {}!", a.name(), lost.def.name)
            };
            self.message(line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{HUMAN_ARM, HUMAN_TORSO};
    use crate::item_body::tests::{creature_with, gear_with};
    use crate::item_roll::Ward;
    use crate::items;
    use crate::test_util::{bare_arena, spawn, sturdy_player, tough};

    fn find_def(b: &Body, def: &'static crate::body::PartDef) -> PartId {
        b.parts.iter().find(|p| std::ptr::eq(p.def, def)).unwrap().id
    }

    fn shot(source: PartId) -> Attack {
        Attack {
            source,
            source_name: "test dart",
            verb: "shoot",
            damage: (1, 1),
            size: 1,
            accuracy: 0,
            damage_type: DamageType::Sharp,
            element: None,
            weapon: None,
            helpers: Vec::new(),
            range: Some(items::RangeDef { min: 1, max: 10, falloff: 0.0 }),
        }
    }

    /// Blocks out of `n` sure ranged hits on the player.
    fn blocked(g: &mut Game, e: usize, n: usize) -> usize {
        let src = g.actors[e].body.parts[0].id;
        (0..n).filter(|_| g.strike(e, 0, &shot(src), None, 100).is_none()).count()
    }

    #[test]
    fn a_held_shield_blocks_about_its_share_of_shots() {
        let mut g = bare_arena(3, (3, 7));
        sturdy_player(&mut g);
        let e = spawn(&mut g, Species::Rat, (6, 7));
        assert_eq!(blocked(&mut g, e, 50), 0);
        let h = g.actors[0].body.hands()[0];
        let tower = gear_with(&mut g.ids, &items::TOWER_SHIELD, &[]);
        g.actors[0].body.hold(h, tower).unwrap();
        let n = blocked(&mut g, e, 400);
        assert!((100..=220).contains(&n), "40% of 400, got {n}");
        assert!(crate::test_util::logged(&g, "block the test dart with your"));
        // Melee is never blocked.
        let atk = Attack { range: None, ..shot(g.actors[e].body.parts[0].id) };
        assert!((0..50).all(|_| g.strike(e, 0, &atk, None, 100).is_some()));
    }

    #[test]
    fn deflecting_turns_shots() {
        let mut g = bare_arena(3, (3, 7));
        sturdy_player(&mut g);
        let e = spawn(&mut g, Species::Rat, (6, 7));
        let torso = find_def(&g.actors[0].body, &HUMAN_TORSO);
        // Ten Deflecting at P = 1: capped at 95%.
        let shirt = gear_with(&mut g.ids, &items::MAIL_SHIRT, &[Affix::Deflecting; 10]);
        g.actors[0].body.wear(torso, shirt).unwrap();
        assert_eq!(g.actors[0].body.deflect_chance(), 95);
        assert!(blocked(&mut g, e, 100) >= 80);
    }

    #[test]
    fn thorned_gear_pricks_a_melee_attacker() {
        let mut g = bare_arena(3, (3, 7));
        sturdy_player(&mut g);
        let e = spawn(&mut g, Species::Rat, (4, 7));
        tough(&mut g, e);
        let torso = find_def(&g.actors[0].body, &HUMAN_TORSO);
        let shirt = gear_with(&mut g.ids, &items::MAIL_SHIRT, &[Affix::Thorned, Affix::Thorned, Affix::Thorned]);
        g.actors[0].body.wear(torso, shirt).unwrap();
        let atk = g.actors[e].body.attacks().remove(0);
        let prot = g.actors[e].body.protection(atk.source);
        let hurt = (3 - prot).max(0);
        assert!(hurt > 0);
        let mut answered = 0;
        for _ in 0..400 {
            g.actors[e].body.part_mut(atk.source).unwrap().hp = 50;
            g.actors[0].body.part_mut(torso).unwrap().hp = 1000;
            let mb = g.melee_before(e, 0);
            let dealt = g.strike(e, 0, &atk, Some(torso), 100);
            g.after_melee(mb, &atk, dealt);
            let lost = 50 - g.actors[e].body.part(atk.source).unwrap().hp;
            assert!(lost == 0 || lost == hurt, "lost {lost}");
            answered += (lost > 0) as i32;
        }
        // Half the hits, give or take 4 standard errors.
        assert!((160..=240).contains(&answered), "{answered} of 400 hits answered");
        assert!(crate::test_util::logged(&g, "thorned gear"));
    }

    #[test]
    fn wards_block_statuses_and_element_bane_hurts_more() {
        let mut g = bare_arena(3, (3, 7));
        let head = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
        let cap = gear_with(&mut g.ids, &items::CAP, &[Affix::Ward(Ward::Bleed)]);
        g.actors[0].body.wear(head, cap).unwrap();
        let bleed = crate::status::Inflict::new(StatusKind::Bleed, 1, 3);
        assert!(!g.inflict(0, bleed, "test", "the test", None));
        assert!(!g.actors[0].status.has(StatusKind::Bleed));
        let poison = crate::status::Inflict::new(StatusKind::Poison, 1, 3);
        assert!(g.inflict(0, poison, "test", "the test", None));
        // Element-bane: +50% from fire.
        assert_eq!(g.elem_hit_damage(0, Some(Element::Fire), 10), (10, None));
        let torso = find_def(&g.actors[0].body, &HUMAN_TORSO);
        let shirt = creature_with(&mut g.ids, &items::MAIL_SHIRT, Affix::Sturdy, Downside::ElementBane(Element::Fire));
        g.actors[0].body.wear(torso, shirt).unwrap();
        assert_eq!(g.elem_hit_damage(0, Some(Element::Fire), 10), (15, None));
        assert_eq!(g.elem_hit_damage(0, None, 10), (10, None));
    }

    #[test]
    fn hushed_creatures_are_noticed_a_tile_later_and_conspicuous_further() {
        let mut g = bare_arena(3, (13, 7));
        let e = spawn(&mut g, Species::Rat, (20, 7));
        let v = g.actor_vision(&g.actors[e]);
        let me = g.actors[0].pos;
        g.actors[e].pos = (me.0 + v, me.1);
        assert!(g.sees(e, me));
        let head = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
        let cap = gear_with(&mut g.ids, &items::CAP, &[Affix::Hushed]);
        g.actors[0].body.wear(head, cap).unwrap();
        assert!(!g.sees(e, me), "hushed: seen 1 tile later");
        g.actors[e].pos = (me.0 + v - 1, me.1);
        assert!(g.sees(e, me));
        // Conspicuous (+2) on top: seen from v + 1.
        let h = g.actors[0].body.hands()[0];
        let glove = creature_with(&mut g.ids, &items::GAUNTLET, Affix::Sturdy, Downside::Conspicuous);
        g.actors[0].body.wear(h, glove).unwrap();
        g.actors[e].pos = (me.0 + v + 1, me.1);
        assert!(g.sees(e, me));
        g.actors[e].pos = (me.0 + v + 2, me.1);
        assert!(!g.sees(e, me));
    }

    /// One player turn of the item turn hook.
    fn turn(g: &mut Game) {
        g.player_turns += 1;
        g.worn_gear_turn_end(PLAYER_ID);
    }

    #[test]
    fn regrowing_draining_and_rejecting() {
        let mut g = bare_arena(3, (3, 7));
        let hands = g.actors[0].body.hands();
        let b = hands[1];
        let torso = find_def(&g.actors[0].body, &HUMAN_TORSO);
        let regrow = gear_with(&mut g.ids, &items::MAIL_SHIRT, &[Affix::Regrowing]);
        g.actors[0].body.wear(torso, regrow).unwrap();
        let drain = creature_with(&mut g.ids, &items::GAUNTLET, Affix::Sturdy, Downside::Draining);
        g.actors[0].body.wear(b, drain).unwrap();
        let max_b = g.actors[0].body.part(b).unwrap().max_hp();
        g.actors[0].body.part_mut(torso).unwrap().hp = 1;
        g.player_turns = 0;
        for _ in 0..30 {
            turn(&mut g);
        }
        assert_eq!(g.actors[0].body.part(torso).unwrap().hp, 1 + 5, "1 HP every 6 turns");
        assert_eq!(g.actors[0].body.part(b).unwrap().hp, max_b - 3, "1 HP every 10 turns");
        // Rejecting: 1% acceptance a turn, never below 0.
        let shirt = creature_with(&mut g.ids, &items::MAIL_SHIRT, Affix::Sturdy, Downside::Rejecting);
        g.actors[0].body.wear(torso, shirt).unwrap();
        g.actors[0].body.part_mut(torso).unwrap().acceptance = 0.5;
        turn(&mut g);
        let acc = g.actors[0].body.part(torso).unwrap().acceptance;
        assert!((acc - 0.49).abs() < 1e-5, "{acc}");
        // Draining never takes the last HP.
        g.actors[0].body.part_mut(b).unwrap().hp = 1;
        for _ in 0..20 {
            turn(&mut g);
        }
        assert_eq!(g.actors[0].body.part(b).unwrap().hp, 1);
    }

    #[test]
    fn moulting_armour_regrows_the_next_lost_limb_once_a_floor() {
        let mut g = bare_arena(3, (3, 7));
        let torso = find_def(&g.actors[0].body, &HUMAN_TORSO);
        let shirt = gear_with(&mut g.ids, &items::MAIL_SHIRT, &[Affix::Moulting]);
        g.actors[0].body.wear(torso, shirt).unwrap();
        let arms = |g: &Game| g.actors[0].body.parts.iter().filter(|p| std::ptr::eq(p.def, &HUMAN_ARM)).count();
        let arm = find_def(&g.actors[0].body, &HUMAN_ARM);
        g.sever(0, arm, "test");
        assert_eq!(arms(&g), 1);
        for _ in 0..MOULT_TURNS - 1 {
            turn(&mut g);
        }
        assert_eq!(arms(&g), 1, "not yet");
        turn(&mut g);
        assert_eq!(arms(&g), 2, "regrown after 30 turns");
        assert!(crate::test_util::logged(&g, "You moult and regrow your human arm!"));
        // Once a floor: the next one stays lost.
        let arm = find_def(&g.actors[0].body, &HUMAN_ARM);
        g.sever(0, arm, "test");
        for _ in 0..MOULT_TURNS + 5 {
            turn(&mut g);
        }
        assert_eq!(arms(&g), 1);
    }

    #[test]
    fn creature_points_and_threat_count_their_gear() {
        let mut g = bare_arena(3, (3, 7));
        g.enemy_gear_chance = 100;
        let mut armed = 0;
        for i in 0..20 {
            let id = g.add_test_enemy(Species::Ape, (10 + i, 7));
            let a = g.actor(id).unwrap();
            let gear = a.body.gear_points();
            assert!((a.points - (a.body.total_points() + gear)).abs() < 1e-4);
            if gear > 0.0 {
                armed += 1;
            }
        }
        assert!(armed > 0, "some apes got gear");
    }
}
