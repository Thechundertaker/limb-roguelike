//! What aliens and their parts sound like (`game::alien_sounds`).

use super::alien_fight_tests::{aliens, at, by_a_camera, win};
use crate::body::{Attack, Category, DamageType, ExtraEffect, PartDef, PartId};
use crate::creatures::alien_parts::*;
use crate::game::alien_fights::Stop;
use crate::game::alien_sounds::Strange;
use crate::game::cues::{Cue, Moment, Place, Sound};
use crate::game::{AbilityKind, Action, Cut, Game, RunState, Species};
use crate::test_util::*;

const ME: (i32, i32) = (5, 5);

/// Bare-handed next to one of the run's aliens.
fn facing(seed: u64) -> (Game, usize) {
    let mut g = gearless_arena(seed, ME);
    g.actors.truncate(1);
    sturdy_player(&mut g);
    let id = g.add_alien(0, 60.0, (ME.0 + 1, ME.1)).expect("one of five");
    let i = index(&g, id);
    g.cues.clear();
    (g, i)
}

fn core(g: &Game, i: usize) -> PartId {
    g.actors[i].body.core.expect("a core")
}

fn heard(g: &Game, sound: Sound) -> usize {
    g.cues.iter().filter(|c| c.sound == sound).count()
}

fn strange(g: &Game, sound: Strange) -> usize {
    heard(g, Sound::Alien(sound))
}

/// The player next to an ape, with this alien part and a mind that uses it.
fn wearing(def: &'static PartDef) -> (Game, PartId, usize) {
    let mut g = bare_arena(3, ME);
    sturdy_player(&mut g);
    let trunk = Some(torso(&g, 0));
    graft(&mut g, 0, &BULB_SKULL, trunk);
    let part = graft(&mut g, 0, def, trunk);
    g.read_alien_parts();
    let ape = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    g.cues.clear();
    (g, part, ape)
}

#[test]
fn an_alien_has_a_voice_of_its_own() {
    let (mut g, i) = facing(3);
    g.cue_voice(i, Moment::Call);
    g.cue_voice(i, Moment::Hurt);
    assert_eq!((heard(&g, Sound::AlienVoice(Moment::Call)), g.cues.len()), (1, 1), "one cry a turn");
    let (id, core) = (g.actors[i].id, core(&g, i));
    g.test_cut(id, core, "you", Cut::Destroy);
    assert_eq!(heard(&g, Sound::AlienVoice(Moment::Call)), 0, "its death is heard instead");
    assert_eq!((heard(&g, Sound::AlienVoice(Moment::Die)), strange(&g, Strange::Dissolves)), (1, 1));
    assert!(!g.cues.iter().any(|c| matches!(c.sound, Sound::Voice(..))));
}

#[test]
fn an_alien_out_of_sight_is_silent() {
    let (mut g, i) = facing(3);
    let far = ME.0 + g.actor_vision(g.player()) + 3;
    g.actors[i].pos = (far, ME.1);
    g.cue_voice(i, Moment::Call);
    let (id, core) = (g.actors[i].id, core(&g, i));
    g.test_cut(id, core, "you", Cut::Destroy);
    assert_eq!(g.cues, []);
}

#[test]
fn a_blow_to_the_core_is_heard() {
    let (mut g, i) = facing(3);
    let core = core(&g, i);
    let fist = g.player().body.attacks().remove(0);
    let fist = Attack { damage: (30, 30), damage_type: DamageType::Sharp, ..fist };
    // A torso may throw itself in the way, and a hit may pass through.
    let mut shuddered = 0;
    for _ in 0..60 {
        for p in g.actors[i].body.parts.iter_mut() {
            p.hp = p.max_hp();
        }
        g.log.clear();
        g.cues.clear();
        g.test_strike(0, i, &fist, Some(core));
        assert_eq!(strange(&g, Strange::Shudders), usize::from(logged(&g, "shudders.")));
        shuddered += strange(&g, Strange::Shudders);
    }
    assert!(shuddered > 0);
}

/// Every remark is heard, unless its alien cried out in the same turn or
/// can't be seen (a cloak skin).
#[test]
fn what_an_alien_says_is_heard() {
    let spoke = par_seeds(0..12, |seed| {
        let mut g = at(Stop::TheProof, seed);
        let mut spoke = 0;
        for _ in 0..30 {
            let from = g.log.len();
            g.player_act(Action::Wait);
            let said = g.log[from.min(g.log.len())..].iter().filter(|l| l.contains(" says: \"")).count();
            let sounds = strange(&g, Strange::Speaks);
            let cries = g.cues.iter().filter(|c| matches!(c.sound, Sound::AlienVoice(_))).count();
            let hidden = g.actors[1..].iter().any(|a| !g.player_sees(a.pos) || g.out_of_sight(a));
            assert!(sounds <= said, "seed {seed}: {said} said, {sounds} heard");
            assert!(hidden || said <= sounds + cries, "seed {seed}: {said} said, {sounds} heard");
            spoke += sounds;
        }
        spoke
    });
    assert!(spoke.iter().sum::<usize>() > 0, "{spoke:?}");
}

#[test]
fn an_alien_ray_is_heard_where_it_leaves_and_a_breath_is_not() {
    for def in [&VISOR_DOME, &RAY_EMITTER] {
        let (mut g, part, ape) = wearing(def);
        g.fire_natural(0, ape, part).expect("in range");
        assert_eq!(strange(&g, Strange::Ray), 1, "{}", def.name);
        let lands = |c: &Cue| matches!(c.sound, Sound::Blow { .. });
        assert_eq!(g.cues.iter().filter(|c| lands(c)).count(), 1, "{} lands", def.name);
    }
    let breathes = |d: &&'static PartDef| d.ranged.as_ref().is_some_and(|r| r.verb == "breathe");
    let (mut g, part, ape) = wearing(every_part().into_iter().find(breathes).expect("a breath"));
    g.fire_natural(0, ape, part).expect("in range");
    assert_eq!(strange(&g, Strange::Ray), 0);
}

#[test]
fn a_reactor_is_heard_and_another_burst_is_not() {
    let bursts = |d: &&'static PartDef| {
        d.category == Category::Extra && d.extra.iter().any(|e| matches!(e, ExtraEffect::Burst(..)))
    };
    let other = every_part().into_iter().find(bursts).expect("an extra that bursts");
    for (def, times) in [(&REACTOR_CHEST, 1), (other, 0)] {
        let (mut g, ..) = wearing(def);
        assert!(g.player_act(Action::Ability { part: def.name, kind: AbilityKind::Burst }), "{:?}", g.log.last());
        assert_eq!(strange(&g, Strange::Reactor), times, "{}", def.name);
    }
}

#[test]
fn the_part_before_the_aliens_come_is_heard_with_its_line() {
    let (mut g, ..) = wearing(&GEL_SAC);
    g.arena = false;
    assert_eq!(g.alien_fights.most_parts, 0);
    g.player_act(Action::Wait);
    assert_eq!((strange(&g, Strange::Watched), logged(&g, "turns to look at you")), (1, true));
    g.player_act(Action::Wait);
    assert_eq!(strange(&g, Strange::Watched), 0);
}

#[test]
fn a_door_opens_onto_their_places_and_a_camera_turns() {
    let mut g = at(Stop::TheProof, 13);
    assert_eq!((heard(&g, Sound::Place(Place::Descend)), strange(&g, Strange::Hatch)), (1, 1));
    win(&mut g);
    let (_, (dx, dy)) = by_a_camera(&mut g);
    assert!(!g.player_act(Action::Move(dx, dy)));
    assert_eq!((strange(&g, Strange::Camera), heard(&g, Sound::Refused)), (1, 0));
}

#[test]
fn the_offer_is_spoken_and_the_answer_applauded() {
    for accept in [true, false] {
        let mut g = at(Stop::Freedom, 5);
        assert_eq!(aliens(&g).len(), 3);
        win(&mut g);
        assert_eq!(strange(&g, Strange::Speaks), 1);
        assert!(g.player_act(Action::AnswerAliens { accept }));
        assert_eq!(strange(&g, Strange::Applause), 1);
        assert_eq!(
            (g.state == RunState::Won, heard(&g, Sound::Place(Place::StairsOpen))),
            (accept, usize::from(!accept))
        );
    }
}
