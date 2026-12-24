//! Whether a weapon beats what the body can do without it.

use super::*;

/// Expected damage of one swing at a plain target (size 2, no evasion):
/// average damage times hit chance, the way `best_attack` compares
/// attacks. Used to compare a held weapon with the bare hand.
pub(super) fn plain_expected(a: &Attack) -> f32 {
    a.average_damage() * hit_chance(a.accuracy, 0, 2, a.size) as f32
}

/// What the weapon `gear` is worth in the hands of `body`, and what the
/// hands holding it would be worth bare: expected damage of a swing at a
/// plain target (`plain_expected`), summed. None if the body does not
/// hold it or it has no melee attack.
pub(super) fn armed_and_bare(body: &Body, gear: GearId) -> Option<(f32, f32)> {
    let grip = body.grips.iter().find(|g| g.gear.id == gear)?;
    grip.gear.melee()?;
    let armed: f32 = body.attacks().iter().filter(|a| a.weapon == Some(gear)).map(plain_expected).sum();
    let bare = body.attacks_without(Some(gear));
    // Worn claw blades count as the bare hand (they stay when it lets go).
    let unarmed: f32 =
        bare.iter().filter(|a| a.weapon != Some(gear) && grip.hands.contains(&a.source)).map(plain_expected).sum();
    Some((armed, unarmed))
}

/// Whether holding the weapon `gear` makes `body` weaker in melee
/// (consistency audit, finding 23): its swing is expected to do less
/// than the natural attacks of the hands holding it would together (a
/// lich's withering hand against a knife). Gear with no melee attack
/// replaces nothing, so it is never weaker. Gear the body was given on
/// purpose (`Body::given_gear`, the ogre's maul) is never let go of.
pub(crate) fn weapon_weakens(body: &Body, gear: GearId) -> bool {
    body.given_gear != Some(gear) && armed_and_bare(body, gear).is_some_and(|(armed, unarmed)| armed < unarmed)
}

/// `armed_and_bare` as it would be with `gear` taken up in `hand` as the
/// main hand (whatever those hands hold now is let go of). None if the
/// hands can't hold it or it has no melee attack.
pub(crate) fn worth_in_hand(body: &Body, hand: PartId, gear: &Gear) -> Option<(f32, f32)> {
    let mut armed = body.clone();
    let id = gear.id;
    armed.hold(hand, gear.clone()).ok()?;
    armed_and_bare(&armed, id)
}

/// What a held weapon is worth in melee where it is (`armed_and_bare`);
/// 0 for gear with no melee attack.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn held_worth(body: &Body, gear: GearId) -> f32 {
    armed_and_bare(body, gear).map_or(0.0, |(armed, _)| armed)
}

/// Whether `body` would be weaker in melee holding `gear` with `hand` as
/// the main hand than with those hands bare (`weapon_weakens`).
pub(crate) fn weapon_would_weaken(body: &Body, hand: PartId, gear: &Gear) -> bool {
    body.given_gear != Some(gear.id) && worth_in_hand(body, hand, gear).is_some_and(|(armed, unarmed)| armed < unarmed)
}

/// Whether a creature with this body and pack would throw `g`, which it
/// holds: a launcher it can't fire (tier 1 always; tier 2 and up once out
/// of ammo), or a weapon made for throwing (tier 1 always; tier 2 and up
/// only with another weapon in hand to fall back on, GUESS).
pub(crate) fn would_throw(body: &Body, pack: &[Gear], g: &Gear) -> bool {
    let tier = body.intelligence_tier();
    // Item generation: a cursed item never leaves the hand.
    if g.roll.cursed {
        return false;
    }
    if let Some(l) = g.launcher() {
        return tier == 1 || (g.loaded.is_none() && !pack.iter().any(|x| item_ranged::fits_launcher(x, l.ammo)));
    }
    if g.def.throw.is_none() {
        return false;
    }
    tier == 1 || body.grips.iter().any(|o| o.gear.id != g.id && o.gear.melee().is_some() && o.gear.launcher().is_none())
}

/// The held weapons a creature lets go of because it fights better
/// without them (finding 23): those that make it weaker in melee
/// (`weapon_weakens`), except what it still has a use for at range. A
/// launcher it can fire is always kept; something it means to throw is
/// kept until a foe is next to it (`foe_adjacent`).
pub(crate) fn weapons_to_shed(body: &Body, pack: &[Gear], foe_adjacent: bool) -> Vec<GearId> {
    body.grips
        .iter()
        .filter(|g| {
            let throws = would_throw(body, pack, &g.gear);
            let fires = g.gear.def.launcher.is_some() && !throws;
            // Item generation: a cursed item stays on.
            !g.gear.roll.cursed && !fires && (foe_adjacent || !throws) && weapon_weakens(body, g.gear.id)
        })
        .map(|g| g.gear.id)
        .collect()
}
