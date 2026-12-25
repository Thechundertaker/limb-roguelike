//! Wolf Den, Hunting Grounds, Giants' Hall and Dragon Hoard (subtype floors
//! handoff, 2026-12-22): who lives there and each one's own rule. What holds
//! for every theme (reachable, saved, walked about in) is in
//! `terrain_tests.rs`.

use crate::body;
use crate::game::floors::{
    self, budgets, group_share, group_size, room_budget, GuardianPlan, HOARD_GEAR, MAIN_KINDS, WOLF_DEN_SHARE,
};
use crate::game::hunting_packs::{ARRIVAL_SPARED_TURNS, PACK_PATIENCE};
use crate::game::special_rooms::{guard_budget, SpecialKind};
use crate::game::{Action, Game, RunState, Species, DIRECTIONS, PLAYER_ID};
use crate::item_roll::CreatureFamily;
use crate::map::{distance, Tile};
use crate::mapgen::{generate, giants_hall};
use crate::mutate::{self, Kind, Role};
use crate::rng::Rng;
use crate::test_util::{par_seeds, toughen};
use crate::theme::{on_offer, Home, Set, Theme};

const FLOORS: [Theme; 4] = [Theme::WolfDen, Theme::HuntingGrounds, Theme::GiantsHall, Theme::DragonHoard];

fn at_home(theme: Theme, s: Species) -> bool {
    matches!(theme.home(), Home::Kin(kin, _) if kin.has(s))
}

// ---- Who lives there, and when ----

/// Chig: every main type, the guardian, the refill creatures, nests and vault
/// guards are of the subtype, or of its category where none of it fits.
#[test]
fn slow_only_the_subtype_or_its_category_is_placed() {
    par_seeds(0..24, |seed| {
        for theme in FLOORS {
            let Home::Kin(_, group) = theme.home() else { panic!("a subtype") };
            let mut g = Game::new_themed(seed, Some(theme));
            for depth in [3, 5, 8, 14] {
                g.enter_floor(depth);
                for _ in 0..3 {
                    g.spawn_backfill();
                }
                assert!(g.seals() > 0);
                for s in g.kinds.iter().map(|k| k.species).chain(g.actors.iter().filter_map(|a| a.species)) {
                    assert!(
                        at_home(theme, s) || s.group() == group,
                        "seed {seed} {} floor {depth}: {}",
                        theme.name(),
                        s.name()
                    );
                    // The first few floors each can be need nobody else.
                    let early = (theme.first_floor()..=theme.first_floor() + 2).contains(&depth);
                    assert!(!early || at_home(theme, s), "seed {seed} {} floor {depth}: {}", theme.name(), s.name());
                }
            }
        }
    });
}

#[test]
fn each_comes_once_a_run_from_its_first_floor_on() {
    assert_eq!(FLOORS.map(Theme::first_floor), [3, 3, 8, 5]);
    let mut seen = [false; 4];
    for seed in 0..400 {
        for depth in 3..12 {
            for (i, t) in FLOORS.into_iter().enumerate() {
                let two = on_offer(seed, depth, Theme::Halls, &[(3, Theme::Rifts)]);
                seen[i] |= two.contains(&t);
                assert!(!two.contains(&t) || depth >= t.first_floor());
                assert!(!on_offer(seed, depth, Theme::Halls, &[(3, t)]).contains(&t), "{} twice", t.name());
                assert!(
                    on_offer(seed, depth, t, &[(depth - 1, t)]).iter().all(|n| n.set() != Set::Subtype),
                    "two running"
                );
            }
        }
    }
    assert_eq!(seen, [true; 4]);
}

// ---- Wolf Den ----

#[test]
fn the_wolf_den_has_bigger_packs_of_weaker_dogs() {
    for depth in [3, 5, 8] {
        let mean = |theme: Theme| {
            let v = par_seeds(0..200, |seed| {
                let kinds = floors::roll_kinds(theme, depth, &mut Rng::new(seed * 71 + depth as u64));
                let group: Vec<&Kind> = kinds.iter().filter(|k| matches!(k.role, Role::Low | Role::Medium)).collect();
                let size: usize =
                    group.iter().map(|k| group_size(theme, room_budget(depth) * group_share(theme), k.points)).sum();
                (size as f32, group.iter().map(|k| k.points).sum::<f32>())
            });
            (v.iter().map(|x| x.0).sum::<f32>() / 1000.0, v.iter().map(|x| x.1).sum::<f32>() / 1000.0)
        };
        let (den, halls) = (mean(Theme::WolfDen), mean(Theme::Halls));
        println!("floor {depth}: {:.2} dogs of {:.1} points, {:.2} in Halls of {:.1}", den.0, den.1, halls.0, halls.1);
        // Few dogs are cheap enough for more on floor 3.
        let more = if depth == 3 { 1.0 } else { 1.2 };
        assert!(den.0 > halls.0 * more && den.1 < halls.1 * 0.9, "floor {depth}");
        let (low, medium, _) = budgets(depth);
        for seed in 0..50 {
            for k in floors::roll_kinds(Theme::WolfDen, depth, &mut Rng::new(seed)) {
                let most = match k.role {
                    Role::Low => low,
                    Role::Medium => medium * WOLF_DEN_SHARE,
                    _ => continue,
                };
                assert!(k.points <= most + 0.51, "floor {depth}: {} of {}", k.name, k.points);
            }
        }
    }
}

// ---- Giants' Hall ----

#[test]
fn giants_halls_are_a_few_huge_rooms_with_wide_doors() {
    par_seeds(0..200, |seed| {
        let lay = generate(Theme::GiantsHall, &mut Rng::new(seed));
        assert!((giants_hall::ROOMS.0..=giants_hall::ROOMS.1).contains(&lay.rooms.len()), "seed {seed}");
        let sides = giants_hall::SIDES.0..=giants_hall::SIDES.1;
        assert!(lay.rooms.iter().all(|r| sides.contains(&r.w) && sides.contains(&r.h)), "seed {seed}");
        assert!(lay.doors.iter().all(|d| d.width == giants_hall::DOOR_WIDTH), "seed {seed}");
    });
}

/// Chig: one giant a room, never a group, the guardian included.
#[test]
fn giants_live_one_to_a_room() {
    par_seeds(0..40, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::GiantsHall));
        for depth in [8, 9, 12] {
            g.enter_floor(depth);
            let what = format!("seed {seed} floor {depth}");
            for r in 0..g.rooms.len() {
                assert!(g.actors.iter().filter(|a| a.mind.room == Some(r)).count() <= 1, "{what}: room {r}");
            }
            assert_eq!(g.actors.iter().filter(|a| a.role == Some(Role::Guardian)).count(), 1, "{what}");
            assert!(g.special.iter().all(|s| s.kind != SpecialKind::Nest), "{what}");
            // Each is worth a vault's guard, bar what no part costs.
            let budget = guard_budget(depth);
            for k in g.kinds.iter().filter(|k| matches!(k.role, Role::Low | Role::Medium)) {
                assert!(
                    k.points <= budget + 0.51 && k.points > budget * 0.8,
                    "{what}: {} of {} for {budget}",
                    k.name,
                    k.points
                );
                assert!(!mutate::is_smart(k), "{what}: {}", k.name);
            }
            g.actors.truncate(1);
            for _ in 0..30 {
                g.spawn_backfill();
            }
            let most = (0..g.rooms.len()).map(|r| g.actors.iter().filter(|a| a.mind.room == Some(r)).count()).max();
            assert_eq!(most, Some(1), "{what}: refill creatures too");
        }
    });
}

// ---- Dragon Hoard ----

#[test]
fn one_dragon_guards_three_pieces_of_gear() {
    par_seeds(0..60, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::DragonHoard));
        for depth in [5, 7, 15] {
            g.enter_floor(depth);
            let what = format!("seed {seed} floor {depth}");
            let guardians: Vec<_> = g.actors.iter().filter(|a| a.role == Some(Role::Guardian)).collect();
            assert_eq!(guardians.len(), 1, "{what}");
            assert!(
                guardians[0].species.unwrap().families().contains(&CreatureFamily::Dragon),
                "{what}: {}",
                guardians[0].name()
            );
            let room = g.rooms[g.stairs_room.unwrap()];
            let finds: Vec<(i32, i32)> = g
                .floor_gear
                .iter()
                .filter(|(p, x)| room.contains(*p) && !std::ptr::eq(x.def, &crate::items::ROCK))
                .map(|(p, _)| *p)
                .collect();
            // The floor's own gear may add a piece, and the guardian one it let
            // go of, a weapon worse than its bare claws.
            assert!((HOARD_GEAR..=HOARD_GEAR + 2).contains(&finds.len()), "{what}: {}", finds.len());
            let normal =
                g.floor_gear.iter().filter(|(_, x)| !std::ptr::eq(x.def, &crate::items::ROCK)).count() - HOARD_GEAR;
            assert!(normal >= g.rooms.len() / floors::GEAR_ROOM_SHARE, "{what}: the rest of the gear is as usual");
            assert!(finds.iter().filter(|p| g.in_view(**p)).count() >= HOARD_GEAR, "{what}: the stairs show the hoard");
        }
    });
}

/// Even where none of the floor's types is a dragon.
#[test]
fn the_hoard_never_lacks_its_dragon() {
    for seed in 0..60 {
        let kinds: Vec<Kind> = [Species::Rat, Species::Wolf].map(|s| Kind::plain(s, Role::Low)).to_vec();
        for depth in [3, 5, 30] {
            let guardian = floors::roll_guardian(Theme::DragonHoard, &kinds, depth, &mut Rng::new(seed));
            let GuardianPlan::Mutant(k) = guardian else { panic!("one dragon") };
            assert!(at_home(Theme::DragonHoard, k.species) && k.role == Role::Guardian, "{}", k.name);
        }
    }
}

// ---- Hunting Grounds ----

/// A floor whose packs are at peace with each other (all count as one
/// species), with the player walled in out of everyone's sight.
fn quiet_grounds(seed: u64, depth: u32) -> Game {
    let mut g = Game::new_themed(seed, Some(Theme::HuntingGrounds));
    g.enter_floor(depth);
    for a in g.actors.iter_mut().skip(1) {
        a.species = Some(Species::Velociraptor);
    }
    g.actors[0].pos = (0, 0);
    g.update_fov();
    g
}

fn positions(g: &Game, ids: &[u32]) -> Vec<(i32, i32)> {
    ids.iter().filter_map(|id| g.actor(*id)).map(|a| a.pos).collect()
}

#[test]
fn slow_packs_cross_the_floor_together() {
    let v = par_seeds(0..24, |seed| {
        let mut g = quiet_grounds(seed, if seed % 2 == 0 { 3 } else { 6 });
        let packs: Vec<Vec<u32>> = g.hunting_packs.iter().map(|p| p.members.clone()).collect();
        assert!(packs.len() >= 7, "seed {seed}: {} packs", packs.len());
        let mut rooms = vec![std::collections::BTreeSet::new(); packs.len()];
        let mut still = vec![0u64; packs.len()];
        let (mut longest, mut near, mut all) = (0, 0, 0);
        for _ in 0..200 {
            let before: Vec<_> = packs.iter().map(|p| positions(&g, p)).collect();
            g.player_act(Action::Wait);
            for (i, p) in packs.iter().enumerate() {
                let now = positions(&g, p);
                rooms[i].extend(now.iter().filter_map(|t| g.room_at(*t)));
                still[i] = if now == before[i] { still[i] + 1 } else { 0 };
                longest = longest.max(still[i]);
                all += now.len();
                near += now.iter().filter(|a| now.iter().all(|b| distance(**a, *b) <= 10)).count();
            }
        }
        for (r, p) in rooms.iter().zip(&packs) {
            // A tier 3 mind has errands of its own.
            let cunning = p.iter().filter_map(|id| g.actor(*id)).any(|a| a.body.intelligence_tier() >= 3);
            assert!(cunning || r.len() >= 4, "seed {seed}: a pack saw only rooms {r:?}");
        }
        (longest, near, all)
    });
    // Packs at peace can jam where several meet, on some floors for long;
    // in play they fight instead. So it is the usual floor that counts, not
    // the worst, which any change to creatures moves.
    let jammed = v.iter().filter(|x| x.0 > 3 * PACK_PATIENCE).count();
    let (near, all) = (v.iter().map(|x| x.1).sum::<usize>(), v.iter().map(|x| x.2).sum::<usize>());
    println!("floors where a whole pack stood still for over {} turns: {jammed} of {}; within 10 tiles of all its mates: {:.1}%", 3 * PACK_PATIENCE, v.len(), 100.0 * near as f64 / all as f64);
    assert!(jammed * 3 <= v.len(), "packs are stuck on {jammed} of {} floors", v.len());
    assert!(near * 10 > all * 8, "packs keep together: {near} of {all}");
}

#[test]
fn a_pack_leaves_behind_who_cannot_follow() {
    let mut tried = 0;
    for seed in 0..20 {
        let mut g = quiet_grounds(seed, 6);
        let Some(pack) = g.hunting_packs.iter().map(|p| p.members.clone()).find(|m| m.len() >= 3) else { continue };
        tried += 1;
        let stuck = pack[0];
        let at = g.actor(stuck).unwrap().pos;
        g.actors.retain(|a| a.id == PLAYER_ID || pack.contains(&a.id) && (a.id == stuck || distance(a.pos, at) > 1));
        for (dx, dy) in DIRECTIONS {
            g.map.set(at.0 + dx, at.1 + dy, Tile::Wall);
        }
        let mut off = 0;
        for _ in 0..120 {
            g.player_act(Action::Wait);
            off = off.max(positions(&g, &pack).iter().map(|p| distance(*p, at)).max().unwrap_or(0));
        }
        assert_eq!(g.actor(stuck).unwrap().pos, at);
        let with = |id: u32| g.hunting_packs.iter().find(|p| p.members.contains(&id)).map(|p| p.members.len());
        assert_eq!(with(stuck), Some(1), "seed {seed}");
        assert!(off > 15, "seed {seed}: they went on, {off} tiles off");
    }
    assert!(tried >= 5, "{tried}");
}

/// Nothing walks in on the player for the first 20 turns; then they may.
#[test]
fn slow_the_arrival_room_is_spared_for_a_while() {
    let later = par_seeds(0..60, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::HuntingGrounds));
        g.enter_floor(3);
        let mut inside = false;
        for turn in 1..=150 {
            toughen(&mut g);
            g.player_act(Action::Wait);
            let within = g.actors.iter().skip(1).any(|a| g.room_at(a.pos) == g.arrival_room);
            assert!(!within || turn > ARRIVAL_SPARED_TURNS, "seed {seed} turn {turn}");
            inside |= within;
        }
        inside as usize
    });
    let later: usize = later.into_iter().sum();
    println!("something came in on {later} of 60 floors within 150 turns");
    assert!(later > 20, "{later} of 60");
}

/// The guardian keeps to the stairs, and the packs don't kill it for you.
#[test]
fn slow_packs_leave_the_guardian_at_the_stairs() {
    par_seeds(0..30, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::HuntingGrounds));
        g.enter_floor(4);
        let seals = g.seals();
        for _ in 0..150 {
            toughen(&mut g);
            g.actors[0].pos = (0, 0);
            g.player_act(Action::Wait);
        }
        assert_eq!(g.seals(), seals, "seed {seed}");
        let room = g.rooms[g.stairs_room.unwrap()];
        for a in g.actors.iter().filter(|a| a.role == Some(Role::Guardian) && a.body.intelligence_tier() < 3) {
            assert!(room.distance_to(a.pos) <= 4, "seed {seed}: {} left", a.name());
        }
    });
}

/// A pack on the move goes on the same after loading.
#[test]
fn packs_on_the_move_are_saved() {
    for seed in 0..4 {
        let mut g = Game::new_themed(seed, Some(Theme::HuntingGrounds));
        g.enter_floor(3);
        for _ in 0..15 {
            toughen(&mut g);
            g.player_act(Action::Wait);
        }
        assert!(g.hunting_packs.iter().any(|p| p.goal.is_some()));
        let mut back = crate::save::decode(&crate::save::encode(&g).unwrap()).unwrap();
        for _ in 0..60 {
            for x in [&mut g, &mut back] {
                toughen(x);
                x.player_act(Action::Wait);
            }
            let at = |g: &Game| g.actors.iter().map(|a| (a.id, a.pos)).collect::<Vec<_>>();
            assert_eq!(at(&g), at(&back), "seed {seed}");
        }
        assert_eq!(g.log, back.log);
    }
}

// ---- Reports ----

/// How often a main type isn't of the subtype, by floor.
#[test]
#[ignore]
fn count_fallbacks() {
    for theme in FLOORS {
        let Home::Kin(kin, _) = theme.home() else { panic!() };
        for depth in [3, 4, 5, 6, 8, 10, 12, 15, 20] {
            if depth < theme.first_floor() {
                continue;
            }
            let v: Vec<[usize; 3]> = par_seeds(0..300, |seed| {
                let kinds = floors::roll_kinds(theme, depth, &mut Rng::new(seed * 977 + depth as u64));
                let out = |role| kinds[..MAIN_KINDS].iter().filter(|k| k.role == role && !kin.has(k.species)).count();
                [out(Role::Low), out(Role::Medium), out(Role::Loner)]
            });
            let sum = |i: usize| v.iter().map(|x| x[i]).sum::<usize>() as f64;
            println!(
                "{} floor {depth}: fallback low {:.0}%, medium {:.0}%, loner {:.0}%",
                theme.name(),
                sum(0) / 9.0,
                sum(1) / 6.0,
                sum(2) / 3.0
            );
        }
    }
}

/// How many creatures there are, and are left after a while with the player
/// out of the way (hidden in the arrival room behind toughened skin).
#[test]
#[ignore]
fn count_survivors() {
    for theme in [Theme::Halls, Theme::Overgrown, Theme::HuntingGrounds, Theme::WolfDen] {
        let v: Vec<Vec<usize>> = par_seeds(0..24, |seed| {
            let mut g = Game::new_themed(seed, Some(theme));
            g.enter_floor(3);
            let b = body::human(g.ids());
            g.set_player_body(b);
            let mut out = vec![g.actors.len() - 1];
            for t in 1..=300 {
                toughen(&mut g);
                g.player_act(Action::Wait);
                if t % 50 == 0 {
                    out.push(g.actors.iter().filter(|a| a.id != PLAYER_ID && a.role != Some(Role::Backfill)).count());
                }
            }
            assert_eq!(g.state, RunState::Playing);
            out
        });
        let mean: Vec<String> =
            (0..7).map(|i| format!("{:.1}", v.iter().map(|x| x[i]).sum::<usize>() as f64 / 24.0)).collect();
        println!("{}: {}", theme.name(), mean.join(" "));
    }
}

/// A careful player walks to the stairs of floor 3 or 5, fighting what comes
/// (`toughen`ed, so that the walk goes on): the damage taken on the way, and
/// how many are after them at once. `real`: how many untouched players die.
#[test]
#[ignore]
fn walk_to_the_stairs() {
    for depth in [3, 5] {
        let only = std::env::var("SIM_THEMES").unwrap_or("Halls,Wilds,Hunting Grounds,Wolf Den".to_string());
        for theme in only.split(',').filter_map(Theme::parse) {
            let v: Vec<[f64; 5]> = par_seeds(0..100, |seed| {
                let mut g = Game::new_themed(seed, Some(theme));
                g.enter_floor(depth);
                let b = body::human(g.ids());
                g.set_player_body(b);
                let hp = |g: &Game| g.player().body.parts.iter().map(|p| p.hp).sum::<i32>();
                let (mut most, mut sum, mut turns, mut hurt, mut first) = (0, 0, 0, 0, 0);
                while g.player().pos != g.stairs.unwrap() && turns < 300 {
                    toughen(&mut g);
                    let me = g.player().pos;
                    let near = g
                        .visible_enemies()
                        .into_iter()
                        .filter_map(|id| g.actor(id))
                        .map(|a| a.pos)
                        .find(|p| crate::map::distance(me, *p) == 1);
                    let step = near.or_else(|| g.path(me, g.stairs.unwrap()).and_then(|p| p.first().copied()));
                    let go = step.map_or(Action::Wait, |s| Action::Move(s.0 - me.0, s.1 - me.1));
                    let before = hp(&g);
                    if !g.player_act(go) {
                        g.player_act(Action::Wait);
                    }
                    hurt += (before - hp(&g)).max(0);
                    turns += 1;
                    if hurt < 40 {
                        first = turns;
                    }
                    let after = g.actors.iter().skip(1).filter(|a| a.mind.target == Some(PLAYER_ID)).count();
                    most = most.max(after);
                    sum += after;
                }
                [most as f64, sum as f64, turns as f64, hurt as f64, first as f64]
            });
            let mean = |i: usize| v.iter().map(|x| x[i]).sum::<f64>() / v.len() as f64;
            println!("{} floor {depth}: at most {:.1} at once, {:.1} on average; {:.0} turns, {:.0} damage, the first 40 after {:.0} turns", theme.name(), mean(0), mean(1) / mean(2), mean(2), mean(3), mean(4));
        }
    }
}
