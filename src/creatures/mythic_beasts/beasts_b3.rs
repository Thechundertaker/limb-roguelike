//! Creature batch 3, mythic beasts (group MythicBeast): the eight of the
//! fantastic first 13 that join the category (tanuki, baku, hellhound,
//! raiju, kelpie, nue, ammit, roc) and the 44 of "Mythic beasts: 44
//! more" (handoff/notes/batch3/doc-snapshot.txt). No category-owned
//! rules: the kelpie's sticky hide (StickyHide) and the snatching
//! talons of the roc, kasha and ziz (Snatch) are shared rules that only
//! sit on the parts here; the game rules are the rules builder's.
//!
//! Bodies are head-rooted like the first animals: index 0 the head,
//! index 1 the torso hanging from it, then any second heads on the
//! torso, the limbs, their end pieces and the extras (`parts::assemble_heads`).
//! Every walking leg has a foot. Legs and feet of the plain animals
//! (cat, fox, hound, wolf, deer, horse, lion, bear) are reused where the
//! beast is that animal in shape.
//!
//! Elements follow the snapshot; statuses follow the element rules
//! (docs/part-rules.md section 3): Bleed only from Metal parts, so the
//! bleeding claws and teeth are small Metal parts, also on beasts
//! listed as element-less or of another element (as the dinosaurs did);
//! Burning only from Fire parts.
//!
//! The snapshot's evasion numbers (+10, +30) are the game's 1 and 3;
//! "Speed +1" is +10 speed. "Bite with Grip" is a grabbing bite
//! (`Grab`), the existing rule that holds on. Size 4-5 bodies keep their
//! limb damage low. Every number is a GUESS, tuned with `SIM_ONLY=...
//! cargo test --release sim_only -- --ignored --nocapture`.

use crate::body::*;
use crate::creatures::mundane::{
    BEAR_LEG, BEAR_PAW, BOAR_HOOF, BOAR_LEG, BULL_HOOF, DEER_HOOF, DEER_LEG, FOX_PAW, HORSE_LEG, LION_LEG, LION_PAW,
    RABBIT_FOOT, RABBIT_LEG, WEASEL_LEG, WEASEL_PAW, WOLF_LEG, WOLF_PAW,
};
use crate::creatures::parts::*;
use crate::creatures::{
    FEATHERED_WINGS, FIRE_GLAND, GREAT_FEATHERED_WINGS, LEATHER_WINGS, SMALL_FEATHERED_WINGS, THIEVING_CROP,
};
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::Lower;

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// Natural shots lose this much hit chance per tile past the first (as
/// the other natural shots).
const MB3_FALLOFF: f32 = 5.0;

/// A natural shot out to `max` tiles. `damage` (0, 0) carries only its
/// status.
#[allow(clippy::too_many_arguments)] // reads like the snapshot's table
const fn mb3_shot(
    verb: &'static str,
    damage: (i32, i32),
    size: i32,
    kind: DamageType,
    max: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> Option<NaturalRanged> {
    Some(NaturalRanged {
        verb,
        damage,
        size,
        kind,
        range: RangeDef { min: 1, max, falloff: MB3_FALLOFF },
        charges,
        recharge,
        inflict,
    })
}

/// `N` copies of one lower limb.
fn mb3_legs<const N: usize>(leg: &'static PartDef, end: &'static PartDef) -> [LimbSpec; N] {
    [(leg, Some(end), Lower); N]
}

/// Two front legs with one foot, two hind legs with another.
fn mb3_fore_hind(fore: LimbSpec, hind: LimbSpec) -> [LimbSpec; 4] {
    [fore, fore, hind, hind]
}

/// A head holding the torso.
const MB3_HEAD: &[Category] = &[S];
/// A head holding the torso and one extra.
const MB3_HEAD_X: &[Category] = &[S, X];
/// A head holding the torso and two extras.
const MB3_HEAD_XX: &[Category] = &[S, X, X];
/// Four legs, no extra.
const MB3_FOUR: &[Category] = &[H, L, L, L, L];
/// Four legs and one extra.
const MB3_FOUR_X: &[Category] = &[H, L, L, L, L, X];
/// Four legs and two extras.
const MB3_FOUR_XX: &[Category] = &[H, L, L, L, L, X, X];
/// Two legs and two extras (wings and one more).
const MB3_BIRD_XX: &[Category] = &[H, L, L, X, X];
/// Two legs and three extras.
const MB3_BIRD_XXX: &[Category] = &[H, L, L, X, X, X];

// ==== Tier 1 ====

// ---- Tanuki: tier 1, size 2, neutral, Wood. Passes for an item. ----

pub static TANUKI_HEAD: PartDef = head("tanuki head", MB3_HEAD, 3, 1, 4.0, 8, sharp("bite", 1, 2, 1));
/// Wood: a forest trickster. GUESS.
pub static TANUKI_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("tanuki torso", 6, 2, MB3_FOUR_XX, 20) };
pub static TANUKI_LEG: PartDef = leg("tanuki leg", 2, 1, 12.0, 0.5);
pub static TANUKI_PAW: PartDef = limb_end("tanuki paw", 1, 1, None, (0.0, 0.10));
/// Torso extra: lies on the floor looking like a loose item until you
/// step next to it (Mimicry, priced like the mimic's gilded veneer).
/// GUESS.
pub static TANUKI_LEAF: PartDef = extra("shape-shifting leaf", 1, 1, &[Mimicry], 1.0);
/// Torso extra: a round belly, +1 protection on the torso. GUESS.
pub static ROUND_BELLY: PartDef = extra("round belly", 3, 1, &[Protection(1)], 0.0);

/// Tanuki: a shape-shifting leaf and a round belly on a raccoon dog.
pub fn tanuki(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &TANUKI_HEAD,
        &TANUKI_TORSO,
        &[],
        &mb3_legs::<4>(&TANUKI_LEG, &TANUKI_PAW),
        &[(&TANUKI_LEAF, 1), (&ROUND_BELLY, 1)],
    )
}

// ---- Cactus cat: tier 1, size 2, predator, Wood. Spines, bleeding blades. ----

pub static CACTUS_CAT_HEAD: PartDef = head("cactus cat head", MB3_HEAD, 3, 1, 4.0, 8, sharp("bite", 1, 1, 1));
/// Wood: a desert plant-cat. GUESS.
pub static CACTUS_CAT_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("cactus cat torso", 6, 2, MB3_FOUR_X, 20) };
pub static CACTUS_CAT_LEG: PartDef = limb("cactus cat leg", Lower, 2, 1, true, 1.0, (0.0, 14.0, 0.6));
/// Fore feet: bony blades whose slashes may bleed (Metal: Bleed is
/// Metal's status). GUESS.
pub static CACTUS_CAT_BLADE: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 2).with_chance(30))],
    ..limb_end("cactus cat forearm blade", 1, 1, sharp("slash", 1, 1, 1), (0.05, 0.10))
};
pub static CACTUS_CAT_PAW: PartDef = limb_end("cactus cat paw", 1, 1, None, (0.0, 0.10));
/// Torso extra: melee attackers take 1 sharp damage. GUESS.
pub static CACTUS_SPINES: PartDef = extra("cactus spines", 2, 1, &[Thorns { damage: 1, sharp: true }], 0.5);

/// Cactus cat: blades on the fore legs, spines on the torso.
pub fn cactus_cat(ids: &mut IdGen) -> Body {
    let legs = mb3_fore_hind(
        (&CACTUS_CAT_LEG, Some(&CACTUS_CAT_BLADE), Lower),
        (&CACTUS_CAT_LEG, Some(&CACTUS_CAT_PAW), Lower),
    );
    assemble_heads(ids, &CACTUS_CAT_HEAD, &CACTUS_CAT_TORSO, &[], &legs, &[(&CACTUS_SPINES, 1)])
}

// ---- Carbuncle: tier 1, size 1, prey, Fire. A gem that flashes. ----

pub static CARBUNCLE_HEAD: PartDef = head("carbuncle head", MB3_HEAD_X, 2, 1, 4.0, 8, sharp("nip", 1, 1, 1));
/// Fire: a glowing red beast. GUESS.
pub static CARBUNCLE_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("carbuncle torso", 4, 1, MB3_FOUR, 15) };
/// Head extra: the gem flashes when struck (melee attackers blinded 1
/// turn) and shines from afar. GUESS.
pub static CARBUNCLE_GEM: PartDef =
    extra("carbuncle gem", 1, 1, &[OnStruck(Inflict::new(Blinded, 2, 1)), Conspicuous(2)], 0.0);

/// Carbuncle: a gem in its forehead, the weasel's legs.
pub fn carbuncle(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &CARBUNCLE_HEAD,
        &CARBUNCLE_TORSO,
        &[],
        &mb3_legs::<4>(&WEASEL_LEG, &WEASEL_PAW),
        &[(&CARBUNCLE_GEM, 0)],
    )
}

// ---- Chamrosh: tier 1, size 2, neutral. A dog with an eagle's head. ----

/// Eagle head: a peck and +2 vision over a dog's. GUESS.
pub static CHAMROSH_HEAD: PartDef = head("chamrosh eagle head", MB3_HEAD, 3, 1, 4.0, 10, sharp("peck", 1, 2, 1));
pub static CHAMROSH_TORSO: PartDef = torso("chamrosh torso", 6, 2, MB3_FOUR_X, 20);
pub static CHAMROSH_LEG: PartDef = leg("chamrosh leg", 2, 1, 13.0, 0.5);
pub static CHAMROSH_PAW: PartDef = limb_end("chamrosh paw", 1, 1, None, (0.0, 0.10));

/// Chamrosh: a dog body with small feathered wings.
pub fn chamrosh(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &CHAMROSH_HEAD,
        &CHAMROSH_TORSO,
        &[],
        &mb3_legs::<4>(&CHAMROSH_LEG, &CHAMROSH_PAW),
        &[(&SMALL_FEATHERED_WINGS, 1)],
    )
}

// ---- Dahu: tier 1, size 2, prey, Earth. Lopsided, nimble. ----

pub static DAHU_HEAD: PartDef = head("dahu head", MB3_HEAD, 3, 1, 4.0, 8, blunt("butt", 1, 1, 1));
/// Earth: a mountain goat. GUESS.
pub static DAHU_TORSO: PartDef = PartDef { element: Some(Element::Earth), ..torso("dahu torso", 6, 2, MB3_FOUR_X, 20) };
pub static DAHU_SHORT_LEG: PartDef = leg("dahu short leg", 2, 1, 12.0, 0.6);
pub static DAHU_LONG_LEG: PartDef = leg("dahu long leg", 2, 1, 14.0, 0.6);
/// Weak kicks. GUESS.
pub static DAHU_HOOF: PartDef = limb_end("dahu hoof", 1, 1, blunt("kick", 1, 1, 1), (0.0, 0.10));
/// Torso extra: a sidelong gait on the slope, +10 speed, +1 evasion and
/// a steady grip. GUESS.
pub static LOPSIDED_GAIT: PartDef = extra("lopsided gait", 2, 1, &[Speed(10.0), Evasion(1.0), Grip(1)], 1.0);

/// Dahu: short legs on one side, long on the other.
pub fn dahu(ids: &mut IdGen) -> Body {
    let legs = mb3_fore_hind((&DAHU_SHORT_LEG, Some(&DAHU_HOOF), Lower), (&DAHU_LONG_LEG, Some(&DAHU_HOOF), Lower));
    assemble_heads(ids, &DAHU_HEAD, &DAHU_TORSO, &[], &legs, &[(&LOPSIDED_GAIT, 1)])
}

// ---- Drop bear: tier 1, size 2, predator. Drops from above. ----

pub static DROP_BEAR_HEAD: PartDef = head("drop bear head", MB3_HEAD, 3, 1, 4.0, 8, sharp("bite", 1, 2, 1));
pub static DROP_BEAR_TORSO: PartDef = torso("drop bear torso", 6, 2, MB3_FOUR_X, 20);
pub static DROP_BEAR_LEG: PartDef = limb("drop bear leg", Lower, 2, 1, true, 1.0, (0.0, 10.0, 0.4));
pub static DROP_BEAR_CLAW: PartDef = limb_end("drop bear claw", 1, 1, sharp("claw", 1, 1, 1), (0.05, 0.10));
/// Torso extra: leaps up to 3 tiles every 6 turns, and the first hit of
/// a charge (the landing) may stun 1 turn (50%). GUESS.
pub static DROP_BEAR_HAUNCHES: PartDef =
    extra("drop bear haunches", 2, 1, &[Leap(3, 6), ChargeInflict(Inflict::new(Stun, 0, 1).with_chance(50))], 0.5);

/// Drop bear: clawed koala legs and leaping haunches.
pub fn drop_bear(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &DROP_BEAR_HEAD,
        &DROP_BEAR_TORSO,
        &[],
        &mb3_legs::<4>(&DROP_BEAR_LEG, &DROP_BEAR_CLAW),
        &[(&DROP_BEAR_HAUNCHES, 1)],
    )
}

// ---- Hidebehind: tier 1, size 2, predator. Hard to see while still. ----

pub static HIDEBEHIND_HEAD: PartDef = head("hidebehind head", MB3_HEAD, 3, 1, 4.0, 8, sharp("bite", 1, 1, 1));
pub static HIDEBEHIND_TORSO: PartDef = torso("hidebehind thin torso", 5, 2, MB3_FOUR_X, 20);
pub static HIDEBEHIND_LEG: PartDef = limb("hidebehind leg", Lower, 2, 1, true, 1.0, (0.0, 13.0, 0.6));
/// Its rakes may bleed (Metal: Bleed is Metal's status). GUESS.
pub static HIDEBEHIND_CLAW: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 2).with_chance(30))],
    ..limb_end("hidebehind claw", 1, 1, sharp("claw", 1, 1, 1), (0.05, 0.10))
};
pub static HIDEBEHIND_PAW: PartDef = limb_end("hidebehind hind paw", 1, 1, None, (0.0, 0.10));
/// Torso extra: after standing still, +3 evasion (priced like the
/// chameleon's shifting scales). GUESS.
pub static HIDEBEHIND_STILLNESS: PartDef = extra("hidebehind stillness", 2, 1, &[WhenStill(&Evasion(3.0))], 0.5);

/// Hidebehind: bleeding fore claws, stillness on the torso.
pub fn hidebehind(ids: &mut IdGen) -> Body {
    let legs = mb3_fore_hind(
        (&HIDEBEHIND_LEG, Some(&HIDEBEHIND_CLAW), Lower),
        (&HIDEBEHIND_LEG, Some(&HIDEBEHIND_PAW), Lower),
    );
    assemble_heads(ids, &HIDEBEHIND_HEAD, &HIDEBEHIND_TORSO, &[], &legs, &[(&HIDEBEHIND_STILLNESS, 1)])
}

// ---- Kamaitachi: tier 1, size 1, predator, Metal. Sickle weasel. ----

pub static KAMAITACHI_HEAD: PartDef = head("kamaitachi head", MB3_HEAD, 2, 1, 4.0, 8, sharp("bite", 1, 1, 1));
/// Metal: a living blade. GUESS.
pub static KAMAITACHI_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("kamaitachi torso", 4, 1, MB3_FOUR_X, 15) };
/// Fore feet: sickles whose cuts may bleed. GUESS.
pub static KAMAITACHI_SICKLE: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 2).with_chance(30))],
    ..limb_end("kamaitachi sickle", 1, 1, sharp("slash", 1, 1, 1), (0.05, 0.10))
};
/// Torso extra: rides the whirlwind, +10 speed and +2 evasion against
/// size 1 attackers. GUESS.
pub static WHIRLWIND_RIDE: PartDef = extra("whirlwind ride", 1, 1, &[Speed(10.0), SmallEvasion(2.0)], 1.0);

/// Kamaitachi: sickles on the weasel's fore legs, a whirlwind ride.
pub fn kamaitachi(ids: &mut IdGen) -> Body {
    let legs = mb3_fore_hind((&WEASEL_LEG, Some(&KAMAITACHI_SICKLE), Lower), (&WEASEL_LEG, Some(&WEASEL_PAW), Lower));
    assemble_heads(ids, &KAMAITACHI_HEAD, &KAMAITACHI_TORSO, &[], &legs, &[(&WHIRLWIND_RIDE, 1)])
}

// ---- Lavellan: tier 1, size 1, neutral, Water. Poison both ways. ----

/// Venomous bite. GUESS.
pub static LAVELLAN_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 3))],
    point_bonus: 0.5,
    ..head("lavellan head", MB3_HEAD, 2, 1, 4.0, 8, sharp("bite", 1, 1, 1))
};
/// Water: a river shrew. GUESS.
pub static LAVELLAN_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("lavellan torso", 4, 1, MB3_FOUR_X, 15) };
/// Torso extra: whatever bites it is poisoned. GUESS.
pub static LAVELLAN_SKIN: PartDef = extra("lavellan venom skin", 1, 1, &[OnBitten(Inflict::new(Poison, 1, 3))], 0.0);

/// Lavellan: a venomous rodent on the weasel's legs.
pub fn lavellan(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &LAVELLAN_HEAD,
        &LAVELLAN_TORSO,
        &[],
        &mb3_legs::<4>(&WEASEL_LEG, &WEASEL_PAW),
        &[(&LAVELLAN_SKIN, 1)],
    )
}

// ---- Leontophone: tier 1, size 1, prey. Toxic flesh. ----

pub static LEONTOPHONE_HEAD: PartDef = head("leontophone head", MB3_HEAD, 2, 1, 4.0, 8, sharp("nip", 1, 1, 1));
pub static LEONTOPHONE_TORSO: PartDef = torso("leontophone torso", 4, 1, MB3_FOUR_X, 15);
/// Torso extra: whatever bites it is poisoned 2 a turn, and every 8
/// turns it sweats poison onto all next to it. No rule fires on death,
/// so the snapshot's death burst is a timed one. GUESS.
pub static TOXIC_FLESH: PartDef =
    extra("toxic flesh", 1, 1, &[OnBitten(Inflict::new(Poison, 2, 3)), Burst(1, 8, Inflict::new(Poison, 1, 3))], 0.0);

/// Leontophone: toxic flesh on the weasel's legs.
pub fn leontophone(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &LEONTOPHONE_HEAD,
        &LEONTOPHONE_TORSO,
        &[],
        &mb3_legs::<4>(&WEASEL_LEG, &WEASEL_PAW),
        &[(&TOXIC_FLESH, 1)],
    )
}

// ---- Squonk: tier 1, size 1, prey, Water. Weeps, flees. ----

pub static SQUONK_HEAD: PartDef = head("squonk head", MB3_HEAD, 2, 1, 3.0, 6, sharp("nip", 1, 1, 1));
/// Water: a creature of tears. GUESS.
pub static SQUONK_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("squonk torso", 4, 1, MB3_FOUR_X, 15) };
pub static SQUONK_LEG: PartDef = leg("squonk stubby leg", 1, 1, 10.0, 0.4);
pub static SQUONK_FOOT: PartDef = limb_end("squonk foot", 1, 1, None, (0.0, 0.05));
/// Torso extra: warty skin that tears (hits on it deal 1 more), so
/// pitiful that attackers hesitate, and every 6 turns a puddle of tears
/// slows all next to it (Slow: Muddy is Earth's). GUESS.
pub static SQUONK_WARTS: PartDef =
    extra("squonk warts", 1, 1, &[Fragile(1), Hesitate(20), Burst(1, 6, Inflict::new(Slow, 20, 2))], 0.5);

/// Squonk: weeping warts on a stubby body.
pub fn squonk(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &SQUONK_HEAD,
        &SQUONK_TORSO,
        &[],
        &mb3_legs::<4>(&SQUONK_LEG, &SQUONK_FOOT),
        &[(&SQUONK_WARTS, 1)],
    )
}

// ---- Sigbin: tier 1, size 2, predator. Walks backwards, kicks. ----

pub static SIGBIN_HEAD: PartDef = head("sigbin head", MB3_HEAD, 3, 1, 4.0, 8, sharp("bite", 1, 1, 1));
pub static SIGBIN_TORSO: PartDef = torso("sigbin torso", 6, 2, MB3_FOUR_X, 20);
pub static SIGBIN_LEG: PartDef = leg("sigbin leg", 2, 1, 13.0, 0.5);
pub static SIGBIN_PAW: PartDef = limb_end("sigbin paw", 1, 1, None, (0.0, 0.10));
/// Hind feet: a backward kick that knocks the target back a tile.
/// GUESS.
pub static SIGBIN_HOOF: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..limb_end("sigbin hind hoof", 1, 1, blunt("kick", 1, 1, 1), (0.0, 0.10))
};
/// Torso extra: a lashing tail that may weaken, and its backward gait
/// is hard to aim at from afar (+3 evasion vs ranged). GUESS.
pub static SIGBIN_TAIL: PartDef = PartDef {
    attack: blunt("lash", 1, 1, 1),
    ..extra(
        "sigbin tail",
        2,
        1,
        &[StrikeInflict(Inflict::new(Weakened, 1, 2).with_chance(30)), RangedEvasion(3.0)],
        0.5,
    )
};

/// Sigbin: kicking hind hooves and a weakening tail.
pub fn sigbin(ids: &mut IdGen) -> Body {
    let legs = mb3_fore_hind((&SIGBIN_LEG, Some(&SIGBIN_PAW), Lower), (&SIGBIN_LEG, Some(&SIGBIN_HOOF), Lower));
    assemble_heads(ids, &SIGBIN_HEAD, &SIGBIN_TORSO, &[], &legs, &[(&SIGBIN_TAIL, 1)])
}

// ---- Wolpertinger: tier 1, size 1, prey, Wood. Antlered, winged hare. ----

pub static WOLPERTINGER_HEAD: PartDef =
    head("wolpertinger fanged head", MB3_HEAD_X, 2, 1, 4.0, 8, sharp("bite", 1, 1, 1));
/// Wood: a forest oddity. GUESS.
pub static WOLPERTINGER_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("wolpertinger torso", 4, 1, MB3_FOUR_X, 15) };
/// Head extra: little antlers that butt with every bump. GUESS.
pub static WOLPERTINGER_ANTLERS: PartDef =
    PartDef { attack: blunt("butt", 1, 1, 1), ..extra("wolpertinger antlers", 1, 1, &[], 0.5) };

/// Wolpertinger: antlers, small duck wings, the rabbit's legs.
pub fn wolpertinger(ids: &mut IdGen) -> Body {
    let legs = mb3_fore_hind((&RABBIT_LEG, Some(&WEASEL_PAW), Lower), (&RABBIT_LEG, Some(&RABBIT_FOOT), Lower));
    assemble_heads(
        ids,
        &WOLPERTINGER_HEAD,
        &WOLPERTINGER_TORSO,
        &[],
        &legs,
        &[(&WOLPERTINGER_ANTLERS, 0), (&SMALL_FEATHERED_WINGS, 1)],
    )
}

// ==== Tier 2 ====

// ---- Baku: tier 2, size 3, neutral. Eats dreams. ----

pub static BAKU_HEAD: PartDef = head("baku head", MB3_HEAD_XX, 9, 2, 5.0, 8, sharp("bite", 3, 4, 2));
pub static BAKU_TORSO: PartDef = torso("baku torso", 26, 3, MB3_FOUR, 25);
pub static BAKU_LEG: PartDef = leg("baku leg", 4, 1, 17.0, 0.4);
pub static BAKU_FOOT: PartDef = limb_end("baku foot", 2, 1, blunt("stomp", 1, 2, 1), (0.0, 0.10));
/// Head extra: a trunk that lashes with every bump and heals the baku 1
/// a hit. It heals on every hit: no rule knows a sleeping target.
/// GUESS.
pub static BAKU_TRUNK: PartDef =
    PartDef { attack: blunt("lash", 2, 3, 1), ..extra("baku trunk", 3, 1, &[HealOnHit(1)], 1.0) };
/// Head extra: a dream-laden breath, 3 tiles every 6 turns; 15% to put
/// the target to sleep 2 turns. GUESS.
pub static DREAM_BREATH: PartDef = PartDef {
    ranged: mb3_shot("exhale", (0, 0), 1, DamageType::Blunt, 3, 1, 6, Some(Inflict::new(Sleep, 0, 2).with_chance(15))),
    ..extra("dream breath", 1, 1, &[], 0.0)
};

/// Baku: a trunk and a dream breath on the head, four thick legs.
pub fn baku(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &BAKU_HEAD,
        &BAKU_TORSO,
        &[],
        &mb3_legs::<4>(&BAKU_LEG, &BAKU_FOOT),
        &[(&BAKU_TRUNK, 0), (&DREAM_BREATH, 0)],
    )
}

// ---- Ahuizotl: tier 2, size 2, predator, Water. A hand on its tail. ----

pub static AHUIZOTL_HEAD: PartDef = head("ahuizotl head", MB3_HEAD, 8, 1, 5.0, 8, sharp("bite", 2, 5, 1));
/// Water: lurks in lakes. GUESS.
pub static AHUIZOTL_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("ahuizotl torso", 20, 2, MB3_FOUR_X, 25) };
pub static AHUIZOTL_LEG: PartDef = limb("ahuizotl leg", Lower, 3, 1, true, 1.0, (0.0, 16.0, 0.8));
pub static AHUIZOTL_PAW: PartDef =
    PartDef { extra: &[Swims], ..limb_end("ahuizotl paw", 2, 1, sharp("scratch", 1, 1, 1), (0.05, 0.10)) };
/// Torso extra: a hand on the end of its tail. It holds gear, clutches
/// with every bump, and what it clutches can't step away and takes 1 a
/// turn. GUESS.
pub static TAIL_HAND: PartDef =
    PartDef { attack: blunt("clutch", 1, 2, 1), ..extra("ahuizotl tail hand", 3, 1, &[Hand, Grab { damage: 1 }], 1.0) };

/// Ahuizotl: a dog-monkey with a grabbing tail hand.
pub fn ahuizotl(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &AHUIZOTL_HEAD,
        &AHUIZOTL_TORSO,
        &[],
        &mb3_legs::<4>(&AHUIZOTL_LEG, &AHUIZOTL_PAW),
        &[(&TAIL_HAND, 1)],
    )
}

// ---- Bonnacon: tier 2, size 3, prey, Fire. Burning dung. ----

pub static BONNACON_HEAD: PartDef = head("bonnacon head", MB3_HEAD_X, 10, 2, 5.0, 8, blunt("butt", 2, 4, 2));
pub static BONNACON_LEG: PartDef = leg("bonnacon leg", 4, 1, 18.0, 0.5);
/// Fire: its dung burns. GUESS.
pub static BONNACON_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("bonnacon torso", 28, 3, MB3_FOUR_X, 25) };
/// Head extra: horns curled inward, too weak to gore, but a charge
/// still hits 2 harder. GUESS.
pub static BONNACON_HORNS: PartDef = extra("inward-curled horns", 3, 1, &[Charge(2)], 0.5);
/// Torso extra: sprays burning dung behind it, 3 tiles, once every 8
/// turns; 50% to set the target burning. Element-only fire (a spray).
/// GUESS.
pub static BURNING_DUNG: PartDef = PartDef {
    element: Some(Element::Fire),
    ranged: mb3_shot(
        "spray",
        (1, 3),
        1,
        DamageType::Elemental,
        3,
        1,
        8,
        Some(Inflict::new(Burning, 1, 3).with_chance(50)),
    ),
    ..extra("burning dung", 2, 1, &[], 0.0)
};

/// Bonnacon: a bull with curled horns, the boar's hooves and burning dung.
pub fn bonnacon(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &BONNACON_HEAD,
        &BONNACON_TORSO,
        &[],
        &mb3_legs::<4>(&BONNACON_LEG, &BOAR_HOOF),
        &[(&BONNACON_HORNS, 0), (&BURNING_DUNG, 1)],
    )
}

// ---- Ceryneian hind: tier 2, size 3, prey, Metal. Never caught. ----

pub static HIND_HEAD: PartDef = head("ceryneian hind head", MB3_HEAD_X, 10, 1, 5.0, 10, blunt("butt", 1, 1, 1));
pub static HIND_LEG: PartDef = leg("ceryneian hind leg", 3, 1, 22.0, 1.0);
/// Metal: golden and bronze. GUESS.
pub static HIND_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("ceryneian hind torso", 24, 3, MB3_FOUR_X, 25) };
/// Head extra: golden antlers that gore with every bump. GUESS.
pub static GOLDEN_ANTLERS: PartDef =
    PartDef { attack: sharp("gore", 1, 2, 1), ..extra("golden antlers", 3, 1, &[], 0.5) };
/// Bronze hooves: a kick that knocks the target back a tile. GUESS.
pub static BRONZE_HOOF: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..limb_end("bronze hoof", 2, 1, blunt("kick", 1, 1, 1), (0.0, 0.15))
};
/// Torso extra: +15 speed, +0.5 evasion, and attackers may hesitate.
/// GUESS.
pub static HIND_FLEETNESS: PartDef = extra("tireless stride", 2, 1, &[Speed(15.0), Evasion(0.5), Hesitate(10)], 1.5);

/// Ceryneian hind: golden antlers, swift legs on bronze hooves.
pub fn ceryneian_hind(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &HIND_HEAD,
        &HIND_TORSO,
        &[],
        &mb3_legs::<4>(&HIND_LEG, &BRONZE_HOOF),
        &[(&GOLDEN_ANTLERS, 0), (&HIND_FLEETNESS, 1)],
    )
}

// ---- Cu sith: tier 2, size 3, predator, Wood. A howl that frightens. ----

/// Its bite holds on. GUESS.
pub static CU_SITH_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("cu sith head", MB3_HEAD_X, 9, 2, 5.0, 8, sharp("bite", 2, 5, 2))
};
/// Wood: shaggy green fur. GUESS.
pub static CU_SITH_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("cu sith shaggy torso", 24, 3, MB3_FOUR, 25) };
/// Head extra: howls out to 4 tiles, 3 howls regrown 10 turns after the
/// last; frightens, no damage. GUESS.
pub static CU_SITH_HOWL: PartDef = PartDef {
    ranged: mb3_shot("howl", (0, 0), 1, DamageType::Blunt, 4, 3, 10, Some(Inflict::new(Frightened, 30, 2))),
    ..extra("cu sith howl", 2, 1, &[], 0.0)
};

/// Cu sith: a grabbing bite and a howl on a huge hound, the wolf's legs.
pub fn cu_sith(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &CU_SITH_HEAD, &CU_SITH_TORSO, &[], &mb3_legs::<4>(&WOLF_LEG, &WOLF_PAW), &[(&CU_SITH_HOWL, 0)])
}

// ---- Hodag: tier 2, size 3, predator, Earth. A spiked back. ----

pub static HODAG_HEAD: PartDef = head("hodag grinning head", MB3_HEAD_X, 9, 2, 5.0, 8, sharp("bite", 2, 3, 2));
/// Earth: a squat swamp brute. GUESS.
pub static HODAG_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("hodag torso", 22, 3, MB3_FOUR_X, 25) };
/// Head extra: horns that gore with every bump; a charge hits 2 harder.
/// GUESS.
pub static HODAG_HORNS: PartDef =
    PartDef { attack: sharp("gore", 1, 2, 1), ..extra("hodag horns", 3, 1, &[Charge(2)], 1.0) };
/// Torso extra: a spiked back, armoured torso 1 and 1 sharp damage to
/// melee attackers. GUESS.
pub static SPIKED_BACK: PartDef =
    extra("hodag spiked back", 4, 1, &[TorsoArmour(1), Thorns { damage: 1, sharp: true }], 1.0);

pub static HODAG_FOOT: PartDef = limb_end("hodag clawed foot", 2, 1, sharp("claw", 1, 1, 1), (0.0, 0.10));

/// Hodag: horns, a spiked back, the boar's legs.
pub fn hodag(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &HODAG_HEAD,
        &HODAG_TORSO,
        &[],
        &mb3_legs::<4>(&BOAR_LEG, &HODAG_FOOT),
        &[(&HODAG_HORNS, 0), (&SPIKED_BACK, 1)],
    )
}

// ---- Impundulu: tier 2, size 2, predator, Lightning. The lightning bird. ----

/// Its beak drinks blood: heals 1 a sharp hit. GUESS.
pub static IMPUNDULU_HEAD: PartDef = PartDef {
    extra: &[Lifesteal(1)],
    point_bonus: 0.5,
    ..head("impundulu head", MB3_HEAD_X, 11, 1, 5.0, 10, sharp("peck", 3, 5, 1))
};
/// Lightning: the bird is the storm. GUESS.
pub static IMPUNDULU_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("impundulu torso", 32, 2, MB3_BIRD_XX, 20) };
pub static IMPUNDULU_LEG: PartDef = limb("impundulu leg", Lower, 4, 1, true, 1.0, (0.0, 17.0, 1.0));
pub static IMPUNDULU_TALON: PartDef = limb_end("impundulu talon", 2, 1, sharp("rake", 2, 3, 1), (0.05, 0.10));
/// Head extra: a lightning bolt, 4 tiles, once every 6 turns; 25% to
/// stun 1 turn. Element-only lightning. Hits of lightning heal it
/// (Element-fed). GUESS.
pub static IMPUNDULU_BOLT: PartDef = PartDef {
    element: Some(Element::Lightning),
    ranged: mb3_shot("bolt", (1, 3), 1, DamageType::Elemental, 4, 1, 6, Some(Inflict::new(Stun, 0, 1).with_chance(25))),
    ..extra("thunder plumes", 2, 1, &[ElementFed], 0.5)
};

/// Impundulu: a blood-drinking beak, thunder plumes, feathered wings.
pub fn impundulu(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &IMPUNDULU_HEAD,
        &IMPUNDULU_TORSO,
        &[],
        &mb3_legs::<2>(&IMPUNDULU_LEG, &IMPUNDULU_TALON),
        &[(&IMPUNDULU_BOLT, 0), (&FEATHERED_WINGS, 1)],
    )
}

// ---- Nekomata: tier 2, size 2, predator, Fire. A forked tail, ghostfire. ----

pub static NEKOMATA_HEAD: PartDef = head("nekomata head", MB3_HEAD_X, 8, 1, 5.0, 10, sharp("bite", 3, 4, 1));
/// Fire: ghostfire burns in it. GUESS.
pub static NEKOMATA_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("nekomata torso", 22, 2, MB3_FOUR_XX, 20) };
pub static NEKOMATA_LEG: PartDef = limb("nekomata leg", Lower, 3, 1, true, 1.0, (0.0, 16.0, 0.8));
pub static NEKOMATA_PAW: PartDef = limb_end("nekomata paw", 2, 1, sharp("claw", 1, 2, 1), (0.05, 0.10));
/// Torso extra (two of them): one fork of the tail, +0.5 evasion each.
/// GUESS.
pub static FORKED_TAIL: PartDef = extra("nekomata tail", 2, 1, &[Evasion(0.5)], 0.0);
/// Head extra: spits ghostfire, 3 tiles, 2 spits regrown 6 turns after
/// the last; 25% to set the target burning. Element-only fire. GUESS.
pub static GHOSTFIRE: PartDef = PartDef {
    element: Some(Element::Fire),
    ranged: mb3_shot(
        "spit",
        (1, 2),
        1,
        DamageType::Elemental,
        3,
        2,
        6,
        Some(Inflict::new(Burning, 1, 2).with_chance(25)),
    ),
    ..extra("ghostfire", 1, 1, &[], 0.0)
};

/// Nekomata: ghostfire on the head, two tails on the torso.
pub fn nekomata(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &NEKOMATA_HEAD,
        &NEKOMATA_TORSO,
        &[],
        &mb3_legs::<4>(&NEKOMATA_LEG, &NEKOMATA_PAW),
        &[(&GHOSTFIRE, 0), (&FORKED_TAIL, 1), (&FORKED_TAIL, 1)],
    )
}

// ---- Shisa: tier 2, size 2, neutral, Earth. A stone guardian. ----

/// Its bite holds on. GUESS.
pub static SHISA_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("shisa stone head", MB3_HEAD, 9, 1, 5.0, 8, sharp("bite", 3, 4, 1))
};
/// Earth: stone-skinned. GUESS.
pub static SHISA_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("shisa torso", 22, 2, MB3_FOUR_X, 25) };
pub static SHISA_LEG: PartDef = limb("shisa leg", Lower, 3, 1, true, 1.0, (0.0, 13.0, 0.5));
pub static SHISA_PAW: PartDef = limb_end("shisa paw", 2, 1, sharp("claw", 1, 2, 1), (0.05, 0.10));
/// Torso extra: stone skin, the first hit each turn deals 2 less, and
/// after standing still +1 armour. GUESS.
pub static SHISA_SKIN: PartDef = extra("shisa stone skin", 4, 1, &[FirstHitArmour(2), WhenStill(&Armour(1))], 1.5);

/// Shisa: a grabbing stone lion-dog with stone skin.
pub fn shisa(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &SHISA_HEAD, &SHISA_TORSO, &[], &mb3_legs::<4>(&SHISA_LEG, &SHISA_PAW), &[(&SHISA_SKIN, 1)])
}

// ---- Splintercat: tier 2, size 2, predator, Wood. Smashes trees. ----

/// A hard, flat head. GUESS.
pub static SPLINTERCAT_HEAD: PartDef = head("splintercat flat head", MB3_HEAD_X, 10, 1, 5.0, 8, sharp("bite", 3, 4, 1));
/// Wood: it lives on splintered trees. GUESS.
pub static SPLINTERCAT_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("splintercat torso", 25, 2, MB3_FOUR, 20) };
pub static SPLINTERCAT_LEG: PartDef = limb("splintercat leg", Lower, 3, 1, true, 1.0, (0.0, 16.0, 0.8));
pub static SPLINTERCAT_PAW: PartDef = limb_end("splintercat paw", 2, 1, sharp("claw", 1, 2, 1), (0.05, 0.10));
/// Head extra: a battering brow; a charge hits 3 harder and knocks the
/// target back. (No rule stuns it when it charges a wall.) GUESS.
pub static BATTERING_BROW: PartDef = extra("battering brow", 3, 1, &[Charge(3), ChargeKnockback], 1.0);

/// Splintercat: a battering brow on a wildcat.
pub fn splintercat(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &SPLINTERCAT_HEAD,
        &SPLINTERCAT_TORSO,
        &[],
        &mb3_legs::<4>(&SPLINTERCAT_LEG, &SPLINTERCAT_PAW),
        &[(&BATTERING_BROW, 0)],
    )
}

// ---- Stymphalian bird: tier 2, size 2, predator, Metal. Feather darts. ----

/// A bronze beak: ignores 1 armour. GUESS.
pub static STYMPHALIAN_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("stymphalian bronze-beaked head", MB3_HEAD, 11, 1, 5.0, 10, sharp("peck", 3, 6, 1))
};
/// Metal: metal feathers. GUESS.
pub static STYMPHALIAN_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("stymphalian torso", 32, 2, MB3_BIRD_XX, 20) };
pub static STYMPHALIAN_LEG: PartDef = limb("stymphalian leg", Lower, 4, 1, true, 1.0, (0.0, 17.0, 1.0));
pub static STYMPHALIAN_TALON: PartDef = limb_end("stymphalian talon", 2, 1, sharp("rake", 2, 3, 1), (0.05, 0.10));
/// Torso extra: a volley of metal feathers, 4 tiles, 3 volleys regrown 8
/// turns after the last; 30% to bleed (Metal). GUESS.
pub static FEATHER_VOLLEY: PartDef = PartDef {
    element: Some(Element::Metal),
    ranged: mb3_shot("shoot", (1, 2), 1, DamageType::Sharp, 4, 3, 8, Some(Inflict::new(Bleed, 1, 2).with_chance(30))),
    ..extra("metal feathers", 2, 1, &[], 0.0)
};

/// Stymphalian bird: a bronze beak, feathered wings, metal feathers.
pub fn stymphalian_bird(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &STYMPHALIAN_HEAD,
        &STYMPHALIAN_TORSO,
        &[],
        &mb3_legs::<2>(&STYMPHALIAN_LEG, &STYMPHALIAN_TALON),
        &[(&FEATHERED_WINGS, 1), (&FEATHER_VOLLEY, 1)],
    )
}

// ---- Warg: tier 2, size 3, predator. A huge, cunning wolf. ----

/// Its bite holds on. GUESS.
pub static WARG_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("warg head", MB3_HEAD, 9, 2, 5.0, 8, sharp("bite", 2, 5, 2))
};
pub static WARG_TORSO: PartDef = torso("warg torso", 24, 3, MB3_FOUR_X, 25);
/// Torso extra: a broad back; a charge hits 2 harder, +2 carry. GUESS.
pub static WARG_BACK: PartDef = extra("warg broad back", 3, 1, &[Charge(2), Carry(2)], 1.0);

/// Warg: a grabbing bite, the wolf's legs, a broad back.
pub fn warg(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &WARG_HEAD, &WARG_TORSO, &[], &mb3_legs::<4>(&WOLF_LEG, &WOLF_PAW), &[(&WARG_BACK, 1)])
}

// ==== Tier 3 ====

// ---- Hellhound: tier 3, size 2, predator, Fire. Fire breath, burning bite. ----

/// Fire: its bite may set you burning. GUESS.
pub static HELLHOUND_HEAD: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[BiteInflict(Inflict::new(Burning, 1, 2).with_chance(30))],
    ..head("hellhound head", MB3_HEAD_X, 9, 1, 5.0, 10, sharp("bite", 3, 4, 1))
};
pub static HELLHOUND_TORSO: PartDef = torso("hellhound torso", 18, 2, MB3_FOUR, 20);
pub static HELLHOUND_LEG: PartDef = limb("hellhound leg", Lower, 4, 1, true, 1.0, (0.0, 18.0, 1.0));
pub static HELLHOUND_PAW: PartDef = limb_end("hellhound paw", 3, 1, sharp("claw", 1, 2, 1), (0.05, 0.15));
/// Head extra: breathes fire, 3 tiles, 2 breaths regrown 6 turns after
/// the last; 35% to set the target burning. Element-only fire. GUESS.
pub static HELLFIRE_THROAT: PartDef = PartDef {
    element: Some(Element::Fire),
    ranged: mb3_shot(
        "breathe",
        (2, 3),
        1,
        DamageType::Elemental,
        3,
        2,
        6,
        Some(Inflict::new(Burning, 1, 3).with_chance(35)),
    ),
    ..extra("hellfire throat", 2, 1, &[], 0.0)
};

/// Hellhound: a burning bite, hellfire breath, a hound's body.
pub fn hellhound(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &HELLHOUND_HEAD,
        &HELLHOUND_TORSO,
        &[],
        &mb3_legs::<4>(&HELLHOUND_LEG, &HELLHOUND_PAW),
        &[(&HELLFIRE_THROAT, 0)],
    )
}

// ---- Raiju: tier 3, size 2, predator, Lightning. Leaps, stunning claws. ----

pub static RAIJU_HEAD: PartDef = head("raiju head", MB3_HEAD, 8, 1, 5.0, 10, sharp("bite", 2, 3, 1));
/// Lightning: a thunder beast. GUESS.
pub static RAIJU_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("raiju torso", 16, 2, MB3_FOUR_X, 20) };
pub static RAIJU_LEG: PartDef = limb("raiju leg", Lower, 4, 1, true, 1.0, (0.0, 18.0, 1.0));
/// Claws that may stun 1 turn (20%). GUESS.
pub static RAIJU_CLAW: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(20))],
    ..limb_end("raiju thunder claw", 2, 1, sharp("claw", 1, 1, 1), (0.05, 0.15))
};
/// Torso extra: leaps up to 3 tiles every 5 turns, +10 speed. GUESS.
pub static RAIJU_HAUNCHES: PartDef = extra("raiju storm haunches", 3, 1, &[Leap(3, 5), Speed(10.0)], 1.0);

/// Raiju: stunning claws and leaping haunches.
pub fn raiju(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &RAIJU_HEAD,
        &RAIJU_TORSO,
        &[],
        &mb3_legs::<4>(&RAIJU_LEG, &RAIJU_CLAW),
        &[(&RAIJU_HAUNCHES, 1)],
    )
}

// ---- Kelpie: tier 3, size 3, predator, Water. Sticky hide. ----

pub static KELPIE_HEAD: PartDef = head("kelpie head", MB3_HEAD, 10, 2, 5.0, 8, sharp("bite", 3, 5, 2));
/// Water: a water horse. GUESS.
pub static KELPIE_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("kelpie torso", 24, 3, MB3_FOUR_X, 25) };
pub static KELPIE_LEG: PartDef = PartDef { extra: &[Swims], ..leg("kelpie leg", 6, 2, 20.0, 0.6) };
pub static KELPIE_HOOF: PartDef = limb_end("kelpie hoof", 3, 2, blunt("kick", 1, 1, 2), (0.0, 0.15));
/// Torso extra (shared rule, Sticky hide): a limb that strikes it gets
/// stuck; 40% a turn to pull free. GUESS.
pub static STICKY_HIDE: PartDef = extra("sticky hide", 4, 1, &[StickyHide(40)], 1.0);

/// Kelpie: a biting water horse with sticky hide.
pub fn kelpie(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &KELPIE_HEAD,
        &KELPIE_TORSO,
        &[],
        &mb3_legs::<4>(&KELPIE_LEG, &KELPIE_HOOF),
        &[(&STICKY_HIDE, 1)],
    )
}

// ---- Jersey devil: tier 3, size 3, predator, Fire. Bat wings, a scream. ----

pub static JERSEY_DEVIL_HEAD: PartDef =
    head("jersey devil goat head", MB3_HEAD_X, 10, 2, 5.0, 8, sharp("bite", 3, 4, 2));
/// Fire: a devil. GUESS.
pub static JERSEY_DEVIL_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("jersey devil torso", 32, 3, MB3_BIRD_XX, 25) };
pub static JERSEY_DEVIL_LEG: PartDef = limb("jersey devil leg", Lower, 6, 1, true, 1.0, (0.0, 18.0, 0.8));
/// Hooves: a kick that knocks the target back a tile. GUESS.
pub static JERSEY_DEVIL_HOOF: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..limb_end("jersey devil hoof", 3, 1, blunt("kick", 1, 3, 1), (0.0, 0.15))
};
/// Head extra: when first hit it screams, frightening all next to it.
/// GUESS.
pub static DEVIL_SCREAM: PartDef =
    extra("shrieking throat", 2, 1, &[ScreamWhenHit(Inflict::new(Frightened, 40, 2))], 0.0);
/// Torso extra: a forked tail that lashes with every bump. GUESS.
pub static DEVIL_TAIL: PartDef =
    PartDef { attack: blunt("lash", 1, 3, 1), ..extra("forked devil tail", 2, 1, &[], 0.5) };

/// Jersey devil: a screaming goat head, hooves, leather wings, a tail.
pub fn jersey_devil(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &JERSEY_DEVIL_HEAD,
        &JERSEY_DEVIL_TORSO,
        &[],
        &mb3_legs::<2>(&JERSEY_DEVIL_LEG, &JERSEY_DEVIL_HOOF),
        &[(&DEVIL_SCREAM, 0), (&LEATHER_WINGS, 1), (&DEVIL_TAIL, 1)],
    )
}

// ---- Karkadann: tier 3, size 4, predator, Earth. One huge horn. ----

pub static KARKADANN_HEAD: PartDef = head("karkadann head", MB3_HEAD_X, 12, 2, 4.0, 6, blunt("butt", 1, 2, 2));
/// Earth: a rhino. GUESS.
pub static KARKADANN_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("karkadann torso", 30, 4, MB3_FOUR_X, 25) };
pub static KARKADANN_LEG: PartDef = leg("karkadann leg", 6, 2, 16.0, 0.3);
pub static KARKADANN_FOOT: PartDef = limb_end("karkadann foot", 3, 2, None, (0.0, 0.10));
/// Head extra: a huge horn that gores with every bump; a charge hits 3
/// harder and its first hit bleeds (Metal: Bleed is Metal's). GUESS.
pub static KARKADANN_HORN: PartDef = PartDef {
    element: Some(Element::Metal),
    attack: sharp("gore", 3, 5, 2),
    ..extra("karkadann great horn", 5, 2, &[Charge(3), ChargeInflict(Inflict::new(Bleed, 1, 3))], 0.5)
};
/// Torso extra: a thick hide, armoured torso 2. GUESS.
pub static KARKADANN_HIDE: PartDef = extra("karkadann hide", 4, 1, &[TorsoArmour(2)], 1.5);

/// Karkadann: a great horn, thick hide, four plain legs.
pub fn karkadann(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &KARKADANN_HEAD,
        &KARKADANN_TORSO,
        &[],
        &mb3_legs::<4>(&KARKADANN_LEG, &KARKADANN_FOOT),
        &[(&KARKADANN_HORN, 0), (&KARKADANN_HIDE, 1)],
    )
}

// ---- Kasha: tier 3, size 3, predator, Fire. Steals bodies. ----

pub static KASHA_HEAD: PartDef = head("kasha head", MB3_HEAD, 9, 2, 5.0, 10, sharp("bite", 3, 4, 2));
/// Fire: a flaming cat-demon. GUESS.
pub static KASHA_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("kasha torso", 22, 3, MB3_FOUR_XX, 25) };
/// Burning claws (Fire): 25% to set the target burning. GUESS.
pub static KASHA_CLAW: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(25))],
    ..limb_end("kasha burning claw", 3, 1, sharp("claw", 1, 3, 1), (0.05, 0.15))
};
pub static KASHA_LEG: PartDef = limb("kasha leg", Lower, 4, 1, true, 1.0, (0.0, 18.0, 0.8));
/// Torso extra: a flaming mantle; enemies next to it may catch fire.
/// The snapshot's Kindled aura is the good fire status (it would help
/// the target), so it burns instead. GUESS.
pub static KASHA_MANTLE: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra("kasha flame mantle", 2, 1, &[Aura(1, Inflict::new(Burning, 1, 1).with_chance(25))], 0.0)
};
/// Torso extra (shared rule, Snatch): carries off a size 1-2 body.
/// GUESS.
pub static KASHA_GRASP: PartDef = extra("corpse-stealing grasp", 3, 1, &[Snatch(2)], 1.5);

/// Kasha: burning claws, a flame mantle and a body-stealing grasp.
pub fn kasha(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &KASHA_HEAD,
        &KASHA_TORSO,
        &[],
        &mb3_legs::<4>(&KASHA_LEG, &KASHA_CLAW),
        &[(&KASHA_MANTLE, 1), (&KASHA_GRASP, 1)],
    )
}

// ---- Leucrota: tier 3, size 3, predator. Mimics voices, crushes bone. ----

/// A bony ridge for teeth: ignores 1 armour. GUESS.
pub static LEUCROTA_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("leucrota ridged head", MB3_HEAD_X, 10, 2, 5.0, 8, sharp("bite", 2, 4, 2))
};
pub static LEUCROTA_TORSO: PartDef = torso("leucrota torso", 26, 3, MB3_FOUR, 25);
/// Head extra: mimics a voice; once, it draws a hit meant for the head
/// and drops off (Decoy). GUESS.
pub static MIMIC_VOICE: PartDef = extra("mimic voice", 3, 1, &[Decoy], 0.5);

/// Leucrota: a bone-crushing ridge and a mimic voice, the deer's legs.
pub fn leucrota(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &LEUCROTA_HEAD,
        &LEUCROTA_TORSO,
        &[],
        &mb3_legs::<4>(&DEER_LEG, &DEER_HOOF),
        &[(&MIMIC_VOICE, 0)],
    )
}

// ---- Orthrus: tier 3, size 3, predator, Fire. Two heads, a snake tail. ----

pub static ORTHRUS_HEAD: PartDef = head("orthrus head", MB3_HEAD, 7, 1, 5.0, 8, sharp("bite", 1, 3, 1));
/// Fire: Cerberus's brother. GUESS.
pub static ORTHRUS_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("orthrus torso", 18, 3, MB3_FOUR_X, 25) };
/// Torso extra: a snake for a tail; its bite poisons. GUESS.
pub static ORTHRUS_TAIL: PartDef = PartDef {
    attack: sharp("bite", 1, 2, 1),
    ..extra("orthrus snake tail", 3, 1, &[StrikeInflict(Inflict::new(Poison, 1, 3))], 0.5)
};

/// Orthrus: two heads, the wolf's legs, a snake tail.
pub fn orthrus(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &ORTHRUS_HEAD,
        &ORTHRUS_TORSO,
        &[&ORTHRUS_HEAD],
        &mb3_legs::<4>(&WOLF_LEG, &WOLF_PAW),
        &[(&ORTHRUS_TAIL, 1)],
    )
}

// ---- Pegasus: tier 3, size 4, prey, Lightning. A winged horse. ----

pub static PEGASUS_HEAD: PartDef = head("pegasus head", MB3_HEAD, 10, 2, 4.0, 10, sharp("bite", 1, 2, 2));
/// Lightning: it carries Zeus's thunderbolts. GUESS.
pub static PEGASUS_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("pegasus torso", 30, 4, MB3_FOUR_XX, 25) };
/// Hooves: a kick that knocks the target back a tile. Low damage (a size
/// 4 body bumps with every leg). GUESS.
pub static PEGASUS_HOOF: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..limb_end("pegasus hoof", 3, 2, blunt("kick", 1, 1, 2), (0.0, 0.15))
};
/// Torso extra: a galloping charge through the sky, +0.5 evasion; a
/// charge hits 2 harder. GUESS.
pub static SKY_GALLOP: PartDef = extra("sky gallop", 3, 1, &[Evasion(0.5), Charge(2)], 1.0);

/// Pegasus: great feathered wings and a sky gallop, the horse's legs.
pub fn pegasus(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &PEGASUS_HEAD,
        &PEGASUS_TORSO,
        &[],
        &mb3_legs::<4>(&HORSE_LEG, &PEGASUS_HOOF),
        &[(&GREAT_FEATHERED_WINGS, 1), (&SKY_GALLOP, 1)],
    )
}

// ---- Teumessian fox: tier 3, size 2, predator. Never caught. ----

pub static TEUMESSIAN_HEAD: PartDef = head("teumessian fox head", MB3_HEAD_X, 8, 1, 5.0, 10, sharp("bite", 2, 4, 1));
pub static TEUMESSIAN_TORSO: PartDef = torso("teumessian fox torso", 18, 2, MB3_FOUR_X, 20);
pub static TEUMESSIAN_LEG: PartDef = limb("teumessian fox leg", Lower, 3, 1, true, 1.0, (0.0, 20.0, 1.2));
/// Head extra: fangs whose bites may bleed (Metal: Bleed is Metal's).
/// GUESS.
pub static TEUMESSIAN_FANGS: PartDef = PartDef {
    element: Some(Element::Metal),
    ..extra("fated fangs", 1, 1, &[BiteInflict(Inflict::new(Bleed, 1, 3).with_chance(30))], 0.0)
};
/// Torso extra: fated never to be caught, +2 evasion and +3 against
/// ranged. GUESS.
pub static UNCATCHABLE: PartDef = extra("uncatchable fate", 3, 1, &[Evasion(2.0), RangedEvasion(3.0)], 1.0);

/// Teumessian fox: bleeding fangs, an uncatchable fate, swift legs.
pub fn teumessian_fox(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &TEUMESSIAN_HEAD,
        &TEUMESSIAN_TORSO,
        &[],
        &mb3_legs::<4>(&TEUMESSIAN_LEG, &FOX_PAW),
        &[(&TEUMESSIAN_FANGS, 0), (&UNCATCHABLE, 1)],
    )
}

// ---- Tiangou: tier 3, size 3, predator, Metal. Devours the light. ----

/// Drinks what it bites: heals 1 a sharp hit; sees far. GUESS.
pub static TIANGOU_HEAD: PartDef = PartDef {
    extra: &[Lifesteal(1)],
    point_bonus: 0.5,
    ..head("tiangou head", MB3_HEAD_X, 10, 2, 5.0, 12, sharp("bite", 2, 4, 2))
};
/// Metal: a celestial dog. GUESS.
pub static TIANGOU_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("tiangou torso", 24, 3, MB3_FOUR, 25) };
/// Head extra: swallows the light; enemies next to it are blinded 1
/// turn, and it sees 3 tiles further. GUESS.
pub static ECLIPSE_MAW: PartDef =
    extra("eclipse maw", 3, 1, &[Aura(1, Inflict::new(Blinded, 2, 1).with_chance(30)), Vision(3)], 0.5);

/// Tiangou: a light-eating maw, the wolf's legs.
pub fn tiangou(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &TIANGOU_HEAD, &TIANGOU_TORSO, &[], &mb3_legs::<4>(&WOLF_LEG, &WOLF_PAW), &[(&ECLIPSE_MAW, 0)])
}

// ==== Tier 4 ====

// ---- Nue: tier 4, size 3, predator, Lightning. Monkey, tiger, snake. ----

pub static NUE_HEAD: PartDef = head("nue monkey head", MB3_HEAD, 10, 2, 5.0, 8, sharp("bite", 3, 4, 2));
/// The tail: a snake's head on the torso, with a poison bite. GUESS.
pub static NUE_SNAKE_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 3))],
    point_bonus: 0.5,
    ..head("nue snake tail head", MB3_HEAD, 6, 1, 5.0, 8, sharp("bite", 1, 3, 1))
};
/// Lightning: it comes with the black thundercloud. GUESS.
pub static NUE_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("nue torso", 30, 3, MB3_FOUR_X, 25) };
pub static NUE_LEG: PartDef = limb("nue tiger leg", Lower, 6, 2, true, 1.0, (0.0, 18.0, 0.8));
/// Tiger claws that may stun 1 turn (10%). GUESS.
pub static NUE_CLAW: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(10))],
    ..limb_end("nue tiger claw", 4, 1, sharp("claw", 1, 1, 2), (0.10, 0.15))
};
/// Torso extra: the black cloud it rides, +3 evasion vs ranged. GUESS.
pub static NUE_CLOUD: PartDef = extra("black thundercloud", 4, 1, &[RangedEvasion(3.0)], 0.0);

/// Nue: a monkey head, a snake-headed tail, tiger legs, a thundercloud.
pub fn nue(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &NUE_HEAD,
        &NUE_TORSO,
        &[&NUE_SNAKE_HEAD],
        &mb3_legs::<4>(&NUE_LEG, &NUE_CLAW),
        &[(&NUE_CLOUD, 1)],
    )
}

// ---- Ammit: tier 4, size 4, predator. Devourer of the dead. ----

/// Crocodile jaws: ignore 1 armour. GUESS.
pub static AMMIT_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("ammit crocodile head", MB3_HEAD, 16, 2, 5.0, 8, sharp("bite", 3, 5, 2))
};
pub static AMMIT_TORSO: PartDef = torso("ammit torso", 44, 4, MB3_FOUR_X, 25);
pub static AMMIT_HIPPO_LEG: PartDef = leg("ammit hippo leg", 8, 2, 14.0, 0.3);
pub static AMMIT_HIPPO_FOOT: PartDef = limb_end("ammit hippo foot", 4, 2, None, (0.0, 0.10));
/// Torso extra: a gullet that swallows a size 1-2 creature whole, 2 a
/// turn until it is cut free. GUESS.
pub static AMMIT_GULLET: PartDef = extra("ammit gullet", 5, 2, &[Swallow { damage: 2, max_size: 2 }], 1.5);

/// Ammit: crocodile jaws, lion fore legs, hippo hind legs, a gullet.
pub fn ammit(ids: &mut IdGen) -> Body {
    let legs = mb3_fore_hind((&LION_LEG, Some(&LION_PAW), Lower), (&AMMIT_HIPPO_LEG, Some(&AMMIT_HIPPO_FOOT), Lower));
    assemble_heads(ids, &AMMIT_HEAD, &AMMIT_TORSO, &[], &legs, &[(&AMMIT_GULLET, 1)])
}

// ---- Anzu: tier 4, size 4, predator, Lightning. A thief of tablets. ----

pub static ANZU_HEAD: PartDef = head("anzu lion head", MB3_HEAD_X, 14, 2, 6.0, 10, sharp("bite", 4, 6, 2));
pub static ANZU_TORSO: PartDef = torso("anzu torso", 62, 4, MB3_BIRD_XXX, 25);
pub static ANZU_LEG: PartDef = limb("anzu leg", Lower, 9, 2, true, 1.0, (0.0, 20.0, 0.8));
pub static ANZU_TALON: PartDef = limb_end("anzu talon", 4, 2, sharp("rake", 2, 3, 2), (0.10, 0.15));
/// Head extra: a thunder roar, 4 tiles, once every 10 turns; 30% to stun
/// 1 turn. Element-only lightning. GUESS.
pub static THUNDER_ROAR: PartDef = PartDef {
    element: Some(Element::Lightning),
    ranged: mb3_shot(
        "roar",
        (2, 4),
        2,
        DamageType::Elemental,
        4,
        1,
        10,
        Some(Inflict::new(Stun, 0, 1).with_chance(30)),
    ),
    ..extra("thunder roar", 3, 1, &[], 0.0)
};

/// Anzu: a roaring lion head, great feathered wings, a thieving crop.
pub fn anzu(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &ANZU_HEAD,
        &ANZU_TORSO,
        &[],
        &mb3_legs::<2>(&ANZU_LEG, &ANZU_TALON),
        &[(&THUNDER_ROAR, 0), (&GREAT_FEATHERED_WINGS, 1), (&THIEVING_CROP, 1)],
    )
}

// ---- Bulgasari: tier 4, size 4, neutral, Metal. Eats iron. ----

/// A corroding bite: strips 1 armour a bite. GUESS.
pub static BULGASARI_HEAD: PartDef = PartDef {
    extra: &[Corrode(1)],
    point_bonus: 0.5,
    ..head("bulgasari head", MB3_HEAD, 14, 2, 5.0, 8, sharp("bite", 3, 4, 2))
};
/// Metal: an iron eater. GUESS.
pub static BULGASARI_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("bulgasari torso", 40, 4, MB3_FOUR_X, 25) };
/// Torso extra: needle fur, armoured torso 1 (the snapshot's armour 2
/// made it unbeatable for its tier); hits of metal heal it
/// (Element-fed); fire shuts it down (Element-bane). GUESS.
pub static NEEDLE_FUR: PartDef = extra("needle fur", 6, 2, &[TorsoArmour(1), ElementFed, ElementBane(5)], 1.0);

/// Bulgasari: a corroding bite, needle fur, the bear's legs.
pub fn bulgasari(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &BULGASARI_HEAD,
        &BULGASARI_TORSO,
        &[],
        &mb3_legs::<4>(&BEAR_LEG, &BEAR_PAW),
        &[(&NEEDLE_FUR, 1)],
    )
}

// ---- Calydonian boar: tier 4, size 4, predator, Earth. ----

pub static CALYDONIAN_HEAD: PartDef = head("calydonian boar head", MB3_HEAD_X, 14, 2, 5.0, 8, sharp("bite", 2, 4, 2));
/// Earth: a ravager of fields. GUESS.
pub static CALYDONIAN_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("calydonian boar torso", 32, 4, MB3_FOUR_XX, 25) };
pub static CALYDONIAN_LEG: PartDef = leg("calydonian boar leg", 7, 2, 18.0, 0.4);
pub static CALYDONIAN_HOOF: PartDef = limb_end("calydonian boar hoof", 4, 2, blunt("kick", 1, 1, 2), (0.0, 0.15));
/// Head extra: tusks that gore with every bump; a charge hits 3 harder
/// and knocks the target back. GUESS.
pub static CALYDONIAN_TUSKS: PartDef =
    PartDef { attack: sharp("gore", 2, 4, 2), ..extra("calydonian tusks", 5, 2, &[Charge(3), ChargeKnockback], 1.5) };
/// Torso extra: below half HP, +40% damage (priced like the cape
/// buffalo's grudge). GUESS.
pub static CALYDONIAN_RAGE: PartDef = extra("calydonian rage", 3, 1, &[WhenHurt(50, &Damage(0.4))], 1.0);
/// Torso extra: bristles like spears, armoured torso 1 (2 made it too
/// strong for its tier). GUESS.
pub static SPEAR_BRISTLES: PartDef = extra("spear bristles", 4, 1, &[TorsoArmour(1)], 0.5);

/// Calydonian boar: tusks, rage and bristles on a monstrous boar.
pub fn calydonian_boar(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &CALYDONIAN_HEAD,
        &CALYDONIAN_TORSO,
        &[],
        &mb3_legs::<4>(&CALYDONIAN_LEG, &CALYDONIAN_HOOF),
        &[(&CALYDONIAN_TUSKS, 0), (&CALYDONIAN_RAGE, 1), (&SPEAR_BRISTLES, 1)],
    )
}

// ---- Gandaberunda: tier 4, size 4, predator. Two-headed giant bird. ----

pub static GANDABERUNDA_HEAD: PartDef = head("gandaberunda head", MB3_HEAD, 13, 2, 5.0, 12, sharp("peck", 3, 5, 2));
pub static GANDABERUNDA_TORSO: PartDef = torso("gandaberunda torso", 40, 4, &[H, L, L, X], 25);
pub static GANDABERUNDA_LEG: PartDef = limb("gandaberunda leg", Lower, 6, 2, true, 1.0, (0.0, 20.0, 0.8));
/// Talons whose rakes grab: the target can't step away and takes 1 a
/// turn (2 priced it past the tier 4 foot band). GUESS.
pub static GANDABERUNDA_TALON: PartDef = PartDef {
    extra: &[Grab { damage: 1 }],
    point_bonus: 0.5,
    ..limb_end("gandaberunda talon", 4, 2, sharp("rake", 2, 3, 2), (0.10, 0.15))
};

/// Gandaberunda: two beaked heads, grabbing talons, great wings.
pub fn gandaberunda(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &GANDABERUNDA_HEAD,
        &GANDABERUNDA_TORSO,
        &[&GANDABERUNDA_HEAD],
        &mb3_legs::<2>(&GANDABERUNDA_LEG, &GANDABERUNDA_TALON),
        &[(&GREAT_FEATHERED_WINGS, 1)],
    )
}

// ---- Lamassu: tier 4, size 4, neutral, Earth. A winged bull guardian. ----

pub static LAMASSU_HEAD: PartDef = head("lamassu crowned head", MB3_HEAD, 14, 2, 5.0, 10, blunt("butt", 2, 4, 2));
/// Earth: a carved guardian. GUESS.
pub static LAMASSU_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("lamassu torso", 41, 4, MB3_FOUR_XX, 25) };
/// Torso extra: great wings that soak hits meant for the torso (+20%
/// redirect). GUESS.
pub static LAMASSU_WINGS: PartDef = extra("lamassu wings", 8, 2, &[Redirect(20), Flies(4)], 0.5);
/// Torso extra: a carved hide, armoured torso 1 (the snapshot's armour 2
/// made it too strong for its tier); a charge hits 2 harder; attackers
/// may hesitate before the guardian. GUESS.
pub static GUARDIAN_HIDE: PartDef = extra("guardian hide", 5, 1, &[TorsoArmour(1), Charge(2), Hesitate(10)], 2.0);
pub static LAMASSU_LEG: PartDef = leg("lamassu leg", 7, 2, 18.0, 0.4);

/// Lamassu: a crowned head, bull hooves, wings and a guardian hide.
pub fn lamassu(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &LAMASSU_HEAD,
        &LAMASSU_TORSO,
        &[],
        &mb3_legs::<4>(&LAMASSU_LEG, &BULL_HOOF),
        &[(&LAMASSU_WINGS, 1), (&GUARDIAN_HIDE, 1)],
    )
}

// ---- Nemean lion: tier 4, size 4, predator. An impervious hide. ----

/// Its bite holds on. GUESS.
pub static NEMEAN_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("nemean lion head", MB3_HEAD, 14, 2, 5.0, 8, sharp("bite", 3, 6, 2))
};
pub static NEMEAN_TORSO: PartDef = torso("nemean lion torso", 38, 4, MB3_FOUR_X, 25);
/// Low limb damage (a size 4 body bumps with every leg). GUESS.
pub static NEMEAN_PAW: PartDef = limb_end("nemean lion paw", 4, 2, sharp("claw", 1, 2, 2), (0.10, 0.15));
/// Torso extra: a golden hide, sharp hits on the torso deal 3 less.
/// GUESS.
pub static GOLDEN_HIDE: PartDef = extra("golden hide", 5, 1, &[SharpProtection(3)], 1.5);

/// Nemean lion: a grabbing bite, a golden hide, the lion's legs.
pub fn nemean_lion(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &NEMEAN_HEAD, &NEMEAN_TORSO, &[], &mb3_legs::<4>(&LION_LEG, &NEMEAN_PAW), &[(&GOLDEN_HIDE, 1)])
}

// ---- Qilin: tier 4, size 4, neutral, Fire. Breathes fire, heals. ----

pub static QILIN_HEAD: PartDef = head("qilin antlered head", MB3_HEAD_X, 14, 2, 5.0, 10, sharp("bite", 2, 4, 2));
/// Fire: a beast of the south. GUESS.
pub static QILIN_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("qilin torso", 30, 4, MB3_FOUR_X, 25) };
pub static QILIN_HOOF: PartDef = limb_end("qilin hoof", 4, 2, blunt("kick", 1, 1, 2), (0.0, 0.15));
/// Torso extra: dragon scales, armoured torso 1 and +1 HP a turn.
/// GUESS.
pub static QILIN_SCALES: PartDef = extra("qilin scales", 5, 1, &[TorsoArmour(1), Regen(1)], 1.5);

/// Qilin: the drake's fire gland, scales, the horse's legs.
pub fn qilin(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &QILIN_HEAD,
        &QILIN_TORSO,
        &[],
        &mb3_legs::<4>(&HORSE_LEG, &QILIN_HOOF),
        &[(&FIRE_GLAND, 0), (&QILIN_SCALES, 1)],
    )
}

// ---- Questing beast: tier 4, size 4, predator. Its belly bays. ----

/// A snake's head: a poison bite. GUESS.
pub static QUESTING_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 3))],
    point_bonus: 0.5,
    ..head("questing beast snake head", MB3_HEAD, 12, 2, 5.0, 8, sharp("bite", 3, 4, 2))
};
pub static QUESTING_TORSO: PartDef = torso("questing beast torso", 38, 4, MB3_FOUR_X, 25);
pub static HART_FOOT: PartDef = limb_end("hart foot", 3, 2, blunt("kick", 1, 1, 2), (0.0, 0.15));
pub static LEOPARD_PAW: PartDef = limb_end("questing beast leopard paw", 4, 2, sharp("claw", 1, 2, 2), (0.10, 0.15));
/// Torso extra: a belly that bays like hounds: enemies within 2 tiles may
/// be frightened; +10 speed. GUESS.
pub static BAYING_BELLY: PartDef =
    extra("baying belly", 5, 2, &[Aura(2, Inflict::new(Frightened, 20, 1)), Speed(10.0)], 0.5);

/// Questing beast: snake head, lion fore legs, hart's hind legs.
pub fn questing_beast(ids: &mut IdGen) -> Body {
    let legs = mb3_fore_hind((&LION_LEG, Some(&LEOPARD_PAW), Lower), (&DEER_LEG, Some(&HART_FOOT), Lower));
    assemble_heads(ids, &QUESTING_HEAD, &QUESTING_TORSO, &[], &legs, &[(&BAYING_BELLY, 1)])
}

// ==== Tier 5 ====

// ---- Roc: tier 5, size 5, predator. Carries off what it grabs. ----

pub static ROC_HEAD: PartDef = head("roc head", MB3_HEAD, 22, 3, 5.0, 12, sharp("peck", 5, 7, 3));
pub static ROC_TORSO: PartDef = torso("roc torso", 62, 5, MB3_BIRD_XXX, 25);
pub static ROC_LEG: PartDef = limb("roc leg", Lower, 10, 3, true, 1.0, (0.0, 16.0, 0.5));
/// Talons (shared rule, Snatch): grab a size 1-3 target, fly up to 3
/// tiles and drop it. GUESS.
pub static ROC_TALONS: PartDef =
    PartDef { extra: &[Snatch(3)], ..limb_end("roc talons", 6, 2, sharp("rake", 2, 4, 2), (0.10, 0.15)) };
/// Torso extra: great feathered wings in everything but how much they
/// lift: a size 5 body (Chig), on any body.
pub static ROC_WINGS: PartDef = PartDef {
    point_bonus: 0.5,
    size: 3,
    ..extra("roc wings", 6, 1, &[Speed(15.0), Evasion(1.0), RangedEvasion(-1.0), Flies(5)], 0.0)
};
/// Torso extra: a wing buffet with every bump that knocks the target
/// back a tile. GUESS.
pub static WING_BUFFET: PartDef =
    PartDef { attack: blunt("buffet", 2, 3, 2), ..extra("roc wing buffet", 6, 2, &[Knockback(1)], 1.0) };

/// Roc: snatching talons, great wings and a wing buffet.
pub fn roc(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &ROC_HEAD,
        &ROC_TORSO,
        &[],
        &mb3_legs::<2>(&ROC_LEG, &ROC_TALONS),
        &[(&ROC_WINGS, 1), (&WING_BUFFET, 1)],
    )
}

// ---- Behemoth: tier 5, size 5, neutral, Earth. Sweeps everything. ----

/// The head swings into every tile around it, knocking back. GUESS.
pub static BEHEMOTH_HEAD: PartDef = PartDef {
    extra: &[Sweep, Knockback(1)],
    armored: true,
    point_bonus: 0.5,
    ..head("behemoth head", MB3_HEAD, 24, 3, 5.0, 8, sharp("bite", 3, 5, 3))
};
/// Earth: a beast of the land. GUESS.
pub static BEHEMOTH_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("behemoth torso", 64, 5, MB3_FOUR_X, 25) };
pub static BEHEMOTH_LEG: PartDef = leg("behemoth pillar leg", 12, 3, 14.0, 0.2);
/// Very low limb damage. GUESS.
pub static BEHEMOTH_FOOT: PartDef = limb_end("behemoth foot", 6, 3, blunt("stomp", 1, 1, 3), (0.0, 0.10));
/// Torso extra: a hide like bronze, +1 armour (with its armoured head;
/// the snapshot's armour 3 made it unbeatable). GUESS.
pub static BEHEMOTH_HIDE: PartDef = extra("behemoth hide", 8, 2, &[Armour(1)], 1.0);

/// Behemoth: a sweeping armoured head, pillar legs, bronze hide.
pub fn behemoth(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &BEHEMOTH_HEAD,
        &BEHEMOTH_TORSO,
        &[],
        &mb3_legs::<4>(&BEHEMOTH_LEG, &BEHEMOTH_FOOT),
        &[(&BEHEMOTH_HIDE, 1)],
    )
}

// ---- Sharabha: tier 5, size 5, predator, Lightning. Eight legs. ----

pub static SHARABHA_HEAD: PartDef = head("sharabha lion head", MB3_HEAD_X, 18, 2, 5.0, 10, sharp("bite", 4, 6, 2));
/// Lightning: Shiva's wrath. Eight legs fill the torso's slots (9 at
/// most at tier 5), so its one extra grows on the head. GUESS.
pub static SHARABHA_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("sharabha torso", 66, 5, &[H, L, L, L, L, L, L, L, L], 25) };
pub static SHARABHA_LEG: PartDef = limb("sharabha leg", Lower, 4, 3, true, 1.0, (0.0, 14.0, 0.4));
/// Claws that may stun 1 turn (15%). Low damage: eight legs bump.
/// GUESS.
pub static SHARABHA_CLAW: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(15))],
    ..limb_end("sharabha claw", 3, 2, sharp("claw", 1, 1, 2), (0.10, 0.10))
};
/// Head extra: a lion-slayer's mane; leaps up to 4 tiles every 6 turns,
/// a charge knocks the target back, +10 speed and a sure grip (its many
/// legs). GUESS.
pub static SHARABHA_POUNCE: PartDef =
    extra("lion-slayer mane", 5, 2, &[Leap(4, 6), ChargeKnockback, Speed(10.0), Grip(1)], 2.0);

/// Sharabha: a lion head with a lion-slayer's mane, eight clawed legs.
pub fn sharabha(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &SHARABHA_HEAD,
        &SHARABHA_TORSO,
        &[],
        &mb3_legs::<8>(&SHARABHA_LEG, &SHARABHA_CLAW),
        &[(&SHARABHA_POUNCE, 0)],
    )
}

// ---- Simurgh: tier 5, size 5, neutral, Wood. The healing bird. ----

pub static SIMURGH_HEAD: PartDef = head("simurgh dog head", MB3_HEAD, 22, 2, 5.0, 12, sharp("bite", 5, 7, 2));
/// Wood: it nests in the tree of all seeds. GUESS.
pub static SIMURGH_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("simurgh torso", 64, 5, MB3_BIRD_XXX, 25) };
pub static SIMURGH_LEG: PartDef = limb("simurgh leg", Lower, 9, 3, true, 1.0, (0.0, 14.0, 0.5));
pub static SIMURGH_TALON: PartDef = limb_end("simurgh talon", 5, 2, sharp("rake", 2, 4, 2), (0.10, 0.15));
/// Torso extra: peacock wings whose buffet hits every adjacent tile and
/// knocks back; +15 speed, +1 evasion. GUESS.
pub static PEACOCK_WINGS: PartDef = PartDef {
    attack: blunt("buffet", 1, 3, 2),
    ..extra("simurgh peacock wings", 8, 3, &[Sweep, Knockback(1), Speed(15.0), Evasion(1.0), Flies(5)], 2.0)
};
/// Torso extra: healing plumes, +1 HP a turn, each hit heals it 1, and
/// its cut parts crawl back after 6 turns. GUESS.
pub static HEALING_PLUMES: PartDef =
    extra("healing plumes", 5, 1, &[Regen(1), HealOnHit(1), BoneKnit { turns: 6, heads_only: false }], 1.5);

/// Simurgh: a dog head, sweeping peacock wings, healing plumes.
pub fn simurgh(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &SIMURGH_HEAD,
        &SIMURGH_TORSO,
        &[],
        &mb3_legs::<2>(&SIMURGH_LEG, &SIMURGH_TALON),
        &[(&PEACOCK_WINGS, 1), (&HEALING_PLUMES, 1)],
    )
}

// ---- Taotie: tier 5, size 5, predator, Metal. All maw. ----

/// A crushing maw: ignores 2 armour. GUESS.
pub static TAOTIE_HEAD: PartDef =
    PartDef { extra: &[BoneCrusher(2)], ..head("taotie maw", MB3_HEAD_X, 26, 3, 6.0, 8, sharp("bite", 5, 7, 3)) };
/// Metal: a bronze-vessel beast. GUESS.
pub static TAOTIE_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("taotie torso", 56, 5, MB3_FOUR, 25) };
pub static TAOTIE_LEG: PartDef = leg("taotie leg", 10, 3, 18.0, 0.3);
pub static TAOTIE_FOOT: PartDef = limb_end("taotie foot", 5, 2, sharp("claw", 1, 3, 2), (0.0, 0.15));
/// Head extra: a gluttonous gullet that swallows a size 1-3 creature, 3
/// a turn; heals 2 per kill or part torn off; fire shuts it down. GUESS.
pub static GLUTTON_GULLET: PartDef =
    extra("glutton gullet", 8, 2, &[Swallow { damage: 3, max_size: 3 }, Feed(2), ElementBane(5)], 2.0);

/// Taotie: a crushing maw with a glutton's gullet, four legs.
pub fn taotie(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &TAOTIE_HEAD,
        &TAOTIE_TORSO,
        &[],
        &mb3_legs::<4>(&TAOTIE_LEG, &TAOTIE_FOOT),
        &[(&GLUTTON_GULLET, 0)],
    )
}

// ---- Ziz: tier 5, size 5, predator, Lightning. Blots out the sky. ----

pub static ZIZ_HEAD: PartDef = head("ziz head", MB3_HEAD, 22, 3, 5.0, 12, sharp("peck", 5, 7, 3));
pub static ZIZ_TORSO: PartDef = torso("ziz torso", 62, 5, MB3_BIRD_XXX, 25);
pub static ZIZ_LEG: PartDef = limb("ziz leg", Lower, 10, 3, true, 1.0, (0.0, 16.0, 0.5));
/// Talons whose rakes grab: can't step away, 2 a turn. GUESS.
pub static ZIZ_TALON: PartDef = PartDef {
    extra: &[Grab { damage: 2 }],
    point_bonus: 1.0,
    ..limb_end("ziz talon", 6, 2, sharp("rake", 2, 4, 2), (0.10, 0.15))
};
/// Torso extra: sky-blotting wings; their wind slows enemies within 2
/// tiles. GUESS.
pub static SKY_WINGS: PartDef =
    extra("sky-blotting wings", 8, 3, &[Speed(15.0), Evasion(1.0), Aura(2, Inflict::new(Slow, 20, 1)), Flies(5)], 1.0);
/// Torso extra (shared rule, Snatch): carries off a size 1-3 body. It
/// holds the bird's Lightning (on a small part, to keep its price in
/// band). GUESS.
pub static ZIZ_GRASP: PartDef =
    PartDef { element: Some(Element::Lightning), ..extra("sky-snatching grasp", 4, 1, &[Snatch(3)], 1.5) };

/// Ziz: grabbing talons, sky-blotting wings, a snatching grasp.
pub fn ziz(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &ZIZ_HEAD,
        &ZIZ_TORSO,
        &[],
        &mb3_legs::<2>(&ZIZ_LEG, &ZIZ_TALON),
        &[(&SKY_WINGS, 1), (&ZIZ_GRASP, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::roster::Group;
    use crate::game::Species;

    /// Every mythic beast this file builds (batch 3, from the tanuki on).
    fn mb3_species() -> Vec<Species> {
        Species::ALL.iter().copied().filter(|s| s.builder_module() == "beasts_b3").collect()
    }

    #[test]
    fn mb3_species_build_with_an_extra_and_their_size() {
        let mut ids = IdGen::default();
        let list = mb3_species();
        assert_eq!(list.len(), 52);
        for s in list {
            assert_eq!(s.group(), Group::MythicBeast, "{}", s.name());
            let b = s.body(&mut ids);
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}", s.name());
            assert_eq!(s.bold(), b.size_class() == 5, "{}", s.name());
            for p in &b.parts {
                assert_eq!(p.slot_kinds, p.def.slots, "{}: {} grew a slot", s.name(), p.name());
            }
        }
    }

    #[test]
    fn mb3_shared_rules_sit_on_their_parts() {
        assert!(STICKY_HIDE.extra.contains(&StickyHide(40)));
        assert!(ROC_TALONS.extra.contains(&Snatch(3)));
        assert!(KASHA_GRASP.extra.contains(&Snatch(2)) && ZIZ_GRASP.extra.contains(&Snatch(3)));
        assert!(IMPUNDULU_BOLT.extra.contains(&ElementFed) && NEEDLE_FUR.extra.contains(&ElementFed));
        let mut ids = IdGen::default();
        let size = |f: fn(&mut IdGen) -> Body, ids: &mut IdGen| f(ids).size_class();
        assert_eq!((size(roc, &mut ids), size(kelpie, &mut ids)), (5, 3));
        assert_eq!(orthrus(&mut ids).parts.iter().filter(|p| p.category() == Category::Head).count(), 2);
        assert_eq!(nue(&mut ids).parts.iter().filter(|p| p.category() == Category::Head).count(), 2);
        assert!(
            raiju(&mut ids).leap().is_some()
                && hellhound(&mut ids).ranged_attacks().iter().any(|a| a.verb == "breathe")
        );
    }
}
