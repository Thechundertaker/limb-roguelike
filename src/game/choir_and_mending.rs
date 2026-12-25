//! Two rules that work among friends. A friend is whoever a creature would
//! not attack (`Game::is_friend`).
//!
//! - Choir (`ExtraEffect::Choir`): a creature with a singing part deals
//!   `CHOIR_DAMAGE` more a hit for each other singer among its friends
//!   within `FRIEND_RANGE`, at most `CHOIR_MAX`.
//!   Hook: `damage_after_statuses`.
//! - Mending (`ExtraEffect::Mending`): every `MENDING_TURNS` of its own turns
//!   it heals `MENDING_HEAL` HP on the most hurt part of the most hurt friend
//!   within `FRIEND_RANGE`, itself included. Hook: `rules_tick`.

use super::*;

/// How near a friend must be to sing along or be mended. GUESS.
pub const FRIEND_RANGE: i32 = 3;
/// Damage each other singer adds. GUESS.
pub const CHOIR_DAMAGE: i32 = 1;
/// The most a choir adds. GUESS.
pub const CHOIR_MAX: i32 = 2;
/// Own turns between two mendings. GUESS.
pub const MENDING_TURNS: u64 = 4;
/// HP a mending heals. GUESS.
pub const MENDING_HEAL: i32 = 3;

fn sings(a: &Actor) -> bool {
    a.body.active_extras().any(|e| e == ExtraEffect::Choir)
}

/// HP missing from the most hurt part that is still on the body.
fn missing_hp(a: &Actor) -> i32 {
    a.body.parts.iter().map(|p| p.max_hp() - p.hp).sum()
}

impl Game {
    /// Whether `a` never picks a fight with `b` for what it is: its own
    /// kind, or where packs roam, the floor's guardian (`hunting_packs`). Allies
    /// count as the player, whom nobody spares.
    pub(super) fn spares(&self, a: &Actor, b: &Actor) -> bool {
        let guardian = |x: &Actor| x.role == Some(Role::Guardian);
        super::tier3::treats_as_kin((a.id, a.rules.t3.stitched_by, a.species), b)
            || self.theme == Theme::HuntingGrounds && (guardian(a) || guardian(b))
    }

    /// Whether `b` is someone else `a` would not attack: one of the player's
    /// side for the player's side; for a creature, one it is not fighting and
    /// would not start on, going by its temperament.
    pub(super) fn is_friend(&self, a: &Actor, b: &Actor) -> bool {
        let ours = |x: &Actor| x.is_player() || x.allied();
        if a.id == b.id || self.hostile(a, b) {
            return false;
        }
        if ours(a) || self.spares(a, b) {
            return true;
        }
        match self.temperament_of(a) {
            Temperament::Aggressive | Temperament::Territorial => false,
            Temperament::Roaming | Temperament::Skittish => self.temperament_of(b) != Temperament::Aggressive,
        }
    }

    /// The friends of `a` near enough to sing with or to mend.
    fn friends_near<'a>(&'a self, a: &'a Actor) -> impl Iterator<Item = (usize, &'a Actor)> + 'a {
        self.actors
            .iter()
            .enumerate()
            .filter(move |(_, b)| distance(a.pos, b.pos) <= FRIEND_RANGE && !b.swallowed() && self.is_friend(a, b))
    }

    /// Extra damage each hit of `a` deals for the choir round it.
    pub(super) fn choir_damage(&self, a: &Actor) -> i32 {
        if !sings(a) {
            return 0;
        }
        let voices = self.friends_near(a).filter(|(_, b)| sings(b)).count() as i32;
        (voices * CHOIR_DAMAGE).min(CHOIR_MAX)
    }

    /// Hook at the end of each of an actor's own turns.
    pub(super) fn tick_mending(&mut self, idx: usize) {
        let me = &self.actors[idx];
        if self.state != RunState::Playing || !me.reactive.turn.is_multiple_of(MENDING_TURNS) || me.swallowed() {
            return;
        }
        let mender = me.body.active_effects().find(|(_, e)| *e == ExtraEffect::Mending).map(|(p, _)| p.name());
        let Some(mender) = mender else { return };
        // Itself comes first, so it wins a tie.
        let hurt = std::iter::once((idx, me))
            .chain(self.friends_near(me))
            .filter(|(_, a)| missing_hp(a) > 0)
            .min_by_key(|(_, a)| std::cmp::Reverse(missing_hp(a)))
            .map(|(i, _)| i);
        let Some(friend) = hurt else { return };
        let worst = self.actors[friend].body.parts.iter_mut().max_by_key(|p| p.max_hp() - p.hp);
        let Some(part) = worst else { return };
        let healed = MENDING_HEAL.min(part.max_hp() - part.hp);
        part.hp += healed;
        let what = part.name();
        if !self.unseen(friend) {
            let mender = status_fx::capitalised(&self.cause(idx, mender));
            let line = format!("{mender} mends {} {what} ({healed}).", self.owner(friend));
            self.message(line);
        }
        self.note_limbs(friend);
    }

    /// Hover and sidebar lines for what these rules and the halo give now.
    pub fn celestial_lines(&self, a: &Actor) -> Vec<String> {
        let mut out = Vec::new();
        if a.body.fallen {
            out.push(format!("Fallen: +{:.0}% damage", body::FALLEN_DAMAGE * 100.0));
        }
        let choir = self.choir_damage(a);
        if choir > 0 {
            out.push(format!("Singing in a choir: +{choir} damage a hit"));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::*;

    const MID: (i32, i32) = (25, 7);

    /// `n` singing wolves in a row from `MID` eastwards, the player far off.
    fn choir(n: i32) -> Game {
        let mut g = bare_arena(1, (3, 4));
        for i in 0..n {
            let w = sturdy(&mut g, Species::Wolf, (MID.0 + i, MID.1));
            graft(&mut g, w, extra_with(ExtraEffect::Choir), None);
        }
        g
    }

    fn sung(g: &Game, idx: usize) -> i32 {
        g.choir_damage(&g.actors[idx])
    }

    /// A tough wolf at `pos` with every part `down` HP under its best.
    fn hurt_wolf(g: &mut Game, pos: (i32, i32), down: i32) -> usize {
        let w = sturdy(g, Species::Wolf, pos);
        for p in g.actors[w].body.parts.iter_mut() {
            p.hp = p.max_hp();
        }
        let t = torso(g, w);
        g.actors[w].body.part_mut(t).unwrap().hp -= down;
        w
    }

    fn missing(g: &Game, idx: usize) -> i32 {
        missing_hp(&g.actors[idx])
    }

    /// The end of the turn on which the actor at `idx` mends.
    fn mend(g: &mut Game, idx: usize) {
        g.actors[idx].reactive.turn = MENDING_TURNS;
        g.tick_mending(idx);
    }

    // ---- Choir ----

    #[test]
    fn each_other_singer_adds_one_up_to_two() {
        assert_eq!(sung(&choir(1), 1), 0, "alone");
        assert_eq!(sung(&choir(2), 1), CHOIR_DAMAGE);
        assert_eq!(sung(&choir(3), 1), CHOIR_MAX);
        assert_eq!(sung(&choir(4), 1), CHOIR_MAX, "a fourth voice adds nothing");
    }

    #[test]
    fn the_bonus_reaches_the_blow_and_the_sidebar() {
        let g = choir(3);
        let atk = g.actors[1].body.attacks()[0].clone();
        assert_eq!(g.damage_after_statuses(1, 0, &atk, 3), 3 + CHOIR_MAX);
        assert_eq!(g.celestial_lines(&g.actors[1]), ["Singing in a choir: +2 damage a hit"]);
    }

    #[test]
    fn only_singers_in_reach_that_are_friends_count() {
        let mut g = choir(1);
        let far = sturdy(&mut g, Species::Wolf, (MID.0 + FRIEND_RANGE + 1, MID.1));
        graft(&mut g, far, extra_with(ExtraEffect::Choir), None);
        assert_eq!(sung(&g, 1), 0, "out of reach");
        g.actors[far].pos.0 -= 1;
        assert_eq!(sung(&g, 1), CHOIR_DAMAGE);

        let mute = sturdy(&mut g, Species::Wolf, (MID.0, MID.1 + 1));
        assert_eq!(sung(&g, 1), CHOIR_DAMAGE, "a silent friend");
        assert_eq!(sung(&g, mute), 0, "it doesn't sing itself");

        // Aggressive creatures of another kind are no friends.
        let bear = sturdy(&mut g, Species::Bear, (MID.0, MID.1 - 1));
        g.actors[bear].mind.fixed = Some(Temperament::Aggressive);
        graft(&mut g, bear, extra_with(ExtraEffect::Choir), None);
        g.actors[1].mind.fixed = Some(Temperament::Aggressive);
        assert_eq!(sung(&g, 1), CHOIR_DAMAGE, "a strange singer");

        // Its own kind stops being one when they fight.
        let id = g.actors[far].id;
        g.actors[1].mind.foe = Some(id);
        assert_eq!(sung(&g, 1), 0, "a foe");
    }

    #[test]
    fn three_of_any_singing_creature_sing_together() {
        let singers: Vec<Species> = Species::ALL
            .into_iter()
            .filter(|s| s.body(&mut IdGen::default()).active_extras().any(|e| e == ExtraEffect::Choir))
            .collect();
        assert!(singers.len() >= 6, "{singers:?}");
        for s in singers {
            let mut g = bare_arena(1, (3, 4));
            for i in 0..3 {
                sturdy(&mut g, s, (MID.0 + i, MID.1));
            }
            assert_eq!(sung(&g, 2), CHOIR_MAX, "{}", s.name());
        }
    }

    #[test]
    fn a_disabled_singer_is_silent() {
        let mut g = choir(2);
        for p in g.actors[2].body.parts.iter_mut() {
            p.disabled = true;
        }
        assert_eq!(sung(&g, 1), 0);
    }

    #[test]
    fn the_player_sings_with_their_allies_only() {
        let mut g = choir(2);
        g.actors[0].pos = (MID.0, MID.1 + 1);
        graft(&mut g, 0, extra_with(ExtraEffect::Choir), None);
        assert_eq!(sung(&g, 0), 0, "strangers");
        g.actors[1].rules.b2.parent = Some(PLAYER_ID);
        assert_eq!(sung(&g, 0), CHOIR_DAMAGE);
        assert_eq!(sung(&g, 1), CHOIR_DAMAGE, "the ally hears the player, not the wild wolf");
    }

    // ---- Mending ----

    /// The player next to a healthy mender at `MID`.
    fn mender() -> (Game, usize) {
        let mut g = bare_arena(1, (MID.0, MID.1 + 1));
        let m = hurt_wolf(&mut g, MID, 0);
        graft(&mut g, m, extra_with(ExtraEffect::Mending), None);
        g.log.clear();
        (g, m)
    }

    #[test]
    fn the_most_hurt_friend_in_reach_is_mended() {
        let (mut g, m) = mender();
        let little = hurt_wolf(&mut g, (MID.0 + 1, MID.1), 2);
        let much = hurt_wolf(&mut g, (MID.0 + 2, MID.1), 5);
        let far = hurt_wolf(&mut g, (MID.0 + FRIEND_RANGE + 1, MID.1), 6);
        mend(&mut g, m);
        assert_eq!([missing(&g, little), missing(&g, much), missing(&g, far)], [2, 5 - MENDING_HEAL, 6]);
        assert!(logged(&g, "The wolf's test gland mends the wolf's"), "{:?}", g.log);
        // Never past the maximum.
        mend(&mut g, m);
        mend(&mut g, m);
        assert_eq!([missing(&g, little), missing(&g, much), missing(&g, far)], [0, 0, 6]);
    }

    #[test]
    fn it_mends_itself_and_only_every_few_turns() {
        let (mut g, m) = mender();
        let t = torso(&g, m);
        g.actors[m].body.part_mut(t).unwrap().hp -= 5;
        for turn in 1..MENDING_TURNS {
            g.actors[m].reactive.turn = turn;
            g.tick_mending(m);
        }
        assert_eq!(missing(&g, m), 5);
        mend(&mut g, m);
        assert_eq!(missing(&g, m), 5 - MENDING_HEAL);
    }

    #[test]
    fn foes_and_strangers_are_left_hurt() {
        let (mut g, m) = mender();
        let foe = hurt_wolf(&mut g, (MID.0 + 1, MID.1), 5);
        g.actors[m].mind.foe = Some(g.actors[foe].id);
        let t = torso(&g, 0);
        g.actors[0].body.part_mut(t).unwrap().hp -= 5;
        mend(&mut g, m);
        assert_eq!((missing(&g, foe), missing(&g, 0)), (5, 5));
        assert!(!logged(&g, "mends"), "{:?}", g.log);
    }

    #[test]
    fn a_mended_limb_of_the_player_works_again() {
        let mut g = bare_arena(1, MID);
        graft(&mut g, 0, extra_with(ExtraEffect::Mending), None);
        let hand = find(&g.player().body, &body::HUMAN_HAND);
        g.actors[0].body.part_mut(hand).unwrap().hp = -1;
        g.note_limbs(0);
        assert!(g.player().body.part(hand).unwrap().disabled);
        mend(&mut g, 0);
        assert_eq!(g.player().body.part(hand).unwrap().hp, MENDING_HEAL - 1);
        assert!(!g.player().body.part(hand).unwrap().disabled);
    }
}
