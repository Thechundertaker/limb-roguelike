//! The map view: tiles, loose parts and gear, creatures, path and hover
//! highlights.

use macroquad::prelude::*;

use super::prefs::{shows, Show};
use super::*;
use crate::body::{Category, Part};
use crate::game::special_rooms::Prize;
use crate::game::{Actor, Game};
use crate::map::{distance, Heading, Tile};
use crate::theme::Theme;

/// Height of the health bar along the bottom of a creature's cell.
const HP_BAR_H: f32 = 2.0;
/// Background of a tile with both loose parts and mulch on it.
const MULCH_BG: Color = Color::new(0.22, 0.15, 0.07, 1.0);
/// A pile of loose parts with gear in it: between the part purple and the
/// gear blue.
const MIXED_PILE: Color = Color::new(0.65, 0.62, 0.9, 1.0);
/// Ends and middle of the enemy threat gradient (`Actor::threat`).
const THREAT_GREEN: Color = Color::new(0.3, 0.9, 0.3, 1.0);
const THREAT_YELLOW: Color = Color::new(0.95, 0.9, 0.25, 1.0);
const THREAT_RED: Color = Color::new(0.95, 0.25, 0.2, 1.0);
/// The player's allies (brood young, a stitched horror): a clear blue (Chig),
/// well apart from the cyan of the open stairs. GUESS on the shade.
pub const ALLY_COLOR: Color = Color::new(0.3, 0.5, 1.0, 1.0);
/// A creature of Paradise that is still calm, or a prisoner in chains: no threat colour. GUESS.
const CALM_COLOR: Color = Color::new(0.8, 0.74, 1.0, 1.0);

/// An enemy's glyph colour from its threat (0.0 green, 0.5 yellow, 1.0
/// red), blended linearly within each half.
pub fn threat_color(threat: f32) -> Color {
    let t = if threat.is_nan() { 0.5 } else { threat.clamp(0.0, 1.0) };
    let (a, b, f) =
        if t <= 0.5 { (THREAT_GREEN, THREAT_YELLOW, t * 2.0) } else { (THREAT_YELLOW, THREAT_RED, t * 2.0 - 1.0) };
    let mix = |x: f32, y: f32| x + (y - x) * f;
    Color::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), 1.0)
}

/// A short word for an enemy's threat, shown beside its name.
pub fn threat_word(threat: f32) -> &'static str {
    if threat < 0.25 {
        "weak"
    } else if threat <= 0.75 {
        "even"
    } else {
        "strong"
    }
}

/// How much of a colour is left on a tile the player remembers but
/// cannot see right now. GUESS: clearly darker than a tile in view, but
/// the walls still read against the black of unexplored tiles.
pub const DIM: f32 = 0.5;
/// Remembered stairs are dimmed less than other tiles: the player needs
/// to find them again from across the floor. GUESS.
const STAIRS_DIM: f32 = 0.75;
/// How strongly the stairs' colour fills their cell behind the '>'.
/// GUESS: enough to catch the eye without hiding a glyph drawn on top.
const STAIRS_TINT: f32 = 0.25;

/// A colour as drawn on a remembered tile out of view.
pub fn dimmed(c: Color, by: f32) -> Color {
    Color::new(c.r * by, c.g * by, c.b * by, c.a)
}

/// How the player knows a tile, which decides how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    /// In the field of view: drawn in full.
    InView,
    /// Seen before but out of view now: drawn dim, without creatures.
    Remembered,
    /// Never seen: not drawn at all.
    Unknown,
}

pub fn sight(game: &Game, pos: (i32, i32)) -> Sight {
    if game.in_view(pos) {
        Sight::InView
    } else if game.has_explored(pos) {
        Sight::Remembered
    } else {
        Sight::Unknown
    }
}

const GATE_COLOR: Color = Color::new(1.0, 0.72, 0.3, 1.0);
const TOMB_COLOR: Color = Color::new(0.72, 0.72, 0.66, 1.0);
const TREE_COLOR: Color = Color::new(0.35, 0.72, 0.3, 1.0);
const SHALLOW_COLOR: Color = Color::new(0.45, 0.75, 0.9, 1.0);
const DEEP_COLOR: Color = Color::new(0.25, 0.42, 0.85, 1.0);
const CHASM_COLOR: Color = Color::new(0.5, 0.3, 0.5, 1.0);
const ALTAR_COLOR: Color = Color::new(1.0, 0.7, 0.95, 1.0);
const TABLE_COLOR: Color = Color::new(0.75, 1.0, 0.85, 1.0);
const PLANTS_COLOR: Color = Color::new(0.45, 0.8, 0.25, 1.0);
const TRAMPLED_COLOR: Color = Color::new(0.5, 0.62, 0.32, 1.0);
const STEM_COLOR: Color = Color::new(0.6, 0.9, 0.35, 1.0);
const HEAP_COLOR: Color = Color::new(0.75, 0.6, 0.55, 1.0);
const SPRING_COLOR: Color = Color::new(0.8, 1.0, 1.0, 1.0);
const BARS_COLOR: Color = Color::new(0.72, 0.78, 0.86, 1.0);
const CELL_DOOR_COLOR: Color = Color::new(0.85, 0.72, 0.5, 1.0);
const TAR_COLOR: Color = Color::new(0.55, 0.4, 0.22, 1.0);
const TUNNEL_COLOR: Color = Color::new(0.85, 0.62, 0.35, 1.0);
const WEB_COLOR: Color = Color::new(0.88, 0.88, 0.92, 1.0);
const CLOUD_COLOR: Color = Color::new(0.85, 0.92, 1.0, 1.0);
const HEDGE_COLOR: Color = Color::new(0.3, 0.55, 0.22, 1.0);
const COIL_COLOR: Color = Color::new(0.3, 0.68, 0.55, 1.0);
const HIGH_ALTAR_COLOR: Color = Color::new(1.0, 0.85, 0.45, 1.0);
const BONE_COLOR: Color = Color::new(0.92, 0.9, 0.78, 1.0);
const BED_COLOR: Color = Color::new(0.8, 0.5, 0.45, 1.0);
const RACK_COLOR: Color = Color::new(0.7, 0.62, 0.45, 1.0);
const BENCH_COLOR: Color = Color::new(0.72, 0.55, 0.35, 1.0);
const GLASS_COLOR: Color = Color::new(0.4, 0.6, 0.6, 1.0);
const FLOWERS_COLOR: Color = Color::new(0.95, 0.6, 0.85, 1.0);
/// Paradise's trees are in bloom.
const BLOSSOM_COLOR: Color = Color::new(1.0, 0.75, 0.88, 1.0);
const EGG_COLOR: Color = Color::new(0.95, 0.9, 0.7, 1.0);
const PILLAR_COLOR: Color = Color::new(0.78, 0.74, 0.66, 1.0);
const STOCKED_RACK_COLOR: Color = Color::new(1.0, 0.85, 0.45, 1.0);
const PLATE_COLOR: Color = Color::new(0.75, 0.75, 0.8, 1.0);
const CAMERA_COLOR: Color = Color::new(1.0, 0.3, 0.3, 1.0);
const MACHINE_COLOR: Color = Color::new(0.45, 0.85, 0.75, 1.0);
/// Lit from behind.
const WINDOW_COLOR: Color = Color::new(0.35, 0.75, 0.9, 1.0);
/// The bare white walls of The proof (Chig).
const CHAMBER_WALL_COLOR: Color = Color::new(0.95, 0.95, 0.97, 1.0);
const BELT_COLOR: Color = Color::new(0.62, 0.62, 0.68, 1.0);
const CRATE_COLOR: Color = Color::new(0.85, 0.65, 0.38, 1.0);
const CRUSHER_COLOR: Color = Color::new(0.8, 0.35, 0.3, 1.0);
const SHELF_COLOR: Color = Color::new(0.6, 0.8, 1.0, 1.0);
const CHUTE_COLOR: Color = Color::new(1.0, 0.55, 0.2, 1.0);
const POWER_COIL_COLOR: Color = Color::new(0.9, 0.6, 1.0, 1.0);
const FILTER_COLOR: Color = Color::new(0.6, 0.8, 0.7, 1.0);
const MAIN_MACHINE_COLOR: Color = Color::new(1.0, 0.8, 0.2, 1.0);
const STOPPED_MACHINE_COLOR: Color = Color::new(0.5, 0.5, 0.5, 1.0);
const EMBERS_COLOR: Color = Color::new(1.0, 0.55, 0.15, 1.0);
/// Behind a vault's prize: a stand that sets it apart from floor loot.
const PRIZE_BG: Color = Color::new(0.34, 0.27, 0.05, 1.0);

/// What fills a terrain tile's cell, behind its glyph and behind whoever
/// stands there; None for tiles that stay black.
fn ground_color(tile: Tile) -> Option<Color> {
    match tile {
        Tile::Shallow => Some(Color::new(0.08, 0.24, 0.34, 1.0)),
        Tile::Deep => Some(Color::new(0.03, 0.08, 0.36, 1.0)),
        Tile::Chasm => Some(Color::new(0.13, 0.05, 0.15, 1.0)),
        Tile::Altar => Some(Color::new(0.32, 0.1, 0.3, 1.0)),
        Tile::Table => Some(Color::new(0.06, 0.3, 0.22, 1.0)),
        Tile::Plants => Some(Color::new(0.05, 0.2, 0.05, 1.0)),
        Tile::Trampled => Some(Color::new(0.07, 0.1, 0.04, 1.0)),
        Tile::Embers => Some(Color::new(0.32, 0.08, 0.02, 1.0)),
        Tile::Spring => Some(Color::new(0.12, 0.45, 0.58, 1.0)),
        Tile::Bars => Some(Color::new(0.1, 0.12, 0.16, 1.0)),
        Tile::Tunnel => Some(Color::new(0.2, 0.13, 0.06, 1.0)),
        Tile::Web => Some(Color::new(0.14, 0.14, 0.15, 1.0)),
        Tile::Cloud => Some(Color::new(0.3, 0.35, 0.42, 1.0)),
        Tile::Hedge => Some(Color::new(0.04, 0.12, 0.03, 1.0)),
        Tile::Coil => Some(Color::new(0.04, 0.14, 0.12, 1.0)),
        Tile::Tar => Some(Color::new(0.13, 0.08, 0.03, 1.0)),
        Tile::HighAltar => Some(Color::new(0.3, 0.29, 0.26, 1.0)),
        Tile::Belt(_) => Some(Color::new(0.1, 0.1, 0.12, 1.0)),
        Tile::Crate => Some(Color::new(0.2, 0.13, 0.05, 1.0)),
        Tile::Crusher => Some(Color::new(0.16, 0.06, 0.05, 1.0)),
        Tile::Shelf => Some(Color::new(0.07, 0.11, 0.16, 1.0)),
        Tile::Chute => Some(Color::new(0.2, 0.09, 0.02, 1.0)),
        Tile::PowerCoil => Some(Color::new(0.14, 0.07, 0.18, 1.0)),
        Tile::Filter => Some(Color::new(0.08, 0.14, 0.11, 1.0)),
        Tile::MainMachine => Some(Color::new(0.32, 0.22, 0.02, 1.0)),
        Tile::Wall
        | Tile::Floor
        | Tile::Stairs
        | Tile::Door
        | Tile::Tomb
        | Tile::Tree
        | Tile::Stem
        | Tile::Heap
        | Tile::Bone
        | Tile::Bed
        | Tile::Rack
        | Tile::Bench
        | Tile::Glass
        | Tile::Flowers
        | Tile::CellDoor
        | Tile::Egg
        | Tile::Pillar
        | Tile::StockedRack
        | Tile::Plate
        | Tile::Camera
        | Tile::Machine
        | Tile::Console
        | Tile::StoppedMachine
        | Tile::Window => None,
        Tile::Gate => Some(Color::new(0.36, 0.1, 0.04, 1.0)),
    }
}

/// How much of an element's colour its room's floor has (Confluence). GUESS.
const ROOM_TINT: f32 = 0.2;

/// What lies behind the glyph of a thing or a creature on bare floor, `by` as
/// dim as the tile is drawn: black, or in a Confluence the room's colour.
fn bare_ground(game: &Game, pos: (i32, i32), by: f32) -> Color {
    game.floor_element(pos).map_or(BLACK, |e| dimmed(super::element_color(e), ROOM_TINT * by))
}

/// The colour of a floor's walls.
fn wall_color(theme: Theme) -> Color {
    match theme {
        Theme::Caves
        | Theme::Undergrowth
        | Theme::Battlefield
        | Theme::TarPits
        | Theme::WolfDen
        | Theme::Warren
        | Theme::DragonHoard => CAVE_WALL_COLOR,
        Theme::TheProof | Theme::Trial(crate::theme::TrialFloor::Core) => CHAMBER_WALL_COLOR,
        _ => WALL_COLOR,
    }
}

/// The colour of a map tile's glyph for what the player knows of it;
/// None when it is not drawn. `sealed` is whether guardian seals still lock
/// the stairs, `theme` the floor's.
pub fn tile_color(tile: Tile, sight: Sight, sealed: bool, theme: Theme) -> Option<Color> {
    let (base, dim) = match tile {
        Tile::Wall => (wall_color(theme), DIM),
        Tile::Floor => (FLOOR_COLOR, DIM),
        Tile::Door => (DOOR_COLOR, DIM),
        Tile::Gate => (GATE_COLOR, STAIRS_DIM),
        Tile::Stairs => (if sealed { STAIRS_SEALED } else { STAIRS_OPEN }, STAIRS_DIM),
        Tile::Tomb => (TOMB_COLOR, DIM),
        Tile::Tree if theme == Theme::Paradise => (BLOSSOM_COLOR, DIM),
        Tile::Tree => (TREE_COLOR, DIM),
        Tile::Shallow => (SHALLOW_COLOR, DIM),
        Tile::Deep => (DEEP_COLOR, DIM),
        Tile::Chasm => (CHASM_COLOR, DIM),
        Tile::Altar => (ALTAR_COLOR, STAIRS_DIM),
        Tile::Table => (TABLE_COLOR, STAIRS_DIM),
        Tile::Plants => (PLANTS_COLOR, DIM),
        Tile::Trampled => (TRAMPLED_COLOR, DIM),
        Tile::CellDoor => (CELL_DOOR_COLOR, DIM),
        Tile::Embers => (EMBERS_COLOR, DIM),
        Tile::Stem => (STEM_COLOR, DIM),
        Tile::Heap => (HEAP_COLOR, DIM),
        Tile::Spring => (SPRING_COLOR, DIM),
        Tile::Bars => (BARS_COLOR, DIM),
        Tile::Tar => (TAR_COLOR, DIM),
        Tile::Web => (WEB_COLOR, DIM),
        Tile::Tunnel => (TUNNEL_COLOR, DIM),
        Tile::Cloud => (CLOUD_COLOR, DIM),
        Tile::Hedge => (HEDGE_COLOR, DIM),
        Tile::Coil => (COIL_COLOR, DIM),
        Tile::HighAltar => (HIGH_ALTAR_COLOR, DIM),
        Tile::Bone => (BONE_COLOR, DIM),
        Tile::Bed => (BED_COLOR, DIM),
        Tile::Rack => (RACK_COLOR, DIM),
        Tile::Bench => (BENCH_COLOR, DIM),
        Tile::Glass => (GLASS_COLOR, DIM),
        Tile::Flowers => (FLOWERS_COLOR, DIM),
        Tile::Egg => (EGG_COLOR, DIM),
        Tile::Pillar => (PILLAR_COLOR, DIM),
        Tile::StockedRack => (STOCKED_RACK_COLOR, DIM),
        Tile::Plate => (PLATE_COLOR, DIM),
        Tile::Camera => (CAMERA_COLOR, STAIRS_DIM),
        Tile::Machine | Tile::Console => (MACHINE_COLOR, DIM),
        Tile::Window => (WINDOW_COLOR, DIM),
        Tile::Belt(_) => (BELT_COLOR, DIM),
        Tile::Crate => (CRATE_COLOR, DIM),
        Tile::Crusher => (CRUSHER_COLOR, DIM),
        Tile::Shelf => (SHELF_COLOR, DIM),
        Tile::Chute => (CHUTE_COLOR, DIM),
        Tile::PowerCoil => (POWER_COIL_COLOR, DIM),
        Tile::Filter => (FILTER_COLOR, DIM),
        Tile::MainMachine => (MAIN_MACHINE_COLOR, STAIRS_DIM),
        Tile::StoppedMachine => (STOPPED_MACHINE_COLOR, DIM),
    };
    match sight {
        Sight::InView => Some(base),
        Sight::Remembered => Some(dimmed(base, dim)),
        Sight::Unknown => None,
    }
}

/// Draw the map in the layout's map area, zoomed and scrolled, as the
/// player knows it: tiles in view in full, remembered tiles dim, the
/// rest left black. Tiles outside the area are skipped; the panels drawn
/// afterwards cover any part-cell overhang.
pub fn draw_world(game: &Game, lay: &Layout, hover: Option<(i32, i32)>, path: Option<&[(i32, i32)]>) {
    let cw = lay.cell_w;
    let sealed = !game.stairs_open();
    for y in 0..game.map.height {
        for x in 0..game.map.width {
            if !lay.tile_visible((x, y)) {
                continue;
            }
            let tile = game.known_tile((x, y));
            let Some(color) = tile_color(tile, sight(game, (x, y)), sealed, game.theme) else { continue };
            if tile == Tile::Stairs {
                // A tinted cell behind the '>' so the stairs stand out
                // from across a room, and a bold glyph.
                lay.fill_cell((x, y), Color::new(color.r, color.g, color.b, STAIRS_TINT));
                lay.draw_glyph_bold(tile.glyph(), (x, y), color);
            } else {
                // An altar or a table with nothing left to give is plain stone.
                let spent = game.altar_at((x, y)) == Some(None) || game.table_at((x, y)) == Some(false);
                if let Some(ground) = ground_color(tile).filter(|_| !spent) {
                    lay.fill_cell((x, y), dimmed(ground, if game.in_view((x, y)) { 1.0 } else { DIM }));
                } else if game.floor_element((x, y)).is_some() {
                    lay.fill_cell((x, y), bare_ground(game, (x, y), if game.in_view((x, y)) { 1.0 } else { DIM }));
                }
                if let Tile::Belt(heading) = tile {
                    draw_belt(lay, (x, y), heading, color);
                } else if matches!(tile, Tile::Altar | Tile::Table | Tile::MainMachine) && !spent {
                    lay.draw_glyph_bold(tile.glyph(), (x, y), color);
                } else {
                    lay.draw_glyph(tile.glyph(), (x, y), if spent { dimmed(color, DIM) } else { color });
                }
            }
        }
    }
    draw_mulch_piles(game, lay);
    draw_floor_items(game, lay);
    draw_mimics(game, lay);
    draw_prizes(game, lay);
    draw_risers(game, lay);
    for &p in path.unwrap_or_default() {
        lay.fill_cell(p, PATH_COLOR);
    }
    if let Some(p) = hover {
        lay.fill_cell(p, HOVER_COLOR);
    }
    let me = game.player().pos;
    for actor in game.actors.iter().rev() {
        // Creatures are only ever drawn where the player can see, by
        // their own eyes or through the stairs' view.
        // A swallowed actor (creature batch 2) is inside its worm: not drawn.
        if actor.swallowed() || !lay.tile_visible(actor.pos) || !(actor.is_player() || game.in_view(actor.pos)) {
            continue;
        }
        // Creature batch 2: a buried creature is not drawn, nor is a mimic
        // (`draw_mimics` draws the gear it passes for).
        if game.out_of_sight(actor) && !actor.is_player() {
            continue;
        }
        let ground = ground_color(game.map.tile(actor.pos.0, actor.pos.1));
        lay.fill_cell(actor.pos, ground.unwrap_or_else(|| bare_ground(game, actor.pos, 1.0)));
        if game.map.tile(actor.pos.0, actor.pos.1) == Tile::Stairs {
            // Whoever stands on the stairs hides the '>': keep the tint,
            // so the player can tell they are on them.
            let c = if sealed { STAIRS_SEALED } else { STAIRS_OPEN };
            lay.fill_cell(actor.pos, Color::new(c.r, c.g, c.b, STAIRS_TINT));
        }
        let (x, y) = lay.cell_origin(actor.pos);
        let color = if actor.is_player() {
            PLAYER_COLOR
        } else if actor.allied() || actor.at_ease() {
            ALLY_COLOR
        } else if actor.is_at_peace() {
            CALM_COLOR
        } else {
            threat_color(game.shown_threat(actor))
        };
        // Player stealth: a dug-in player is drawn dimmed.
        let color = if actor.is_player() && game.player_drawn_dimmed() {
            Color::new(color.r * DIM, color.g * DIM, color.b * DIM, color.a)
        } else {
            color
        };
        if actor.bold() {
            lay.draw_glyph_bold(actor.glyph(), actor.pos, color);
        } else {
            lay.draw_glyph(actor.glyph(), actor.pos, color);
        }
        if !actor.is_player() && distance(actor.pos, me) == 1 && shows(Show::Outlines) {
            // Attackable: a faint outline round the cell, in its threat colour.
            lay.outline_cell(actor.pos, 1.0, Color::new(color.r, color.g, color.b, 0.55));
        }
        // t3ai: a tier 3 creature taking aim at your head: a red corner mark.
        if actor.rules.t3.t3ai_aim.is_some() {
            draw_triangle(vec2(x + cw - 6.0, y), vec2(x + cw, y), vec2(x + cw, y + 6.0), ENEMY_COLOR);
        }
        if shows_seal(actor) && shows(Show::SealMarks) {
            let s = (SEAL_MARK * lay.zoom).round().max(SEAL_MARK);
            draw_triangle(vec2(x, y), vec2(x + s, y), vec2(x, y + s), SEAL_COLOR);
        }
        if shows(Show::HealthBars) {
            draw_hp_bar(actor, lay, x, y);
        }
    }
    draw_plates(game, lay);
    draw_star_marks(game, lay);
    draw_blow_marks(game, lay);
}

/// A belt's tile: an arrowhead that says which way it runs.
fn draw_belt(lay: &Layout, at: (i32, i32), heading: Heading, color: Color) {
    let (x, y) = lay.cell_origin(at);
    let (middle, half) = (vec2(x + lay.cell_w / 2.0, y + lay.cell_h / 2.0), lay.cell_w.min(lay.cell_h) * 0.28);
    let (dx, dy) = heading.step();
    let along = vec2(dx as f32, dy as f32) * half;
    let aside = vec2(along.y, along.x);
    for side in [aside, -aside] {
        let (tail, tip) = (middle - along * 0.5 + side, middle + along * 0.5);
        draw_line(tail.x, tail.y, tip.x, tip.y, (1.5 * lay.zoom).max(1.0), color);
    }
}

/// A tile a star is about to land on: a box in the star's colour over
/// whoever stands there, fuller on its last turn. The 8 tiles round it get a
/// faint one.
fn draw_star_marks(game: &Game, lay: &Layout) {
    for (at, turns) in game.marked_tiles() {
        for y in at.1 - 1..=at.1 + 1 {
            for x in at.0 - 1..=at.0 + 1 {
                if lay.tile_visible((x, y)) && !game.map.is_solid((x, y)) {
                    let (width, alpha) = if (x, y) == at { (2.0, 1.0) } else { (1.0, 0.35) };
                    lay.outline_cell((x, y), width, Color::new(STAR_COLOR.r, STAR_COLOR.g, STAR_COLOR.b, alpha));
                }
            }
        }
        if lay.tile_visible(at) {
            let alpha = if turns <= 1 { 0.45 } else { 0.2 };
            lay.fill_cell(at, Color::new(STAR_COLOR.r, STAR_COLOR.g, STAR_COLOR.b, alpha));
        }
    }
}

/// The plates of an oddity boss's arena in their elements' colours, the lit
/// one brightest.
fn draw_plates(game: &Game, lay: &Layout) {
    for p in game.plates_seen().into_iter().filter(|p| lay.tile_visible(p.at)) {
        let c = element_color(p.element);
        let alpha = if p.lit.is_some() { 0.6 } else { 0.2 };
        lay.fill_cell(p.at, Color::new(c.r, c.g, c.b, alpha));
        if p.lit.is_some() {
            lay.outline_cell(p.at, 2.0, c);
        }
    }
}

/// The tiles a boss's charge, breath or stars hit next turn, a conqueror's
/// ship or a floor's machinery.
fn draw_blow_marks(game: &Game, lay: &Layout) {
    let boss = game.blow_marks().map(|(_, tiles)| tiles).unwrap_or_default();
    for at in boss.into_iter().chain(game.shelled_tiles()).chain(game.trial_marks()).filter(|t| lay.tile_visible(*t)) {
        lay.fill_cell(at, Color::new(BLOW_COLOR.r, BLOW_COLOR.g, BLOW_COLOR.b, 0.4));
        lay.outline_cell(at, 1.0, BLOW_COLOR);
    }
}

/// A boss's marks. GUESS.
const BLOW_COLOR: Color = Color::new(1.0, 0.35, 0.15, 1.0);

/// A falling star's mark. GUESS.
const STAR_COLOR: Color = Color::new(1.0, 0.45, 0.75, 1.0);

/// Side of the gold corner on a creature with a guardian seal, at zoom 1.
const SEAL_MARK: f32 = 6.0;
/// That corner's gold: deeper than the yellows of the player and of threat
/// colours. GUESS.
const SEAL_COLOR: Color = Color::new(1.0, 0.72, 0.1, 1.0);

/// Whether a creature is marked as carrying a guardian seal. A disguise hides
/// it, as it does in the sidebar.
pub fn shows_seal(actor: &Actor) -> bool {
    !actor.is_player() && !actor.disguised() && actor.body.has_seal()
}

/// How much of its colour something lying on `pos` keeps: all of it in
/// view, `DIM` on a remembered tile. None on an unexplored tile, where
/// it is not drawn.
fn item_dim(game: &Game, pos: (i32, i32)) -> Option<f32> {
    match sight(game, pos) {
        Sight::InView => Some(1.0),
        Sight::Remembered => Some(DIM),
        Sight::Unknown => None,
    }
}

/// Loose parts, gear and consumables. A tile with one thing shows its
/// glyph (a part's category glyph, a gear's own `GearDef::glyph`); several
/// parts, or parts and gear together, show '%'. Gear alone shows the top
/// item's glyph even when there are several, as gear glyphs say more than
/// a pile would. Consumables alone show the top stack: '!' in the potion's
/// look colour, '%' in the organ's creature colour; with parts or gear on
/// the tile too they join the pile. Remembered tiles show, dim, what was
/// last seen there (`game::last_seen`); unexplored ones nothing.
fn draw_floor_items(game: &Game, lay: &Layout) {
    let mut drawn: Vec<(i32, i32)> = Vec::new();
    // Walk backwards so the first thing met on a tile is the top one.
    let (parts, gear, consumables) = (game.known_parts(), game.known_gear(), game.known_consumables());
    let mulch = game.known_mulch();
    let tiles = parts.iter().rev().map(|(p, _)| *p);
    let tiles = tiles.chain(gear.iter().rev().map(|(p, _)| *p)).chain(consumables.iter().rev().map(|(p, _)| *p));
    for pos in tiles {
        if drawn.contains(&pos) || !lay.tile_visible(pos) {
            continue;
        }
        drawn.push(pos);
        let Some(by) = item_dim(game, pos) else { continue };
        let n_parts = parts.iter().filter(|(p, _)| *p == pos).count();
        let n_gear = gear.iter().filter(|(p, _)| *p == pos).count();
        let top_part = parts.iter().rev().find(|(p, _)| *p == pos).map(|(_, part)| *part);
        let top_gear = gear.iter().rev().find(|(p, _)| *p == pos).map(|(_, g)| *g);
        let top_consumable = consumables.iter().rev().find(|(p, _)| *p == pos).map(|(_, c)| *c);
        let (glyph, color) = match (top_part, top_gear, top_consumable) {
            (None, None, Some(c)) => (c.glyph(), super::consumable_ui::consumable_color(game, c)),
            (Some(part), None, None) if n_parts == 1 => item_look(part),
            // Item generation: coloured by quality (Chig 34).
            (None, Some(g), None) => (g.def.glyph, super::item_ui::gear_color(g)),
            _ => ('%', if n_gear > 0 { MIXED_PILE } else { ITEM_COLOR }),
        };
        lay.fill_cell(
            pos,
            if mulch.iter().any(|(p, _)| *p == pos) { dimmed(MULCH_BG, by) } else { bare_ground(game, pos, by) },
        );
        lay.draw_glyph(glyph, pos, dimmed(color, by));
    }
}

/// Creature batch 2: mimics, as the gear they pass for. Dim on remembered
/// tiles, like real gear.
fn draw_mimics(game: &Game, lay: &Layout) {
    for (pos, d) in game.known_mimics() {
        let Some(by) = item_dim(game, pos).filter(|_| lay.tile_visible(pos)) else { continue };
        lay.fill_cell(pos, bare_ground(game, pos, by));
        lay.draw_glyph(d.def.glyph, pos, dimmed(GEAR_COLOR, by));
    }
}

/// A vault's prizes and Paradise's treasures, each with the glyph of its kind
/// on a gold stand.
fn draw_prizes(game: &Game, lay: &Layout) {
    for (pos, g) in game.open_treasures() {
        let Some(by) = item_dim(game, pos).filter(|_| lay.tile_visible(pos)) else { continue };
        lay.fill_cell(pos, dimmed(PRIZE_BG, by));
        lay.draw_glyph(g.def.glyph, pos, dimmed(super::item_ui::gear_color(g), by));
    }
    for (pos, prize) in game.special.iter().flat_map(|s| &s.prizes) {
        let Some(by) = item_dim(game, *pos).filter(|_| lay.tile_visible(*pos)) else { continue };
        let (glyph, color) = match prize {
            Prize::Gear(g) => (g.def.glyph, super::item_ui::gear_color(g)),
            Prize::Part(p) => item_look(p),
        };
        lay.fill_cell(*pos, dimmed(PRIZE_BG, by));
        lay.draw_glyph(glyph, *pos, dimmed(color, by));
    }
}

/// Mulch piles: '*' in brown. Loose parts on the same tile draw over the
/// glyph but keep the brown background, so the pile still shows. Dim on
/// remembered tiles, not drawn on unexplored ones.
fn draw_mulch_piles(game: &Game, lay: &Layout) {
    for (pos, _) in game.known_mulch() {
        let Some(by) = item_dim(game, pos).filter(|_| lay.tile_visible(pos)) else { continue };
        lay.fill_cell(pos, bare_ground(game, pos, by));
        lay.draw_glyph('*', pos, dimmed(MULCH_COLOR, by));
    }
}

/// Creature batch 3 (rise again): a corpse that will get up, drawn as
/// its creature's glyph in grey where it fell. Dim on remembered tiles,
/// not drawn on unexplored ones.
fn draw_risers(game: &Game, lay: &Layout) {
    for (pos, glyph) in game.known_corpses() {
        let Some(by) = item_dim(game, pos).filter(|_| lay.tile_visible(pos)) else { continue };
        lay.fill_cell(pos, bare_ground(game, pos, by));
        lay.draw_glyph(glyph, pos, dimmed(CORPSE_COLOR, by));
    }
}

/// A corpse waiting to rise again (`draw_risers`).
const CORPSE_COLOR: Color = Color::new(0.55, 0.55, 0.55, 1.0);

fn item_look(part: &Part) -> (char, Color) {
    let (glyph, shade) = match part.category() {
        Category::Head => ('"', 1.15),
        Category::Structural => ('&', 0.85),
        Category::Limb => ('/', 1.0),
        Category::Appendage => (',', 1.1),
        Category::Extra => ('~', 1.2),
    };
    let c = ITEM_COLOR;
    (glyph, Color::new((c.r * shade).min(1.0), (c.g * shade).min(1.0), (c.b * shade).min(1.0), 1.0))
}

fn draw_hp_bar(actor: &Actor, lay: &Layout, x: f32, y: f32) {
    let (hp, max) = actor.body.parts.iter().fold((0, 0), |(h, m), p| (h + p.hp.max(0), m + p.max_hp()));
    if max <= 0 {
        return;
    }
    let frac = (hp as f32 / max as f32).clamp(0.0, 1.0);
    let bar_h = (HP_BAR_H * lay.zoom).round().max(HP_BAR_H);
    let bar_w = lay.cell_w - 2.0;
    let by = y + lay.cell_h - bar_h;
    draw_rectangle(x + 1.0, by, bar_w, bar_h, Color::new(0.2, 0.05, 0.05, 1.0));
    let fill = if frac > 0.6 {
        GOOD_COLOR
    } else if frac > 0.3 {
        HIGHLIGHT
    } else {
        ENEMY_COLOR
    };
    draw_rectangle(x + 1.0, by, bar_w * frac, bar_h, fill);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Color, b: Color) -> bool {
        (a.r - b.r).abs() < 1e-5 && (a.g - b.g).abs() < 1e-5 && (a.b - b.b).abs() < 1e-5
    }

    #[test]
    fn threat_color_endpoints_and_midpoint() {
        assert!(close(threat_color(0.0), THREAT_GREEN));
        assert!(close(threat_color(0.5), THREAT_YELLOW));
        assert!(close(threat_color(1.0), THREAT_RED));
        // Out of range clamps.
        assert!(close(threat_color(-1.0), THREAT_GREEN));
        assert!(close(threat_color(2.0), THREAT_RED));
        // A quarter of the way is halfway from green to yellow.
        let q = threat_color(0.25);
        assert!((q.r - (THREAT_GREEN.r + THREAT_YELLOW.r) / 2.0).abs() < 1e-5);
    }

    #[test]
    fn tiles_dim_out_of_view_and_vanish_when_unknown() {
        for tile in [
            Tile::Wall,
            Tile::Floor,
            Tile::Stairs,
            Tile::Door,
            Tile::Gate,
            Tile::Tomb,
            Tile::Tree,
            Tile::Shallow,
            Tile::Deep,
            Tile::Chasm,
            Tile::Altar,
            Tile::Table,
            Tile::Plants,
            Tile::Embers,
            Tile::Stem,
            Tile::Heap,
            Tile::Spring,
            Tile::Bars,
            Tile::Tar,
            Tile::HighAltar,
            Tile::Bone,
            Tile::Bed,
            Tile::Rack,
            Tile::Bench,
            Tile::Glass,
            Tile::Flowers,
            Tile::Egg,
            Tile::Pillar,
            Tile::StockedRack,
            Tile::Plate,
            Tile::Camera,
            Tile::Machine,
            Tile::Console,
            Tile::Window,
            Tile::Web,
            Tile::Tunnel,
            Tile::Trampled,
            Tile::CellDoor,
            Tile::Cloud,
            Tile::Hedge,
            Tile::Coil,
            Tile::Belt(Heading::East),
            Tile::Crate,
            Tile::Crusher,
            Tile::Shelf,
            Tile::Chute,
            Tile::PowerCoil,
            Tile::Filter,
            Tile::MainMachine,
            Tile::StoppedMachine,
        ] {
            let full = tile_color(tile, Sight::InView, false, Theme::Halls).unwrap();
            let dim = tile_color(tile, Sight::Remembered, false, Theme::Halls).unwrap();
            assert!(dim.r < full.r && dim.g < full.g && dim.b < full.b, "{tile:?} is dimmer out of view");
            assert_eq!(tile_color(tile, Sight::Unknown, false, Theme::Halls), None);
        }
        assert!(close(
            tile_color(Tile::Wall, Sight::Remembered, false, Theme::Halls).unwrap(),
            dimmed(WALL_COLOR, DIM)
        ));
        assert_eq!(tile_color(Tile::Wall, Sight::InView, false, Theme::Caves), Some(CAVE_WALL_COLOR));
        // Sealed and open stairs look different; other tiles do not care.
        assert_ne!(
            tile_color(Tile::Stairs, Sight::InView, true, Theme::Halls),
            tile_color(Tile::Stairs, Sight::InView, false, Theme::Halls)
        );
        assert_eq!(
            tile_color(Tile::Wall, Sight::InView, true, Theme::Halls),
            tile_color(Tile::Wall, Sight::InView, false, Theme::Halls)
        );
    }

    #[test]
    fn sight_follows_the_field_of_view() {
        let g = Game::new(5);
        assert_eq!(sight(&g, g.player().pos), Sight::InView);
        // The stairs show themselves from the first turn.
        assert!(!g.player_sees(g.stairs.unwrap()));
        assert_eq!(sight(&g, g.stairs.unwrap()), Sight::InView);
        let dark = (0..g.map.height)
            .flat_map(|y| (0..g.map.width).map(move |x| (x, y)))
            .find(|p| g.map.is_walkable(p.0, p.1) && !g.has_explored(*p))
            .expect("a floor tile never seen");
        assert_eq!(sight(&g, dark), Sight::Unknown);
        let mut g = g;
        let i = g.map.index(dark).unwrap();
        g.explored[i] = true;
        assert_eq!(sight(&g, dark), Sight::Remembered);
    }

    #[test]
    fn threat_words() {
        assert_eq!(threat_word(0.0), "weak");
        assert_eq!(threat_word(0.5), "even");
        assert_eq!(threat_word(1.0), "strong");
    }
}
