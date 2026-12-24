//! What several celestials share: the halo, a singer's throat, the limbs of
//! the winged folk and the weapons they spawn holding.
//! Every number is a GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::items::{self, GearDef};
use ExtraEffect::*;
use LimbPos::Upper;

/// What the celestials' rules add to a part's price (`PartDef::point_bonus`),
/// the once-per-body half point included. Choir and Mending are priced for a
/// body among friends: alone, the bump sim sees nothing of a choir and only
/// the healer's own share of the mending. GUESS.
pub const CHOIR_BONUS: f32 = 1.0;
pub const MENDING_BONUS: f32 = 1.5;
pub const STARFALL_BONUS: f32 = 1.5;
pub const EYE_FOR_AN_EYE_BONUS: f32 = 1.0;

/// Head extra: a ring of light. The first hit each turn deals 1 less while
/// it shines; losing it is the fall. GUESS.
pub static HALO: PartDef = extra("halo", 2, 1, &[Halo, FirstHitArmour(1)], 0.5);
/// Head extra: a voice for the choir. GUESS.
pub static SINGING_THROAT: PartDef = extra("singing throat", 2, 1, &[Choir], CHOIR_BONUS);

/// Man-sized limbs, for size 3 bodies of tier 2 up.
pub static ANGEL_ARM: PartDef = limb("angel arm", Upper, 5, 2, true, 1.5, (0.0, 8.0, 0.2));
pub static ANGEL_HAND: PartDef = hand("angel hand", 3, 2, blunt("punch", 1, 3, 2), 0.10, 2);
pub static ANGEL_LEG: PartDef = leg("angel leg", 6, 2, 22.0, 1.0);
pub static ANGEL_FOOT: PartDef = foot("angel foot", 3, 2, blunt("kick", 1, 2, 2), 0.15);
/// Great limbs, for size 4 bodies of tier 4 up.
pub static ARCHANGEL_ARM: PartDef = limb("archangel arm", Upper, 8, 2, true, 1.5, (0.0, 8.0, 0.2));
pub static ARCHANGEL_HAND: PartDef = hand("archangel hand", 5, 2, blunt("pound", 1, 3, 2), 0.10, 3);
pub static ARCHANGEL_LEG: PartDef = leg("archangel leg", 9, 2, 22.0, 0.6);
pub static ARCHANGEL_FOOT: PartDef = foot("archangel foot", 4, 2, blunt("stomp", 1, 2, 2), 0.10);

/// What each celestial that is armed in its design holds when it spawns, in
/// one hand (`Game::hand_out_weapon`). GUESS.
pub fn given_weapon(s: crate::game::Species) -> Option<(&'static GearDef, usize)> {
    use crate::game::Species as Sp;
    Some(match s {
        Sp::Angel | Sp::Einherjar | Sp::Archangel | Sp::Girtablilu => (&items::SPEAR, 1),
        Sp::LightElf | Sp::Vidyadhara | Sp::GuardianAngel | Sp::FallenAngel => (&items::SHORT_SWORD, 1),
        Sp::Drangue => (&items::CLUB, 1),
        Sp::Ugallu => (&items::KNIFE, 1),
        _ => return None,
    })
}
