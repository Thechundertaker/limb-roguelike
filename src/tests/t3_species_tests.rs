//! Tests for the tier 3 batch's species rules (handoff/tier3-creatures-
//! behaviours-handoff.md, part A and item 12): lich stitching, dullahan
//! head-taking, rakshasa disguise, the ogre's tier drop, and natural tier
//! 3 species only as the loner.

use crate::body::{Category, PartId, RAT_HEAD, RAT_LEG, RAT_TORSO};
use crate::game::{Action, Cut, Game, Species, Temperament};
use crate::mutate::{self, make_kind, Kind, Role};
use crate::rng::Rng;
use crate::test_util::{bare_arena, logged, loose};

/// A tile in the small west room: nothing in the big room can see it.
const HIDDEN: (i32, i32) = (2, 2);
/// The far east end of the big room's open rows: in sight, but more than
/// 3 tiles from everything the tests put down.
const FAR: (i32, i32) = (34, 6);

/// A human player at `me`, nothing else: no enemies, no loose parts, no
/// gear.
fn arena(me: (i32, i32)) -> Game {
    bare_arena(1, me)
}

/// `test_util::spawn`, returning the new creature's id.
fn spawn(g: &mut Game, species: Species, pos: (i32, i32)) -> u32 {
    let i = crate::test_util::spawn(g, species, pos);
    g.actors[i].id
}

/// A rat's head, torso and two legs lying from `at` eastward.
fn rat_parts(g: &mut Game, at: (i32, i32)) {
    loose(g, &RAT_HEAD, at);
    loose(g, &RAT_TORSO, (at.0 + 1, at.1));
    loose(g, &RAT_LEG, (at.0 + 2, at.1));
    loose(g, &RAT_LEG, (at.0 + 2, at.1));
}

fn horrors(g: &Game, lich: u32) -> Vec<u32> {
    g.actors.iter().filter(|a| a.rules.t3.stitched_by == Some(lich)).map(|a| a.id).collect()
}

// ---- Lich ----

#[test]
fn a_lich_walks_to_loose_parts_and_stitches_a_horror_from_them() {
    let mut g = arena(FAR);
    let lich = spawn(&mut g, Species::Lich, (20, 7));
    rat_parts(&mut g, (26, 7));
    for _ in 0..10 {
        g.test_mind_act(lich);
        if !horrors(&g, lich).is_empty() {
            break;
        }
    }
    let made = horrors(&g, lich);
    assert_eq!(made.len(), 1, "{:?}", g.log);
    assert!(logged(&g, "The lich stitches a stitched horror together."));
    let h = g.actor(made[0]).unwrap();
    assert_eq!(h.name(), "stitched horror");
    assert_eq!(h.species, None);
    assert_eq!(h.glyph(), 'h');
    // Built from the real parts: the rat's head, torso and both legs.
    let names: Vec<&str> = h.body.parts.iter().map(|p| p.name()).collect();
    assert_eq!(names.iter().filter(|n| **n == "rat leg").count(), 2, "{names:?}");
    assert!(names.contains(&"rat head") && names.contains(&"rat torso"));
    assert_eq!(h.body.parts[0].category(), Category::Head);
    assert!(g.floor.is_empty(), "the parts were used up");
    assert_eq!(g.temperament_of(h), Temperament::Aggressive);
    assert_eq!(g.tier_of(h), 1);
    // The hover tells who made it.
    assert_eq!(g.tier3_hover_lines(h), vec!["stitched by the lich".to_string()]);
    // A horror killed by the player scores like any creature.
    assert!(h.points > 0.0);
    // Stitching takes 5 turns.
    let l = g.actor(lich).unwrap();
    assert_eq!(l.mind.extra_cost, 4 * crate::game::TURN);
}

#[test]
fn stitching_needs_a_head_and_a_torso_near_one_spot() {
    let mut g = arena(HIDDEN);
    let lich = spawn(&mut g, Species::Lich, (14, 7));
    loose(&mut g, &RAT_HEAD, (20, 7));
    loose(&mut g, &RAT_TORSO, (30, 7));
    for _ in 0..20 {
        g.test_mind_act(lich);
    }
    assert!(horrors(&g, lich).is_empty());
}

#[test]
fn a_lich_keeps_at_most_two_horrors() {
    let mut g = arena(FAR);
    let lich = spawn(&mut g, Species::Lich, (20, 7));
    for x in [14, 20, 26] {
        rat_parts(&mut g, (x, 7));
    }
    for _ in 0..60 {
        g.test_mind_act(lich);
    }
    assert_eq!(horrors(&g, lich).len(), 2, "{:#?}", g.log);
    // One rat's parts are left.
    assert_eq!(g.floor.iter().filter(|(_, p)| p.category() == Category::Head).count(), 1);
    // A horror dies: the lich stitches another.
    let dead = horrors(&g, lich)[0];
    g.test_kill(dead, "you");
    // (It may have wandered off: bring it back in sight of the last rat.)
    let at = (28, 7);
    g.actors.retain(|a| a.pos != at || a.id == lich);
    g.actors.iter_mut().find(|a| a.id == lich).unwrap().pos = at;
    for _ in 0..60 {
        g.test_mind_act(lich);
    }
    assert_eq!(horrors(&g, lich).len(), 2);
}

#[test]
fn a_horror_and_its_lich_never_fight_each_other() {
    let mut g = arena(HIDDEN);
    let lich = spawn(&mut g, Species::Lich, (20, 7));
    rat_parts(&mut g, (22, 7));
    for _ in 0..10 {
        g.test_mind_act(lich);
    }
    let h = horrors(&g, lich)[0];
    let (lich_a, h_a) = (g.actor(lich).unwrap(), g.actor(h).unwrap());
    assert!(crate::game::tier3_allied(lich_a, h_a));
    let lich_hp: i32 = lich_a.body.parts.iter().map(|p| p.hp).sum();
    // A wolf nearby: both go for it, never for each other.
    let wolf = spawn(&mut g, Species::Wolf, (30, 7));
    for _ in 0..10 {
        g.test_mind_act(h);
        g.test_mind_act(lich);
        let (l, hh) = (g.actor(lich).unwrap(), g.actor(h));
        assert_ne!(l.mind.target, Some(h));
        if let Some(hh) = hh {
            assert_ne!(hh.mind.target, Some(lich));
        }
    }
    let after: i32 = g.actor(lich).unwrap().body.parts.iter().map(|p| p.hp).sum();
    assert!(after >= lich_hp - 100, "sanity");
    assert!(g.actor(h).is_none_or(|a| a.mind.target == Some(wolf) || g.actor(wolf).is_none()));
}

// ---- Dullahan ----

#[test]
fn a_dullahan_grafts_a_loose_head_onto_its_neck() {
    let mut g = arena(FAR);
    let d = spawn(&mut g, Species::Dullahan, (22, 7));
    assert_eq!(g.actor(d).unwrap().body.intelligence(), 12.0);
    // It walks to a head it can see, then grafts it.
    loose(&mut g, &RAT_HEAD, (26, 7));
    for _ in 0..8 {
        g.test_mind_act(d);
    }
    assert!(logged(&g, "The dullahan grafts the rat head onto its neck."), "{:?}", g.log);
    let a = g.actor(d).unwrap();
    assert_eq!(a.body.intelligence(), 13.0);
    let torso = a.body.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
    assert!(torso.free_slot(Category::Head).is_none(), "its neck is full");
    assert!(g.floor.is_empty());
}

#[test]
fn a_dullahan_dies_only_when_its_last_head_goes() {
    let mut g = arena(HIDDEN);
    let d = spawn(&mut g, Species::Dullahan, (20, 7));
    loose(&mut g, &RAT_HEAD, (20, 7));
    g.test_mind_act(d);
    // Its own head goes: it lives on with the rat head on its neck.
    let own = g.actor(d).unwrap().body.parts.iter().find(|p| p.name() == "dullahan head").unwrap().id;
    g.test_cut(d, own, "you", Cut::Destroy);
    let a = g.actor(d).expect("still alive on the rat head");
    assert_eq!(a.body.intelligence(), 1.0);
    let rat: PartId = a.body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    g.test_cut(d, rat, "you", Cut::Destroy);
    assert!(g.actor(d).is_none());
}

#[test]
fn hits_on_the_hand_holding_a_dullahans_head_can_land_on_the_head() {
    let mut g = arena(HIDDEN);
    let d = spawn(&mut g, Species::Dullahan, (20, 7));
    let idx = g.actors.iter().position(|a| a.id == d).unwrap();
    let hand = g.actors[idx].body.parts.iter().find(|p| p.name() == "dullahan head-holding hand").unwrap().id;
    let head = g.actors[idx].body.parts[0].id;
    let hits: Vec<PartId> = (0..200).map(|_| g.hit_held_head(idx, hand)).collect();
    assert!(hits.contains(&head) && hits.contains(&hand));
    // Other parts are left alone.
    let torso = g.actors[idx].body.parts[1].id;
    assert_eq!(g.hit_held_head(idx, torso), torso);
}

// ---- Rakshasa ----

#[test]
fn a_rakshasa_passes_for_the_weakest_species_until_it_is_next_to_you() {
    let mut g = arena((20, 7));
    g.kinds = vec![
        Kind::plain(Species::Wolf, Role::Low),
        Kind::plain(Species::Cat, Role::Low),
        Kind::plain(Species::Elephant, Role::Loner),
    ];
    let r = spawn(&mut g, Species::Rakshasa, (26, 7));
    let a = g.actor(r).unwrap();
    assert!(a.disguised());
    assert_eq!(a.name(), "cat");
    assert_eq!(a.glyph(), Species::Cat.glyph());
    assert_eq!(a.threat, 0.0, "green");
    // The giveaway: the fake body has one tiger leg; the speed is real.
    let shown = a.shown_body();
    assert!(shown.parts.iter().any(|p| p.name() == "cat head"));
    assert_eq!(shown.parts.iter().filter(|p| p.name() == "striped tiger leg").count(), 1);
    assert_eq!(g.shown_mind(a).0, 1);
    // It comes close: next to the player it shows itself.
    g.actors.iter_mut().find(|x| x.id == r).unwrap().pos = (21, 7);
    g.player_act(Action::Wait);
    let a = g.actor(r).unwrap();
    assert!(!a.disguised());
    assert_eq!(a.name(), "rakshasa");
    assert!(logged(&g, "The cat was a rakshasa!"));
    assert!(a.threat > 0.0);
    // It never puts the disguise back on.
    g.actors.iter_mut().find(|x| x.id == r).unwrap().pos = (30, 7);
    g.player_act(Action::Wait);
    assert!(!g.actor(r).unwrap().disguised());
}

#[test]
fn a_rakshasa_without_a_floor_passes_for_a_rat_and_shows_itself_when_hit() {
    let mut g = arena((20, 7));
    let r = spawn(&mut g, Species::Rakshasa, (21, 7));
    assert_eq!(g.actor(r).unwrap().name(), "rat");
    // Hit until something lands.
    for _ in 0..20 {
        if !g.actor(r).unwrap().disguised() {
            break;
        }
        // Skip the adjacency check: hit it straight away.
        g.actors.iter_mut().find(|x| x.id == r).unwrap().energy = -1_000_000;
        g.player_act(Action::Attack { target: r, attack: 0, aim: None });
    }
    assert!(!g.actor(r).unwrap().disguised());
    assert!(logged(&g, "The rat was a rakshasa!"));
}

// ---- Ogre ----

#[test]
fn an_ogre_holds_a_maul_and_drops_to_tier_2_when_a_head_goes() {
    let mut g = arena(HIDDEN);
    let o = spawn(&mut g, Species::ThreeHeadedOgre, (20, 7));
    let a = g.actor(o).unwrap();
    assert_eq!(a.glyph(), 'O');
    assert_eq!(g.tier_of(a), 3);
    assert_eq!(a.body.grips.len(), 1);
    assert_eq!(a.body.grips[0].gear.def.name, crate::items::MAUL.name);
    assert_eq!(a.body.grips[0].hands.len(), 2, "two-handed");
    let head = a.body.parts.iter().filter(|p| p.category() == Category::Head).nth(1).unwrap().id;
    g.test_cut(o, head, "you", Cut::Destroy);
    let a = g.actor(o).unwrap();
    assert_eq!(g.tier_of(a), 2);
    assert_eq!(a.body.intelligence(), 8.0);
    assert!(logged(&g, "The three-headed ogre looks confused."));
}

// ---- Glyphs ----

#[test]
fn tier3_species_glyphs() {
    assert_eq!(Species::Sphinx.glyph(), 'S');
    assert!(!Species::Sphinx.bold());
    assert_eq!(Species::Lich.glyph(), 'l');
    assert_eq!(Species::Dullahan.glyph(), 'd');
    assert_eq!(Species::Rakshasa.glyph(), 'r');
    assert_eq!(Species::ThreeHeadedOgre.glyph(), 'O');
}

// ---- Item 12: natural tier 3 only as the loner ----

/// Census of the species born at tier 3 (`mutate::natural_tier3`):
/// `[species.natural_tier3]`. ai_tests checks that exactly these are
/// born with a tier 3 mind.
#[test]
fn natural_tier_3_species_are_known() {
    let names: Vec<&str> = Species::ALL.iter().filter(|s| mutate::natural_tier3(**s)).map(|s| s.name()).collect();
    crate::tests::snapshot::snapshot("species.natural_tier3", &names.join("\n"));
}

#[test]
fn a_natural_tier_3_template_is_only_ever_the_loner() {
    let mut loners = 0;
    for seed in 0..200 {
        let mut rng = Rng::new(seed);
        for budget in [8.0, 15.0, 25.0, 40.0, mutate::species_points(Species::Sphinx)] {
            for role in [Role::Low, Role::Medium, Role::Backfill] {
                let k = make_kind(role, budget, &mut rng);
                assert!(!mutate::natural_tier3(k.species), "{} as {role:?}", k.name);
            }
            loners += mutate::natural_tier3(make_kind(Role::Loner, budget, &mut rng).species) as u32;
        }
    }
    assert!(loners > 0, "a natural tier 3 does come out as the loner");
    // Whole floors: the low, medium and backfill types never are one.
    for depth in 1..=4 {
        for seed in 0..40 {
            let kinds = crate::game::floors::roll_kinds(crate::theme::Theme::Halls, depth, &mut Rng::new(seed));
            for k in kinds.iter().filter(|k| k.role != Role::Loner) {
                assert!(!mutate::natural_tier3(k.species), "{} as {:?}", k.name, k.role);
            }
        }
    }
}
