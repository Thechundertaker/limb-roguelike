//! Second independent review of slot ownership / slot menu / evolve cost.
#![allow(unused_imports, dead_code)]

use std::collections::HashMap;

use crate::body::{
    self, random_start, Body, Category, IdGen, Part, PartDef, PartId, SlotOrigin, Step, ALL_PARTS, BUYABLE_SLOTS,
};
use crate::rng::Rng;

fn layout_ok(b: &Body, what: &str) -> Result<(), String> {
    let Some(mem) = &b.memory else { return Ok(()) };
    let pos = b.positions();
    for p in &b.parts {
        let Some(at) = pos.get(&p.id) else { continue };
        let empty = Vec::new();
        let rem = mem.get(at).unwrap_or(&empty);
        let mut steps: Vec<Step> = (0..p.slots.len()).map(|i| p.slot_step(i)).collect();
        let n = steps.len();
        steps.sort_by_key(|s| format!("{s:?}"));
        steps.dedup();
        if steps.len() != n {
            return Err(format!("{what}: {} has duplicate steps", p.name()));
        }
        let mut bought = 0;
        for i in 0..p.slots.len() {
            if p.slot_origins[i] == SlotOrigin::Layout {
                match rem.iter().find(|r| r.step == p.slot_step(i)) {
                    None => {
                        return Err(format!("{what}: {} layout slot {:?} not remembered", p.name(), p.slot_step(i)))
                    }
                    Some(r) if r.kind != p.slot_kinds[i] => {
                        return Err(format!(
                            "{what}: {} slot {:?} is {:?}, remembered {:?}",
                            p.name(),
                            p.slot_step(i),
                            p.slot_kinds[i],
                            r.kind
                        ))
                    }
                    Some(r) => bought += r.bought as u32,
                }
            }
        }
        for r in rem {
            if !(0..p.slots.len()).any(|i| p.slot_step(i) == r.step && p.slot_origins[i] == SlotOrigin::Layout) {
                return Err(format!("{what}: {} lacks remembered {:?}", p.name(), r));
            }
        }
        if bought != p.bought_slots {
            return Err(format!(
                "{what}: {} bought_slots {} but {} remembered bought",
                p.name(),
                p.bought_slots,
                bought
            ));
        }
        if p.slot_origins.iter().filter(|o| **o == SlotOrigin::Own).count() != p.def.travelling_slots().len() {
            return Err(format!("{what}: {} own slots", p.name()));
        }
    }
    Ok(())
}

fn fuzz(seed: u64) -> Result<(), String> {
    let mut ids = IdGen::default();
    let mut rng = Rng::new(seed);
    let mut b = random_start(&mut ids, &mut rng);
    b.remember_slots();
    let mut log = Vec::new();
    for step in 0..300 {
        let parts: Vec<PartId> = b.parts.iter().map(|p| p.id).collect();
        let id = parts[rng.index(parts.len())];
        let p = b.part(id).unwrap().clone();
        let op = rng.range(0, 6);
        match op {
            0 => {
                let k = BUYABLE_SLOTS[rng.range(0, 3) as usize];
                let _ = b.grow_slot(id, k);
                log.push(format!("grow {} {:?}", p.name(), k));
            }
            1 => {
                let opts = p.def.upgrade_options();
                if !opts.is_empty() {
                    let to = opts[rng.index(opts.len())];
                    let _ = b.upgrade(id, to);
                    log.push(format!("upgrade {} -> {}", p.name(), to.name));
                }
            }
            2 => {
                let cands: Vec<&&PartDef> = ALL_PARTS.iter().filter(|d| d.category == p.category()).collect();
                let d = cands[rng.index(cands.len())];
                let _ = b.swap(id, Part::grown(ids.next(), d));
                log.push(format!("swap {} -> {}", p.name(), d.name));
            }
            3 => {
                if let Some(i) = (0..p.slots.len()).find(|&i| p.slots[i].is_none()) {
                    let k = p.slot_kinds[i];
                    let cands: Vec<&&PartDef> = ALL_PARTS.iter().filter(|d| d.category == k).collect();
                    let d = cands[rng.index(cands.len())];
                    let _ = b.attach(id, i, Part::grown(ids.next(), d));
                    log.push(format!("attach {} on {}", d.name, p.name()));
                }
            }
            4 => {
                if p.category() != Category::Head
                    && !b.branch(id).iter().any(|c| b.part(*c).unwrap().category() == Category::Head)
                {
                    b.sever(id);
                    log.push(format!("sever {}", p.name()));
                }
            }
            _ => {
                b.record_event(id);
            }
        }
        layout_ok(&b, &format!("seed {seed} step {step} op {op}"))
            .map_err(|e| format!("{e}\n{}", log.iter().rev().take(6).rev().cloned().collect::<Vec<_>>().join("\n")))?;
    }
    Ok(())
}

/// Passing invariant fuzz (graft, swap, evolve, buy, sever, acceptance on
/// random starts): every part's layout slots match what is remembered for
/// its position, and `bought_slots` matches the remembered bought flags.
#[test]
fn slow_fuzz_layout_matches_memory_and_bought_count() {
    let mut errs = Vec::new();
    for seed in 0..200 {
        if let Err(e) = fuzz(seed) {
            errs.push(e);
        }
    }
    for e in errs.iter().take(5) {
        println!("{e}\n---");
    }
    assert!(errs.is_empty(), "{} failing seeds", errs.len());
}

use crate::creatures::serpents_d2::{HYDRA_HEAD, REGROWTH_STUMPS};
use crate::game::{Action, Cut, Game, PLAYER_ID};

fn remembered_count(b: &Body) -> usize {
    b.memory.as_ref().map_or(0, |m| m.values().map(|v| v.len()).sum())
}

/// Review find (fixed): heads regrown on the player by grafted regrowth stumps
/// (`regrowing_heads::tick_regrowing_heads`) are `Part::new` (full template) and go on with
/// `Body::add`. Under the new origins the head's template structural slot
/// and any head slot `add` grows on the torso are `Layout`, so the next
/// sync remembers them as the player's layout for good. The handoff: the
/// player's layout is the start's slots plus bought ones, and a part
/// arriving brings only its own slots (`travelling_slots`). Before this
/// branch they were Natural / Built and never remembered.
#[test]
fn regrown_heads_on_the_player_bring_only_their_own_slots() {
    let mut g = Game::arena(1);
    let mut b = body::human(g.ids());
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let stumps = Part::grown(g.ids().next(), &REGROWTH_STUMPS);
    b.add(stumps, Some(torso));
    let hydra = Part::grown(g.ids().next(), &HYDRA_HEAD);
    let hydra = b.add(hydra, Some(torso));
    b.remember_slots();
    g.set_player_body(b);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    let start = remembered_count(&g.player().body);
    g.test_cut(PLAYER_ID, hydra, "test", Cut::Sever);
    for _ in 0..8 {
        g.player_act(Action::Wait);
    }
    let regrown: Vec<&Part> = g.player().body.parts.iter().filter(|p| std::ptr::eq(p.def, &HYDRA_HEAD)).collect();
    assert_eq!(regrown.len(), 2, "{:?}", g.log);
    for h in &regrown {
        assert_eq!(
            h.slot_kinds,
            HYDRA_HEAD.travelling_slots(),
            "a regrown head brings only its own slots: {:?}",
            h.slot_origins
        );
    }
    // The heads' own template slots are never remembered. The torso grew
    // one head slot for the second head (the first refilled the severed
    // hydra's slot).
    // Chig 2026-12-15 22:38: that slot is NOT permanent any more. It
    // belongs to the regrown head (`SlotOrigin::Regrown`), goes when the
    // head comes off and never joins the layout. (This test used to
    // assert the old rule: the grown head slot joined the layout, so the
    // count was start + 2.)
    let t = g.player().body.part(torso).unwrap();
    assert_eq!(t.slot_origins.iter().filter(|o| **o == body::SlotOrigin::Regrown).count(), 1, "{:?}", t.slot_origins);
    g.mulch = 10_000;
    assert!(g.player_act(Action::GrowSlot { part: torso, kind: Category::Appendage }));
    assert_eq!(remembered_count(&g.player().body), start + 1, "only the bought slot joins the layout");
}

/// Review find (fixed): the "bought" mark now lives only in `Body::memory`, keyed by
/// position. When positions shift (the display head is lost and another
/// head becomes the start of every position), `sync_memory` records the
/// part's bought slots at its new position with `bought: false`. The slot
/// loses its "(bought)" label, and the next part grafted there gets the
/// remembered slot back without it counting for the slot price. Before
/// this branch the slot's own origin (`Bought`) carried that, so it
/// survived the move.
#[test]
fn a_bought_slot_stays_bought_when_the_display_head_changes() {
    let mut ids = IdGen::default();
    let mut b = body::human(&mut ids);
    b.remember_slots();
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let first_head = b.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    // A second head in a bought head slot, with a bought slot of its own.
    b.grow_slot(torso, Category::Head).unwrap();
    let slot = b.part(torso).unwrap().free_slot(Category::Head).unwrap();
    let second = ids.next();
    b.attach(torso, slot, Part::grown(second, &body::HUMAN_HEAD)).unwrap();
    b.grow_slot(second, Category::Appendage).unwrap();
    let bought = b.part(second).unwrap().slots.len() - 1;
    assert!(b.slot_bought(second, bought));
    assert_eq!(b.part(second).unwrap().bought_slots, 1);
    // The first head is destroyed: the second is now where positions start.
    b.destroy(first_head);
    b.grow_slot(torso, Category::Limb).unwrap(); // any sync
    assert!(b.slot_bought(second, bought), "the head's bought slot is no longer marked bought");
    // A new head grafted in its place gets the slot back, still bought.
    let third = ids.next();
    b.swap(second, Part::grown(third, &body::HUMAN_HEAD)).unwrap();
    let p = b.part(third).unwrap();
    assert_eq!(p.slot_kinds, vec![Category::Appendage]);
    assert_eq!(p.bought_slots, 1, "the remembered bought slot no longer counts for the price");
}
