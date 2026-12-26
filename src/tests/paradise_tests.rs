//! Paradise (Chig, 2026-12-26): who is calm, what turns a room and which room,
//! and the treasures in the open.

use crate::body::IdGen;
use crate::consumables::{Consumable, PotionKind};
use crate::creatures::roster::Group;
use crate::game::cues::{Place, Sound};
use crate::game::paradise::{Goods, TREASURES};
use crate::game::special_rooms::SpecialKind;
use crate::game::{Action, Game, Species, PLAYER_ID};
use crate::map::{distance, Tile};
use crate::mutate::{Kind, Role};
use crate::test_util::{index, logged, par_seeds, sturdy_player, tough};
use crate::theme::Theme;

fn paradise(seed: u64, depth: u32) -> Game {
    let mut g = Game::new_themed(seed, Some(Theme::Paradise));
    if depth > 1 {
        g.enter_floor(depth);
    }
    sturdy_player(&mut g);
    g
}

fn taken(g: &Game, at: (i32, i32)) -> bool {
    g.actors.iter().any(|a| a.pos == at)
}

/// A free floor tile of a room.
fn free_tile(g: &Game, room: usize) -> (i32, i32) {
    let tiles = g.rooms[room].tiles();
    tiles.into_iter().find(|t| g.map.tile(t.0, t.1) == Tile::Floor && !taken(g, *t)).expect("a free tile")
}

/// The ids of a room's calm creatures.
fn calm_in(g: &Game, room: usize) -> Vec<u32> {
    g.actors.iter().filter(|a| a.is_calm() && a.mind.room == Some(room)).map(|a| a.id).collect()
}

/// A room with at least `least` calm creatures.
fn calm_room(g: &Game, least: usize) -> Option<usize> {
    (0..g.rooms.len()).find(|r| calm_in(g, *r).len() >= least)
}

/// A floor with such a room, that room, and the player next to one of them.
fn visiting(least: usize) -> (Game, usize, u32) {
    (0..50)
        .find_map(|seed| {
            let mut g = paradise(seed, 3);
            let room = calm_room(&g, least)?;
            let id = calm_in(&g, room)[0];
            let at = g.actor(id)?.pos;
            let mut beside = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (at.0 + dx, at.1 + dy)));
            let free = beside.find(|t| g.map.tile(t.0, t.1) == Tile::Floor && !taken(&g, *t))?;
            g.actors[0].pos = free;
            g.update_fov();
            Some((g, room, id))
        })
        .expect("a floor with such a room")
}

#[test]
fn everyone_but_the_guardian_the_loner_and_followers_is_calm() {
    for seed in 0..20 {
        let g = paradise(seed, 3 + seed as u32 % 6);
        for a in &g.actors[1..] {
            let calm = !matches!(a.role, Some(Role::Guardian | Role::Loner));
            assert_eq!(a.is_calm(), calm, "seed {seed}: {} {:?}", a.name(), a.role);
        }
    }
    let g = Game::new_themed(1, Some(Theme::SacredGrove));
    assert!(!g.actors.iter().any(|a| a.is_calm()), "only in Paradise");
}

#[test]
fn slow_the_calm_leave_everyone_alone_and_keep_to_their_rooms() {
    par_seeds(0..12, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::Paradise));
        g.enter_floor(3 + seed as u32 % 5);
        // Only the calm ones, and the player among them.
        g.actors.retain(|a| a.is_player() || a.is_calm());
        // Draining gear would hurt its wearer.
        g.actors.iter_mut().for_each(|a| drop(a.body.strip_gear()));
        let Some(room) = calm_room(&g, 1) else { return };
        g.actors[0].pos = free_tile(&g, room);
        g.update_fov();
        let health =
            |g: &Game| g.actors.iter().map(|a| a.body.parts.iter().map(|p| p.hp).sum::<i32>()).collect::<Vec<i32>>();
        let before = health(&g);
        for _ in 0..100 {
            g.player_act(Action::Wait);
        }
        // (Some of them mend over time.)
        assert!(
            health(&g).iter().zip(&before).all(|(now, was)| now >= was),
            "seed {seed}: nobody was hurt: {:?}",
            g.log
        );
        for a in g.actors.iter().skip(1) {
            assert!(a.is_calm() && a.mind.target.is_none(), "seed {seed}: {}", a.name());
            let of = a.mind.room.expect("a room");
            assert!(g.rooms[of].contains(a.pos), "seed {seed}: {} left its room", a.name());
        }
    });
}

#[test]
fn a_hit_turns_the_whole_room_and_no_other() {
    let (mut g, room, id) = visiting(2);
    let others: Vec<u32> = g.actors.iter().filter(|a| a.is_calm() && a.mind.room != Some(room)).map(|a| a.id).collect();
    let i = index(&g, id);
    tough(&mut g, i);
    let mates = calm_in(&g, room);
    // A miss breaks nothing; keep at it until one lands.
    for _ in 0..200 {
        if !g.actors[index(&g, id)].is_calm() {
            break;
        }
        assert_eq!(calm_in(&g, room), mates, "all or nobody");
        let Some(at) = g.actor(id).map(|a| a.pos) else { break };
        if distance(at, g.player().pos) > 1 {
            let i = index(&g, id);
            let me = g.player().pos;
            let mut near = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (me.0 + dx, me.1 + dy)));
            let free = near.find(|t| g.map.is_walkable(t.0, t.1) && !taken(&g, *t)).expect("a tile");
            g.actors[i].pos = free;
        }
        g.player_act(Action::Attack { target: id, attack: 0, aim: None });
    }
    assert!(logged(&g, "The peace breaks"));
    assert!(calm_in(&g, room).is_empty());
    for m in mates {
        assert!(g.actor(m).is_none_or(|a| a.rules.alarmed > 0), "it comes for the player");
    }
    assert!(others.iter().all(|o| g.actor(*o).is_none_or(|a| a.is_calm())), "the other rooms stay calm");
}

#[test]
fn killing_one_outright_turns_the_rest() {
    let (mut g, room, id) = visiting(2);
    let i = index(&g, id);
    for p in &mut g.actors[i].body.parts {
        p.hp = 1;
    }
    for _ in 0..200 {
        let Some(a) = g.actor(id) else { break };
        if distance(a.pos, g.player().pos) > 1 {
            break;
        }
        g.player_act(Action::Attack { target: id, attack: 0, aim: None });
        if logged(&g, "The peace breaks") {
            break;
        }
    }
    assert!(logged(&g, "The peace breaks") && calm_in(&g, room).is_empty());
}

#[test]
fn a_bad_potion_turns_them_and_a_good_one_does_not() {
    for (kind, turns) in [(PotionKind::Mending, false), (PotionKind::Venom, true), (PotionKind::Fear, true)] {
        let (mut g, room, id) = visiting(1);
        let at = g.actor(id).expect("there").pos;
        g.shatter(0, at, Consumable::potion(kind, 1));
        assert_eq!(calm_in(&g, room).is_empty(), turns, "{kind:?}");
    }
}

#[test]
fn a_treasure_can_be_looked_at_but_not_taken() {
    let mut g = (0..20).map(|s| paradise(s, 3)).find(|g| g.open_treasures().count() == TREASURES).expect("a floor");
    let t = g.rules.calm.treasures.iter().find(|t| matches!(t.goods, Goods::Gear(_))).cloned().expect("a treasure");
    assert!(!calm_in(&g, t.room).is_empty(), "somebody minds it");
    if let Some(i) = g.actors.iter().position(|a| a.pos == t.at) {
        g.actors.remove(i);
    }
    // Next to it, and onto it.
    let from = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .find(|d| g.map.is_walkable(t.at.0 - d.0, t.at.1 - d.1) && !taken(&g, (t.at.0 - d.0, t.at.1 - d.1)));
    let (dx, dy) = from.expect("a way onto it");
    g.actors[0].pos = (t.at.0 - dx, t.at.1 - dy);
    let mates = calm_in(&g, t.room);
    assert!(!mates.is_empty());
    assert!(g.player_act(Action::Move(dx, dy)));
    assert!(logged(&g, "It belongs to the calm ones"));
    assert_eq!(calm_in(&g, t.room), mates, "stepping there takes nothing");
    assert!(g.player_act(Action::PickUp));
    assert!(calm_in(&g, t.room).is_empty() && logged(&g, "The peace breaks"));
    assert!(g.cues.iter().any(|c| c.sound == Sound::Place(Place::ParadiseTurns)));
    assert_eq!(g.open_treasures().count(), TREASURES - 1);
}

#[test]
fn what_somebody_else_takes_turns_nobody() {
    let mut g = (0..20).map(|s| paradise(s, 3)).find(|g| g.open_treasures().count() == TREASURES).expect("a floor");
    let calm = g.actors.iter().filter(|a| a.is_calm()).count();
    let (at, _) = g.open_treasures().next().expect("a treasure");
    g.floor_gear.retain(|(p, _)| *p != at);
    assert_ne!(g.player().pos, at);
    g.player_act(Action::Wait);
    assert_eq!(g.open_treasures().count(), TREASURES - 1);
    assert_eq!(g.actors.iter().filter(|a| a.is_calm()).count(), calm);
}

#[test]
fn nests_and_vaults_guard_what_lies_in_them() {
    let (mut nests, mut vaults) = (0, 0);
    for seed in 0..60 {
        let mut g = paradise(seed, 4);
        for s in g.special.clone() {
            let own: Vec<_> = g.rules.calm.treasures.iter().filter(|t| t.room == s.room).cloned().collect();
            match s.kind {
                SpecialKind::Nest => {
                    nests += 1;
                    assert_eq!(own.len(), 3, "seed {seed}: mulch and two organs");
                }
                SpecialKind::Vault => {
                    vaults += 1;
                    assert_eq!(own.len(), s.prizes.len(), "seed {seed}");
                }
                _ => {
                    assert!(own.is_empty(), "seed {seed}");
                    continue;
                }
            }
            // Mulch is gathered by walking onto it, a prize with G.
            let t = own[0].clone();
            if !g.player().body.can_carry() || calm_in(&g, s.room).is_empty() || g.actors.iter().any(|a| a.pos == t.at)
            {
                continue;
            }
            g.actors[0].pos = t.at;
            assert!(g.treasure_warning(t.at).is_some(), "seed {seed}");
            if t.goods == Goods::Prize {
                assert!(g.player_act(Action::PickUp));
            } else {
                g.mulch_piles.retain(|(at, _)| *at != t.at);
                g.player_act(Action::Wait);
            }
            assert!(calm_in(&g, s.room).is_empty(), "seed {seed}: {:?}", s.kind);
        }
    }
    assert!(nests > 3 && vaults > 3, "{nests} nests, {vaults} vaults");
}

#[test]
fn refill_creatures_are_calm_unless_their_room_has_turned() {
    let (mut g, room, id) = visiting(1);
    g.turn_room(room);
    assert!(!g.actors[index(&g, id)].is_calm());
    let kind = g.kinds.iter().find(|k| k.role == Role::Backfill).cloned().expect("a refill type");
    let other = calm_room(&g, 1).expect("another calm room");
    for (r, calm) in [(room, false), (other, true)] {
        let at = free_tile(&g, r);
        let id = g.spawn_kind(&kind, at, Some(r));
        assert_eq!(g.actor(id).expect("there").is_calm(), calm);
    }
}

#[test]
fn the_calm_stay_behind_when_the_player_leaves() {
    let mut g = paradise(1, 3);
    let room = calm_room(&g, 1).expect("a calm room");
    let at = free_tile(&g, room);
    let clever = Species::ALL
        .iter()
        .find(|s| s.group() == Group::Celestial && s.body(&mut IdGen::default()).intelligence_tier() >= 3)
        .expect("a clever celestial");
    let clever = g.spawn_kind(&Kind::plain(*clever, Role::Low), at, Some(room));
    assert!(g.actor(clever).is_some_and(|a| a.is_calm() && a.body.intelligence_tier() >= 3), "it would follow");
    let calm: Vec<u32> = g.actors.iter().filter(|a| a.is_calm()).map(|a| a.id).collect();
    for a in g.actors.iter_mut().filter(|a| !a.is_player()) {
        let seals: Vec<_> = a.body.parts.iter().filter(|p| p.is_seal()).map(|p| p.id).collect();
        seals.into_iter().for_each(|s| drop(a.body.destroy(s)));
    }
    g.actors[0].pos = g.stairs.expect("stairs");
    assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
    assert!(!g.followers.iter().any(|f| calm.contains(&f.actor.id)));
}

#[test]
fn creatures_and_the_players_own_side_let_the_calm_be() {
    let (g, _, id) = visiting(1);
    let i = index(&g, id);
    assert!(!g.hostile(&g.actors[0], &g.actors[i]));
    assert!(g.visible_enemies().contains(&id), "still something to aim at");
    assert!(!g.restless_enemies().contains(&id), "but nothing that stops a walk");
    assert_eq!(g.actors[0].id, PLAYER_ID);
}
