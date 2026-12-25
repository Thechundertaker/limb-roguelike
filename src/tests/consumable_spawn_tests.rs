//! Consumables build, spawns (handoff/consumables-build-handoff.md,
//! sections 2 and 3): room spawns, organ drops from kills by floor role,
//! potency by floor, the stairs rule, carriers and what an enemy does
//! with its potion.

use crate::body::Category;
use crate::consumables::{
    potency, Consumable, Item, OrganKind, PotionKind, CARRIER_CHANCE, DROP_LONER, DROP_LOW, DROP_MEDIUM,
};
use crate::game::floors::{
    organ_drop_chance, organ_mulch_value, CONSUMABLE_EXTRA_CHANCE, CONSUMABLE_ROOM_SHARE, LEFT_BEHIND_MULCH,
};
use crate::game::{Action, Cut, Game, Species, Temperament};
use crate::mutate::{Kind, Role};
use crate::test_util::{bare_arena, logged, toughen};

// ---- Helpers ----

/// How many of a floor's rooms have a consumable lying in them.
fn rooms_with_consumables(g: &Game) -> usize {
    (0..g.rooms.len()).filter(|r| normal_loot(g).any(|(p, _)| g.room_at(*p) == Some(*r))).count()
}

/// The consumables of the floor's normal loot: not the organs in a nest,
/// where no normal loot lies.
fn normal_loot(g: &Game) -> impl Iterator<Item = &((i32, i32), Consumable)> {
    g.floor_consumables.iter().filter(|(p, _)| !g.special.iter().any(|s| g.room_at(*p) == Some(s.room)))
}

/// Every consumable lying on the floor, counting stacks.
fn lying(g: &Game) -> u32 {
    g.floor_consumables.iter().map(|(_, c)| c.count).sum()
}

/// Remove every seal carrier, stand on the stairs and take them.
fn go_down(g: &mut Game) {
    g.actors.retain(|a| !a.body.has_seal());
    let stairs = g.stairs.expect("a generated floor has stairs");
    g.actors.retain(|a| a.is_player() || a.pos != stairs);
    g.actors[0].pos = stairs;
    g.update_fov();
    assert!(g.player_act(Action::Descend), "the open stairs can be taken");
}

/// A species whose plain body is intelligence tier 3.
fn smart_species(g: &mut Game) -> Species {
    for s in Species::ALL {
        let b = Kind::plain(s, Role::Low).body(g.ids());
        if b.intelligence_tier() >= 3 {
            return s;
        }
    }
    panic!("no species is tier 3");
}

/// The arena with a human player at (20, 7) and a tier 3 creature `dx`
/// tiles east carrying `kind`. Returns the game and the creature's index.
fn carrier(kind: PotionKind, dx: i32) -> (Game, usize) {
    let mut g = bare_arena(1, (20, 7));
    toughen(&mut g);
    let s = smart_species(&mut g);
    let id = g.spawn_kind(&Kind::plain(s, Role::Loner), (20 + dx, 7), None);
    let idx = g.actors.iter().position(|a| a.id == id).unwrap();
    g.actors[idx].mind.fixed = Some(Temperament::Aggressive);
    g.actors[idx].potion = Some(Consumable::potion(kind, 1));
    g.update_fov();
    (g, idx)
}

fn player_hp(g: &Game) -> i32 {
    g.actors[0].body.parts.iter().map(|p| p.hp).sum()
}

// ---- Room spawns ----

#[test]
fn a_third_of_the_rooms_rounded_up_get_a_consumable_then_one_in_four() {
    let (mut extra, mut others) = (0usize, 0usize);
    for seed in 0..150 {
        let g = Game::new(seed);
        let n = g.rooms.len();
        let min = n.div_ceil(CONSUMABLE_ROOM_SHARE);
        let with = rooms_with_consumables(&g);
        assert!(with >= min, "seed {seed}: {with} of {n} rooms have one, the minimum is {min}");
        // One per chosen room, never on the stairs or the arrival tile.
        assert_eq!(
            normal_loot(&g).map(|(_, c)| c.count).sum::<u32>() as usize,
            with,
            "seed {seed}: one consumable per room"
        );
        for (p, _) in &g.floor_consumables {
            assert_ne!(*p, g.arrival);
            assert_ne!(Some(*p), g.stairs);
        }
        extra += with - min;
        others += n - min;
    }
    let rate = extra as f32 / others as f32 * 100.0;
    let want = CONSUMABLE_EXTRA_CHANCE as f32;
    assert!((rate - want).abs() < 5.0, "extra rooms got one {rate:.1}% of the time, want about {want}%");
}

#[test]
fn floor_spawns_are_two_potions_to_one_organ_from_the_floors_own_types() {
    let (mut potions, mut organs) = (0u32, 0u32);
    let mut kinds_seen = Vec::new();
    for seed in 0..150 {
        let g = Game::new(seed);
        let species: Vec<Species> =
            g.kinds.iter().filter(|k| k.role.is_main() && k.role != Role::Guardian).map(|k| k.species).collect();
        for (_, c) in normal_loot(&g) {
            match c.item {
                Item::Potion(k) => {
                    potions += 1;
                    if !kinds_seen.contains(&k) {
                        kinds_seen.push(k);
                    }
                }
                Item::Organ { species: s, .. } => {
                    organs += 1;
                    assert!(species.contains(&s), "seed {seed}: a {} organ is not from this floor's types", s.name());
                }
            }
        }
    }
    let share = organs as f32 / (potions + organs) as f32;
    assert!((share - 1.0 / 3.0).abs() < 0.06, "organs are {:.1}% of floor spawns, want about 33%", share * 100.0);
    assert_eq!(kinds_seen.len(), PotionKind::all().len(), "every potion kind spawns");
}

#[test]
fn spawned_consumables_carry_their_floors_potency() {
    assert_eq!((potency(1), potency(3), potency(4), potency(7)), (1, 1, 2, 3));
    for depth in [1, 3, 4, 7, 10] {
        let mut g = Game::new(depth as u64);
        g.enter_floor(depth);
        assert!(!g.floor_consumables.is_empty());
        for (_, c) in &g.floor_consumables {
            assert_eq!(c.potency, potency(depth), "floor {depth}");
        }
        for a in g.actors.iter().filter_map(|a| a.potion) {
            assert_eq!(a.potency, potency(depth), "floor {depth}: a carrier's potion");
        }
    }
}

#[test]
fn the_arena_has_no_consumables() {
    let g = Game::arena(3);
    assert!(g.floor_consumables.is_empty());
    assert!(g.actors.iter().all(|a| a.potion.is_none()));
}

// ---- Kill drops ----

/// Kill `n` plain rats of `role` in the arena with every part rotting,
/// on floor `depth`. Returns the organs left (all of them rat organs at
/// the floor's potency).
fn kill_rats(role: Role, n: usize, depth: u32) -> u32 {
    let mut g = bare_arena(5, (3, 4));
    g.mulch_chance = 100;
    g.depth = depth;
    for _ in 0..n {
        let id = g.spawn_kind(&Kind::plain(Species::Rat, role), (30, 7), None);
        g.test_kill(id, "you");
        assert!(g.actors.iter().all(|a| a.id != id), "the rat died");
    }
    for (p, c) in &g.floor_consumables {
        assert_eq!(*p, (30, 7));
        assert!(matches!(c.item, Item::Organ { species: Species::Rat, .. }));
        assert_eq!(c.potency, potency(depth));
    }
    lying(&g)
}

#[test]
fn organ_drop_chance_follows_the_floor_role() {
    assert_eq!(organ_drop_chance(Some(Role::Loner)), DROP_LONER);
    assert_eq!(organ_drop_chance(Some(Role::Guardian)), DROP_LONER);
    assert_eq!(organ_drop_chance(Some(Role::Medium)), DROP_MEDIUM);
    assert_eq!(organ_drop_chance(Some(Role::Low)), DROP_LOW);
    assert_eq!(organ_drop_chance(Some(Role::Backfill)), 0);
    assert_eq!(organ_drop_chance(None), 0);
    let n = 3000;
    for (role, want) in [
        (Role::Loner, DROP_LONER),
        (Role::Guardian, DROP_LONER),
        (Role::Medium, DROP_MEDIUM),
        (Role::Low, DROP_LOW),
        (Role::Backfill, 0),
    ] {
        let got = kill_rats(role, n, 4) as f32 / n as f32 * 100.0;
        let slack = if want == 0 { 0.0 } else { 0.25 * want as f32 };
        assert!((got - want as f32).abs() <= slack, "{role:?}: organs from {got:.1}% of kills, want about {want}%");
    }
}

/// Every kill rolls, also when nothing rots or only a last head is left
/// (Chig, 2026-12-23).
#[test]
fn a_kill_rolls_for_an_organ_whatever_is_left_of_the_body() {
    let n = 3000;
    let mut g = bare_arena(5, (3, 4));
    g.mulch_chance = 0;
    for _ in 0..n {
        let id = g.spawn_kind(&Kind::plain(Species::Rat, Role::Loner), (30, 7), None);
        let idx = g.actors.iter().position(|a| a.id == id).unwrap();
        let of = |g: &Game, c: Category| g.actors[idx].body.parts.iter().find(|p| p.category() == c).unwrap().id;
        let torso = of(&g, Category::Structural);
        g.test_cut(id, torso, "you", Cut::Destroy);
        let head = of(&g, Category::Head);
        assert_eq!(g.actors[idx].body.parts.len(), 1, "a lone head");
        g.test_cut(id, head, "you", Cut::Destroy);
        assert!(g.actors.iter().all(|a| a.id != id), "it died");
    }
    let got = lying(&g) as f32 / n as f32 * 100.0;
    let want = DROP_LONER as f32;
    assert!((got - want).abs() <= 0.15 * want, "organs from {got:.1}% of kills, want about {want}%");
}

#[test]
fn an_organ_takes_the_place_of_a_part_that_rots() {
    // Everything rots: the organ is one part fewer in the mulch.
    let mut g = bare_arena(9, (30, 6));
    g.mulch_chance = 100;
    for _ in 0..200 {
        let id = g.spawn_kind(&Kind::plain(Species::Rat, Role::Loner), (30, 7), None);
        let before = g.log.len();
        g.test_kill(id, "you");
        if !g.floor_consumables.is_empty() {
            assert!(g.log[before..].iter().any(|l| l.starts_with("It leaves a rat ")), "{:?}", &g.log[before..]);
            return;
        }
    }
    panic!("no organ in 200 loner kills");
}

// ---- Stairs ----

#[test]
fn stairs_destroy_potions_and_rot_organs_at_half_value() {
    let seed = 11;
    let mut twin = Game::new(seed);
    let mut g = Game::new(seed);
    for game in [&mut g, &mut twin] {
        game.floor_consumables.clear();
        game.floor.clear();
    }
    let far = g.rooms[g.arrival_room.unwrap()].center();
    g.drop_consumable_at(far, Consumable { count: 3, ..Consumable::potion(PotionKind::Mending, 1) });
    g.drop_consumable_at(far, Consumable { count: 2, ..Consumable::organ(OrganKind::Heart, Species::Rat, 1) });
    g.drop_consumable_at(far, Consumable::organ(OrganKind::Brain, Species::Hound, 1));
    let full = 2 * organ_mulch_value(Species::Rat) + organ_mulch_value(Species::Hound);
    assert_eq!(full, 2 * 10 + 20);
    let rot = (full as f32 * LEFT_BEHIND_MULCH).round() as u32;
    let mulch = g.mulch;
    go_down(&mut g);
    go_down(&mut twin);
    assert_eq!(g.mulch, mulch + rot);
    assert!(logged(&g, &format!("3 organs left behind rot into {rot} mulch.")), "{:?}", g.log);
    // Nothing came along: the new floor holds what it spawned, as for a
    // twin run that left nothing behind.
    assert_eq!(g.floor_consumables, twin.floor_consumables);
    assert!(g.consumables.is_empty());
}

// ---- Carriers ----

#[test]
fn a_quarter_of_tier_3_creatures_carry_a_potion() {
    let mut g = Game::new(2);
    g.enter_floor(4);
    let smart = smart_species(&mut g);
    let pos = g.arrival;
    let n = 2000;
    let mut carriers = 0;
    for _ in 0..n {
        let id = g.spawn_kind(&Kind::plain(smart, Role::Medium), pos, None);
        let a = g.actors.pop().unwrap();
        assert_eq!(a.id, id);
        assert_eq!(g.tier_of(&a), 3);
        if let Some(c) = a.potion {
            carriers += 1;
            assert!(c.is_potion());
            assert_eq!((c.potency, c.count), (potency(4), 1));
        }
    }
    let got = carriers as f32 / n as f32 * 100.0;
    assert!((got - CARRIER_CHANCE as f32).abs() < 4.0, "{got:.1}% carry a potion");
    // Lower tiers never do.
    for _ in 0..300 {
        g.spawn_kind(&Kind::plain(Species::Rat, Role::Medium), pos, None);
        assert!(g.actors.pop().unwrap().potion.is_none());
    }
}

#[test]
fn a_carriers_potion_drops_where_it_dies() {
    let (mut g, idx) = carrier(PotionKind::Venom, 10);
    let id = g.actors[idx].id;
    let at = g.actors[idx].pos;
    g.test_kill(id, "you");
    assert!(g.floor_consumables.iter().any(|(p, c)| *p == at && c.item == Item::Potion(PotionKind::Venom)));
}

// ---- Enemy AI ----

#[test]
fn a_carrier_under_half_hp_drinks_mending_instead_of_attacking() {
    let (mut g, idx) = carrier(PotionKind::Mending, 1);
    for p in g.actors[idx].body.parts.iter_mut() {
        p.hp = (p.max_hp() / 3).max(1);
    }
    let (hp, pos) = (player_hp(&g), g.actors[idx].pos);
    g.enemy_act(idx);
    assert!(g.actors[idx].potion.is_none(), "it drank it");
    assert!(g.log.iter().any(|l| l.contains(" drinks a") && l.contains("potion.")), "{:?}", g.log);
    assert_eq!((player_hp(&g), g.actors[idx].pos), (hp, pos), "drinking took its turn");
}

#[test]
fn a_carrier_keeps_mending_while_healthy() {
    let (mut g, idx) = carrier(PotionKind::Mending, 1);
    g.enemy_act(idx);
    assert!(g.actors[idx].potion.is_some());
}

#[test]
fn a_carrier_with_a_harmful_status_drinks_clarity() {
    use crate::status::{Status, StatusKind};
    let (mut g, idx) = carrier(PotionKind::Clarity, 8);
    g.enemy_act(idx);
    assert!(g.actors[idx].potion.is_some(), "nothing to clear yet");
    let burn =
        Status { kind: StatusKind::Burning, power: 1, turns: 10, source: "test", part: None, fresh: false, uses: 0 };
    g.actors[idx].status.add(burn);
    g.enemy_act(idx);
    assert!(g.actors[idx].potion.is_none());
}

#[test]
fn a_carrier_throws_a_bad_potion_at_the_player_in_range() {
    let (mut g, idx) = carrier(PotionKind::Venom, 4);
    let pos = g.actors[idx].pos;
    g.enemy_act(idx);
    assert!(g.actors[idx].potion.is_none(), "it threw it");
    assert!(
        g.log.iter().any(|l| l.contains(" throws a") && l.contains("potion at ") && l.ends_with('!')),
        "{:?}",
        g.log
    );
    assert_eq!(g.actors[idx].pos, pos, "throwing took its turn");
}

#[test]
fn a_carrier_holds_its_bad_potion_out_of_range_or_with_no_clear_line() {
    let (mut g, idx) = carrier(PotionKind::Venom, 12);
    let id = g.actors[idx].id;
    g.enemy_act(idx);
    assert!(g.actors.iter().any(|a| a.id == id && a.potion.is_some()), "still carried out of range");
    assert!(!logged(&g, " throws a"));
    // A creature in the way: no throw.
    let (mut g, idx2) = carrier(PotionKind::Venom, 4);
    let id = g.actors[idx2].id;
    g.spawn_kind(&Kind::plain(Species::Rat, Role::Low), (22, 7), None);
    let idx2 = g.actors.iter().position(|a| a.id == id).unwrap();
    g.enemy_act(idx2);
    assert!(g.actors[idx2].potion.is_some(), "no clear line of fire");
}

#[test]
fn a_gas_is_not_thrown_from_next_to_the_player() {
    let (mut g, idx) = carrier(PotionKind::Sleep, 1);
    g.enemy_act(idx);
    assert!(g.actors[idx].potion.is_some());
}
