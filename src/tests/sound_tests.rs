//! What a turn sounds like: the cues the rules note for `audio` to play.

use crate::body::{Attack, Category, DamageType, ExtraEffect};
use crate::consumables::{Consumable, Item, PotionKind};
use crate::creatures::alien_parts::ALIEN_PARTS;
use crate::creatures::roster::Group;
use crate::element::Element;
use crate::game::cues::{
    verb_contact, verb_release, Change, Contact, Cue, Ground, Handling, Loss, Moment, Outcome, Place, Release, Sound,
    Warning,
};
use crate::game::{Action, Game, GearSource, RunState, Source, Species, Thing};
use crate::items::ALL_GEAR;
use crate::map::Tile;
use crate::status::{Inflict, StatusKind};
use crate::test_util::{
    bare_arena, every_part, extra_with, graft, heads, logged, par_seeds, spawn, sturdy, sturdy_player, torso,
};

/// An arena with the player and a sturdy ape beside them.
fn duel() -> (Game, usize) {
    let mut g = bare_arena(3, (5, 5));
    sturdy_player(&mut g);
    let ape = sturdy(&mut g, Species::Ape, (6, 5));
    g.cues.clear();
    (g, ape)
}

fn swing(g: &Game, who: usize) -> Attack {
    g.actors[who].body.attacks().into_iter().next().unwrap()
}

fn sounds(g: &Game) -> Vec<Sound> {
    g.cues.iter().map(|c| c.sound).collect()
}

fn warned(g: &Game, w: Warning) -> usize {
    sounds(g).into_iter().filter(|s| *s == Sound::Warning(w)).count()
}

#[test]
fn every_melee_attack_has_a_contact_sound() {
    let aliens = ALIEN_PARTS.iter().copied();
    let parts = every_part().into_iter().chain(aliens).filter_map(|d| d.attack.as_ref().map(|a| (d.name, a.verb)));
    let gear = ALL_GEAR.iter().filter_map(|d| d.melee.as_ref().map(|m| (d.name, m.verb)));
    let silent: Vec<_> = parts.chain(gear).filter(|(_, verb)| verb_contact(verb).is_none()).collect();
    assert!(silent.is_empty(), "give these verbs a contact in `game::cues`: {silent:?}");
}

#[test]
fn a_blow_says_what_it_did() {
    let (mut g, ape) = duel();
    let mut atk =
        Attack { verb: "bite", damage: (3, 3), damage_type: DamageType::Blunt, size: 4, element: None, ..swing(&g, 0) };
    let last = |g: &mut Game| g.cues.drain(..).next_back().unwrap();
    g.strike(0, ape, &atk, None, 0);
    let Cue { sound, size, on_player, by_player, offset, .. } = last(&mut g);
    assert_eq!(sound, Sound::Blow { contact: Some(Contact::Teeth), element: None, outcome: Outcome::Miss, loss: None });
    assert_eq!((size, on_player, by_player, offset), (4, false, true, (1, 0)));
    // Back at the player, and hard enough for any armour.
    atk.damage = (30, 30);
    g.strike(ape, 0, &atk, Some(torso(&g, 0)), 100);
    let landed = g.cues.iter().find(|c| matches!(c.sound, Sound::Blow { outcome: Outcome::Landed, .. })).unwrap();
    assert!(landed.on_player && !landed.by_player && landed.offset == (0, 0));
    g.cues.clear();
    // Armour takes all of a feeble one.
    let t = torso(&g, ape);
    graft(&mut g, ape, extra_with(ExtraEffect::Protection(20)), Some(t));
    atk.damage = (0, 1);
    let stopped = (0..60).any(|_| {
        g.strike(0, ape, &atk, Some(t), 100);
        matches!(last(&mut g).sound, Sound::Blow { outcome: Outcome::Armour, .. })
    });
    assert!(stopped);
}

#[test]
fn a_part_lost_to_a_blow_is_heard_with_it() {
    let (mut g, ape) = duel();
    for (damage_type, want) in [(DamageType::Blunt, Loss::Destroyed), (DamageType::Sharp, Loss::Severed)] {
        let arm = g.actors[ape].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
        // The torso may throw itself in the way, and not every cut severs.
        for _ in 0..500 {
            if g.actors[ape].body.part(arm).is_none() {
                break;
            }
            let hp = if damage_type == DamageType::Blunt { 1 } else { 3 };
            g.actors[ape].body.part_mut(arm).unwrap().hp = hp;
            g.cues.clear();
            let atk = Attack {
                verb: "slash",
                damage: (hp * 2 / 3 + 4, hp * 2 / 3 + 4),
                damage_type,
                element: None,
                ..swing(&g, 0)
            };
            g.strike(0, ape, &atk, Some(arm), 100);
        }
        assert!(g.actors[ape].body.part(arm).is_none());
        let heard = sounds(&g);
        // One sound for the blow and the loss, and the ape's cry.
        assert_eq!(heard[1..], [Sound::Voice(Group::Mundane, Moment::Hurt)], "{heard:?}");
        let Sound::Blow { outcome: Outcome::Landed, loss: Some(loss), .. } = heard[0] else { panic!("{heard:?}") };
        if damage_type == DamageType::Blunt || logged(&g, "sever roll hits") {
            assert_eq!(loss, want);
        }
    }
}

#[test]
fn what_the_player_cannot_see_is_silent() {
    let (mut g, ape) = duel();
    let atk = Attack { damage: (1, 1), ..swing(&g, 0) };
    g.actors[ape].rules.b2.buried = true;
    g.strike(0, ape, &atk, None, 0);
    assert!(g.cues.is_empty(), "it is dug in");
    g.actors[ape].rules.b2.buried = false;
    let sight = g.actor_vision(g.player());
    g.actors[ape].pos = (5 + sight + 2, 5);
    g.strike(0, ape, &atk, None, 0);
    assert!(g.cues.is_empty(), "out of sight");
}

#[test]
fn every_natural_shot_has_a_release_or_is_known_to_have_none() {
    let shots = every_part().into_iter().filter_map(|d| d.ranged.as_ref().map(|r| (d.name, r.verb)));
    let unknown: Vec<_> = shots.filter(|(_, verb)| verb_release(verb).is_none()).collect();
    assert!(unknown.is_empty(), "give these verbs a release in `game::cues`: {unknown:?}");
}

#[test]
fn a_shot_is_heard_where_it_leaves_and_lands() {
    let mut g = bare_arena(3, (5, 5));
    sturdy_player(&mut g);
    let ape = sturdy(&mut g, Species::Ape, (8, 5));
    let mut fire = |verb: &str, kind: DamageType| {
        let def = every_part()
            .into_iter()
            .find(|d| d.ranged.as_ref().is_some_and(|r| r.verb == verb && r.kind == kind && r.range.max >= 3))
            .unwrap();
        let part = graft(&mut g, ape, def, None);
        g.cues.clear();
        g.fire_natural(ape, 0, part).unwrap();
        sounds(&g)
    };
    let heard = fire("spit", DamageType::Blunt);
    assert_eq!(heard[0], Sound::Shot(Release::Spit));
    assert!(matches!(heard[1], Sound::Blow { contact: Some(Contact::Soft), .. }), "{heard:?}");
    let heard = fire("hurl", DamageType::Blunt);
    assert_eq!(heard[0], Sound::Shot(Release::Throw));
    assert!(matches!(heard[1], Sound::Blow { contact: Some(Contact::Blow), .. }), "{heard:?}");
    // A breath is heard where it lands, and a howl is a voice (an ape's).
    let heard = fire("breathe", DamageType::Elemental);
    assert!(matches!(heard[0], Sound::Blow { contact: None, element: Some(_), .. }), "{heard:?}");
    let heard = fire("howl", DamageType::Blunt);
    assert_eq!(heard[0], Sound::Voice(Group::Mundane, Moment::Call));
    assert!(!heard.iter().any(|s| matches!(s, Sound::Shot(_) | Sound::Blow { .. })), "{heard:?}");
}

#[test]
fn a_pure_element_has_no_contact() {
    let (mut g, ape) = duel();
    let atk =
        Attack { damage: (2, 2), damage_type: DamageType::Elemental, element: Some(Element::Fire), ..swing(&g, ape) };
    g.strike(ape, 0, &atk, None, 0);
    assert_eq!(
        sounds(&g),
        [Sound::Blow { contact: None, element: Some(Element::Fire), outcome: Outcome::Miss, loss: None }]
    );
}

#[test]
fn warnings_come_once() {
    let mut g = bare_arena(3, (5, 5));
    // A status: when it is caught, not when it is renewed.
    let bleed = Inflict::new(StatusKind::Bleed, 1, 5);
    for _ in 0..2 {
        g.inflict(0, bleed, "test", "a test", None);
    }
    assert_eq!(warned(&g, Warning::Status), 1);
    // A limb that stops working.
    let foot = g.player().body.parts.iter().find(|p| p.category() == Category::Appendage).unwrap().id;
    g.actors[0].body.part_mut(foot).unwrap().hp = 0;
    g.note_limbs(0);
    g.note_limbs(0);
    assert_eq!(warned(&g, Warning::Disabled), 1);
    // The last head, on the action that hurt it and not again.
    g.actors[0].status = Default::default();
    let head = heads(&g.player().body)[0];
    let max = g.player().body.part(head).unwrap().max_hp();
    g.actors[0].body.part_mut(head).unwrap().hp = max;
    g.inflict(0, Inflict::new(StatusKind::Bleed, max - 1, 1), "test", "a test", Some(head));
    g.player_act(Action::Wait);
    assert!(g.last_head_low());
    assert_eq!(warned(&g, Warning::LastHead), 1);
    g.player_act(Action::Wait);
    assert_eq!(warned(&g, Warning::LastHead), 0);
}

#[test]
fn a_refusal_is_heard_and_a_new_action_starts_afresh() {
    let mut g = bare_arena(3, (5, 5));
    assert!(!g.player_act(Action::PickUp));
    assert_eq!(sounds(&g), [Sound::Refused]);
    g.player_act(Action::Wait);
    assert!(g.cues.is_empty());
}

#[test]
fn the_first_clever_mind_is_heard_once() {
    let mut g = Game::new(5);
    g.cues.clear();
    let near = (g.player().pos.0 + 1, g.player().pos.1);
    let clever = Species::ALL.into_iter().find(|s| s.body(&mut Default::default()).intelligence_tier() >= 3).unwrap();
    spawn(&mut g, clever, near);
    g.check_t3_notice();
    g.check_t3_notice();
    assert_eq!(warned(&g, Warning::Mind), 1);
}

/// Played by a bot: whatever is heard, the log also says.
#[test]
fn nothing_is_heard_that_the_log_leaves_out() {
    let heard: usize = par_seeds(0..12, |seed| {
        let mut g = Game::new(seed);
        let mut heard = 0;
        for turn in 0..250u64 {
            if g.state != RunState::Playing {
                break;
            }
            let lines = g.log.len();
            let (dx, dy) = crate::game::DIRECTIONS[((seed * 31 + turn / 9 * 7) % 8) as usize];
            g.player_act(Action::Move(dx, dy));
            let logged = |s: Sound| !matches!(s, Sound::Refused | Sound::Step(_) | Sound::Voice(_, Moment::Call));
            let blows = g.cues.iter().filter(|c| logged(c.sound)).count();
            assert!(
                blows <= 3 * (g.log.len() - lines),
                "seed {seed}, turn {turn}: {:?} but {:?}",
                g.cues,
                &g.log[lines..]
            );
            heard += blows;
        }
        heard
    })
    .into_iter()
    .sum();
    assert!(heard > 50, "the bot fought too little to tell: {heard}");
}

fn voices(g: &Game) -> Vec<(Group, Moment)> {
    let voice = |c: &Cue| if let Sound::Voice(group, moment) = c.sound { Some((group, moment)) } else { None };
    g.cues.iter().filter_map(voice).collect()
}

#[test]
fn a_creature_cries_out_at_a_hard_blow_only_and_once_a_turn() {
    let (mut g, ape) = duel();
    let target = torso(&g, ape);
    let hit = |g: &mut Game, dmg: i32| {
        let atk = Attack { damage: (dmg, dmg), damage_type: DamageType::Blunt, element: None, ..swing(g, 0) };
        g.strike(0, ape, &atk, Some(target), 100);
    };
    let max = g.actors[ape].body.part(target).unwrap().max_hp();
    hit(&mut g, max / 10);
    assert_eq!(voices(&g), []);
    hit(&mut g, max / 3);
    hit(&mut g, max / 3);
    assert_eq!(voices(&g), [(Group::Mundane, Moment::Hurt)]);
}

#[test]
fn a_death_is_heard_instead_of_the_cry_and_only_in_sight() {
    let (mut g, ape) = duel();
    g.cue_voice(ape, Moment::Hurt);
    let id = g.actors[ape].id;
    g.test_kill(id, "you");
    assert_eq!(voices(&g), [(Group::Mundane, Moment::Die)]);
    g.cues.clear();
    let far = 5 + g.actor_vision(g.player()) + 2;
    let ape = spawn(&mut g, Species::Ape, (far, 5));
    let id = g.actors[ape].id;
    g.test_kill(id, "you");
    assert_eq!(voices(&g), []);
}

#[test]
fn a_hunter_is_heard_once_when_the_player_can_see_it() {
    let (mut g, ape) = duel();
    let here = g.actors[ape].pos;
    g.actors[ape].rules.b2.buried = true;
    g.cue_hunt(ape);
    assert_eq!(voices(&g), [], "a creature that hides stays silent");
    g.actors[ape].rules.b2.buried = false;
    g.actors[ape].pos = here;
    g.enemy_act(ape);
    assert_eq!(voices(&g), [(Group::Mundane, Moment::Call)]);
    g.cues.clear();
    g.enemy_act(ape);
    assert_eq!(voices(&g), []);
}

#[test]
fn the_young_sound_like_what_they_grow_into() {
    let mut g = bare_arena(3, (5, 5));
    for (species, group) in [(Species::Spiderling, Group::Arthropod), (Species::Hatchling, Group::Dinosaur)] {
        g.cues.clear();
        let i = spawn(&mut g, species, (6, 5));
        g.cue_voice(i, Moment::Hurt);
        assert_eq!(voices(&g), [(group, Moment::Hurt)]);
    }
}

/// Not even by howling.
#[test]
fn one_in_disguise_keeps_the_voice_of_what_it_passes_for() {
    let (mut g, ape) = duel();
    let howl = every_part().into_iter().find(|d| d.ranged.as_ref().is_some_and(|r| r.verb == "howl")).unwrap();
    let body = Species::Spiderling.body(&mut Default::default());
    g.actors[ape].rules.t3.disguise =
        Some(Box::new(crate::game::tier3::Disguise { species: Species::Spiderling, body, threat: 0.0 }));
    let part = graft(&mut g, ape, howl, None);
    g.fire_natural(ape, 0, part).unwrap();
    assert_eq!(voices(&g)[0], (Group::Arthropod, Moment::Call));
    let id = g.actors[ape].id;
    g.actors[ape].rules.t3.disguise = None;
    g.cues.clear();
    g.test_kill(id, "you");
    assert_eq!(voices(&g), [(Group::Mundane, Moment::Die)]);
}

#[test]
fn a_step_sounds_like_the_ground() {
    let mut g = bare_arena(3, (5, 5));
    let grounds = [
        (Tile::Floor, Ground::Stone),
        (Tile::Shallow, Ground::Water),
        (Tile::Plants, Ground::Plants),
        (Tile::Embers, Ground::Embers),
        (Tile::Tar, Ground::Tar),
        (Tile::Glass, Ground::Glass),
    ];
    for (i, (tile, ground)) in grounds.into_iter().enumerate() {
        let x = 6 + i as i32;
        g.map.set(x, 5, tile);
        assert!(g.player_act(Action::Move(1, 0)), "{tile:?}: {:?}", g.log);
        assert_eq!(sounds(&g)[0], Sound::Step(ground));
    }
    g.player_act(Action::Wait);
    assert!(!sounds(&g).iter().any(|s| matches!(s, Sound::Step(_))));
}

#[test]
fn handling_things_and_tending_the_body_are_heard() {
    let mut g = bare_arena(3, (5, 5));
    let act = |g: &mut Game, action: Action| {
        assert!(g.player_act(action), "{action:?}: {:?}", g.log);
        sounds(g)
    };
    let pos = g.player().pos;
    let knife = g.roll_gear(&crate::items::KNIFE, crate::item_roll::Make::Worked, None);
    g.floor_gear.push((pos, knife));
    assert_eq!(act(&mut g, Action::PickUp), [Sound::Handling(Handling::Handle)]);
    g.gear[0].roll.cursed = false;
    let hand = g.player().body.hands()[0];
    let equip = Action::Equip { source: GearSource::Inventory(0), on: hand };
    g.gear[0].roll.material = Some(crate::item_roll::Material::Iron);
    assert_eq!(act(&mut g, equip), [Sound::Handling(Handling::EquipMetal)]);
    let gear = g.player().body.grips[0].gear.id;
    assert_eq!(act(&mut g, Action::Unequip { gear }), [Sound::Handling(Handling::EquipMetal)]);
    assert_eq!(
        act(&mut g, Action::Drop { thing: Thing::Gear(GearSource::Inventory(0)) }),
        [Sound::Handling(Handling::Handle)]
    );
    // Mulch: healing and a new slot. A refusal is only a refusal.
    let t = torso(&g, 0);
    g.actors[0].body.part_mut(t).unwrap().hp -= 1;
    assert!(!g.player_act(Action::HealPart { part: t }));
    assert_eq!(sounds(&g), [Sound::Refused]);
    g.mulch = 500;
    assert_eq!(act(&mut g, Action::HealPart { part: t }), [Sound::Change(Change::Heal)]);
    assert_eq!(act(&mut g, Action::GrowSlot { part: t, kind: Category::Limb }), [Sound::Change(Change::Grow)]);
    // A part cut loose goes into the new slot, then is mulched.
    let slot = g.player().body.part(t).unwrap().slots.iter().position(|s| s.is_none()).unwrap();
    let mut ids = crate::body::IdGen::default();
    let spare = Species::Ape.body(&mut ids).parts.into_iter().find(|p| p.category() == Category::Limb).unwrap();
    let loose = |g: &mut Game| {
        let mut p = spare.clone();
        p.id = g.ids().next();
        p.slots.iter_mut().for_each(|s| *s = None);
        g.inventory.insert(0, p);
    };
    loose(&mut g);
    assert_eq!(
        act(&mut g, Action::Graft { holder: t, slot, source: Source::Inventory(0) }),
        [Sound::Change(Change::Graft)]
    );
    loose(&mut g);
    assert_eq!(act(&mut g, Action::MulchPart { source: Source::Inventory(0) }), [Sound::Handling(Handling::Mulch)]);
}

/// Every potion goes down the same: the sound names no kind.
#[test]
fn potions_are_heard_where_they_are_drunk_or_break() {
    let mut g = bare_arena(3, (5, 5));
    let potion = Consumable { item: Item::Potion(PotionKind::Mending), potency: 1, count: 1 };
    g.drink(0, potion);
    assert_eq!(sounds(&g), []);
    let ape = sturdy(&mut g, Species::Ape, (7, 5));
    g.drink(ape, potion);
    assert_eq!(sounds(&g), [Sound::Handling(Handling::Drink)]);
    g.cues.clear();
    g.shatter(0, (7, 6), potion);
    assert_eq!((g.cues[0].sound, g.cues[0].offset), (Sound::Handling(Handling::Shatter), (2, 1)));
    g.cues.clear();
    let far = 5 + g.actor_vision(g.player()) + 2;
    g.shatter(0, (far, 5), potion);
    assert_eq!(sounds(&g), []);
}

#[test]
fn acceptance_and_a_broken_seal_are_heard() {
    let mut g = bare_arena(3, (5, 5));
    sturdy_player(&mut g);
    let ape = sturdy(&mut g, Species::Ape, (6, 5));
    let t = torso(&g, 0);
    let blow = Attack { damage: (1, 1), damage_type: DamageType::Blunt, element: None, ..swing(&g, ape) };
    for (from, want) in [(0.49, Change::HalfAccepted), (0.99, Change::Accepted)] {
        let hp = g.player().body.part(t).unwrap().max_hp();
        let p = g.actors[0].body.part_mut(t).unwrap();
        p.acceptance = from;
        p.hp = hp;
        g.cues.clear();
        for _ in 0..40 {
            g.actors[0].body.part_mut(t).unwrap().hp = hp;
            g.strike(ape, 0, &blow, Some(t), 100);
        }
        assert_eq!(sounds(&g).iter().filter(|s| **s == Sound::Change(want)).count(), 1, "{:?}", g.log);
    }
    g.actors[0].status = Default::default();
    let mut body = std::mem::take(&mut g.actors[ape].body);
    g.add_seal(&mut body);
    g.actors[ape].body = body;
    g.cues.clear();
    let id = g.actors[ape].id;
    g.test_kill(id, "you");
    let heard = sounds(&g);
    assert!(heard.contains(&Sound::Place(Place::StairsOpen)), "{heard:?}");
}
