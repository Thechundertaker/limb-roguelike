//! Special rooms: vaults, nests, shrines and graft rooms
//! (`game::special_rooms`). What a graft room's table does is in
//! `graft_room_tests.rs`.

use crate::body::{Category, ExtraEffect, LimbPos, Part, PartId, HUMAN_ARM, HUMAN_HAND};
use crate::consumables::{Item, HIDE_MAX};
use crate::element::Element;
use crate::game::floors::BACKFILL_MAX_PER_ROOM;
use crate::game::special_rooms::*;
use crate::game::{Action, Game, Temperament};
use crate::item_roll::Make;
use crate::map::Tile;
use crate::mutate::Role;
use crate::rng::Rng;
use crate::save;
use crate::test_util::{find, find_seed, logged, par_seeds, toughen};
use crate::theme::Theme;

/// A game on `depth` with a special room of this kind, and the index of it.
fn with_room(depth: u32, ok: impl Fn(&Game, &SpecialRoom) -> bool) -> (Game, usize) {
    find_seed(0..400, |seed| {
        let mut g = Game::new(seed);
        if depth > 1 {
            g.enter_floor(depth);
        }
        let i = g.special.iter().position(|s| ok(&g, s))?;
        let human = crate::body::human(g.ids());
        g.set_player_body(human);
        Some((g, i))
    })
}

/// Nobody but the player, who stands at `pos`.
fn alone_at(g: &mut Game, pos: (i32, i32)) {
    g.actors.truncate(1);
    g.actors[0].pos = pos;
    g.update_fov();
}

fn altar(g: &Game) -> (i32, i32) {
    (0..g.map.height)
        .flat_map(|y| (0..g.map.width).map(move |x| (x, y)))
        .find(|p| g.map.tile(p.0, p.1) == Tile::Altar)
        .expect("an altar")
}

/// How many separate ways lead out of a room: door tiles touching it, as
/// connected groups.
fn openings(g: &Game, room: usize) -> usize {
    let r = &g.rooms[room];
    let edge: Vec<(i32, i32)> = (0..g.map.height)
        .flat_map(|y| (0..g.map.width).map(move |x| (x, y)))
        .filter(|p| g.map.is_walkable(p.0, p.1) && !g.rooms.iter().any(|o| o.contains(*p)))
        .filter(|p| r.tiles().iter().any(|t| crate::map::distance(*t, *p) == 1))
        .collect();
    let mut left = edge;
    let mut n = 0;
    while let Some(p) = left.pop() {
        n += 1;
        let mut todo = vec![p];
        while let Some(p) = todo.pop() {
            let (near, far): (Vec<_>, Vec<_>) = left.into_iter().partition(|q| crate::map::distance(*q, p) == 1);
            todo.extend(near);
            left = far;
        }
    }
    n
}

#[test]
fn slow_special_rooms_are_plain_dead_ends_off_the_way() {
    let counts = par_seeds(0..60, |seed| {
        let theme = Theme::ALL[seed as usize % Theme::ALL.len()];
        let mut g = Game::new_themed(seed, Some(theme));
        let mut out = Vec::new();
        for depth in 1..=5 {
            if depth > 1 {
                g.enter_floor(depth);
            }
            let what = format!("seed {seed} {} floor {depth}", theme.name());
            assert!(g.special.len() <= if depth == 1 { 1 } else { 2 }, "{what}");
            if let [a, b] = g.special.as_slice() {
                assert_ne!(a.kind, b.kind, "{what}");
                assert_ne!(a.room, b.room, "{what}");
            }
            for s in &g.special {
                assert!(Some(s.room) != g.stairs_room && Some(s.room) != g.arrival_room, "{what}");
                assert_eq!(openings(&g, s.room), 1, "{what}: {:?} is a dead end", s.kind);
                assert!(
                    g.rooms[s.room]
                        .tiles()
                        .iter()
                        .all(|t| matches!(g.map.tile(t.0, t.1), Tile::Floor | Tile::Altar | Tile::Table)),
                    "{what}"
                );
                let here: Vec<_> = g.actors.iter().filter(|a| a.mind.room == Some(s.room)).collect();
                assert!(here.iter().all(|a| a.role != Some(Role::Loner)), "{what}");
                match s.kind {
                    SpecialKind::Vault => {
                        assert_eq!(here.len(), 1, "{what}");
                        assert_eq!(here[0].role, Some(Role::Guard), "{what}");
                        assert!(here[0].body.intelligence_tier() < 3, "{what}");
                        assert_eq!(s.prizes.len(), VAULT_PRIZES, "{what}");
                        for (i, (p, prize)) in s.prizes.iter().enumerate() {
                            assert!(g.gear_at(*p).is_empty() && g.rooms[s.room].contains(*p), "{what}");
                            assert!(
                                s.prizes[..i].iter().all(|(q, o)| p != q && prize.name() != o.name()),
                                "{what}: {}",
                                prize.name()
                            );
                            match prize {
                                Prize::Gear(x) => {
                                    assert!(x.roll.known && !x.roll.cursed && x.roll.make == Make::Worked, "{what}");
                                    assert!(
                                        x.roll.quality() >= 1 && x.roll.downsides().count() == 0,
                                        "{what}: {}",
                                        x.label()
                                    );
                                }
                                Prize::Part(p) => {
                                    assert!(p.hp == p.max_hp() && p.acceptance == 0.0 && !p.is_seal(), "{what}")
                                }
                            }
                        }
                    }
                    SpecialKind::Nest => {
                        assert!(!here.is_empty(), "{what}");
                        let kind = here[0].type_name();
                        assert!(here.iter().all(|a| a.role == Some(Role::Low)), "{what}: {kind}");
                        assert!(here.iter().all(|a| a.mind.fixed == Some(Temperament::Territorial)), "{what}");
                        let inside = |p: &(i32, i32)| g.rooms[s.room].contains(*p);
                        let organs: Vec<_> = g.floor_consumables.iter().filter(|(p, _)| inside(p)).collect();
                        assert_eq!(organs.len(), NEST_ORGANS, "{what}");
                        assert!(organs.iter().all(|(_, c)| matches!(c.item, Item::Organ { species, .. } if Some(species) == here[0].species)), "{what}");
                        let mulch: Vec<u32> =
                            g.mulch_piles.iter().filter(|(p, _)| inside(p)).map(|(_, n)| *n).collect();
                        assert_eq!(mulch, [nest_mulch(depth)], "{what}");
                    }
                    SpecialKind::Shrine => {
                        assert!(here.is_empty() && s.gift.is_some(), "{what}");
                        assert!(g.rooms[s.room].contains(altar(&g)), "{what}");
                    }
                    SpecialKind::GraftRoom => {
                        let tables = g.rooms[s.room].tiles().into_iter().filter(|t| g.table_at(*t) == Some(true));
                        assert!(here.is_empty() && tables.count() == 1, "{what}");
                    }
                }
            }
            // Normal loot is not less for it.
            let gear = g.floor_gear.iter().filter(|(_, x)| !std::ptr::eq(x.def, &crate::items::ROCK)).count();
            assert!(gear >= g.rooms.len() / 3, "{what}: {gear} pieces in {} rooms", g.rooms.len());
            out.push((depth, g.special.iter().map(|s| s.kind).collect::<Vec<_>>()));
        }
        out
    });
    let all: Vec<_> = counts.into_iter().flatten().collect();
    // Nearly every floor has one, and about half of the deeper ones two.
    let none = all.iter().filter(|(_, k)| k.is_empty()).count();
    assert!(none * 50 <= all.len(), "{none} of {} floors have none", all.len());
    let deep: Vec<_> = all.iter().filter(|(d, _)| *d > 1).collect();
    let two = deep.iter().filter(|(_, k)| k.len() == 2).count();
    assert!((deep.len() * 35 / 100..deep.len() * 65 / 100).contains(&two), "{two} of {} have two", deep.len());
    for kind in SpecialKind::ALL {
        let n = all.iter().filter(|(_, k)| k.contains(&kind)).count();
        // Four kinds share about one and a half rooms a floor.
        assert!((all.len() * 22 / 100..all.len() * 50 / 100).contains(&n), "{kind:?}: {n} of {}", all.len());
    }
}

#[test]
fn a_floor_has_the_same_special_rooms_whatever_came_before() {
    let mut a = Game::new(7);
    let mut b = Game::new(7);
    b.enter_floor(2);
    b.mulch = 50;
    // The same floor above, so the stairs offer both the same.
    b.theme = a.theme;
    a.enter_floor(3);
    b.enter_floor(3);
    let show = |g: &Game| {
        g.special
            .iter()
            .map(|s| (s.room, s.kind, s.gift, s.prizes.iter().map(|(p, x)| (*p, x.name())).collect::<Vec<_>>()))
            .collect::<Vec<_>>()
    };
    assert_eq!(show(&a), show(&b));
}

#[test]
fn taking_one_prize_crumbles_the_others() {
    for part_vault in [false, true] {
        let (mut g, i) = with_room(2, |_, s| {
            matches!(s.prizes.first(), Some((_, Prize::Part(_)))) == part_vault && s.kind == SpecialKind::Vault
        });
        let (pos, name) = (g.special[i].prizes[1].0, g.special[i].prizes[1].1.name());
        alone_at(&mut g, pos);
        let (gear, floor, before) = (g.floor_gear.len(), g.floor.len(), g.carried());
        assert!(g.player_act(Action::PickUp));
        assert!(g.special[i].prizes.is_empty());
        assert_eq!(g.carried(), before + 1);
        assert_eq!((g.floor_gear.len(), g.floor.len()), (gear, floor), "nothing spills onto the floor");
        let got =
            if part_vault { g.inventory.last().unwrap().name().to_string() } else { g.gear.last().unwrap().label() };
        assert_eq!(got, name);
        assert!(logged(&g, "crumble to dust"));
        // It is gone from the map, and there is nothing more to take.
        assert!(g.known_prize_at(pos).is_none());
    }
}

#[test]
fn a_prize_that_cannot_be_carried_stays() {
    let (mut g, i) = with_room(1, |_, s| s.kind == SpecialKind::Vault);
    let pos = g.special[i].prizes[0].0;
    alone_at(&mut g, pos);
    while g.carried() < g.capacity() {
        let hand = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Upper);
        g.inventory.push(hand);
    }
    let turn = g.player_turns;
    assert!(!g.player_act(Action::PickUp));
    assert_eq!((g.special[i].prizes.len(), g.player_turns), (VAULT_PRIZES, turn));
    g.inventory.clear();
    let hound = crate::body::hound(g.ids());
    g.set_player_body(hound);
    assert!(!g.player_act(Action::PickUp), "no hands");
    assert_eq!(g.special[i].prizes.len(), VAULT_PRIZES);
}

#[test]
fn first_sight_is_told_once_and_names_the_room() {
    for kind in SpecialKind::ALL {
        let (mut g, i) = with_room(2, |_, s| s.kind == kind);
        let tile = g.rooms[g.special[i].room].center();
        assert!(g.known_special_at(tile).is_none(), "{kind:?}: nothing tells from afar");
        alone_at(&mut g, tile);
        let word = ["vault", "nest", "shrine", "graft room"][SpecialKind::ALL.iter().position(|k| *k == kind).unwrap()];
        let told = |g: &Game| g.log.iter().filter(|l| l.starts_with("A") && l.contains(word)).count();
        assert_eq!(told(&g), 0);
        g.player_act(Action::Wait);
        g.player_act(Action::Wait);
        assert_eq!(told(&g), 1, "{:?}", g.log);
        assert_eq!(g.known_special_at(tile).map(|s| s.kind), Some(kind));
    }
}

/// A shrine with this gift, the player on its altar as a human with one arm
/// accepted enough to give: the game, the arm, its hand and the torso.
fn at_shrine(gift: Gift) -> (Game, usize, PartId, PartId, PartId) {
    let (mut g, i) = with_room(1, |_, s| s.kind == SpecialKind::Shrine);
    g.special[i].gift = Some(gift);
    let pos = altar(&g);
    alone_at(&mut g, pos);
    let body = &mut g.actors[0].body;
    let arm = find(body, &HUMAN_ARM);
    let hand = body.children(arm)[0];
    let torso = body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    body.part_mut(arm).unwrap().acceptance = SHRINE_ACCEPTANCE;
    (g, i, arm, hand, torso)
}

#[test]
fn a_shrine_takes_the_part_keeps_the_slot_and_works_once() {
    let (mut g, i, arm, hand, torso) = at_shrine(Gift::MaxHp(8));
    let (hp, turn) = (g.player().body.part(torso).unwrap().max_hp(), g.player_turns);
    let slots = g.player().body.part(torso).unwrap().slots.clone();
    let slot = slots.iter().position(|s| *s == Some(arm)).unwrap();
    let mulch = (g.mulch, g.mulch_piles.len());
    assert!(g.player_act(Action::Offer { give: arm, to: torso }));
    let body = &g.player().body;
    assert!(body.part(arm).is_none() && body.part(hand).is_none());
    assert_eq!(body.part(torso).unwrap().max_hp(), hp + 8);
    assert_eq!(body.part(torso).unwrap().slots.len(), slots.len());
    assert_eq!(body.part(torso).unwrap().slots[slot], None, "the slot is free");
    assert_eq!((g.mulch, g.mulch_piles.len()), mulch, "it pays no mulch");
    assert_eq!(g.player_turns, turn + 1);
    assert!(g.inventory.iter().any(|p| p.id == hand), "the hand comes loose whole, into the pack");
    assert!(g.inventory.iter().chain(g.floor.iter().map(|(_, p)| p)).all(|p| p.id != arm));
    // Something new fits there.
    let new = Part::new(g.ids().next(), &HUMAN_ARM, LimbPos::Upper);
    g.inventory.push(new);
    let source = crate::game::Source::Inventory(g.inventory.len() - 1);
    assert!(g.player_act(Action::Graft { holder: torso, slot, source }));
    // Used up.
    assert_eq!(g.special[i].gift, None);
    for p in g.actors[0].body.parts.iter_mut() {
        p.acceptance = 1.0;
    }
    let other = g
        .player()
        .body
        .part(torso)
        .unwrap()
        .slots
        .iter()
        .flatten()
        .copied()
        .find(|p| g.offer_refusal(*p).is_none())
        .unwrap();
    assert!(!g.player_act(Action::Offer { give: other, to: torso }));
    assert!(logged(&g, "The altar is spent."));
}

#[test]
fn nothing_regrows_a_given_part() {
    let parts = crate::test_util::every_part();
    let has = |f: fn(&ExtraEffect) -> bool| {
        parts.iter().copied().find(|d| d.category == Category::Extra && d.extra.iter().any(f)).unwrap()
    };
    for shell in [has(|e| matches!(e, ExtraEffect::Moult(_))), has(|e| matches!(e, ExtraEffect::RegrowHeads { .. }))] {
        let (mut g, _, arm, _, torso) = at_shrine(Gift::MaxHp(8));
        g.mark_natural_parts();
        crate::test_util::graft(&mut g, 0, shell, None);
        // A second head, so that one can go.
        let second = crate::test_util::graft(&mut g, 0, &crate::body::RAT_HEAD, None);
        g.actors[0].body.part_mut(second).unwrap().acceptance = 1.0;
        let give = if shell.extra.iter().any(|e| matches!(e, ExtraEffect::Moult(_))) { arm } else { second };
        let n = g.player().body.parts.len() - 1 - g.player().body.children(give).len();
        assert!(g.player_act(Action::Offer { give, to: torso }));
        for _ in 0..200 {
            g.player_act(Action::Wait);
        }
        assert_eq!(g.player().body.parts.len(), n, "{}: {:?}", shell.name, g.log);
    }
}

#[test]
fn a_shrine_refuses_bad_offers_for_free() {
    let (mut g, i, arm, hand, torso) = at_shrine(Gift::Armour(2));
    let head = g.player().body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    g.actors[0].body.part_mut(head).unwrap().acceptance = 1.0;
    let turn = g.player_turns;
    let parts = g.player().body.parts.len();
    // The last head, a part under 50%, the part itself, what hangs from it.
    for (give, to) in [(head, torso), (hand, torso), (arm, arm), (arm, hand)] {
        assert!(!g.player_act(Action::Offer { give, to }));
    }
    g.actors[0].body.part_mut(torso).unwrap().organ.armour = HIDE_MAX;
    assert!(!g.player_act(Action::Offer { give: arm, to: torso }), "no gain");
    assert_eq!((g.player_turns, g.player().body.parts.len()), (turn, parts));
    assert!(g.special[i].gift.is_some());
    // Nor anywhere but on the altar.
    let off = (g.player().pos.0 + 1, g.player().pos.1);
    g.actors[0].pos = off;
    assert!(!g.player_act(Action::Offer { give: arm, to: head }));
}

#[test]
fn every_gift_reaches_its_part_and_never_takes_away() {
    let extra = crate::consumables::ExtraDef(
        crate::test_util::every_part().into_iter().find(|d| d.name == "cat whiskers").unwrap(),
    );
    for gift in [Gift::MaxHp(4), Gift::Armour(2), Gift::Element(Element::Fire), Gift::Extra(extra)] {
        let (mut g, _, arm, _, torso) = at_shrine(gift);
        assert_eq!(g.gift_refusal(gift, arm, torso), None);
        assert!(g.player_act(Action::Offer { give: arm, to: torso }), "{gift:?}");
        let t = g.player().body.part(torso).unwrap();
        match gift {
            Gift::MaxHp(n) => assert_eq!(t.organ.hp, n),
            Gift::Armour(n) => assert_eq!(t.organ.armour, n),
            Gift::Element(e) => assert_eq!(t.def.element, Some(e)),
            Gift::Extra(x) => assert_eq!(t.organ.extras[0].name, x.0.name),
        }
        // A second one of these would flip or do nothing: refused.
        if !matches!(gift, Gift::MaxHp(_)) {
            assert!(gift.refusal(t).is_some(), "{gift:?}");
        }
    }
}

#[test]
fn saving_keeps_prizes_gifts_and_used_shrines() {
    let show = |g: &Game| format!("{:?}", g.special);
    let mut kinds = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let mut g = Game::new(seed);
        g.enter_floor(2 + seed as u32 % 4);
        for s in g.special.iter_mut() {
            kinds.insert(s.kind.name());
            s.seen = seed % 2 == 0;
            if seed % 3 == 0 {
                s.gift = None;
            }
        }
        let back = save::decode(&save::encode(&g).unwrap()).unwrap();
        assert_eq!(show(&g), show(&back), "seed {seed}");
        assert_eq!(g.map.is_whole(), back.map.is_whole());
    }
    assert_eq!(kinds.len(), SpecialKind::ALL.len(), "{kinds:?}");
}

#[test]
fn slow_nobody_takes_a_prize_and_nothing_backfills_vaults_and_shrines() {
    par_seeds(0..16, |seed| {
        let mut g = Game::new(seed);
        g.enter_floor(3 + seed as u32 % 3);
        let prizes = |g: &Game| {
            g.special
                .iter()
                .map(|s| s.prizes.iter().map(|(p, x)| (*p, x.name())).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };
        let before = prizes(&g);
        // Clear every special room, so only backfill could be in there.
        let rooms: Vec<(usize, SpecialKind)> = g.special.iter().map(|s| (s.room, s.kind)).collect();
        let quiet: Vec<usize> = rooms.iter().filter(|r| r.1 != SpecialKind::Nest).map(|r| r.0).collect();
        g.actors.retain(|a| a.is_player() || !rooms.iter().any(|(r, _)| a.mind.room == Some(*r)));
        for r in &rooms {
            let seen = g.rooms[r.0].tiles().into_iter().any(|t| g.player_sees(t));
            assert_eq!(g.backfill_rooms().contains(&r.0), r.1 == SpecialKind::Nest && !seen, "seed {seed} {:?}", r.1);
        }
        for _ in 0..g.rooms.len() * BACKFILL_MAX_PER_ROOM {
            g.spawn_backfill();
        }
        let mut rng = Rng::new(seed);
        for _ in 0..150 {
            toughen(&mut g);
            let d = crate::game::DIRECTIONS[rng.range(0, 7) as usize];
            if !g.player_act(Action::Move(d.0, d.1)) {
                g.player_act(Action::Wait);
            }
        }
        assert!(
            g.actors.iter().all(|a| a.role != Some(Role::Backfill) || !quiet.iter().any(|r| a.mind.room == Some(*r))),
            "seed {seed}"
        );
        assert_eq!(prizes(&g), before, "seed {seed}");
        g.enter_floor(7);
        assert!(prizes(&g) != before || before.iter().all(|p| p.is_empty()), "seed {seed}: they stay behind");
    });
}

#[test]
fn the_guard_keeps_out_of_the_guardian_roll_and_the_organ_pool() {
    let (g, _) = with_room(3, |_, s| s.kind == SpecialKind::Vault);
    let guard = g.kinds.iter().find(|k| k.role == Role::Guard).expect("listed for the run screen");
    let only: Vec<_> = g.kinds.iter().filter(|k| k.role == Role::Low).cloned().chain([guard.clone()]).collect();
    for seed in 0..40 {
        let guardian =
            match crate::game::floors::roll_guardian(crate::theme::Theme::Halls, &only, 3, &mut Rng::new(seed)) {
                crate::game::floors::GuardianPlan::Mutant(k)
                | crate::game::floors::GuardianPlan::Swarm(k, _)
                | crate::game::floors::GuardianPlan::Court(k, ..) => k,
            };
        assert!(only[..3].iter().any(|k| k.species == guardian.species));
    }
}

#[test]
fn a_hide_that_is_half_grown_gains_the_other_half() {
    let (mut g, _, arm, _, torso) = at_shrine(Gift::Armour(2));
    g.actors[0].body.part_mut(torso).unwrap().organ.armour = HIDE_MAX - 1;
    let gain = Gift::Armour(2).on(g.player().body.part(torso).unwrap());
    assert_eq!(gain, Gift::Armour(1), "and the altar's screen says so");
    assert!(g.player_act(Action::Offer { give: arm, to: torso }));
    assert_eq!(g.player().body.part(torso).unwrap().organ.armour, HIDE_MAX);
}
