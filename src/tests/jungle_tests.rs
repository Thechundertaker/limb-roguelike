//! The Jungle: how much of it the plants cover, who leaves a trail through
//! them, and what the player knows of one.

use crate::game::cues::{Place, Sound};
use crate::game::jungle::{leaves_trail, TRAIL_TURNS};
use crate::game::{Action, Game, Species};
use crate::map::{Moves, Tile};
use crate::mapgen::generate;
use crate::rng::Rng;
use crate::test_util::{bare_arena, index, par_seeds, sturdy, sturdy_player};
use crate::theme::Theme;

/// The bare hall with tall plants from column 5 to 12, the player west of
/// them at (3, 4).
fn overgrown(theme: Theme) -> Game {
    let mut g = bare_arena(1, (3, 4));
    sturdy_player(&mut g);
    g.theme = theme;
    for y in 1..8 {
        for x in 5..=12 {
            g.map.set(x, y, Tile::Plants);
        }
    }
    g
}

fn at(g: &Game, x: i32) -> Tile {
    g.map.tile(x, 4)
}

/// A creature that stands still on column `x`.
fn stands(g: &mut Game, species: Species, x: i32) -> u32 {
    let idx = sturdy(g, species, (x, 4));
    g.actors[idx].rules.statue = true;
    g.actors[idx].id
}

fn wait(g: &mut Game) {
    assert!(g.player_act(Action::Wait));
}

#[test]
fn plants_cover_about_three_quarters_of_a_jungle() {
    let covers = par_seeds(0..100, |seed| {
        let lay = generate(Theme::Jungle, &mut Rng::new(seed));
        let count = |r: usize, tile| lay.rooms[r].tiles().iter().filter(|t| lay.map.tile(t.0, t.1) == tile).count();
        let grown: Vec<usize> = (0..lay.rooms.len()).filter(|r| count(*r, Tile::Plants) > 0).collect();
        // All but the stairs room and the dead ends kept for special rooms.
        assert!(grown.len() + 3 >= lay.rooms.len(), "seed {seed}");
        assert!(!lay.map.tiles_of(Tile::Tree).is_empty(), "seed {seed}");
        let plants: usize = grown.iter().map(|r| count(*r, Tile::Plants)).sum();
        let area: i32 = grown.iter().map(|r| lay.rooms[*r].area()).sum();
        100.0 * plants as f32 / area as f32
    });
    let mean = covers.iter().sum::<f32>() / covers.len() as f32;
    println!("{mean:.1}% covered");
    assert!((68.0..=80.0).contains(&mean), "{mean}%");
}

#[test]
fn only_big_bodies_leave_a_trail() {
    for (species, big) in [(Species::Triceratops, true), (Species::Velociraptor, false)] {
        let mut g = overgrown(Theme::Jungle);
        let id = stands(&mut g, species, 8);
        assert_eq!(leaves_trail(&g.actors[index(&g, id)].body), big, "{species:?}");
        wait(&mut g);
        assert_eq!(at(&g, 8) == Tile::Trampled, big, "{species:?}");
    }
}

#[test]
fn other_floors_have_no_trails() {
    let mut g = overgrown(Theme::Overgrown);
    stands(&mut g, Species::Triceratops, 8);
    wait(&mut g);
    assert_eq!(at(&g, 8), Tile::Plants);
}

#[test]
fn a_trail_gives_a_view_until_it_grows_over() {
    let mut g = overgrown(Theme::Jungle);
    let id = stands(&mut g, Species::Triceratops, 5);
    for x in 5..=12 {
        let i = index(&g, id);
        g.actors[i].pos = (x, 4);
        wait(&mut g);
        assert!(g.player_sees((x, 4)), "the trail is open up to column {x}");
    }
    assert!(g.map.line_of_sight((3, 4), (13, 4)));
    // The first tiles it left close first, the one it stands on never.
    for _ in 1..TRAIL_TURNS {
        assert!(at(&g, 11) == Tile::Trampled);
        wait(&mut g);
    }
    assert_eq!(at(&g, 11), Tile::Plants);
    for _ in 0..TRAIL_TURNS {
        wait(&mut g);
    }
    assert_eq!((at(&g, 12), at(&g, 5)), (Tile::Trampled, Tile::Plants));
    assert!(!g.map.line_of_sight((3, 4), (13, 4)));
}

#[test]
fn a_big_player_cuts_trails_too() {
    let mut g = overgrown(Theme::Jungle);
    let mut body = Species::Triceratops.body(g.ids());
    for p in &mut body.parts {
        p.hp = p.max_hp();
    }
    g.set_player_body(body);
    for _ in 0..3 {
        assert!(g.player_act(Action::Move(1, 0)));
    }
    assert_eq!([at(&g, 5), at(&g, 6), at(&g, 7)], [Tile::Trampled, Tile::Trampled, Tile::Plants]);
    assert!(g.cues.iter().any(|c| c.sound == Sound::Place(Place::PlantsCrushed)));
}

/// The remembered map must not give away who passed out of sight.
#[test]
fn an_unseen_trail_shows_as_the_plants_the_player_remembers() {
    let mut g = overgrown(Theme::Jungle);
    // The arena is all in plain sight and remembers nothing.
    g.arena = false;
    g.update_fov();
    let big = stands(&mut g, Species::Triceratops, 9);
    wait(&mut g);
    assert_eq!(at(&g, 9), Tile::Trampled);
    assert!(!g.in_view((9, 4)));
    assert_eq!(g.known_tile((9, 4)), Tile::Plants);
    g.actors[0].pos = (8, 4);
    wait(&mut g);
    assert_eq!(g.known_tile((9, 4)), Tile::Trampled);
    // Seen once, it is remembered.
    g.actors[0].pos = (3, 4);
    g.update_fov();
    assert!(!g.in_view((9, 4)));
    assert_eq!(g.known_tile((9, 4)), Tile::Trampled);
    // Nor do they see it grow over.
    let big = index(&g, big);
    g.actors[big].pos = (12, 4);
    for _ in 0..TRAIL_TURNS {
        wait(&mut g);
    }
    assert_eq!((at(&g, 9), g.known_tile((9, 4))), (Tile::Plants, Tile::Trampled));
}

#[test]
fn trails_are_saved_and_stay_on_their_floor() {
    let mut g = overgrown(Theme::Jungle);
    stands(&mut g, Species::Triceratops, 8);
    wait(&mut g);
    assert_eq!(g.rules.trails.len(), 1);
    let bytes = rmp_serde::to_vec_named(&g).expect("saves");
    let back: Game = rmp_serde::from_slice(&bytes).expect("loads");
    assert_eq!(back.rules.trails.len(), 1);
    g.arena = false;
    g.enter_floor_as(4, crate::game::Way::Floor(Theme::Halls));
    assert!(g.rules.trails.is_empty());
}

/// Whoever is stranded nowhere: flattened plants hold everyone.
#[test]
fn flattened_plants_are_open_ground() {
    assert!(Tile::Trampled.holds(Moves::ON_FOOT.wary()) && Tile::Trampled.is_open() && !Tile::Trampled.is_solid());
}
