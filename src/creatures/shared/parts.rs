//! Shared part and body builders for creature data.
//!
//! New creature files use these helpers; don't add per-file copies. Bring
//! them in with `use crate::creatures::parts::*;`. A field a helper does
//! not take keeps its `BLANK` value (size 1, natural `Lower`, no slots, no
//! intelligence, no attack). When a part needs a field no helper sets,
//! write the `PartDef` out in full, or override a helper's result with
//! `PartDef { field: value, ..head(...) }`.
//!
//! These replaced the per-batch copies (`ud3_head`, `be4_extra`,
//! `di4_body`, ...) without changing any part's data.

use crate::body::*;
use LimbPos::{Lower, Upper};

// ---- Attacks ----

/// An attack: verb, damage range, size and damage type.
pub(crate) const fn hit(verb: &'static str, lo: i32, hi: i32, size: i32, kind: DamageType) -> Option<AttackDef> {
    Some(AttackDef { verb, damage: (lo, hi), size, kind })
}

/// A sharp attack (bite, claw, sting): verb, damage range and size.
pub(crate) const fn sharp(verb: &'static str, lo: i32, hi: i32, size: i32) -> Option<AttackDef> {
    hit(verb, lo, hi, size, DamageType::Sharp)
}

/// A blunt attack (kick, slam, butt): verb, damage range and size.
pub(crate) const fn blunt(verb: &'static str, lo: i32, hi: i32, size: i32) -> Option<AttackDef> {
    hit(verb, lo, hi, size, DamageType::Blunt)
}

// ---- Heads and torsos ----

/// A head with no intelligence: its slots, HP, size, accuracy, vision and
/// attack (bite).
pub(crate) const fn head(
    name: &'static str,
    slots: &'static [Category],
    max_hp: i32,
    size: i32,
    accuracy: f32,
    vision: i32,
    attack: Option<AttackDef>,
) -> PartDef {
    PartDef { name, category: Category::Head, slots, max_hp, size, accuracy, vision, attack, ..BLANK }
}

/// A head with an intelligence (tier 3 minds, `SMART_INTELLIGENCE`, a
/// batch's own constant): like `head`, with `intelligence` before the
/// attack.
#[allow(clippy::too_many_arguments)]
pub(crate) const fn smart_head(
    name: &'static str,
    slots: &'static [Category],
    max_hp: i32,
    size: i32,
    accuracy: f32,
    vision: i32,
    intelligence: f32,
    attack: Option<AttackDef>,
) -> PartDef {
    PartDef { intelligence, ..head(name, slots, max_hp, size, accuracy, vision, attack) }
}

/// A torso (structural part): HP, size, slots and redirect.
pub(crate) const fn torso(
    name: &'static str,
    max_hp: i32,
    size: i32,
    slots: &'static [Category],
    redirect: i32,
) -> PartDef {
    PartDef { name, category: Category::Structural, max_hp, size, slots, redirect, ..BLANK }
}

// ---- Limbs ----

/// Any limb: natural slot (`Upper` arm or `Lower` leg), HP, size, whether
/// it has an end slot (for a hand, foot, paw or claw), upper accuracy and
/// lower (damage, speed, evasion).
pub(crate) const fn limb(
    name: &'static str,
    natural: LimbPos,
    max_hp: i32,
    size: i32,
    end: bool,
    upper_accuracy: f32,
    lower: (f32, f32, f32),
) -> PartDef {
    PartDef {
        name,
        category: Category::Limb,
        natural,
        max_hp,
        size,
        slots: if end { END_SLOT } else { &[] },
        upper_accuracy,
        lower_damage: lower.0,
        lower_speed: lower.1,
        lower_evasion: lower.2,
        ..BLANK
    }
}

/// The usual leg: natural `Lower`, an end slot for its foot, upper
/// accuracy 0.5, no lower damage; HP, size, speed and evasion.
pub(crate) const fn leg(name: &'static str, max_hp: i32, size: i32, speed: f32, evasion: f32) -> PartDef {
    limb(name, Lower, max_hp, size, true, 0.5, (0.0, speed, evasion))
}

/// A leg with no end slot (insect, spider and crab legs): like `leg`
/// otherwise.
pub(crate) const fn bare_leg(name: &'static str, max_hp: i32, size: i32, speed: f32, evasion: f32) -> PartDef {
    limb(name, Lower, max_hp, size, false, 0.5, (0.0, speed, evasion))
}

// ---- Limb ends (appendages) ----

/// A hand or claw (natural `Upper`): HP, size, attack, upper efficiency
/// and grip. It grasps when `grip` is above 0; a grip of 0 makes a
/// non-grasping claw or pincer.
pub(crate) const fn hand(
    name: &'static str,
    max_hp: i32,
    size: i32,
    attack: Option<AttackDef>,
    upper_eff: f32,
    grip: i32,
) -> PartDef {
    PartDef { name, natural: Upper, max_hp, size, attack, upper_eff, grasping: grip > 0, grip, ..BLANK }
}

/// A foot, hoof or talon (natural `Lower`): HP, size, attack and lower
/// efficiency.
pub(crate) const fn foot(
    name: &'static str,
    max_hp: i32,
    size: i32,
    attack: Option<AttackDef>,
    lower_eff: f32,
) -> PartDef {
    PartDef { name, max_hp, size, attack, lower_eff, ..BLANK }
}

/// A limb end that helps both slots (a paw that also works as a hand):
/// natural `Lower`, HP, size, attack and (upper, lower) efficiency.
pub(crate) const fn limb_end(
    name: &'static str,
    max_hp: i32,
    size: i32,
    attack: Option<AttackDef>,
    eff: (f32, f32),
) -> PartDef {
    PartDef { name, max_hp, size, attack, upper_eff: eff.0, lower_eff: eff.1, ..BLANK }
}

// ---- Extras ----

/// An extra: HP, size, effects and point bonus.
pub(crate) const fn extra(
    name: &'static str,
    max_hp: i32,
    size: i32,
    effects: &'static [ExtraEffect],
    point_bonus: f32,
) -> PartDef {
    PartDef { name, category: Category::Extra, max_hp, size, extra: effects, point_bonus, ..BLANK }
}

// ---- Bodies ----

/// A limb on the torso: its template, the appendage on its end (if any)
/// and its slot position.
pub(crate) type LimbSpec = (&'static PartDef, Option<&'static PartDef>, LimbPos);

/// Two arms with their hands, then two legs with their feet (arms first).
pub(crate) fn biped(
    arm: &'static PartDef,
    hand: Option<&'static PartDef>,
    leg: &'static PartDef,
    foot: Option<&'static PartDef>,
) -> [LimbSpec; 4] {
    [(arm, hand, Upper), (arm, hand, Upper), (leg, foot, Lower), (leg, foot, Lower)]
}

/// Two legs with their feet, then two arms with their hands (legs first,
/// the dinosaur order).
pub(crate) fn biped_legs_first(
    leg: &'static PartDef,
    foot: Option<&'static PartDef>,
    arm: &'static PartDef,
    hand: Option<&'static PartDef>,
) -> [LimbSpec; 4] {
    [(leg, foot, Lower), (leg, foot, Lower), (arm, hand, Upper), (arm, hand, Upper)]
}

/// Four lower legs, each with the same appendage (or none).
pub(crate) fn four_legs(leg: &'static PartDef, end: Option<&'static PartDef>) -> [LimbSpec; 4] {
    [(leg, end, Lower); 4]
}

/// Root (0, a head or a human's torso), torso (1), the limbs on the torso,
/// one appendage per limb that has one, then extras on the given index
/// (0 the root, 1 the torso).
pub(crate) fn assemble(
    ids: &mut IdGen,
    root: &'static PartDef,
    torso: &'static PartDef,
    limbs: &[LimbSpec],
    extras: &[(&'static PartDef, usize)],
) -> Body {
    assemble_heads(ids, root, torso, &[], limbs, extras)
}

/// Like `assemble`, with more heads on the torso (from index 2), before
/// its limbs.
pub(crate) fn assemble_heads(
    ids: &mut IdGen,
    root: &'static PartDef,
    torso: &'static PartDef,
    heads: &[&'static PartDef],
    limbs: &[LimbSpec],
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let mut spec = vec![(root, None, Lower), (torso, Some(0), Lower)];
    spec.extend(heads.iter().map(|h| (*h, Some(1), Lower)));
    let first_limb = spec.len();
    spec.extend(limbs.iter().map(|(l, _, pos)| (*l, Some(1), *pos)));
    for (i, (_, end, pos)) in limbs.iter().enumerate() {
        if let Some(end) = end {
            spec.push((*end, Some(first_limb + i), *pos));
        }
    }
    spec.extend(extras.iter().map(|(def, at)| (*def, Some(*at), Lower)));
    build(ids, &spec)
}

/// Where an extra hangs on a body built by `assemble_necked`.
#[derive(Clone, Copy)]
pub(crate) enum Holder {
    Head,
    /// The neck; with no neck this is the torso.
    Neck,
    Torso,
}

/// Head (0), an optional neck (1), the torso, its limbs with their
/// appendages, then extras on the head, neck or torso.
pub(crate) fn assemble_necked(
    ids: &mut IdGen,
    head: &'static PartDef,
    neck: Option<&'static PartDef>,
    torso: &'static PartDef,
    limbs: &[LimbSpec],
    extras: &[(&'static PartDef, Holder)],
) -> Body {
    let mut spec = vec![(head, None, Lower)];
    if let Some(n) = neck {
        spec.push((n, Some(0), Lower));
    }
    let torso_at = spec.len();
    spec.push((torso, Some(torso_at - 1), Lower));
    let first_limb = spec.len();
    spec.extend(limbs.iter().map(|(l, _, pos)| (*l, Some(torso_at), *pos)));
    for (i, (_, end, pos)) in limbs.iter().enumerate() {
        if let Some(end) = end {
            spec.push((*end, Some(first_limb + i), *pos));
        }
    }
    for (def, at) in extras {
        let holder = match at {
            Holder::Head => 0,
            Holder::Neck => 1,
            Holder::Torso => torso_at,
        };
        spec.push((*def, Some(holder), Lower));
    }
    build(ids, &spec)
}

/// An arthropod: head (0), torso (1), `n` copies of each leg (no ends),
/// then arms (natural `Upper`) each with an optional claw, then extras on
/// the given index.
pub(crate) fn assemble_arthropod(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    legs: &[(&'static PartDef, usize)],
    arms: &[(&'static PartDef, Option<&'static PartDef>)],
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let mut spec = vec![(head, None, Lower), (torso, Some(0), Lower)];
    for (leg, n) in legs {
        spec.extend((0..*n).map(|_| (*leg, Some(1), Lower)));
    }
    let first_arm = spec.len();
    spec.extend(arms.iter().map(|(arm, _)| (*arm, Some(1), Upper)));
    for (i, (_, claw)) in arms.iter().enumerate() {
        if let Some(claw) = claw {
            spec.push((*claw, Some(first_arm + i), Upper));
        }
    }
    spec.extend(extras.iter().map(|(def, holder)| (*def, Some(*holder), Lower)));
    build(ids, &spec)
}
