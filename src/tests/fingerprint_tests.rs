//! Behaviour fingerprint: scripted games on fixed seeds, hashed. A change
//! that is meant to keep behaviour the same must keep every hash. The
//! hashes are pinned in `src/tests/snapshots.txt` (`[fingerprint.floors]`,
//! `[fingerprint.arena]`). When a change is meant to alter play, re-pin
//! them with `UPDATE_SNAPSHOTS=1 cargo test --release fingerprint` and
//! say in the PR why they moved.

use crate::game::{Action, Game, RunState, Species};
use crate::rng::Rng;
use crate::test_util::par_seeds;
use crate::tests::snapshot::snapshot;

/// The hash of every byte of every game in turn (FNV-1a). The games are
/// played side by side and each hands back its bytes, which are folded
/// in here in the games' order, so the hash is the one a single thread
/// playing them one after another gives.
fn hash(games: Vec<Vec<u8>>) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for b in games.iter().flatten() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

fn mix(h: &mut Vec<u8>, bytes: &[u8]) {
    h.extend_from_slice(bytes);
}

/// Add what happened since `seen` log lines to the game's bytes.
fn absorb(h: &mut Vec<u8>, g: &Game, seen: &mut usize) {
    for line in &g.log[(*seen).min(g.log.len())..] {
        mix(h, line.as_bytes());
    }
    *seen = g.log.len();
    for a in &g.actors {
        let hp: i32 = a.body.parts.iter().map(|p| p.hp).sum();
        mix(h, &a.id.to_le_bytes());
        mix(h, &a.pos.0.to_le_bytes());
        mix(h, &a.pos.1.to_le_bytes());
        mix(h, &hp.to_le_bytes());
        mix(h, &(a.body.parts.len() as u32).to_le_bytes());
    }
    mix(h, &g.mulch.to_le_bytes());
    mix(h, &g.score.to_bits().to_le_bytes());
    mix(h, &g.depth.to_le_bytes());
    mix(h, &(g.floor.len() as u32).to_le_bytes());
}

/// Random walks through generated floors: moves, bumps, waits, pick-ups
/// and stairs, until death or the turn cap.
fn floors_hash() -> u64 {
    hash(par_seeds(0..120, |seed| {
        let mut h = Vec::new();
        let mut g = Game::new(seed);
        let mut script = Rng::new(seed ^ 0xF1F1);
        let mut seen = 0;
        for _ in 0..250 {
            if g.state != RunState::Playing {
                break;
            }
            let action = match script.range(0, 11) {
                0 => Action::Wait,
                1 => Action::PickUp,
                2 => Action::Descend,
                _ => Action::Move(script.range(-1, 1), script.range(-1, 1)),
            };
            g.player_act(action);
            absorb(&mut h, &g, &mut seen);
        }
        h
    }))
}

/// One arena fight against every species: walk at it and bump.
fn arena_hash() -> u64 {
    hash(par_seeds(0..Species::ALL.len() as u64, |i| {
        let mut h = Vec::new();
        let s = Species::ALL[i as usize];
        for seed in 0..3u64 {
            let mut g = Game::arena(seed * 1000 + i);
            let p = g.player().pos;
            g.place_only_enemy(s, (p.0 + 4, p.1));
            let mut seen = 0;
            for _ in 0..150 {
                if g.state != RunState::Playing {
                    break;
                }
                let me = g.player().pos;
                let action = match g.actors.get(1) {
                    Some(e) => Action::Move((e.pos.0 - me.0).signum(), (e.pos.1 - me.1).signum()),
                    None => Action::Wait,
                };
                g.player_act(action);
                absorb(&mut h, &g, &mut seen);
            }
        }
        h
    }))
}

#[test]
fn slow_fingerprint_floors() {
    let h = floors_hash();
    println!("FLOORS = {h:#018X}");
    // Play on generated floors.
    snapshot("fingerprint.floors", &format!("{h:#018X}"));
}

#[test]
fn slow_fingerprint_arena() {
    let h = arena_hash();
    println!("ARENA = {h:#018X}");
    // Arena fights against every species.
    snapshot("fingerprint.arena", &format!("{h:#018X}"));
}
