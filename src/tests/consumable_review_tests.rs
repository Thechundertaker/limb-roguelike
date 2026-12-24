//! Consumables, review fixes (handoff/consumables-build-handoff.md): enemy
//! throws, organ-granted extras everywhere, regrowth vs moult and bone
//! knit, one drink log, horror stitching, stairs mulch, exact toughness,
//! budding, consumable keys and stacking.

use crate::body::{Body, Category, LimbPos, Part, PartId, HUMAN_ARM, HUMAN_HEAD, HUMAN_TORSO};
use crate::consumables::{strongest_extra, Consumable, Item, OrganTrait, PotionKind, STACK_MAX};
use crate::creatures::dinos_b::THAGOMIZER;
use crate::creatures::undead_b2::KNITTING_MARROW;
use crate::creatures::{rules_b2, THIEVING_CROP};
use crate::game::{Action, Cut, Game, Species, Temperament, PLAYER_ID};
use crate::mutate::{Kind, Role};
use crate::status::StatusKind;
use crate::test_util::{bare_arena, find, graft, human_game, logged, organ_with, toughen};
use crate::ui::body_screen::loose_things;

fn potion(kind: PotionKind) -> Consumable {
    Consumable::potion(kind, 1)
}

fn arm(g: &Game) -> PartId {
    find(&g.player().body, &HUMAN_ARM)
}

/// A species whose plain body is intelligence tier 3.
fn smart_species(g: &mut Game) -> Species {
    // The dragon, named so the roster's order doesn't change the tests.
    let s = Species::Dragon;
    assert_eq!(Kind::plain(s, Role::Low).body(g.ids()).intelligence_tier(), 3);
    s
}

/// The arena (seed `seed`) with a human player at (20, 7) and a tier 3
/// creature `dx` tiles east, of temperament `temper`, carrying `kind`.
fn carrier(seed: u64, kind: PotionKind, dx: i32, temper: Temperament) -> (Game, usize) {
    let mut g = bare_arena(seed, (20, 7));
    toughen(&mut g);
    let s = smart_species(&mut g);
    let id = g.spawn_kind(&Kind::plain(s, Role::Loner), (20 + dx, 7), None);
    let idx = g.actors.iter().position(|a| a.id == id).unwrap();
    g.actors[idx].mind.fixed = Some(temper);
    g.actors[idx].potion = Some(Consumable::potion(kind, 1));
    g.update_fov();
    (g, idx)
}

// ---- 2: enemy throws ----

#[test]
fn a_carrier_throws_only_when_it_would_fight_the_player() {
    // Kin (the player's own young) overlooks the player: no throw.
    let (mut g, idx) = carrier(1, PotionKind::Venom, 4, Temperament::Aggressive);
    g.actors[idx].rules.b2.parent = Some(PLAYER_ID);
    g.enemy_act(idx);
    assert!(g.actors[idx].potion.is_some());
    assert!(!logged(&g, " throws a"), "{:?}", g.log);
    // Aggressive, but the player is dug in: overlooked, so no throw.
    let (mut g, idx) = carrier(1, PotionKind::Venom, 4, Temperament::Aggressive);
    g.actors[0].rules.b2.buried = true;
    g.enemy_act(idx);
    assert!(g.actors[idx].potion.is_some());
    assert!(!logged(&g, " throws a"), "{:?}", g.log);
}

#[test]
fn an_enemy_throw_rolls_to_hit_and_a_miss_shatters_beside_the_player() {
    let (mut hits, mut misses) = (0, 0);
    for seed in 0..60 {
        let (mut g, idx) = carrier(seed, PotionKind::Venom, 6, Temperament::Aggressive);
        // Hard to hit: the player is all but impossible to see coming.
        g.actors[idx].status.add(crate::status::Status {
            kind: StatusKind::Blinded,
            power: 3,
            turns: 10,
            source: "test",
            part: None,
            fresh: false,
            uses: 0,
        });
        g.enemy_act(idx);
        if g.actors[idx].potion.is_some() {
            continue;
        }
        if g.player().status.has(StatusKind::Poison) {
            hits += 1;
        } else {
            misses += 1;
        }
    }
    assert!(misses > 0, "a throw can miss (hits {hits})");
    assert!(hits + misses > 0);
}

// ---- 3: organ-granted extras ----

#[test]
fn an_extra_from_an_organ_works_where_the_extra_is_read() {
    let mut g = human_game(30);
    let arm = arm(&g);
    assert!(!rules_b2::sweeps_all_around(&g.player().body, arm));
    let cap = g.capacity();
    let p = g.actors[0].body.part_mut(arm).unwrap();
    p.organ.extras.push(&THAGOMIZER);
    p.organ.extras.push(&THIEVING_CROP);
    let p = g.player().body.part(arm).unwrap();
    assert!(p.extras().any(|e| e == crate::body::ExtraEffect::Sweep));
    assert!(rules_b2::sweeps_all_around(&g.player().body, arm), "sweeps like the tail it borrowed");
    assert!(g.capacity() > cap, "a borrowed thieving crop adds carry slots");
    let stats = g.player().body.part_stats(arm);
    let organs = stats.iter().find(|s| s.label == "Organs").expect("an Organs line");
    assert!(organs.value.contains("extras: thagomizer tail"), "{}", organs.value);
}

#[test]
fn an_organ_from_a_kill_carries_its_bodys_strongest_extra() {
    let mut g = bare_arena(5, (3, 4));
    g.mulch_chance = 100;
    for _ in 0..400 {
        let id = g.spawn_kind(&Kind::plain(Species::Rat, Role::Loner), (30, 7), None);
        let idx = g.actors.iter().position(|a| a.id == id).unwrap();
        // A mutation: the rat grew a thagomizer.
        graft(&mut g, idx, &THAGOMIZER, None);
        let want = strongest_extra(&g.actors[idx].body.parts).unwrap();
        g.test_kill(id, "you");
        if let Some((_, c)) = g.floor_consumables.first() {
            let Item::Organ { extra, .. } = c.item else { panic!("an organ") };
            assert!(std::ptr::eq(extra.unwrap().0, want), "recorded the mutated body's extra");
            let mut c = *c;
            // It gives that extra, not the plain rat's.
            let kind = organ_with(&g, OrganTrait::StrongestExtra);
            if let Item::Organ { kind: k, .. } = &mut c.item {
                *k = kind;
            }
            let arm = arm(&g);
            g.apply_organ(arm, c).unwrap();
            assert!(g.player().body.part(arm).unwrap().organ.extras.iter().any(|d| std::ptr::eq(*d, want)));
            // Organs with different recorded extras don't stack.
            let plain = Consumable::organ(kind, Species::Rat, c.potency);
            assert!(!plain.same_kind(&c));
            return;
        }
    }
    panic!("no organ in 400 loner kills");
}

// ---- 4: regrowth ----

#[test]
fn a_limb_regrowth_takes_is_not_also_moulted_and_a_second_potion_is_wasted() {
    let mut g = human_game(31);
    g.drink(0, potion(PotionKind::Regrowth));
    g.drink(0, potion(PotionKind::Regrowth));
    assert!(logged(&g, "nothing more happens"), "{:?}", g.log);
    let arm = arm(&g);
    g.test_cut(PLAYER_ID, arm, "test", Cut::Sever);
    assert!(g.player().rules.b2.lost.is_empty(), "taken by regrowth, not left for moult");
    assert!(format!("{:?}", g.player().rules.b2.regrowth).contains("Growing"));
}

#[test]
fn regrowth_skips_a_limb_bone_knit_will_reattach() {
    let mut g = human_game(32);
    toughen(&mut g);
    graft(&mut g, 0, &KNITTING_MARROW, None);
    g.drink(0, potion(PotionKind::Regrowth));
    let arm = arm(&g);
    g.test_cut(PLAYER_ID, arm, "test", Cut::Sever);
    assert!(g.floor.iter().any(|(_, p)| p.id == arm), "lying there to crawl back");
    assert!(
        format!("{:?}", g.player().rules.b2.regrowth).contains("Waiting"),
        "still waiting for a limb that stays lost"
    );
}

// ---- 5: one drink line ----

#[test]
fn an_enemy_drink_is_logged_once_with_its_article() {
    let (mut g, idx) = carrier(1, PotionKind::Mending, 1, Temperament::Aggressive);
    for p in g.actors[idx].body.parts.iter_mut() {
        p.hp = (p.max_hp() / 3).max(1);
    }
    g.enemy_act(idx);
    let lines: Vec<&String> = g.log.iter().filter(|l| l.contains(" drinks ")).collect();
    assert_eq!(lines.len(), 1, "{:?}", g.log);
    let name = g.lore.name(&potion(PotionKind::Mending));
    assert!(lines[0].ends_with(&format!(" drinks {}.", crate::game::floors::with_article(&name))), "{}", lines[0]);
}

// ---- 6: a stitched horror keeps organ changes ----

#[test]
fn a_stitched_part_keeps_its_organ_changes() {
    let mut g = bare_arena(33, (3, 4));
    let spot = (10, 7);
    let mut torso = Part::new(g.ids().next(), &HUMAN_TORSO, LimbPos::Lower);
    torso.organ.hp = 6;
    torso.organ.armour = 1;
    torso.hp = torso.max_hp();
    let head = Part::new(g.ids().next(), &HUMAN_HEAD, LimbPos::Lower);
    g.floor.push((spot, torso));
    g.floor.push((spot, head));
    let id = g.make_horror(0, spot).expect("a horror");
    let h = g.actors.iter().find(|a| a.id == id).unwrap();
    let t = h.body.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
    assert_eq!((t.organ.hp, t.organ.armour), (6, 1));
    assert_eq!(t.hp, t.max_hp(), "its organ HP came with it");
}

// ---- 7: stairs mulch uses the value template ----

#[test]
fn stairs_mulch_ignores_an_organ_element_change() {
    let mut g = Game::new(34);
    g.floor.clear();
    g.floor_consumables.clear();
    let mut p = Part::new(g.ids().next(), &HUMAN_ARM, LimbPos::Lower);
    p.def = crate::body::organ_variant(&HUMAN_ARM, Some(crate::element::Element::Fire), HUMAN_ARM.size);
    p.organ.value_def = Some(&HUMAN_ARM);
    assert_ne!(p.def.full_mulch_value(), HUMAN_ARM.full_mulch_value(), "the fire copy is worth more");
    let at = g.player().pos;
    g.floor.push((at, p));
    g.actors.retain(|a| !a.body.has_seal());
    let stairs = g.stairs.unwrap();
    g.actors.retain(|a| a.is_player() || a.pos != stairs);
    g.actors[0].pos = stairs;
    let before = g.mulch;
    assert!(g.player_act(Action::Descend));
    let want = (HUMAN_ARM.full_mulch_value() as f32 * crate::game::floors::LEFT_BEHIND_MULCH).round() as u32;
    assert_eq!(g.mulch - before, want);
}

// ---- 8: toughness is exact ----

#[test]
fn toughness_adds_exactly_its_text_whatever_the_acceptance() {
    let mut g = human_game(35);
    let arm = arm(&g);
    let kind = organ_with(&g, OrganTrait::Toughness);
    g.apply_organ(arm, Consumable::organ(kind, Species::Hound, 2)).unwrap(); // 2 x 2 x 2
    g.actors[0].body.part_mut(arm).unwrap().acceptance = 1.0;
    let a = g.player().body.part(arm).unwrap();
    assert_eq!(a.max_hp(), a.accepted(HUMAN_ARM.max_hp as f32).round() as i32 + 8);
}

// ---- 9: budding ----

#[test]
fn budding_is_never_a_bought_slot_and_says_when_nothing_buds() {
    let mut g = human_game(36);
    let cost = |g: &Game| {
        g.player().body.parts.iter().map(|p| g.player().body.slot_cost(p.id, Category::Limb)).collect::<Vec<_>>()
    };
    let before = cost(&g);
    g.drink(0, potion(PotionKind::Budding));
    assert!(logged(&g, " buds a new "), "{:?}", g.log);
    let b = &g.player().body;
    assert!(b.parts.iter().all(|p| (0..p.slots.len()).all(|i| !b.slot_bought(p.id, i))));
    assert_eq!(cost(&g), before, "the price of bought slots stays");

    // Nothing that can grow a slot: a lone hand.
    let mut g = human_game(37);
    let mut body = Body::default();
    let hand = Part::new(g.ids().next(), &crate::body::HUMAN_HAND, LimbPos::Lower);
    body.add(hand, None);
    g.actors[0].body = body;
    g.drink(0, potion(PotionKind::Budding));
    assert!(logged(&g, "nothing buds"), "{:?}", g.log);
}

// ---- 10: keys and stacking ----

#[test]
fn two_carried_stacks_of_one_kind_have_their_own_keys() {
    let mut g = human_game(38);
    g.consumables.push(Consumable { count: STACK_MAX, ..potion(PotionKind::Venom) });
    g.consumables.push(potion(PotionKind::Venom));
    let keys: Vec<_> = loose_things(&g).iter().filter(|l| l.carried()).map(|l| l.key()).collect();
    assert_eq!(keys.len(), 2);
    assert_ne!(keys[0], keys[1]);
}

#[test]
fn pickup_tops_up_a_partial_stack_then_takes_a_slot_or_what_fits() {
    let mut g = human_game(39);
    g.floor_consumables.clear();
    let pos = g.player().pos;
    g.consumables.push(Consumable { count: 4, ..potion(PotionKind::Venom) });
    g.floor_consumables.push((pos, Consumable { count: 3, ..potion(PotionKind::Venom) }));
    assert!(g.player_act(Action::PickUp));
    let counts: Vec<u32> = g.consumables.iter().map(|c| c.count).collect();
    assert_eq!(counts, vec![5, 2]);
    assert!(g.consumables_at(pos).is_empty());

    // A full pack: only the top-up fits, the rest stays.
    let mut g = human_game(40);
    g.floor_consumables.clear();
    let pos = g.player().pos;
    g.consumables.push(Consumable { count: 4, ..potion(PotionKind::Venom) });
    while g.carried() < g.capacity() {
        g.consumables.push(potion(PotionKind::Ink));
    }
    g.floor_consumables.push((pos, Consumable { count: 3, ..potion(PotionKind::Venom) }));
    assert!(g.player_act(Action::PickUp));
    assert_eq!(g.consumables[0].count, 5);
    assert_eq!(g.consumables_at(pos).iter().map(|c| c.count).sum::<u32>(), 2);
}
