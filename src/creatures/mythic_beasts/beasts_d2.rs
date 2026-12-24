//! Mythic beasts from roster batch 3, group D2 (serpent bodies and many
//! heads): cerberus and chimera. Builders and parts shared with other groups
//! stay in `creatures::serpents_d2`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::mundane::{CURLED_HORNS, GOAT_HEAD, LION_HEAD, LION_LEG, LION_PAW};
use crate::creatures::mutation_extras::HELLHOUND_MAW;
use crate::creatures::parts::*;
use crate::creatures::serpents_d2::*;
use crate::creatures::{FIRE_GLAND, MANE};
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L};
use ExtraEffect::*;
use LimbPos::Lower;

/// Cerberus: two more heads, four legs and the serpent mane.
const CERBERUS_TORSO_SLOTS: &[Category] = &[H, H, L, L, L, L, X];
/// Chimera: the goat head, the snake-headed tail, four legs, fire gland.
const CHIMERA_TORSO_SLOTS: &[Category] = &[H, H, L, L, L, L, X];

// ---- Cerberus: tier 5, size 4. Three heads, a mane of snakes. ----

// GUESS: three heads at +5 each and 1-3 claws were too much for a basic
// human once fights start apart (sim_ranged); then +2 heads, 1-2 claws.
// Consistency audit finding 40: +2 was one of only two heads in the game
// that low, so +4 now. Each head has an extra slot; the root head's holds
// the hellhound maw (finding 6). Only that head's bite burns, at 35%
// (every head's did, every time), so the torso has 32 HP (was 28) to keep
// it where it was in tier 5 (sim: 35.8% human wins adjacent). GUESS.
pub static CERBERUS_HEAD: PartDef = head("cerberus head", SERPENT_HEAD_SLOTS, 9, 2, 4.0, 10, sharp("bite", 2, 3, 2));
pub static CERBERUS_TORSO: PartDef = torso("cerberus torso", 32, 4, CERBERUS_TORSO_SLOTS, 25);
pub static CERBERUS_LEG: PartDef = limb("cerberus leg", Lower, 9, 2, true, 1.5, (0.0, 20.0, 1.0));
pub static CERBERUS_PAW: PartDef = PartDef {
    name: "cerberus paw",
    max_hp: 5,
    size: 2,
    attack: sharp("claw", 1, 2, 2),
    upper_eff: 0.10,
    lower_eff: 0.15,
    ..BLANK
};
/// Torso extra: cerberus. Snakes for a mane: melee attackers are poisoned
/// 1 for 3 turns. (The mane's thorn damage was cut in the batch 3 balance
/// pass: with three heads it made the cerberus too strong.)
pub static SERPENT_MANE: PartDef =
    PartDef { size: 2, ..extra("serpent mane", 4, 1, &[OnStruck(Inflict::new(Poison, 1, 3))], 0.0) };

pub fn cerberus_d2(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &CERBERUS_HEAD,
        &CERBERUS_TORSO,
        &[&CERBERUS_HEAD, &CERBERUS_HEAD],
        &[(&CERBERUS_LEG, Some(&CERBERUS_PAW), Lower); 4],
        &[(&HELLHOUND_MAW, 0), (&SERPENT_MANE, 1)],
    )
}

// ---- Chimera: tier 5, size 4. Lion, goat and snake heads; breathes fire. ----

// GUESS: 34 HP made it too tough for a basic human once fights start
// apart (sim_ranged); its heads, legs and gland are shared with the lion,
// goat and drake, so the torso carries the cut.
pub static CHIMERA_TORSO: PartDef = torso("chimera torso", 23, 4, CHIMERA_TORSO_SLOTS, 25);
/// The tail: a snake's head on the torso's second head slot.
pub static CHIMERA_SNAKE_HEAD: PartDef =
    head("chimera snake head", ANIMAL_HEAD_SLOTS, 6, 1, 5.0, 8, sharp("bite", 2, 3, 1));

/// Chimera: a lion head with its mane (the root), a goat head with curled
/// horns and a snake-headed tail on the torso, four lion legs and paws,
/// and a fire gland on the torso.
pub fn chimera_d2(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &LION_HEAD,
        &CHIMERA_TORSO,
        &[&GOAT_HEAD, &CHIMERA_SNAKE_HEAD],
        &[(&LION_LEG, Some(&LION_PAW), Lower); 4],
        &[(&MANE, 0), (&CURLED_HORNS, 2), (&FIRE_GLAND, 1)],
    )
}
