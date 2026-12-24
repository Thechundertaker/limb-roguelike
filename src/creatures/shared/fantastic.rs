//! The first batch of fantastic creatures (roster draft 2026-12-15), split
//! by creature group. This file keeps only what several groups share: the
//! `humanoid` body builder and a few shared parts (the part helpers are in
//! `creatures::parts`). The creatures themselves are in
//! `beasts_b1`, `humanoids_b1`, `oddities_b1`, `serpents_b1` and
//! `undead_b1`. All stats GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use LimbPos::{Lower, Upper};

/// Torso extra: imp. The leather wings of a size 1 body: the same flight,
/// but a part no bigger than the torso that carries it (consistency audit
/// finding 31).
pub static SMALL_LEATHER_WINGS: PartDef = PartDef {
    name: "small leather wings",
    category: Category::Extra,
    max_hp: 1,
    size: 1,
    extra: &[ExtraEffect::Speed(10.0), ExtraEffect::Evasion(2.0), ExtraEffect::Flies(2)],
    point_bonus: 0.5,
    ..BLANK
};

// ---- Group B (roster batch 2): monsters with reactive extras. ----

/// Head, torso, two arms with a hand each, two legs with an optional foot
/// each, then extras on the head (0) or torso (1).
pub(crate) fn humanoid(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    arm: (&'static PartDef, &'static PartDef),
    leg: (&'static PartDef, Option<&'static PartDef>),
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let mut spec = vec![
        (head, None, Lower),
        (torso, Some(0), Lower),
        (arm.0, Some(1), Upper),
        (arm.0, Some(1), Upper),
        (leg.0, Some(1), Lower),
        (leg.0, Some(1), Lower),
        (arm.1, Some(2), Upper),
        (arm.1, Some(3), Upper),
    ];
    if let Some(foot) = leg.1 {
        spec.push((foot, Some(4), Lower));
        spec.push((foot, Some(5), Lower));
    }
    spec.extend(extras.iter().map(|(def, holder)| (*def, Some(*holder), Lower)));
    build(ids, &spec)
}
/// Torso extra: heals 3 HP per kill or part torn off a foe. GUESS.
pub static CARRION_GUT: PartDef = extra("carrion gut", 3, 1, &[ExtraEffect::Feed(3), ExtraEffect::Conspicuous(2)], 0.5);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::beasts_b1::*;
    use crate::creatures::humanoids_b1::*;

    use crate::creatures::bugs::tests::{check_body, print_stats};

    #[test]
    fn fantastic_bodies_are_well_formed() {
        let mut ids = IdGen::default();
        for (name, b) in [("griffin", griffin(&mut ids)), ("hippogriff", hippogriff(&mut ids))] {
            check_body(name, &b, 4);
            print_stats(name, &b);
        }
        for (name, b, size) in [
            ("imp", imp(&mut ids), 1),
            ("jackalope", jackalope(&mut ids), 1),
            ("minotaur", minotaur(&mut ids), 4),
            ("unicorn", unicorn(&mut ids), 4),
        ] {
            check_body(name, &b, size);
            print_stats(name, &b);
        }
    }
}
