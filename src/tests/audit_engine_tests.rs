//! Consistency audit (handoff/consistency-audit-handoff.md): tests for the engine fixes.

use crate::body::{
    self, AttackDef, Category, DamageType, ExtraEffect, LimbPos, NaturalRanged, PartDef, BLANK, HUMAN_HAND,
};
use crate::creatures::arthropods_b2::SPIDERLING_BROOD;
use crate::creatures::dinos_a::PSITTACOSAURUS_TORSO;
use crate::creatures::dinos_b::NEST_MOTHER;
use crate::creatures::humanoids_t3::SHAPESHIFTER_SKIN;
use crate::creatures::undead_t3::{NECK_STUMP, STITCHING_KIT};
use crate::game::{weapon_weakens, weapons_to_shed, Action, Game, Species};
use crate::items::{self, Gear, GearDef, GearId, RangeDef};
use crate::status::{blinded_accuracy_loss, Inflict, StatusKind};
use crate::test_util::{all_of, bare_arena, find, give, graft, human_game, logged, spawn, sturdy, tough, toughen};

fn hold(g: &mut Game, idx: usize, def: &'static GearDef) -> GearId {
    let gear = Gear::new(g.ids().next(), def);
    let id = gear.id;
    let body = &mut g.actors[idx].body;
    let hand = body.hands().into_iter().find(|h| body.grip_of(*h).is_none()).expect("a free hand");
    assert!(body.hold(hand, gear).is_ok());
    id
}

fn holds(g: &Game, idx: usize, def: &'static GearDef) -> bool {
    g.actors[idx].body.grips.iter().any(|x| std::ptr::eq(x.gear.def, def))
}

fn total_hp(g: &Game, idx: usize) -> i32 {
    g.actors[idx].body.parts.iter().map(|p| p.hp).sum()
}

// ---- Finding 20, undone by the player creature rules build (Q13) ----

#[test]
fn rule_extras_work_for_the_player_and_keep_their_price() {
    // Priced as before v0.2.1: these rules now work on the player.
    for (def, bonus) in [
        (&STITCHING_KIT, 1.0),
        (&NECK_STUMP, 1.0),
        (&SHAPESHIFTER_SKIN, 1.0),
        (&NEST_MOTHER, 0.5),
        (&SPIDERLING_BROOD, 0.5),
    ] {
        let text = def.extra_text();
        assert!(!text.contains("creatures only") && !text.contains("does nothing for you"), "{}: {text}", def.name);
        assert!(text.contains("on you:"), "{}: {text}", def.name);
        assert_eq!(def.point_bonus, bonus, "{}", def.name);
        assert!(def.point_value() > 0.0, "{}", def.name);
    }
    assert!(!PSITTACOSAURUS_TORSO.extra_text().contains("does nothing for you"));
    assert_eq!(PSITTACOSAURUS_TORSO.point_bonus, 0.5);
    // No part says a rule does nothing for you any more.
    for def in body::ALL_PARTS {
        let text = def.extra_text();
        assert!(!text.contains("creatures only") && !text.contains("does nothing for you"), "{}: {text}", def.name);
    }
}

// ---- Finding 21: the young come from the part ----

fn brood_of(species: Species, part: Option<&'static PartDef>) -> (Vec<Species>, Vec<String>) {
    let mut g = bare_arena(3, (3, 7));
    let s = spawn(&mut g, species, (30, 7));
    if let Some(def) = part {
        graft(&mut g, s, def, None);
        g.mimic_on_spawn(s); // as for a creature born with it
    }
    // Nearly dead: under every brood's threshold.
    for p in g.actors[s].body.parts.iter_mut() {
        p.hp = i32::from(matches!(p.category(), Category::Head | Category::Structural));
    }
    assert!(g.actors[s].body.is_alive());
    let before = g.actors.len();
    g.tick_natural_rules(s);
    (g.actors[before..].iter().filter_map(|a| a.species).collect(), g.log.clone())
}

#[test]
fn the_young_are_the_brood_parts_own_not_the_carriers() {
    // Born with it: spiderlings from the wolf spider, hatchlings from the maiasaura.
    assert_eq!(brood_of(Species::GiantWolfSpider, None).0, vec![Species::Spiderling; 3]);
    assert_eq!(brood_of(Species::Maiasaura, None).0, vec![Species::Hatchling; 3]);
    // A mutant spider with a "nest mother" broods hatchlings, and a rat
    // with a "spiderling brood" broods spiderlings.
    let (young, log) = brood_of(Species::GiantSpider, Some(&NEST_MOTHER));
    assert_eq!(young, vec![Species::Hatchling; 3]);
    assert!(!log.iter().any(|l| l.contains("Spiderlings")), "{log:?}");
    assert_eq!(brood_of(Species::Rat, Some(&SPIDERLING_BROOD)).0, vec![Species::Spiderling; 3]);
}

// ---- Finding 22: mutated names ----

/// Words ending in "-ered" that are right: the part is a feather, a
/// whisker and so on. Anything else ending so is a doer's name with "ed"
/// stuck on ("pit-lurkered"). Add a body-part word here if a new part
/// needs it.
const ERED_WORDS: &[&str] = &[
    "feathered",
    "whiskered",
    "suckered",
    "pincered",
    "flippered",
    "tempered",
    "antlered",
    "shouldered",
    "fingered",
    "stingered",
    "feelered",
    "bladdered",
    "uddered",
    "hammered",
];
/// Words ending in "-inged" that are right.
const INGED_WORDS: &[&str] = &["winged", "ringed", "fringed", "hinged"];
/// What a part does, with "ed" stuck on: it should say "-ing".
const DEEDS: &[&str] = &[
    "hurled",
    "spitted",
    "roared",
    "howled",
    "sweated",
    "drooled",
    "breathed",
    "angered",
    "furied",
    "screamed",
    "mothered",
    "kitted",
    "hungered",
    "displayed",
    "tossed",
    "sprayed",
    "stroked",
];

/// What is wrong with a describing word, if anything.
fn bad_word(word: &str) -> Option<&'static str> {
    let last = word.rsplit('-').next().unwrap_or(word);
    let earlier_ed = word.split('-').rev().skip(1).any(|w| w.len() > 4 && w.ends_with("ed") && !w.ends_with("eed"));
    let checks = [
        (word.is_empty() || word.contains(' '), "empty or more than one word"),
        (word.starts_with('-') || word.ends_with('-') || word.contains("--"), "a stray hyphen"),
        (last.len() < 3, "too short"),
        (last.ends_with("yed") && !last.ends_with("eyed"), "\"-yed\" (y becomes ied)"),
        (last.ends_with("ered") && !ERED_WORDS.contains(&last), "\"-ered\" (a doer's name with ed)"),
        (last.ends_with("inged") && !INGED_WORDS.contains(&last), "\"-inged\" (sting becomes stinging)"),
        (last.ends_with("eded") || last.ends_with("edded") || last.ends_with("eed"), "a doubled \"ed\""),
        (last.ends_with("ed") && earlier_ed, "two \"-ed\" words"),
        (word.contains('\'') && !word.starts_with("will-o'-"), "an apostrophe"),
        (DEEDS.contains(&last), "a deed with \"ed\" on it"),
        (last.ends_with("aed") && last != "antennaed", "\"-aed\" (saliva is no describing word)"),
    ];
    checks.iter().find(|(bad, _)| *bad).map(|(_, why)| *why)
}

#[test]
fn every_part_makes_a_grammatical_describing_word() {
    assert_eq!(bad_word("twig-bodyed"), Some("\"-yed\" (y becomes ied)"));
    assert!(
        bad_word("pit-lurkered").is_some()
            && bad_word("agony-stinged").is_some()
            && bad_word("spiked-tailed").is_some()
    );
    assert!(bad_word("keen-eyed").is_none() && bad_word("winged").is_none() && bad_word("phoenix-feathered").is_none());
    let mut wrong = Vec::new();
    for def in body::ALL_PARTS {
        let word = crate::mutate::describing_word(def);
        if let Some(why) = bad_word(&word) {
            wrong.push(format!("{} -> {word}: {why}", def.name));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // The ones the audit named, and a few of each rule.
    let word = |name: &str| {
        let def =
            body::ALL_PARTS.iter().copied().find(|d| d.name == name).unwrap_or_else(|| panic!("no part named {name}"));
        crate::mutate::describing_word(def)
    };
    for (name, want) in [
        ("twig body", "twig-bodied"),
        ("pit lurker", "pit-lurking"),
        ("agony sting", "agony-stinging"),
        ("pistol claw", "pistol-clawed"),
        ("bushy tail", "bushy-tailed"),
        ("forked tongue", "fork-tongued"),
        ("banded tail", "band-tailed"),
        ("boulder hurl", "boulder-hurling"),
        ("feathered wings", "winged"),
        ("keen eyes", "keen-eyed"),
    ] {
        assert_eq!(word(name), want, "{name}");
    }
}

/// Prints every part's describing word, to read through by eye:
/// `cargo test --release describing_words_to_read -- --ignored --nocapture`.
#[test]
#[ignore = "a list to read: run with -- --ignored --nocapture"]
fn describing_words_to_read() {
    for def in body::ALL_PARTS {
        println!("WORD|{:?}|{}|{}", def.category, def.name, crate::mutate::describing_word(def));
    }
}

// ---- Finding 23: a weapon worse than the bare hand is dropped ----

#[test]
fn a_lich_holding_a_knife_drops_it_and_fights_with_its_hands() {
    let mut g = bare_arena(5, (3, 7));
    toughen(&mut g);
    let l = spawn(&mut g, Species::Lich, (8, 7));
    let knife = hold(&mut g, l, &items::KNIFE);
    assert!(weapon_weakens(&g.actors[l].body, knife), "a knife is worse than a withering hand");
    g.update_fov();
    g.enemy_act(l);
    assert!(!holds(&g, l, &items::KNIFE));
    assert!(logged(&g, "The lich drops its knife: it fights better without it."), "{:?}", g.log);
    // It lies where the lich stood (or went into its pack: a lich picks
    // things up), and the lich never takes it in hand again.
    let on_floor = g.gear_at((8, 7)).iter().any(|x| std::ptr::eq(x.def, &items::KNIFE));
    assert!(on_floor || g.actors[l].mind.pack.iter().any(|x| std::ptr::eq(x.def, &items::KNIFE)));
    for _ in 0..30 {
        g.enemy_act(l);
        assert!(!holds(&g, l, &items::KNIFE), "{:?}", g.log);
    }
}

#[test]
fn a_creature_keeps_a_weapon_that_is_better_than_its_hand_and_its_armour() {
    let mut g = bare_arena(5, (3, 7));
    let a = spawn(&mut g, Species::Ape, (20, 7));
    let sword = hold(&mut g, a, &items::GREATSWORD);
    assert!(!weapon_weakens(&g.actors[a].body, sword));
    // Armour is never let go of, whatever its size.
    let head = g.actors[a].body.parts[0].id;
    let helmet = Gear::new(g.ids().next(), &items::HELMET);
    assert!(g.actors[a].body.wear(head, helmet).is_ok());
    g.enemy_act(a);
    assert!(holds(&g, a, &items::GREATSWORD));
    assert!(g.actors[a].body.parts[0].armour.is_some());
    assert!(!g.log.iter().any(|l| l.contains("drops its")), "{:?}", g.log);
}

/// Give every hand of the actor at `idx` a lich's withering touch.
fn lich_hands(g: &mut Game, idx: usize) {
    for h in g.actors[idx].body.hands() {
        g.actors[idx].body.replace_def(h, &crate::creatures::undead_t3::LICH_HAND);
    }
}

#[test]
fn something_to_throw_or_fire_is_kept_until_a_foe_is_next_to_it() {
    let mut g = bare_arena(5, (3, 7));
    // A tier 1 creature with strong hands and a knife.
    let gh = spawn(&mut g, Species::Ghoul, (20, 7));
    lich_hands(&mut g, gh);
    assert_eq!(g.actors[gh].body.intelligence_tier(), 1);
    let knife = hold(&mut g, gh, &items::KNIFE);
    let body = &g.actors[gh].body;
    assert!(weapon_weakens(body, knife));
    assert!(weapons_to_shed(body, &[], false).is_empty(), "tier 1 means to throw it");
    assert_eq!(weapons_to_shed(body, &[], true), vec![knife], "but not to stab with it");
    // A tier 2 archer keeps a bow it has arrows for, even next to a foe;
    // out of arrows it will throw the bow, so it keeps it only at range.
    let a = spawn(&mut g, Species::Ape, (24, 7));
    lich_hands(&mut g, a);
    assert!(g.actors[a].body.intelligence_tier() >= 2);
    let bow = hold(&mut g, a, &items::SHORTBOW);
    let arrows = [Gear::new(g.ids().next(), &items::ARROWS)];
    let body = &g.actors[a].body;
    assert!(weapon_weakens(body, bow), "as a club the bow is worse than the hands");
    assert!(weapons_to_shed(body, &arrows, true).is_empty());
    assert!(weapons_to_shed(body, &[], false).is_empty());
    assert_eq!(weapons_to_shed(body, &[], true), vec![bow]);
}

#[test]
fn spawn_gear_never_leaves_a_creature_weaker_than_its_bare_hands() {
    let mut g = bare_arena(9, (3, 7));
    g.enemy_gear_chance = 100;
    let (mut shed, mut kept) = (0, 0);
    for i in 0..300 {
        let species = [Species::Lich, Species::Ape, Species::Ghoul, Species::Zombie][i % 4];
        let pos = (10 + (i as i32 % 40), 3 + (i as i32 / 40));
        g.floor_gear.clear();
        let id = g.add_test_enemy(species, pos);
        let a = g.actor(id).unwrap();
        assert!(weapons_to_shed(&a.body, &a.mind.pack, false).is_empty(), "{}: {:?}", a.name(), a.body.grips);
        kept += a.body.grips.len();
        // What it let go of lies under it.
        assert!(g.floor_gear.iter().all(|(p, x)| *p == pos && x.def.melee.is_some()), "{:?}", g.floor_gear);
        shed += g.floor_gear.len();
        if species == Species::Lich {
            assert!(!a.body.grips.iter().any(|x| std::ptr::eq(x.gear.def, &items::KNIFE)), "a lich with a knife");
        }
    }
    assert!(shed > 0 && kept > 0, "shed {shed}, kept {kept}");
}

// A species' own gear is kept: the three-headed ogre's maul is worse
// than its two pounding hands by the numbers, and it holds on to it.
#[test]
fn an_ogre_never_drops_the_maul_it_was_given() {
    let mut g = bare_arena(5, (3, 7));
    toughen(&mut g);
    let o = spawn(&mut g, Species::ThreeHeadedOgre, (6, 7));
    let maul = g.actors[o].body.grips[0].gear.id;
    assert_eq!(g.actors[o].body.given_gear, Some(maul));
    // By the numbers alone it would go: the exemption is what keeps it.
    let mut plain = g.actors[o].body.clone();
    plain.given_gear = None;
    assert!(weapon_weakens(&plain, maul), "the test needs hands that beat the maul");
    assert!(!weapon_weakens(&g.actors[o].body, maul));
    g.update_fov();
    for _ in 0..40 {
        g.enemy_act(o);
        assert!(holds(&g, o, &items::MAUL), "{:?}", g.log);
    }
    assert!(!g.log.iter().any(|l| l.contains("drops its")), "{:?}", g.log);
    // Lost and found again, it takes it back up (`t3_equip`).
    let gear = g.actors[o].body.release(maul).unwrap();
    g.actors[o].mind.pack.push(gear);
    assert!(g.t3_equip(o));
    assert!(holds(&g, o, &items::MAUL));
    // In anyone else's hands the maul is ordinary gear.
    let gear = g.actors[o].body.release(maul).unwrap();
    g.actors[o].body.given_gear = None;
    let hand = g.actors[o].body.hands()[0];
    assert!(crate::game::weapon_would_weaken(&g.actors[o].body, hand, &gear));
}

/// A tier 3 head that aims badly, so that hit chances are under 100%
/// and a heavy weapon's poor accuracy counts.
static DIM_HEAD: PartDef = PartDef {
    name: "dim skull",
    category: Category::Head,
    slots: crate::creatures::undead_t3::LICH_HEAD.slots,
    max_hp: 9,
    accuracy: -3.0,
    vision: 12,
    intelligence: 14.0,
    ..BLANK
};

// `t3_equip` ranks weapons by item points (item generation, Chig 33), and
// never swaps in one worse than the bare hand, which the drop rule would
// throw out again.
#[test]
fn a_weapon_is_only_swapped_for_one_worth_more_item_points() {
    use crate::game::{held_worth, worth_in_hand};
    let mut g = bare_arena(5, (3, 7));
    let l = spawn(&mut g, Species::Lich, (30, 7));
    let head = g.actors[l].body.parts[0].id;
    g.actors[l].body.replace_def(head, &DIM_HEAD);
    for h in g.actors[l].body.hands() {
        g.actors[l].body.replace_def(h, &HUMAN_HAND);
    }
    g.actors[l].mind.pack.clear();
    let pts = |d: &'static GearDef| Gear::new(0, d).points();
    let (low, high) = (&items::GREATSWORD, &items::BATTLEAXE);
    assert!(pts(low) < pts(high));
    // The better one held, the worse in the pack: no swap.
    let held = hold(&mut g, l, high);
    let other = Gear::new(g.ids().next(), low);
    g.actors[l].mind.pack.push(other);
    assert!(!g.t3_equip(l), "{:?}", g.log);
    assert!(holds(&g, l, high) && !holds(&g, l, low));
    // The other way round it does swap.
    let held = g.actors[l].body.release(held).unwrap();
    let other = g.actors[l].mind.pack.pop().unwrap();
    let hand = g.actors[l].body.hands()[0];
    assert!(g.actors[l].body.hold(hand, other).is_ok());
    g.actors[l].mind.pack.push(held);
    assert!(g.t3_equip(l));
    assert!(holds(&g, l, high) && !holds(&g, l, low));
    // A weapon worse than the bare hand is never swapped in, even for a
    // weaker one: withering hands, knife in hand, spear in the pack.
    let m = spawn(&mut g, Species::Lich, (34, 7));
    g.actors[m].mind.pack.clear();
    let knife = hold(&mut g, m, &items::KNIFE);
    let spear = Gear::new(g.ids().next(), &items::SPEAR);
    let body = &g.actors[m].body;
    let hand = body.grip_with(knife).unwrap().hands[0];
    assert!(worth_in_hand(body, hand, &spear).unwrap().0 > held_worth(body, knife));
    assert!(crate::game::weapon_would_weaken(body, hand, &spear));
    g.actors[m].mind.pack.push(spear);
    assert!(!g.t3_equip(m), "{:?}", g.log);
    assert!(!holds(&g, m, &items::SPEAR));
}

// A hidden creature gives nothing away: it drops nothing while dug in,
// and at spawn what it lets go of stays in its pack.
#[test]
fn a_hidden_creature_drops_nothing_and_marks_no_tile() {
    let mut g = bare_arena(5, (3, 7));
    toughen(&mut g);
    let l = spawn(&mut g, Species::Lich, (5, 7));
    hold(&mut g, l, &items::KNIFE);
    g.actors[l].rules.b2.buried = true;
    g.update_fov();
    g.drop_weak_weapons(l);
    assert!(holds(&g, l, &items::KNIFE));
    assert!(g.floor_gear.is_empty() && !g.log.iter().any(|x| x.contains("drops its")), "{:?}", g.log);
    // Out of the ground, it lets go of it as anyone would.
    g.actors[l].rules.b2.buried = false;
    g.drop_weak_weapons(l);
    assert!(!holds(&g, l, &items::KNIFE));
    // At spawn: a lich that burrows, given gear every time.
    g.enemy_gear_chance = 100;
    let mut shed = 0;
    for i in 0..200 {
        g.floor_gear.clear();
        let mut body = Species::Lich.body(g.ids());
        let torso = find(&body, &crate::creatures::undead_t3::LICH_TORSO);
        body.add(
            body::Part::new(g.ids().next(), &crate::creatures::effects_d1::MOLE_DIGGING_CLAW, LimbPos::Lower),
            Some(torso),
        );
        let before = g.actors.len();
        let id = g.add_test_creature(Species::Lich, body, (10 + i % 40, 3 + i / 40));
        assert_eq!(g.actors.len(), before + 1);
        let a = g.actor(id).unwrap();
        assert!(g.floor_gear.is_empty(), "{:?}", g.floor_gear);
        assert!(weapons_to_shed(&a.body, &a.mind.pack, false).is_empty());
        shed += a.mind.pack.iter().filter(|x| std::ptr::eq(x.def, &items::KNIFE)).count();
    }
    assert!(shed > 0, "no lich was ever given a knife to let go of");
}

// ---- Finding 46: blinded costs accuracy too ----

#[test]
fn a_blinded_attacker_next_to_its_target_hits_less_often() {
    assert_eq!([0, 1, 2, 3, 4, 8, 1000].map(blinded_accuracy_loss), [0, 1, 1, 2, 2, 4, 4]);
    let mut g = human_game(4);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    // The player's swing and the hound's bite, clear-eyed and blinded.
    for (att, def) in [(0, e), (e, 0)] {
        let atk = g.actors[att].body.attacks()[0].clone();
        let clear = g.chance(&g.actors[att], &atk, &g.actors[def], None);
        give(&mut g, att, StatusKind::Blinded, 3, 5);
        assert_eq!(g.accuracy_penalty(&g.actors[att]), 2);
        assert_eq!(
            g.chance(&g.actors[att], &atk, &g.actors[def], None),
            (clear - 10).max(5),
            "5 points of hit chance for each accuracy lost"
        );
        // Less than the same power of distracted, and the two add up.
        give(&mut g, att, StatusKind::AccuracyDown, 3, 5);
        assert_eq!(g.accuracy_penalty(&g.actors[att]), 5);
        g.actors[att].status.list.clear();
    }
    assert_eq!(StatusKind::Blinded.detail(3).as_deref(), Some("-3 vision, -2 accuracy"));
    assert_eq!(Inflict::new(StatusKind::Blinded, 2, 2).describe(), "-2 vision, -1 accuracy for 2 turns");
    give(&mut g, 0, StatusKind::Blinded, 3, 5);
    let lines: Vec<String> = g.status_lines(g.player()).iter().map(|l| l.text.clone()).collect();
    assert!(lines.iter().any(|l| l.starts_with("Blinded (-3 vision, -2 accuracy")), "{lines:?}");
}

// ---- Finding 45: an attack that carries a status puts it on its target ----

/// A burning hand: its own blows set the target burning.
static EMBER_HAND: PartDef = PartDef {
    name: "test ember hand",
    category: Category::Appendage,
    natural: LimbPos::Upper,
    max_hp: 50,
    size: 2,
    attack: Some(AttackDef { verb: "scorch", damage: (1, 2), size: 2, kind: DamageType::Blunt }),
    grasping: true,
    grip: 2,
    element: Some(crate::element::Element::Fire),
    extra: &[ExtraEffect::StrikeInflict(Inflict::new(StatusKind::Burning, 1, 3))],
    ..BLANK
};
/// A burning sting on the torso, which joins every bump.
static EMBER_STING: PartDef = PartDef {
    name: "test ember sting",
    category: Category::Extra,
    max_hp: 50,
    attack: Some(AttackDef { verb: "sting", damage: (1, 2), size: 2, kind: DamageType::Blunt }),
    element: Some(crate::element::Element::Fire),
    extra: &[ExtraEffect::StrikeInflict(Inflict::new(StatusKind::Burning, 1, 3))],
    ..BLANK
};
/// A fire shot that frightens what it hits.
static DREAD_SPIT: PartDef = PartDef {
    name: "test dread spit",
    category: Category::Extra,
    max_hp: 50,
    ranged: Some(NaturalRanged {
        verb: "spit",
        damage: (1, 2),
        size: 2,
        kind: DamageType::Blunt,
        range: RangeDef { min: 1, max: 5, falloff: 0.0 },
        charges: 1,
        recharge: 1,
        inflict: Some(Inflict::new(StatusKind::Frightened, 50, 3)),
    }),
    element: Some(crate::element::Element::Fire),
    ..BLANK
};
/// A burning aura that fire itself puts out for a while.
static DOUSABLE_BLAZE: PartDef = PartDef {
    name: "test dousable blaze",
    category: Category::Extra,
    max_hp: 50,
    extra: &[ExtraEffect::ElementBane(5), ExtraEffect::Aura(1, Inflict::new(StatusKind::Burning, 2, 1))],
    ..BLANK
};

fn ember_handed_player(seed: u64) -> Game {
    let mut g = human_game(seed);
    for h in all_of(&g.actors[0].body, &HUMAN_HAND) {
        g.actors[0].body.replace_def(h, &EMBER_HAND);
    }
    g
}

#[test]
fn the_players_burning_hand_sets_its_target_burning_but_a_knife_in_it_does_not() {
    let mut g = ember_handed_player(6);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    for _ in 0..30 {
        g.player_act(Action::Move(1, 0));
        if g.actors[e].status.has(StatusKind::Burning) {
            break;
        }
    }
    let s = g.actors[e].status.get(StatusKind::Burning).expect("the hound burns");
    assert_eq!((s.power, s.source), (1, "you"));
    assert!(!g.player().status.has(StatusKind::Burning), "the target, not the attacker");

    // With knives in both hands the blows are the knives': nothing burns.
    let mut g = ember_handed_player(6);
    hold(&mut g, 0, &items::KNIFE);
    hold(&mut g, 0, &items::KNIFE);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    for _ in 0..30 {
        g.player_act(Action::Move(1, 0));
    }
    assert!(logged(&g, "knife"), "{:?}", g.log);
    assert!(!g.actors[e].status.has(StatusKind::Burning), "{:?}", g.log);
}

#[test]
fn a_creatures_burning_sting_sets_the_player_burning() {
    let mut g = human_game(7);
    toughen(&mut g);
    let e = spawn(&mut g, Species::Hound, (4, 4));
    tough(&mut g, e);
    graft(&mut g, e, &EMBER_STING, None);
    for _ in 0..30 {
        g.enemy_act(e);
        if g.player().status.has(StatusKind::Burning) {
            break;
        }
    }
    let s = g.player().status.get(StatusKind::Burning).expect("the player burns");
    assert_eq!((s.power, s.source), (1, "hound"));
    assert!(!g.actors[e].status.has(StatusKind::Burning), "the target, not the attacker");
}

#[test]
fn a_shot_that_carries_a_status_puts_it_on_whoever_it_hits() {
    // The player's shot at a creature.
    let mut g = human_game(8);
    let spit = graft(&mut g, 0, &DREAD_SPIT, None);
    let e = sturdy(&mut g, Species::Hound, (6, 4));
    for _ in 0..40 {
        g.actors[0].status.tick_charges();
        g.fire_natural(0, e, spit).unwrap();
        if g.actors[e].status.has(StatusKind::Frightened) {
            break;
        }
    }
    assert_eq!(g.actors[e].status.power(StatusKind::Frightened), 50, "{:?}", g.log);
    assert!(!g.player().status.has(StatusKind::Frightened));
    // A creature's shot at the player.
    let mut g = human_game(8);
    toughen(&mut g);
    let e = sturdy(&mut g, Species::Hound, (6, 4));
    let spit = graft(&mut g, e, &DREAD_SPIT, None);
    for _ in 0..40 {
        g.actors[e].status.tick_charges();
        g.fire_natural(e, 0, spit).unwrap();
        if g.player().status.has(StatusKind::Frightened) {
            break;
        }
    }
    assert_eq!(g.player().status.power(StatusKind::Frightened), 50, "{:?}", g.log);
    assert!(!g.actors[e].status.has(StatusKind::Frightened));
}

#[test]
fn a_burning_aura_on_a_part_doused_by_fire_does_not_burn() {
    let mut g = human_game(9);
    toughen(&mut g);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    let blaze = graft(&mut g, e, &DOUSABLE_BLAZE, None);
    assert_eq!(find(&g.actors[e].body, &DOUSABLE_BLAZE), blaze);
    let me = g.actors[0].id;
    let before = total_hp(&g, 0);
    g.end_turn_effects(me);
    assert_eq!(total_hp(&g, 0), before - 2, "{:?}", g.log);
    // Doused: no aura in the status list, and no burn either.
    g.actors[e].body.part_mut(blaze).unwrap().fire_doused = 3;
    assert!(g.auras_on(g.player()).is_empty());
    g.end_turn_effects(me);
    assert_eq!(total_hp(&g, 0), before - 2, "{:?}", g.log);
}
