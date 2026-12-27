//! Creatures shooting, throwing and using potions.

use super::*;

impl Game {
    /// Whether the creature has a shot at `t` ready this turn: a natural
    /// ranged part off cooldown or a loaded launcher, with `t` in range.
    pub(super) fn can_fire_now(&self, idx: usize, t: usize) -> bool {
        let (a, target) = (&self.actors[idx], &self.actors[t]);
        let d = distance(a.pos, target.pos);
        a.body.ranged_attacks().iter().any(|atk| self.shot_ready(a, atk, d))
    }

    /// Whether `a` can loose `atk` right now at a target `d` tiles away:
    /// in range, and not a natural ranged part still recharging.
    pub(in crate::game) fn shot_ready(&self, a: &Actor, atk: &Attack, d: i32) -> bool {
        atk.range.is_some_and(|r| r.contains(d))
            && self.natural_unready(a, atk).is_none()
            && !self.oath_bars(a, atk.source)
    }

    /// Tier 3 won't fire with a creature in the way unless it is much
    /// weaker than itself (under `T3_IGNORE_RATIO` of its total
    /// effectiveness, GUESS).
    pub(in crate::game) fn clear_shot(&self, idx: usize, t: usize) -> bool {
        let mine = self.actors[idx].body.total_effectiveness();
        self.blockers(idx, t).into_iter().all(|b| self.actors[b].body.total_effectiveness() < T3_IGNORE_RATIO * mine)
    }

    /// Use held gear at range on `t`: tier 2 and up fires a loaded
    /// launcher or loads one (1 turn); any tier throws what `will_throw`
    /// allows. True if it used its turn.
    pub(in crate::game) fn enemy_gear_ranged(&mut self, idx: usize, t: usize) -> bool {
        let a = &self.actors[idx];
        let d = distance(a.pos, self.actors[t].pos);
        if self.tier_of(a) >= 2 {
            let shot = a.body.ranged_attacks().into_iter().find(|atk| {
                atk.weapon.is_some() && atk.range.is_some_and(|r| r.contains(d)) && !self.oath_bars(a, atk.source)
            });
            // A held launcher too: next to its target, a better bump wins.
            if let Some(atk) = shot.filter(|atk| !self.melee_beats_shot(idx, t, atk, None)) {
                self.enemy_fire(idx, t, &atk);
                return true;
            }
            if d > 1 && self.enemy_load(idx) {
                return true;
            }
        }
        if d <= 1 {
            return false;
        }
        let a = &self.actors[idx];
        let throw = a.body.grips.iter().find(|g| self.will_throw(a, &g.gear) && g.gear.throw_range().contains(d));
        // Item generation: else something made to be thrown from its pack.
        let Some(gear) = throw.map(|g| g.gear.id) else { return self.throw_from_pack(idx, t) };
        self.enemy_throw(idx, t, gear);
        true
    }

    /// Load a held, empty launcher from the pack. True if it did (1 turn).
    pub(super) fn enemy_load(&mut self, idx: usize) -> bool {
        // Item generation: a loaded crossbow that has shot reloads first.
        if self.enemy_reloads(idx) {
            return true;
        }
        let a = &self.actors[idx];
        let found = a.body.grips.iter().enumerate().find_map(|(i, g)| {
            if g.gear.loaded.is_some() {
                return None;
            }
            self.ammo_for(a, &g.gear).map(|ammo| (i, ammo))
        });
        let Some((grip, ammo)) = found else { return false };
        let a = &mut self.actors[idx];
        let stack = a.mind.pack.remove(ammo);
        let line = format!("The {} loads its {} ({}).", a.name(), a.body.grips[grip].gear.name(), stack.label());
        a.body.grips[grip].gear.loaded = Some(Box::new(stack));
        a.body.grips[grip].gear.reloading = false;
        self.message(line);
        true
    }

    /// Fire one shot from the loaded launcher behind `atk` at `t`.
    pub(super) fn enemy_fire(&mut self, idx: usize, t: usize, atk: &Attack) {
        let Some(launcher) = atk.weapon else { return };
        let Some(one) = self.take_shot_ammo(idx, launcher) else { return };
        let (me, target) = (self.actors[idx].id, self.actors[t].id);
        let line =
            format!("{} {} its {} at {}.", self.subject(idx), third_person(atk.verb), atk.source_name, self.object(t));
        self.message(line);
        let chance = self.enemy_shot_chance(idx, t, atk);
        self.loose(idx, t, atk, chance, Some(Projectile::Gear(one)));
        self.launcher_after_shot(me, target, launcher, atk);
    }

    /// Throw the held gear `gear` at `t`.
    pub(super) fn enemy_throw(&mut self, idx: usize, t: usize, gear: GearId) {
        let Some(hand) = self.actors[idx].body.grip_with(gear).map(|g| g.hands[0]) else { return };
        let Some(g) = self.actors[idx].body.release(gear) else { return };
        let atk = self.gear_throw_by(&self.actors[idx], hand, &g);
        let line = format!("{} throws its {} at {}.", self.subject(idx), g.name(), self.object(t));
        self.message(line);
        let chance = self.enemy_shot_chance(idx, t, &atk);
        self.loose(idx, t, &atk, chance, Some(Projectile::Gear(g)));
    }

    /// Hit chance of a ranged attack between two actors, with falloff.
    pub(in crate::game) fn enemy_shot_chance(&self, idx: usize, t: usize, atk: &Attack) -> i32 {
        let (a, target) = (&self.actors[idx], &self.actors[t]);
        let falloff = atk.range.map_or(0.0, |r| r.falloff);
        ranged_chance(self.chance(a, atk, target, None), falloff, distance(a.pos, target.pos))
    }

    // ---- Consumables: a carrier's potion ----

    /// A carrier (`Actor::potion`) knows every effect. It drinks a good
    /// potion when it fits:
    /// - Mending: under half its total HP.
    /// - Clarity: it has a harmful status.
    /// - A tonic: a hostile is in sight, and it doesn't already have that
    ///   good status (GUESS).
    /// - Binding, Budding, Regrowth, Mulch: no hostile in sight and not
    ///   running from anything, so it spends a quiet turn on it (GUESS).
    ///
    /// A bad potion it throws at the player, only when it would fight them
    /// (its plan, or they are its foe) and isn't fooled or blind to them
    /// (`overlooks`), when it sees them within the
    /// default throw range of a size 1 thing (`items::default_throw_range`)
    /// with no creature in the line of fire; a gas only from beyond its
    /// cloud (`GAS_RADIUS`), so it doesn't gas itself (GUESS). The throw
    /// rolls to hit like any thrown thing; a miss shatters beside them. Either
    /// costs its turn: true if it used it. Enemies never use organs.
    pub(super) fn enemy_potion(&mut self, idx: usize, plan: &Plan) -> bool {
        use crate::consumables::{Consumable, Item, PotionKind, GAS_RADIUS};
        let Some(c) = self.actors[idx].potion else { return false };
        let Item::Potion(kind) = c.item else { return false };
        let a = &self.actors[idx];
        let me = a.pos;
        let seen = self.sees(0, me);
        if kind.good() {
            let hostile_seen = || self.hostiles_of(idx).into_iter().any(|h| self.sees(idx, self.actors[h].pos));
            let fits = match kind {
                PotionKind::Mending => {
                    let (hp, max) = a.body.parts.iter().fold((0, 0), |(h, m), p| (h + p.hp.max(0), m + p.max_hp()));
                    hp * 2 < max
                }
                PotionKind::Clarity => a.status.list.iter().any(|s| s.kind.harmful()),
                PotionKind::Blessed => self.has_cursed_gear(idx),
                PotionKind::Tonic(e) => !a.status.has(crate::status::StatusKind::good_of(e)) && hostile_seen(),
                PotionKind::Binding | PotionKind::Budding | PotionKind::Regrowth | PotionKind::Mulch => {
                    !matches!(plan, Plan::Flee(_)) && !hostile_seen()
                }
                _ => false,
            };
            if !fits {
                return false;
            }
            self.actors[idx].potion = None;
            // `drink` logs it.
            self.drink(idx, c);
            return true;
        }
        // Only at the player, and only when it would fight them: its plan
        // is to fight them or they are its foe, and it isn't overlooking
        // them (hidden, or fooled by a disguise: `overlooks`).
        let at_player = matches!(plan, Plan::Fight(0)) || a.mind.foe == Some(PLAYER_ID);
        if !at_player || self.overlooks(idx, 0) {
            return false;
        }
        let player = &self.actors[0];
        let at = player.pos;
        let d = distance(me, at);
        let reach = items::default_throw_range(1).contains(d) && (!kind.gas() || d > GAS_RADIUS);
        if self.state != RunState::Playing
            || player.swallowed()
            || !reach
            || !self.sees(idx, at)
            || !self.blockers(idx, 0).is_empty()
        {
            return false;
        }
        // Thrown like any other thing: its best hand (any part if it has
        // no hands), rolled with the normal ranged hit chance. A miss
        // shatters beside the player (`loose`).
        let body = &a.body;
        let hand = body
            .hands()
            .into_iter()
            .max_by(|x, y| body.accuracy_from(*x).total_cmp(&body.accuracy_from(*y)))
            .or_else(|| body.parts.first().map(|q| q.id));
        let Some(hand) = hand else { return false };
        let atk = self.consumable_throw_by(a, hand, &c);
        self.actors[idx].potion = None;
        if seen {
            let line = format!(
                "{} throws {} at {}!",
                self.subject(idx),
                floors::with_article(&self.lore.name(&c)),
                self.object(0)
            );
            self.message(line);
        }
        let chance = self.enemy_shot_chance(idx, 0, &atk);
        self.loose(idx, 0, &atk, chance, Some(Projectile::Consumable(Consumable { count: 1, ..c })));
        true
    }

    // ---- Tier 3: looting, grafting, healing ----

    /// Pick up the mulch pile under the creature at `idx`.
    pub(super) fn enemy_gather_mulch(&mut self, idx: usize) {
        let pos = self.actors[idx].pos;
        if let Some(i) = self.mulch_piles.iter().position(|(p, _)| *p == pos) {
            let (_, n) = self.mulch_piles.remove(i);
            self.actors[idx].mind.mulch += n;
            let line = format!("The {} gathers {n} mulch.", self.actors[idx].name());
            self.message(line);
        }
    }
}
