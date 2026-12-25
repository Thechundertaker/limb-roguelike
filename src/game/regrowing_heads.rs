//! Group D2 game rules (roster batch 3): many-headed bumps and regrowing
//! heads. The body side is in `src/creatures/effects_d2.rs`. Each hook here
//! is one call from shared code (`bump_attacks`, `cut`, the turn loops,
//! `Actor::reactive_statuses`). All numbers GUESS.

use super::*;

/// Heads waiting to grow back, kept on `Actor::d2`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct D2State {
    pub regrow: Vec<Regrow>,
}

/// Heads that grow on the actor's torso when `turns` of its own turns have
/// passed.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Regrow {
    pub turns: u32,
    pub count: u32,
    #[serde(with = "crate::save::by_name")]
    pub def: &'static body::PartDef,
}

impl Actor {
    /// Pending regrowth for the sidebar and hover panel ("2 heads
    /// regrowing (3 turns)").
    pub fn d2_statuses(&self) -> Vec<String> {
        self.rules
            .d2
            .regrow
            .iter()
            .map(|r| {
                let s = if r.count == 1 { "" } else { "s" };
                format!("{} head{s} regrowing ({})", r.count, super::status_fx::turns_text(r.turns))
            })
            .collect()
    }
}

impl Game {
    /// Each head's best attack, by expected damage (`values`, one per
    /// preview: `Game::preview_values`, with the element multiplier), as
    /// indices into `previews` (body order).
    pub(super) fn head_attacks_d2(&self, body: &Body, previews: &[AttackPreview], values: &[f32]) -> Vec<usize> {
        let expected = |i: usize| values[i];
        let mut per_head: Vec<(PartId, usize)> = Vec::new();
        for (i, p) in previews.iter().enumerate() {
            let src = p.attack.source;
            if !body.part(src).is_some_and(|h| h.category() == Category::Head) {
                continue;
            }
            match per_head.iter_mut().find(|(h, _)| *h == src) {
                Some(entry) if expected(i) > expected(entry.1) => entry.1 = i,
                Some(_) => {}
                None => per_head.push((src, i)),
            }
        }
        per_head.into_iter().map(|(_, i)| i).collect()
    }

    /// Hook at the top of `cut`: the heads the actor has before a part
    /// comes off, but for alien ones, which never grow back.
    pub(super) fn d2_heads(&self, idx: usize) -> Vec<(PartId, &'static body::PartDef)> {
        self.actors[idx].body.heads_d2().into_iter().filter(|(_, d)| d.alien.is_none()).collect()
    }

    /// Hook in `cut` once the actor has survived losing a part: with
    /// regrowth stumps, each head lost starts growing back.
    pub(super) fn d2_after_cut(&mut self, idx: usize, before: Vec<(PartId, &'static body::PartDef)>) {
        let a = &self.actors[idx];
        let Some(((delay, count, _), _)) = a.body.regrowth_d2() else { return };
        let lost: Vec<&'static body::PartDef> =
            before.into_iter().filter(|(id, _)| a.body.part(*id).is_none()).map(|(_, d)| d).collect();
        if lost.is_empty() {
            return;
        }
        let stump = a.owned("neck stump");
        for def in lost {
            self.message(format!("{stump} starts to regrow: {count} {}s in {delay} turns.", def.name));
            self.actors[idx].rules.d2.regrow.push(Regrow { turns: delay, count, def });
        }
    }

    /// Hook at the end of each of an actor's turns: pending heads count
    /// down and grow, on the structural part holding the stumps (growing
    /// head slots as needed), up to the cap.
    pub(crate) fn tick_regrowing_heads(&mut self, idx: usize) {
        // Extras pass: regrowth waits while fire has the stumps doused.
        if self.actors[idx].rules.d2.regrow.is_empty() || self.actors[idx].body.regrowth_shut_down() {
            return;
        }
        let mut ready = Vec::new();
        self.actors[idx].rules.d2.regrow.retain_mut(|r| {
            r.turns = r.turns.saturating_sub(1);
            if r.turns == 0 {
                ready.push((r.count, r.def));
            }
            r.turns > 0
        });
        for (count, def) in ready {
            let a = &self.actors[idx];
            let who = if a.is_player() { "You grow".to_string() } else { format!("The {} grows", a.name()) };
            let Some(((_, _, cap), torso)) = a.body.regrowth_d2() else { return };
            let have = a.body.heads_d2().len() as u32;
            let n = count.min(cap.saturating_sub(have));
            if n == 0 {
                self.message(format!("{who} no more heads: it has {have}, the most it can."));
                continue;
            }
            for _ in 0..n {
                // The player's new heads bring only their own slots, like
                // any part arriving on the player (Chig 2026-12-15: layout
                // vs own slots); creatures keep full templates.
                // A head slot the player's torso grows for one belongs to
                // that head and goes with it (`SlotOrigin::Regrown`, Chig
                // 2026-12-15 22:38); a creature's stays (`Body::add`).
                let id = self.ids().next();
                if self.actors[idx].is_player() {
                    self.actors[idx].body.add_regrown(Part::grown(id, def), torso);
                } else {
                    self.actors[idx].body.add(Part::new(id, def, LimbPos::Lower), Some(torso));
                }
            }
            let s = if n == 1 { "" } else { "s" };
            self.message(format!("{who} {n} new {}{s}! ({} heads)", def.name, have + n));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::serpents_d2::{HYDRA_HEAD, REGROWTH_STUMPS};
    use crate::test_util::{human_game, logged};

    fn heads(g: &Game, idx: usize) -> Vec<PartId> {
        g.actors[idx].body.heads_d2().into_iter().map(|(id, _)| id).collect()
    }

    #[test]
    fn every_head_joins_a_bump() {
        let mut g = human_game(1);
        let id = g.place_only_enemy(Species::Cerberus, (4, 4));
        let c = g.actor(id).unwrap();
        let attacks = c.body.attacks();
        let bump = g.bump_attacks(c, g.player());
        let bites = bump.iter().filter(|i| attacks[**i].verb == "bite").count();
        assert_eq!(bites, 3);
        // Two of the four legs' claws join too.
        assert_eq!(bump.iter().filter(|i| attacks[**i].verb == "claw").count(), 2);
    }

    #[test]
    fn a_player_with_a_grafted_second_head_bites_twice() {
        let mut g = human_game(1);
        let id = g.place_only_enemy(Species::Rat, (4, 4));
        let torso = g.player().body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
        let head = Part::new(g.ids().next(), &HYDRA_HEAD, LimbPos::Lower);
        g.actors[0].body.add(head, Some(torso));
        let me = g.player();
        let attacks = me.body.attacks();
        let verbs: Vec<&str> = g.bump_attacks(me, g.actor(id).unwrap()).iter().map(|i| attacks[*i].verb).collect();
        assert!(verbs.contains(&"headbutt") && verbs.contains(&"bite"), "{verbs:?}");
    }

    #[test]
    fn a_hydra_regrows_two_heads_for_one_after_five_turns() {
        let mut g = human_game(2);
        let id = g.place_only_enemy(Species::Hydra, (6, 4));
        let idx = g.index_of(id).unwrap();
        let hs = heads(&g, idx);
        assert_eq!(hs.len(), 5);
        // Destroy a head on the torso (not the root).
        let victim = hs[1];
        g.actors[idx].body.part_mut(victim).unwrap().hp = 0;
        g.cut(idx, victim, "test", Cut::Destroy);
        assert_eq!(heads(&g, idx).len(), 4);
        assert!(logged(&g, "neck stump starts to regrow: 2 hydra heads in 5 turns"));
        assert_eq!(g.actors[idx].d2_statuses(), vec!["2 heads regrowing (5 turns)".to_string()]);
        for _ in 0..4 {
            g.tick_regrowing_heads(idx);
        }
        assert_eq!(heads(&g, idx).len(), 4);
        assert_eq!(g.actors[idx].d2_statuses(), vec!["2 heads regrowing (1 turn)".to_string()]);
        g.tick_regrowing_heads(idx);
        assert_eq!(heads(&g, idx).len(), 6);
        assert!(g.actors[idx].d2_statuses().is_empty());
        assert!(logged(&g, "The hydra grows 2 new hydra heads! (6 heads)"));
        // The new heads bite in its bump.
        let h = &g.actors[idx];
        let attacks = h.body.attacks();
        let bites = g.bump_attacks(h, g.player()).iter().filter(|i| attacks[**i].verb == "bite").count();
        assert_eq!(bites, 6);
    }

    #[test]
    fn hydra_heads_stop_at_nine() {
        let mut g = human_game(3);
        let id = g.place_only_enemy(Species::Hydra, (6, 4));
        let idx = g.index_of(id).unwrap();
        for _ in 0..4 {
            let victim = heads(&g, idx)[1];
            g.cut(idx, victim, "test", Cut::Sever);
        }
        assert_eq!(heads(&g, idx).len(), 1);
        for _ in 0..5 {
            g.tick_regrowing_heads(idx);
        }
        assert_eq!(heads(&g, idx).len(), 9);
        let torso = g.actors[idx].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
        assert!(torso.slots.len() > torso.def.slots.len(), "grew head slots");
        // Losing another still lives, but no more fit.
        let victim = heads(&g, idx)[1];
        g.cut(idx, victim, "test", Cut::Sever);
        for _ in 0..5 {
            g.tick_regrowing_heads(idx);
        }
        assert_eq!(heads(&g, idx).len(), 9);
    }

    #[test]
    fn a_dead_hydra_regrows_nothing_and_stumps_alone_do_nothing_else() {
        let mut g = human_game(4);
        // A player with grafted stumps regrows a lost head too.
        let torso = g.player().body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
        let stumps = Part::new(g.ids().next(), &REGROWTH_STUMPS, LimbPos::Lower);
        g.actors[0].body.add(stumps, Some(torso));
        let extra = Part::new(g.ids().next(), &HYDRA_HEAD, LimbPos::Lower);
        g.actors[0].body.add(extra, Some(torso));
        let bitey = heads(&g, 0)[1];
        g.cut(0, bitey, "test", Cut::Sever);
        assert!(logged(&g, "Your neck stump starts to regrow"));
        assert_eq!(g.player().d2_statuses().len(), 1);
        // A hand coming off doesn't start anything.
        let hand = g.player().body.hands()[0];
        g.cut(0, hand, "test", Cut::Sever);
        assert_eq!(g.player().d2_statuses().len(), 1);
    }
}
