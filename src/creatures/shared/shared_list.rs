//! Shared: the brood young's roster rows (`Species`, group `Young`, last
//! in `Species::ALL`) and the parts defined in `shared/` and `body.rs` (the
//! human first), which open `ALL_PARTS`. `creatures/roster.rs` and `creatures/all_parts.rs` join
//! every group's lists in a fixed order, so a creature task only edits
//! its own group's list.
//!
//! ORDER MATTERS inside each list (spawns, sims, part indices and random
//! growth follow it): append new rows and parts at the end, never reorder.
//! Paths are resolved where the lists are joined: rows in `roster.rs`
//! (every creature file module is in scope there, plus `body`) and parts
//! in `all_parts.rs` (`crate::body::*` and `creatures`).

/// The brood young, one row each (see `roster!` for the fields).
macro_rules! shared_species {
    ([$next:ident $($rest:ident)*] $($rows:tt)*) => {
        $next! { [$($rest)*] $($rows)*
            Spiderling => { tier: 1, name: "spiderling", diet: Predator, group: Young, family: [Bug], body: young::spiderling },
            Hatchling => { tier: 1, name: "hatchling", diet: Prey, group: Young, family: [Dinosaur], body: young::hatchling },
            YoungLocust => { tier: 1, name: "young locust", key: "young-locust", diet: Predator, group: Young, family: [Bug, Celestial], body: young::young_locust },
        }
    };
}
pub(crate) use shared_species;

/// Every part template defined in `shared/` or `body.rs`.
macro_rules! shared_parts {
    ([$next:ident $($rest:ident)*] $($parts:tt)*) => {
        $next! { [$($rest)*] $($parts)*
            &HUMAN_HEAD, &HUMAN_TORSO, &HUMAN_ARM, &HUMAN_LEG, &HUMAN_HAND, &HUMAN_FOOT, &creatures::ANTENNAE,
            &creatures::COMPOUND_EYES, &creatures::GAUZY_WINGS, &creatures::DRAGONFLY_WINGS,
            &creatures::FEATHERED_WINGS, &creatures::GREAT_FEATHERED_WINGS, &creatures::LEATHER_WINGS,
            &creatures::STRONGBACK, &creatures::TYMPANAL_EARS, &creatures::SENSORY_LEGS, &creatures::KEEN_EYES,
            &creatures::FACIAL_DISC, &creatures::BIG_EARS, &creatures::LONG_EARS, &creatures::BUSHY_TAIL,
            &creatures::LITHE_SPINE, &creatures::THICK_RUFF, &creatures::SENSITIVE_WHISKERS,
            &creatures::ECHOLOCATION, &creatures::SMALL_FEATHERED_WINGS, &creatures::HORSE_TAIL,
            &creatures::ANTLERS, &creatures::BULL_HORNS, &creatures::fantastic::SMALL_LEATHER_WINGS,
            &creatures::CURLING_PLATES, &creatures::fantastic::CARRION_GUT, &creatures::EYESPOT_WINGS,
            &creatures::BOMBARDIER_GLAND, &creatures::TYMBAL, &creatures::GLOW_LANTERN, &creatures::DUST_WINGS,
            &creatures::ANTICOAGULANT_SPIT, &creatures::SPINNERETS, &creatures::MANE,
            &creatures::PAROTOID_GLANDS, &creatures::SCENT_GLAND, &creatures::FAIRY_DUST,
            &creatures::LESSER_GAZE, &creatures::SHRIEK, &creatures::ROOT_SCREAM, &creatures::FIRE_GLAND,
            &creatures::FOX_FIRE, &creatures::FOX_TAIL, &creatures::SPIKE_TAIL, &creatures::FROST_FUR,
            &creatures::effects_d1::VENOM_STINGER, &creatures::effects_d1::SCORPION_TAIL,
            &creatures::effects_d1::FIRE_ANT_HEAD, &creatures::effects_d1::FIRE_ANT_THORAX,
            &creatures::effects_d1::FIRE_ANT_LEG, &creatures::effects_d1::WASP_HEAD,
            &creatures::effects_d1::WASP_THORAX, &creatures::effects_d1::WASP_LEG,
            &creatures::effects_d1::HORNET_HEAD, &creatures::effects_d1::HORNET_THORAX,
            &creatures::effects_d1::HORNET_LEG, &creatures::effects_d1::SCORPION_HEAD,
            &creatures::effects_d1::SCORPION_CARAPACE, &creatures::effects_d1::SCORPION_LEG,
            &creatures::effects_d1::SCORPION_ARM, &creatures::effects_d1::SCORPION_PINCER,
            &creatures::effects_d1::MOLE_HEAD, &creatures::effects_d1::MOLE_TORSO,
            &creatures::effects_d1::MOLE_LEG, &creatures::effects_d1::MOLE_DIGGING_CLAW,
            &creatures::effects_d1::MOLE_HIND_FOOT, &creatures::effects_d1::TREMOR_SNOUT,
            &creatures::effects_d1::MONKEY_HEAD, &creatures::effects_d1::MONKEY_TORSO,
            &creatures::effects_d1::MONKEY_ARM, &creatures::effects_d1::MONKEY_LEG,
            &creatures::effects_d1::MONKEY_HAND, &creatures::effects_d1::MONKEY_FOOT,
            &creatures::effects_d1::PREHENSILE_TAIL, &creatures::effects_d1::CENTAUR_HEAD,
            &creatures::effects_d1::CENTAUR_TORSO, &creatures::effects_d1::CENTAUR_ARM,
            &creatures::effects_d1::CENTAUR_HAND, &creatures::effects_d1::CENTAUR_HORSE_BODY,
            &creatures::effects_d1::CENTAUR_LEG, &creatures::effects_d1::CENTAUR_HOOF,
            &creatures::THIEVING_CROP, &creatures::HEAD_BOWL, &creatures::ASH_HEART,
            &creatures::DRAGON_FIRE_GLAND, &creatures::CROW_HEAD, &creatures::CROW_TORSO, &creatures::CROW_LEG,
            &creatures::CROW_TALON, &creatures::KAPPA_HEAD, &creatures::KAPPA_SHELL, &creatures::KAPPA_ARM,
            &creatures::KAPPA_HAND, &creatures::KAPPA_LEG, &creatures::DRAGON_HEAD, &creatures::DRAGON_TORSO,
            &creatures::DRAGON_LEG, &creatures::DRAGON_FOOT, &creatures::PHOENIX_HEAD,
            &creatures::PHOENIX_TORSO, &creatures::PHOENIX_LEG, &creatures::GREAT_LEATHER_WINGS,
            &creatures::PHOENIX_TALON, &creatures::ranged_e::WATER_SPOUT, &creatures::mutation_extras::INK_SAC,
            &creatures::mutation_extras::ELECTRIC_ORGAN, &creatures::mutation_extras::RATTLE,
            &creatures::mutation_extras::CHAMELEON_SKIN, &creatures::mutation_extras::ADRENAL_GLAND,
            &creatures::mutation_extras::HEAVY_SHELL, &creatures::mutation_extras::PUFFER_SAC,
            &creatures::mutation_extras::SLIME_GLANDS, &creatures::ROARING_LARYNX,
            &creatures::mutation_extras::BIGHORN_SKULL, &creatures::mutation_extras::BLOOD_SQUIRTING_EYES,
            &creatures::mutation_extras::PHOENIX_FEATHERS, &creatures::mutation_extras::HELLHOUND_MAW,
            &creatures::mutation_extras::WRAITH_SHROUD, &creatures::mutation_extras::DREAD_MASK,
            &creatures::mutation_extras::BANSHEE_THROAT, &creatures::mutation_extras::HEXING_EYE,
            &creatures::mutation_extras::ACID_DROOL, &creatures::mutation_extras::GRAVECOLD_HEART,
            &creatures::mutation_extras::MIRROR_SCALES, &creatures::mutation_extras::BERSERKER_HEART,
            &creatures::mutation_extras::NIGHTMARE_HORN, &creatures::mutation_extras::CYCLOPS_EYE,
            &creatures::fantastic_b2::HUNGRY_STITCHES, &creatures::fantastic_b2::BLIGHT_BREATH,
            &crate::creatures::young::SPIDERLING_HEAD, &crate::creatures::young::SPIDERLING_BODY,
            &crate::creatures::young::SPIDERLING_LEG, &crate::creatures::young::SPIDERLING_HAIRS,
            &crate::creatures::young::HATCHLING_HEAD, &crate::creatures::young::HATCHLING_BODY,
            &crate::creatures::young::HATCHLING_LEG, &crate::creatures::young::HATCHLING_EGG_TOOTH,
            &creatures::DRAGON_WINGS, &creatures::young::YOUNG_LOCUST_HEAD, &creatures::young::YOUNG_LOCUST_BODY,
            &creatures::young::YOUNG_LOCUST_LEG, &creatures::young::YOUNG_LOCUST_WINGS,
        }
    };
}
pub(crate) use shared_parts;
