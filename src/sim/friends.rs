//! What choir and mending are worth in company. The tier bands are one on
//! one, where a choir is silent and a mender has only itself to mend, so
//! this plays three of a kind against one human, with the singing or
//! mending parts and with them cut off beforehand.

use super::*;
use crate::body::ExtraEffect;
use crate::game::Temperament;

const SIZE: usize = 3;
const FRIEND_SEEDS: u64 = 300;

/// The rule among friends that a species' body carries, if any.
fn friendly_rule(species: Species) -> Option<ExtraEffect> {
    plain_body(species).active_extras().find(|e| matches!(e, ExtraEffect::Choir | ExtraEffect::Mending))
}

/// Three of `species` in the hall round a human whose parts are all fully
/// accepted; `rule` names the parts to cut off first.
fn trio(seed: u64, species: Species, without: Option<ExtraEffect>) -> (Outcome, usize) {
    let mut game = floor_arena(seed, Theme::default(), 1);
    game.map = hall();
    game.rooms = vec![HALL_ROOM];
    let mut human = body::human(game.ids());
    for p in human.parts.iter_mut() {
        p.acceptance = 1.0;
        p.hp = p.max_hp();
    }
    game.set_player_body(human);
    game.actors[0].pos = (HALL_ROOM.x, HALL_ROW);
    let mut ids = Vec::new();
    for y in -1..=1 {
        let id = game.add_test_enemy(species, (HALL_ROOM.x + 3, HALL_ROW + y));
        let a = game.actors.iter_mut().find(|a| a.id == id).expect("just added");
        a.mind.fixed = Some(Temperament::Aggressive);
        let cut: Vec<PartId> =
            a.body.parts.iter().filter(|p| without.is_some_and(|e| p.def.extra.contains(&e))).map(|p| p.id).collect();
        for part in cut {
            a.body.sever(part);
        }
        ids.push(id);
    }
    assert_eq!(ids.len(), SIZE);
    game.update_fov();
    fight_group(game, &ids, false)
}

/// Win % of the human, mean number of the trio it kills and mean turns.
fn row(species: Species, without: Option<ExtraEffect>) -> (f64, f64, f64) {
    let runs = crate::test_util::par_seeds(0..FRIEND_SEEDS, |seed| trio(seed, species, without));
    let n = runs.len() as f64;
    let wins = runs.iter().filter(|r| r.0.result == Result::Win).count() as f64;
    let killed: usize = runs.iter().map(|r| SIZE - r.1).sum();
    let turns: u32 = runs.iter().map(|r| r.0.turns).sum();
    (100.0 * wins / n, killed as f64 / n, turns as f64 / n)
}

/// `cargo test --release sim_friends -- --ignored --nocapture`
#[test]
#[ignore]
fn sim_friends() {
    println!("\n| species | tier | rule | win % | without | killed | without | turns | without |");
    println!("|---|---|---|---|---|---|---|---|---|");
    for s in Species::ALL {
        let Some(rule) = friendly_rule(s) else { continue };
        let (with, without) = (row(s, None), row(s, Some(rule)));
        println!(
            "| {} | {} | {rule:?} | {:.0} | {:.0} | {:.2} | {:.2} | {:.0} | {:.0} |",
            s.name(),
            s.tier(),
            with.0,
            without.0,
            with.1,
            without.1,
            with.2,
            without.2
        );
    }
}
