//! Roster batch 3, group D3: the game rules for one-off special extras.
//! The ash heart (a phoenix rises once from its ashes), the head bowl (a
//! hit on the kappa's head spills its water) and the thieving crop (a crow
//! snatches gear off the floor and flees with it). Parts and body helpers
//! are in `src/creatures/effects_d3.rs`. Each hook here is called from one
//! line in `game.rs`. All numbers GUESS.

use super::*;

/// Per-actor state for group D3, kept on `Actor::d3`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct D3State {
    /// The gear a thieving crop holds (one item at a time).
    pub carrying: Option<Gear>,
    /// It has risen from its ashes once (a phoenix).
    pub risen: bool,
}

impl Actor {
    /// Group D3 lines for the hover panel ("carrying a short sword").
    pub fn d3_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(g) = &self.rules.d3.carrying {
            out.push(format!("carrying {}", floors::with_article(&g.label())));
        }
        if self.body.ash_heart().is_some() {
            let who = if self.is_player() { "you rise" } else { "it rises" };
            out.push(format!("ash heart: when killed, {who} again once at half HP"));
        }
        out
    }
}

impl Game {
    /// A hit landed on `target`: if a head bowl sits on it, the water
    /// spills and the bowl is lost.
    pub(super) fn spill_water_bowl(&mut self, def: usize, target: PartId) {
        let Some(bowl) = self.actors[def].body.bowl_on(target) else { return };
        self.actors[def].body.destroy(bowl);
        self.message(format!("The water in {} head bowl spills!", self.owner(def)));
    }

    /// Whatever the creature's crop carried falls where it stands.
    fn drop_swallowed_loot(&mut self, idx: usize) {
        if let Some(g) = self.actors[idx].rules.d3.carrying.take() {
            self.message(format!("The {} drops the {}.", self.actors[idx].name(), g.label()));
            self.floor_gear.push((self.actors[idx].pos, g));
        }
    }

    /// The creature at `idx` was just killed. It drops what its crop
    /// carried; then, if it had an ash heart (`heart`, looked up before the
    /// killing cut) and hasn't risen yet, it rises in a fresh body of its
    /// type at half HP, without the heart but with the guardian seals (`seals`)
    /// it still had. Returns true if it rose: the kill gives no score and
    /// nothing respawns.
    pub(super) fn rise_from_ashes(&mut self, idx: usize, heart: Option<PartId>, seals: usize) -> bool {
        self.drop_swallowed_loot(idx);
        let a = &self.actors[idx];
        let (Some(heart), Some(species)) = (heart, a.species) else { return false };
        if a.rules.d3.risen {
            return false;
        }
        // The heart burns away: it never drops as a loose part.
        self.floor.retain(|(_, p)| p.id != heart);
        // A generated type rises as itself, not as its plain template.
        let mut body = match a.proto.clone() {
            Some(proto) => proto.reissued(&mut self.ids),
            None => species.body(&mut self.ids),
        };
        // Extras pass: the heart's own downside (`OnUse`) on rising.
        let heart_def = body.ash_heart().and_then(|h| body.part(h)).map(|p| p.def);
        if let Some(h) = body.ash_heart() {
            body.destroy(h);
        }
        self.fortify_if_boss(self.actors[idx].id, &mut body);
        body.halve_hp();
        for _ in 0..seals {
            self.add_seal(&mut body);
        }
        let a = &mut self.actors[idx];
        a.body = body;
        a.rules.d3.risen = true;
        a.status = StatusSet::default();
        a.reactive = Reactive::default();
        a.motion = Motion::default();
        let name = a.name();
        self.message(format!("The {name} bursts into flame and rises from its ashes!"));
        if let Some(d) = heart_def {
            self.apply_use_downside_of(idx, d);
        }
        true
    }

    /// The player is about to lose `part` (cut `how`) and with it their
    /// last head. If an ash heart elsewhere on the body would survive the
    /// cut, it burns away instead: the cut doesn't happen, and every part
    /// (the doomed one too) heals to at least half its HP. Returns true if
    /// so (`cut` then does nothing).
    pub(super) fn player_rises_from_ashes(&mut self, idx: usize, part: PartId, how: Cut) -> bool {
        let a = &self.actors[idx];
        if !a.is_player() {
            return false;
        }
        let Some(heart) = a.body.ash_heart() else { return false };
        if a.body.branch(part).contains(&heart) {
            return false;
        }
        let mut after = a.body.clone();
        match how {
            Cut::Sever => drop(after.sever(part)),
            Cut::Destroy => drop(after.destroy(part)),
        }
        if after.is_alive() {
            return false;
        }
        let heart_def = a.body.part(heart).map(|p| p.def);
        let body = &mut self.actors[idx].body;
        // Heal first: a body whose only head sits at 0 HP would be pruned
        // away whole when the heart goes (the engine panic of the
        // 2026-12-19 evaluation).
        for p in body.parts.iter_mut() {
            p.hp = p.hp.max((p.max_hp() + 1) / 2);
        }
        body.destroy(heart);
        self.actors[idx].rules.d3.risen = true;
        self.message(
            "Your ash heart bursts into flame and you rise from your ashes, whole again at half HP!".to_string(),
        );
        if let Some(d) = heart_def {
            self.apply_use_downside_of(idx, d); // extras pass: the heart's downside
        }
        true
    }

    /// A thieving crow's turn: with nothing in its crop it goes for gear
    /// lying in sight and snatches it up; carrying something, it flees
    /// from the player. Returns true if it acted (false: act as usual).
    pub(super) fn thief_act(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        if a.is_player() {
            return false;
        }
        let me = a.pos;
        if !a.body.has_thieving_crop() {
            // The crop is gone: whatever it held falls out.
            self.drop_swallowed_loot(idx);
            return false;
        }
        let vision = self.actor_vision(a);
        let player = self.player().pos;
        if a.rules.d3.carrying.is_some() {
            let sees = distance(me, player) <= vision && self.map.line_of_sight(me, player);
            if !sees {
                return false;
            }
            let step = self.free_steps(idx).max_by_key(|p| distance(*p, player));
            // Cornered: it fights as usual.
            let Some(p) = step.filter(|p| distance(*p, player) > distance(me, player)) else { return false };
            self.actors[idx].pos = p;
            return true;
        }
        if let Some(i) = self.floor_gear.iter().position(|(p, _)| *p == me) {
            let (_, g) = self.floor_gear.remove(i);
            self.message(format!("The {} snatches up the {}!", self.actors[idx].name(), g.label()));
            self.actors[idx].rules.d3.carrying = Some(g);
            return true;
        }
        let goal = self
            .floor_gear
            .iter()
            .map(|(p, _)| *p)
            .filter(|p| distance(me, *p) <= vision && !self.occupied(*p) && self.map.line_of_sight(me, *p))
            .min_by_key(|p| distance(me, *p));
        goal.is_some_and(|goal| self.path_step(idx, goal))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::human;

    fn game_with(species: Species) -> (Game, u32) {
        let mut g = Game::arena(7);
        let body = human(g.ids());
        g.set_player_body(body);
        g.actors[0].pos = (3, 4);
        g.floor_gear.clear();
        let id = g.place_only_enemy(species, (4, 4));
        (g, id)
    }

    fn head_of(g: &Game, id: u32) -> PartId {
        g.actor(id).unwrap().body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id
    }

    #[test]
    fn phoenix_rises_once_without_score() {
        let (mut g, id) = game_with(Species::Phoenix);
        let idx = g.index_of(id).unwrap();
        let head = head_of(&g, id);
        let score = g.score;
        g.cut(idx, head, "you", Cut::Sever);
        let a = g.actor(id).expect("the phoenix rose");
        assert!(a.rules.d3.risen);
        assert!(a.body.ash_heart().is_none());
        assert_eq!(a.body.parts[1].hp, (PHOENIX_TORSO_HP + 1) / 2);
        assert_eq!(g.score, score);
        assert!(g.log.iter().any(|l| l == "The phoenix bursts into flame and rises from its ashes!"));
        assert!(!g.floor.iter().any(|(_, p)| p.def.extra.contains(&ExtraEffect::AshHeart)));
        // The second death is for good.
        let idx = g.index_of(id).unwrap();
        let head = head_of(&g, id);
        g.cut(idx, head, "you", Cut::Sever);
        assert!(g.actor(id).is_none());
        assert!(g.score > score);
    }

    const PHOENIX_TORSO_HP: i32 = 30;

    #[test]
    fn phoenix_without_its_heart_stays_dead() {
        let (mut g, id) = game_with(Species::Phoenix);
        let idx = g.index_of(id).unwrap();
        let heart = g.actors[idx].body.ash_heart().unwrap();
        g.cut(idx, heart, "you", Cut::Sever);
        assert!(g.floor.iter().any(|(_, p)| p.id == heart), "a severed heart drops for grafting");
        let head = head_of(&g, id);
        g.cut(idx, head, "you", Cut::Sever);
        assert!(g.actor(id).is_none());
    }

    #[test]
    fn a_head_at_zero_hp_rises_with_its_body() {
        // Regression (balance eval 2026-12-19): a real hit leaves the last
        // head at 0 HP before the cut. The rise used to burn the heart
        // first, which pruned the whole body (no living head), and the
        // next hit on the player panicked on a missing part.
        let (mut g, _) = game_with(Species::Rat);
        let torso = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
        let heart = Part::new(g.ids().next(), &crate::creatures::ASH_HEART, LimbPos::Lower);
        g.actors[0].body.add(heart, Some(torso));
        let parts = g.actors[0].body.parts.len();
        let head = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
        g.actors[0].body.parts.iter_mut().find(|p| p.id == head).unwrap().hp = 0;
        g.cut(0, head, "rat", Cut::Destroy);
        assert_eq!(g.state, RunState::Playing);
        let b = &g.player().body;
        assert_eq!(b.parts.len(), parts - 1, "only the heart goes");
        assert!(b.part(head).is_some_and(|h| h.hp > 0));
    }

    #[test]
    fn player_with_an_ash_heart_rises_once() {
        let (mut g, _) = game_with(Species::Rat);
        let torso = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
        let heart = Part::new(g.ids().next(), &crate::creatures::ASH_HEART, LimbPos::Lower);
        g.actors[0].body.add(heart, Some(torso));
        let parts = g.actors[0].body.parts.len();
        let head = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
        g.actors[0].body.parts.iter_mut().find(|p| p.id == head).unwrap().hp = 1;
        // Losing an arm with a heart on doesn't use it up.
        let arm = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
        g.cut(0, arm, "rat", Cut::Sever);
        assert!(g.player().body.ash_heart().is_some());
        g.cut(0, head, "rat", Cut::Destroy);
        assert_eq!(g.state, RunState::Playing);
        let b = &g.player().body;
        assert!(b.is_alive());
        assert!(b.ash_heart().is_none());
        assert!(b.parts.len() < parts);
        let h = b.part(head).unwrap();
        assert_eq!(h.hp, (h.max_hp() + 1) / 2);
        assert!(b.parts.iter().all(|p| p.hp * 2 >= p.max_hp()));
        // Without a heart the next one kills.
        g.cut(0, head, "rat", Cut::Sever);
        assert_eq!(g.state, RunState::Dead);
    }

    #[test]
    fn a_hit_on_the_head_spills_the_kappas_bowl() {
        let (mut g, id) = game_with(Species::Kappa);
        let idx = g.index_of(id).unwrap();
        let acc = g.actors[idx].body.extra_accuracy();
        let torso = g.actors[idx].body.parts[1].id;
        g.spill_water_bowl(idx, torso);
        assert_eq!(g.actors[idx].body.extra_accuracy(), acc, "a torso hit spills nothing");
        let head = head_of(&g, id);
        g.spill_water_bowl(idx, head);
        assert!((acc - g.actors[idx].body.extra_accuracy() - 3.0).abs() < 1e-4);
        assert!(g.log.iter().any(|l| l == "The water in the kappa's head bowl spills!"));
        assert!(g.actors[idx].body.bowl_on(head).is_none());
    }

    #[test]
    fn strikes_on_the_head_spill_the_bowl() {
        let (mut g, id) = game_with(Species::Kappa);
        let head = head_of(&g, id);
        for _ in 0..100 {
            let Some(idx) = g.index_of(id) else { break };
            if g.actors[idx].body.bowl_on(head).is_none() {
                break;
            }
            // Keep both standing where they are, alive and whole.
            g.actors[idx].pos = (4, 4);
            g.actors[idx].body.heal_all();
            let fresh = human(g.ids());
            g.set_player_body(fresh);
            g.actors[0].pos = (3, 4);
            let atk = g.best_attack(g.player(), g.actor(id).unwrap()).unwrap();
            let _ = g.player_act(Action::Attack { target: id, attack: atk, aim: Some(head) });
        }
        assert!(g.log.iter().any(|l| l == "The water in the kappa's head bowl spills!"));
    }

    #[test]
    fn player_head_bowl_spills_too() {
        let (mut g, _) = game_with(Species::Rat);
        let head = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
        let bowl = Part::new(g.ids().next(), &crate::creatures::HEAD_BOWL, LimbPos::Lower);
        let slot = g.actors[0].body.part(head).unwrap().free_slot(Category::Extra);
        match slot {
            Some(_) => {
                g.actors[0].body.add(bowl, Some(head));
            }
            None => return, // human heads have no extra slot to graft into
        }
        g.spill_water_bowl(0, head);
        assert!(g.log.iter().any(|l| l == "The water in your head bowl spills!"));
    }

    #[test]
    fn crow_snatches_gear_and_flees_and_drops_it_on_death() {
        let (mut g, id) = game_with(Species::Crow);
        let idx = g.index_of(id).unwrap();
        g.actors[idx].pos = (6, 4);
        let gear = Gear::new(g.ids().next(), items::ALL_GEAR[0]);
        let label = gear.label();
        g.floor_gear.push(((7, 4), gear));
        assert!(g.thief_act(idx));
        assert_eq!(g.actors[idx].pos, (7, 4));
        assert!(g.thief_act(idx));
        assert!(g.floor_gear.is_empty());
        assert!(g.actors[idx].d3_lines().contains(&format!("carrying a {label}")));
        // Carrying, it flees from the player.
        let before = distance(g.actors[idx].pos, g.player().pos);
        assert!(g.thief_act(idx));
        assert!(distance(g.actors[idx].pos, g.player().pos) > before);
        // Killed, it drops the loot.
        let pos = g.actors[idx].pos;
        let head = head_of(&g, id);
        g.cut(idx, head, "you", Cut::Sever);
        assert!(g.floor_gear.iter().any(|(p, gr)| *p == pos && gr.label() == label));
    }

    #[test]
    fn crow_with_nothing_to_steal_acts_as_usual() {
        let (mut g, id) = game_with(Species::Crow);
        let idx = g.index_of(id).unwrap();
        assert!(!g.thief_act(idx));
    }
}
