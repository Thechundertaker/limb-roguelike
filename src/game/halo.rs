//! Halo and the fall (`ExtraEffect::Halo`): a creature that loses a halo it
//! lives without falls. It hits `body::FALLEN_DAMAGE` harder for the rest of
//! its life, once however many halos it had (`Body::fallen`, kept on the body
//! because attacks are worked out there). A part the player takes off
//! themselves is no fall.
//!
//! Hooks: `rules_before_cut` and `rules_after_cut`.

use super::*;

/// The `killer` of a part the player cuts off their own body.
pub(super) const OWN_HAND: &str = "yourself";

/// The parts with a halo, working or not: a numb halo is a halo still.
fn halos(body: &Body) -> Vec<PartId> {
    body.parts.iter().filter(|p| p.all_extras().any(|e| e == ExtraEffect::Halo)).map(|p| p.id).collect()
}

impl Game {
    /// The halos a cut by `killer` could cost the actor at `idx`.
    pub(super) fn halos_at_risk(&self, idx: usize, killer: &str) -> Vec<PartId> {
        let body = &self.actors[idx].body;
        if body.fallen || killer == OWN_HAND {
            return Vec::new();
        }
        halos(body)
    }

    /// After a cut that the actor at `idx` lived through: it falls if one of
    /// `before` is gone.
    pub(super) fn fall_without_halo(&mut self, idx: usize, before: &[PartId]) {
        let a = &mut self.actors[idx];
        if before.iter().all(|id| a.body.part(*id).is_some()) {
            return;
        }
        a.body.fallen = true;
        let bonus = body::FALLEN_DAMAGE * 100.0;
        let line = if a.is_player() {
            format!("Your halo is gone. You fall: +{bonus:.0}% damage from now on.")
        } else {
            format!("Its halo gone, the {} falls: +{bonus:.0}% damage from now on.", a.name())
        };
        if !self.unseen(idx) {
            self.message(line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{decode, encode};
    use crate::test_util::*;

    const MID: (i32, i32) = (25, 7);

    /// The player at `MID` and a tough wolf beside them, with `halos` halos
    /// on the wolf. Returns the wolf's index and the halos.
    fn wolf_with(halos: usize) -> (Game, usize, Vec<PartId>) {
        let mut g = bare_arena(1, MID);
        let w = sturdy(&mut g, Species::Wolf, (26, 7));
        let on = (0..halos).map(|_| graft(&mut g, w, extra_with(ExtraEffect::Halo), None)).collect();
        g.log.clear();
        (g, w, on)
    }

    #[test]
    fn a_halo_that_is_cut_off_or_destroyed_makes_its_owner_fall() {
        for how in [Cut::Sever, Cut::Destroy] {
            let (mut g, w, halos) = wolf_with(1);
            let before = g.actors[w].body.damage_mult();
            g.cut(w, halos[0], "you", how);
            assert!(g.actors[w].body.fallen);
            assert!((g.actors[w].body.damage_mult() - before - body::FALLEN_DAMAGE).abs() < 1e-6);
            assert!(logged(&g, "Its halo gone, the wolf falls: +20% damage from now on."), "{:?}", g.log);
            assert_eq!(g.celestial_lines(&g.actors[w]), ["Fallen: +20% damage"]);
        }
    }

    #[test]
    fn losing_the_part_that_holds_the_halo_counts() {
        let (mut g, w, _) = wolf_with(0);
        let leg = g.actors[w].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
        graft(&mut g, w, extra_with(ExtraEffect::Halo), Some(leg));
        g.cut(w, leg, "you", Cut::Sever);
        assert!(g.actors[w].body.fallen);
    }

    #[test]
    fn a_body_falls_once_however_many_halos_it_loses() {
        let (mut g, w, halos) = wolf_with(2);
        g.cut(w, halos[0], "you", Cut::Sever);
        let once = g.actors[w].body.damage_mult();
        g.log.clear();
        g.cut(w, halos[1], "you", Cut::Sever);
        assert_eq!(g.actors[w].body.damage_mult(), once);
        assert!(!logged(&g, "falls: +"), "{:?}", g.log);
    }

    #[test]
    fn losing_anything_else_is_no_fall() {
        let (mut g, w, _) = wolf_with(1);
        let leg = g.actors[w].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
        g.cut(w, leg, "you", Cut::Sever);
        assert!(!g.actors[w].body.fallen);
    }

    #[test]
    fn the_dead_do_not_fall() {
        let (mut g, w, _) = wolf_with(0);
        let id = g.actors[w].id;
        let head = heads(&g.actors[w].body)[0];
        graft(&mut g, w, extra_with(ExtraEffect::Halo), Some(head));
        g.cut(w, head, "you", Cut::Sever);
        assert!(g.actor(id).is_none(), "a wolf dies with its head");
        assert!(!logged(&g, "falls: +"), "{:?}", g.log);
    }

    #[test]
    fn the_player_falls_too_but_not_by_their_own_hand() {
        let halo = extra_with(ExtraEffect::Halo);
        let mut g = bare_arena(1, MID);
        let on = graft(&mut g, 0, halo, None);
        g.cut(0, on, OWN_HAND, Cut::Destroy);
        assert!(!g.player().body.fallen, "taking it off yourself is safe");

        let on = graft(&mut g, 0, halo, None);
        g.cut(0, on, "a wolf", Cut::Sever);
        assert!(g.player().body.fallen);
        assert!(logged(&g, "Your halo is gone. You fall: +20% damage from now on."), "{:?}", g.log);
    }

    #[test]
    fn a_fallen_body_stays_fallen_in_a_save() {
        let (mut g, w, halos) = wolf_with(1);
        g.cut(w, halos[0], "you", Cut::Sever);
        g.actors[w].body.parts.retain(|p| p.name() != "test gland"); // no part list knows it
        g.floor.clear();
        let g = decode(&encode(&g).expect("saves")).expect("loads");
        assert!(g.actors[w].body.fallen);
    }
}
