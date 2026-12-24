//! Creature batch 4 (Chig): the first time in a run a floor holds a
//! living tier 3 mind, the player is told once (`game::t3_notice`).

use crate::game::{Action, Game, Species, PLAYER_ID, T3_NOTICE};
use crate::map::Tile;
use crate::test_util::spawn;

fn notices(g: &Game) -> usize {
    g.log.iter().filter(|l| l.as_str() == T3_NOTICE).count()
}

/// A new run whose first floor holds no tier 3 mind.
fn quiet_run() -> Game {
    (0..500u64).map(Game::new).find(|g| !g.floor_has_t3_mind()).expect("some seed has a floor 1 with no tier 3 mind")
}

/// A floor tile with nobody on it.
fn free_tile(g: &Game) -> (i32, i32) {
    for y in 0..g.map.height {
        for x in 0..g.map.width {
            if g.map.tile(x, y) == Tile::Floor && g.actors.iter().all(|a| a.pos != (x, y)) {
                return (x, y);
            }
        }
    }
    panic!("no free floor tile");
}

/// A dragon (natural tier 3) on the current floor. Returns its index.
fn dragon(g: &mut Game) -> usize {
    let pos = free_tile(g);
    let d = spawn(g, Species::Dragon, pos);
    assert_eq!(g.actors[d].body.intelligence_tier(), 3);
    d
}

#[test]
fn a_new_run_tells_the_player_only_when_floor_1_holds_a_tier_3_mind() {
    let mut seen = [false; 2];
    for seed in 0..40u64 {
        let g = Game::new(seed);
        let t3 = g.floor_has_t3_mind();
        seen[t3 as usize] = true;
        assert_eq!(g.rules.t3_noticed, t3, "seed {seed}");
        assert_eq!(notices(&g), t3 as usize, "seed {seed}: {:?}", g.log);
        if t3 {
            assert_eq!(g.log.last().map(String::as_str), Some(T3_NOTICE), "seed {seed}: the notice is the newest line");
        }
    }
    assert!(seen[0], "some seed has no tier 3 mind on floor 1");
}

#[test]
fn no_tier_3_mind_no_notice() {
    let mut g = quiet_run();
    g.check_t3_notice();
    assert!(!g.rules.t3_noticed);
    assert_eq!(notices(&g), 0);
}

#[test]
fn a_tier_3_mind_is_noticed_once_and_never_again() {
    let mut g = quiet_run();
    dragon(&mut g);
    g.check_t3_notice();
    assert!(g.rules.t3_noticed);
    assert_eq!(notices(&g), 1);
    g.check_t3_notice();
    dragon(&mut g);
    g.check_t3_notice();
    assert_eq!(notices(&g), 1, "only once per run");
    // Not again on the next floor either.
    g.actors.retain(|a| a.is_player());
    let stairs = g.stairs.expect("stairs");
    g.actors[0].pos = stairs;
    g.update_fov();
    assert!(g.player_act(Action::Descend));
    assert_eq!(g.depth, 2);
    assert_eq!(notices(&g), 1, "only once per run");
}

#[test]
fn taking_the_stairs_to_a_floor_with_a_tier_3_mind_tells_the_player() {
    // The first runs in seed order whose floor 3 holds a tier 3 mind (the
    // floors above never do).
    let mut checked = 0;
    for seed in 0..200u64 {
        let mut g = Game::new(seed);
        g.enter_floor(2);
        assert!(!g.floor_has_t3_mind() && notices(&g) == 0, "seed {seed}");
        g.actors.retain(|a| a.is_player());
        let stairs = g.stairs.expect("stairs");
        g.actors[0].pos = stairs;
        g.update_fov();
        assert!(g.player_act(Action::Descend));
        assert_eq!(g.rules.t3_noticed, g.floor_has_t3_mind(), "seed {seed}");
        assert_eq!(notices(&g), g.floor_has_t3_mind() as usize, "seed {seed}");
        if g.floor_has_t3_mind() {
            // It comes last of what is told on arriving; a special room in
            // view and what creatures then do may follow.
            let at = |line: &str| {
                g.log.iter().rposition(|l| l.contains(line)).unwrap_or_else(|| panic!("seed {seed}: no {line:?}"))
            };
            assert!(at(T3_NOTICE) > at(g.theme.arrival()), "seed {seed}");
            checked += 1;
            if checked >= 3 {
                return;
            }
        }
    }
    assert!(checked > 0, "some seed has a tier 3 mind on floor 3");
}

#[test]
fn the_players_allies_and_the_dead_do_not_count() {
    let mut g = quiet_run();
    let d = dragon(&mut g);
    g.actors[d].rules.t3.stitched_by = Some(PLAYER_ID);
    assert!(g.actors[d].allied());
    g.check_t3_notice();
    assert_eq!(notices(&g), 0, "an ally is no threat");
    g.actors[d].rules.t3.stitched_by = None;
    for p in g.actors[d].body.parts.iter_mut() {
        p.hp = 0;
    }
    if !g.actors[d].body.is_alive() {
        g.check_t3_notice();
        assert_eq!(notices(&g), 0, "a dead creature is no threat");
    }
}

#[test]
fn a_new_run_starts_without_the_notice() {
    let mut g = quiet_run();
    dragon(&mut g);
    g.check_t3_notice();
    assert!(g.rules.t3_noticed);
    let again = Game::new(g.seed);
    assert!(!again.rules.t3_noticed, "a new run is told again");
}

#[test]
fn the_notice_names_no_creature() {
    let text = T3_NOTICE.to_lowercase();
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).collect();
    for s in Species::ALL {
        let name = s.name().to_lowercase();
        assert!(!words.contains(&name.as_str()) && !text.contains(&format!(" {name} ")), "{name}");
    }
}

/// A creature that grows a tier 3 head mid-floor thinks like one from its
/// next turn, and the player is told at the end of the turn.
#[test]
fn growing_into_tier_3_mid_floor_counts_at_once() {
    let mut g = quiet_run();
    let pos = free_tile(&g);
    let d = crate::test_util::spawn_as(&mut g, Species::Rat, pos, crate::game::Temperament::Skittish);
    g.actors[d].energy = -1_000_000;
    assert!(g.player_act(Action::Wait));
    assert_eq!(notices(&g), 0);
    let id = g.actors.last().unwrap().id;
    let d = g.actors.iter().position(|a| a.id == id).unwrap();
    let dragon = Species::Dragon.body(g.ids());
    g.actors[d].body = dragon;
    assert_eq!(g.temperament_of(&g.actors[d]), crate::game::Temperament::Aggressive);
    assert!(g.player_act(Action::Wait));
    assert_eq!(notices(&g), 1);
}
