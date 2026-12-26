//! Tier 3 batch (handoff/tier3-creatures-behaviours-handoff.md, part B):
//! behaviours of every tier 3 creature: retreat and heal, called shots,
//! rally, pick its fights. State lives on `Actor::t3` (src/game/tier3.rs,
//! the `t3ai` group). Hooks: `Game::plan` (ai_act) asks `t3ai_plan`
//! first, `Game::fight` asks `t3ai_called_shot`, and the strike path
//! (`bump_strike`, `fly_at`) takes the called part with `t3ai_take_call`
//! / `t3ai_ranged_call`. Numbers marked GUESS are proposals.

use super::ai::Temperament;
use super::ai_act::{Plan, FORGET_TURNS};
use super::alien_speech::Remark;
use super::*;

/// A tier 3 creature breaks off to heal below this share of its total HP
/// (if it carries mulch). GUESS.
pub const T3AI_RETREAT_HP: f32 = 0.40;
/// A called shot loses this much accuracy. GUESS.
pub const T3AI_CALL_PENALTY: i32 = 2;
/// Rally: creatures within this many tiles answer when the caller stands
/// in no room. GUESS.
pub const T3AI_RALLY_RADIUS: i32 = 6;
/// Rally: a rallied creature hunts the player for this many of its own
/// turns (Chig: 20).
pub const T3AI_RALLY_TURNS: u32 = 20;
/// Pick its fights: under this share of the player's total effectiveness
/// (the threat colour's measure) a tier 3 creature avoids the player.
/// GUESS.
pub const T3AI_WEAK_RATIO: f32 = 0.8;
/// Pick its fights: it re-checks how it measures up this often (its own
/// turns). GUESS.
pub const T3AI_RECHECK_TURNS: u32 = 10;

impl Actor {
    /// The tier 3 behaviour lines for the hover panel ("aiming at your
    /// head", "rallied (12 turns left)").
    pub fn t3ai_statuses(&self) -> Vec<String> {
        let t = &self.rules.t3;
        let mut out = Vec::new();
        // A disguise passes for a plain creature: no tier 3 mind shows.
        if self.disguised() {
            return out;
        }
        if t.t3ai_aim.is_some() {
            out.push("aiming at your head".to_string());
        }
        if t.t3ai_rallied > 0 {
            out.push(format!("rallied ({} left)", super::status_fx::turns_text(t.t3ai_rallied)));
        }
        if self.body.intelligence_tier() >= 3 {
            if t.t3ai_retreat {
                out.push("retreating to lick its wounds".to_string());
            } else if t.t3ai_weak {
                out.push("picks its fights: avoids you for now".to_string());
            }
        }
        out
    }
}

impl Game {
    /// The tier 3 behaviours' say in a creature's plan this turn, asked
    /// before its temperament. Runs every creature's rally countdown; for
    /// a tier 3 creature, re-checks whether it is too weak, rallies its
    /// room on first sight of the player, and retreats to heal. None:
    /// plan as usual.
    pub(super) fn t3ai_plan(&mut self, idx: usize) -> Option<Plan> {
        if self.actors[idx].is_player() {
            return None;
        }
        let rallied = {
            let t = &mut self.actors[idx].rules.t3;
            // A called shot only lives within the turn it was picked; a
            // head aimed at last turn is ready now.
            t.t3ai_call = None;
            t.t3ai_ready = t.t3ai_aim.take();
            let on = t.t3ai_rallied > 0;
            t.t3ai_rallied = t.t3ai_rallied.saturating_sub(1);
            on
        };
        let me = self.actors[idx].pos;
        let player_pos = self.actors[0].pos;
        let tier3 = self.tier_of(&self.actors[idx]) >= 3;
        if self.actors[idx].rules.t3.t3ai_ready.is_some() && !self.sees(idx, player_pos) {
            // The player got out of its sight: the aim is lost.
            self.actors[idx].rules.t3.t3ai_ready = None;
            if self.player_sees(me) {
                let line = format!("The {} loses its aim.", self.actors[idx].name());
                self.message(line);
            }
        }
        // The hunter of a Bramble Maze comes whatever the odds (Chig), and like
        // an alien it knows where its prey is: it is not to be hidden from.
        let hunter = self.is_maze_hunter(&self.actors[idx]);
        // A boss never avoids the player, nor breaks off to heal. GUESS.
        let boss = self.is_floor_boss(self.actors[idx].id);
        if tier3 {
            // Nor does an alien avoid them: nobody could win its fight then.
            if !boss && !hunter && !self.actors[idx].rules.alien.sides_with_aliens {
                self.t3ai_measure(idx);
            }
            if !self.actors[idx].rules.t3.t3ai_weak
                && !self.actors[idx].rules.t3.t3ai_seen
                && self.sees(idx, player_pos)
            {
                self.actors[idx].rules.t3.t3ai_seen = true;
                self.t3ai_rally(idx);
            }
            if let Some(p) = if boss { None } else { self.t3ai_retreat(idx) } {
                return Some(p);
            }
        }
        let alien = self.actors[idx].rules.alien.is_alien();
        if rallied || alien || hunter {
            // Called to arms: it goes for the player, ignoring its
            // temperament and leash; a creature that hit it comes first.
            let foe = self.actors[idx]
                .mind
                .foe
                .and_then(|id| self.index_of(id))
                .filter(|f| *f != 0 && self.can_target(idx, *f));
            // A swallowed player is out of reach: plan as usual.
            if let Some(t) = foe.or_else(|| (!self.actors[0].swallowed()).then_some(0)) {
                return Some(Plan::Fight(t));
            }
        }
        if !tier3 || !self.actors[idx].rules.t3.t3ai_weak {
            return None;
        }
        // Too weak to take the player on. Hit by the player, it fights
        // back as usual (an aggressive creature fights its foe first).
        let mind = &self.actors[idx].mind;
        if mind.foe == Some(PLAYER_ID) && mind.since_hit < FORGET_TURNS {
            return None;
        }
        if let Some(p) = self.t3ai_shun_player(idx) {
            return Some(p);
        }
        // Out of the player's way, it hunts other creatures (never its own
        // species, nor its stitched allies, nor anything hidden or
        // swallowed) and loots to grow.
        let species = self.actors[idx].species;
        let kin = (self.actors[idx].id, self.actors[idx].rules.t3.stitched_by, species);
        let prey = (1..self.actors.len())
            .filter(|i| *i != idx && !super::tier3::treats_as_kin(kin, &self.actors[*i]) && self.can_target(idx, *i))
            .min_by_key(|i| (distance(me, self.actors[*i].pos), *i));
        Some(prey.map_or(Plan::Prowl, Plan::Fight))
    }

    /// Re-check, every `T3AI_RECHECK_TURNS` of its turns, whether the tier
    /// 3 creature at `idx` is too weak to hunt the player.
    fn t3ai_measure(&mut self, idx: usize) {
        if self.actors[idx].rules.t3.t3ai_recheck > 0 {
            self.actors[idx].rules.t3.t3ai_recheck -= 1;
            return;
        }
        let mine = self.actors[idx].body.total_effectiveness();
        let theirs = self.actors[0].body.total_effectiveness().max(0.01);
        let t = &mut self.actors[idx].rules.t3;
        t.t3ai_weak = mine / theirs < T3AI_WEAK_RATIO;
        t.t3ai_recheck = T3AI_RECHECK_TURNS - 1;
    }

    /// Rally: every other creature in the caller's room (or within
    /// `T3AI_RALLY_RADIUS` without a room) hunts the player for
    /// `T3AI_RALLY_TURNS` turns.
    fn t3ai_rally(&mut self, idx: usize) {
        let me = self.actors[idx].pos;
        let room = self.rooms.iter().find(|r| r.contains(me)).copied();
        let near = |p: (i32, i32)| match room {
            Some(r) => r.contains(p),
            None => distance(me, p) <= T3AI_RALLY_RADIUS,
        };
        // The player's allies don't answer the call.
        let called: Vec<usize> = (1..self.actors.len())
            .filter(|i| *i != idx && !self.actors[*i].allied() && near(self.actors[*i].pos))
            .collect();
        if called.is_empty() {
            return;
        }
        for i in called {
            self.actors[i].rules.t3.t3ai_rallied = T3AI_RALLY_TURNS;
        }
        if self.player_sees(me) {
            let line = format!("The {} calls its room to arms.", self.actors[idx].name());
            self.message(line);
        }
    }

    /// Retreat and heal: below `T3AI_RETREAT_HP` of its HP, with mulch to
    /// heal, it breaks off, gets out of the player's sight and heals
    /// (`t3_heal`, through its errand), then hunts again. No mulch: it
    /// fights on.
    fn t3ai_retreat(&mut self, idx: usize) -> Option<Plan> {
        let can_heal = self.actors[idx].healable().next().is_some();
        let me = self.actors[idx].pos;
        if !self.actors[idx].rules.t3.t3ai_retreat {
            let (hp, max) = self.actors[idx].body.total_hp();
            if !can_heal || hp as f32 >= T3AI_RETREAT_HP * max as f32 {
                return None;
            }
            self.actors[idx].rules.t3.t3ai_retreat = true;
            if self.player_sees(me) {
                let line = format!("The {} retreats to lick its wounds.", self.actors[idx].name());
                self.message(line);
            }
        }
        if !can_heal {
            // Healed all it can: back to the hunt.
            self.actors[idx].rules.t3.t3ai_retreat = false;
            return None;
        }
        // Out of sight (or nowhere to go): its errand heals first.
        Some(self.t3ai_shun_player(idx).unwrap_or(Plan::Prowl))
    }

    /// Keeping out of the player's way while either sees the other: flee,
    /// or cornered with the player next to it, fight. None: the player is
    /// out of sight, or it is stuck with the player not in reach.
    fn t3ai_shun_player(&self, idx: usize) -> Option<Plan> {
        let (me, player_pos) = (self.actors[idx].pos, self.actors[0].pos);
        if !(self.player_sees(me) || self.sees(idx, player_pos)) {
            return None;
        }
        if self.step_away(idx, &[player_pos]).is_some() {
            return Some(Plan::Flee(vec![player_pos]));
        }
        // Cornered: it fights (not a player inside a worm).
        (distance(me, player_pos) == 1 && !self.actors[0].swallowed()).then_some(Plan::Fight(0))
    }

    // ---- Called shots ----

    /// Whether the creature at `idx` could hit the player this turn: next
    /// to it with a melee attack, or with a ready shot in range and a
    /// clear line.
    fn t3ai_in_reach(&self, idx: usize) -> bool {
        let (a, p) = (&self.actors[idx], &self.actors[0]);
        let d = distance(a.pos, p.pos);
        if d > self.actor_vision(a) || !self.map.line_of_sight(a.pos, p.pos) {
            return false;
        }
        if d <= 1 && self.best_attack(a, p).is_some() {
            return true;
        }
        self.t3ai_max_hit(idx).is_some() && self.clear_shot(idx, 0)
    }

    /// The most damage one hit of the attack it would use now can deal:
    /// the first attack of a bump next to the player, else its best
    /// ready ranged attack in range. None if it has none.
    fn t3ai_max_hit(&self, idx: usize) -> Option<i32> {
        let (a, p) = (&self.actors[idx], &self.actors[0]);
        let d = distance(a.pos, p.pos);
        if d <= 1 {
            let first = *self.bump_attacks(a, p).first()?;
            return a.body.attacks().get(first).map(|x| x.damage.1);
        }
        a.body.ranged_attacks().iter().filter(|x| self.shot_ready(a, x, d)).map(|x| x.damage.1).max()
    }

    /// Which of the player's parts a tier 3 attacker calls: a head it can
    /// kill with one hit's max damage; else the upper limb holding the
    /// player's best weapon; else the weakest limb (GUESS order).
    fn t3ai_pick_target(&self, idx: usize) -> Option<PartId> {
        let max = self.t3ai_max_hit(idx)?;
        let body = &self.actors[0].body;
        // (Creature batch 3: a hollow body can't be head-shot.)
        let head = body
            .parts
            .iter()
            .filter(|p| {
                p.category() == Category::Head
                    && p.hp <= max - body.protection(p.id)
                    && super::grips_and_rising::aim_allowed_at(body, p.id)
            })
            .min_by_key(|p| p.hp);
        if let Some(h) = head {
            return Some(h.id);
        }
        let avg = super::ai_act::melee_average;
        let best = body
            .grips
            .iter()
            .filter(|g| body.grip_works(g))
            .filter(|g| g.gear.melee().is_some() || g.gear.launcher().is_some())
            .max_by(|a, b| avg(&a.gear).total_cmp(&avg(&b.gear)));
        if let Some(hand) = best.and_then(|g| g.hands.first().copied()) {
            let limb = body
                .parent(hand)
                .filter(|l| l.category() == Category::Limb && l.pos == LimbPos::Upper)
                .map_or(hand, |l| l.id);
            return Some(limb);
        }
        body.parts.iter().filter(|p| p.category() == Category::Limb && !p.disabled).min_by_key(|p| p.hp).map(|p| p.id)
    }

    /// Called shots, asked when a tier 3 creature fights the player
    /// (before anything else it does in the fight). A head aimed at last
    /// turn is struck now if the player is still in reach and sight, else
    /// the aim is lost. Otherwise, with the player in reach, it picks a
    /// part: a head takes aim this turn (a warning; true: the turn is
    /// used); any other part is called for this turn's first strike.
    pub(super) fn t3ai_called_shot(&mut self, idx: usize, t: usize) -> bool {
        if t != 0 || self.tier_of(&self.actors[idx]) < 3 {
            return false;
        }
        let reach = self.t3ai_in_reach(idx);
        let name = self.actors[idx].name();
        if let Some(head) = self.actors[idx].rules.t3.t3ai_ready.take() {
            if reach && self.actors[0].body.part(head).is_some() {
                self.actors[idx].rules.t3.t3ai_call = Some(head);
            } else {
                self.message(format!("The {name} loses its aim."));
            }
            return false;
        }
        if !reach {
            return false;
        }
        let Some(part) = self.t3ai_pick_target(idx) else { return false };
        if self.actors[0].body.part(part).is_some_and(|p| p.category() == Category::Head) {
            self.actors[idx].rules.t3.t3ai_aim = Some(part);
            self.message(format!("The {name} takes aim at your head!"));
            self.cue_warning(cues::Warning::Aim);
            self.alien_remarks(idx, Remark::AimsAt(part));
            return true;
        }
        self.actors[idx].rules.t3.t3ai_call = Some(part);
        false
    }

    /// The part a tier 3 attacker called for this strike on `def`, if any
    /// (the call is used up either way). Takes `T3AI_CALL_PENALTY` off the
    /// attack's accuracy and logs a called shot that isn't a head shot.
    pub(super) fn t3ai_take_call(&mut self, att: usize, def: usize, atk: &mut Attack) -> Option<PartId> {
        let part = self.actors[att].rules.t3.t3ai_call.take()?;
        if !self.actors[def].is_player() {
            return None;
        }
        let p = self.actors[def].body.part(part)?;
        let (name, head, part_name) = (self.actors[att].name(), p.category() == Category::Head, p.name());
        atk.accuracy -= T3AI_CALL_PENALTY;
        if !head {
            self.message(format!("The {name} aims at your {part_name}."));
            self.alien_remarks(att, Remark::AimsAt(part));
        }
        Some(part)
    }

    /// `t3ai_take_call` for a shot: the called part and the shot's chance
    /// with the aim and the penalty in (the caller's chance moves by as
    /// much as the aim moves the plain ranged chance).
    pub(super) fn t3ai_ranged_call(
        &mut self,
        att: usize,
        def: usize,
        atk: &Attack,
        chance: i32,
    ) -> (Option<PartId>, i32) {
        if self.actors[att].rules.t3.t3ai_call.is_none() {
            return (None, chance);
        }
        let mut called = atk.clone();
        let Some(part) = self.t3ai_take_call(att, def, &mut called) else { return (None, chance) };
        let (a, d) = (&self.actors[att], &self.actors[def]);
        let falloff = atk.range.map_or(0.0, |r| r.falloff);
        let plain = self.enemy_shot_chance(att, def, atk);
        let aimed = ranged_chance(self.chance(a, &called, d, Some(part)), falloff, distance(a.pos, d.pos));
        (Some(part), (chance + aimed - plain).clamp(0, 100))
    }

    /// Run one enemy turn for the actor at `idx` (tests outside the game
    /// module).
    #[cfg(test)]
    pub fn t3ai_enemy_turn(&mut self, idx: usize) {
        self.enemy_act(idx);
    }

    /// Whether the creature at `idx` is rallied.
    #[cfg(test)]
    pub fn t3ai_is_rallied(&self, idx: usize) -> bool {
        self.actors[idx].rules.t3.t3ai_rallied > 0
    }

    /// Its temperament while rallied, for `temperament_of`.
    pub(super) fn t3ai_temperament(a: &Actor) -> Option<Temperament> {
        (a.rules.t3.t3ai_rallied > 0).then_some(Temperament::Aggressive)
    }
}
