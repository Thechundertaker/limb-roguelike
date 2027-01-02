//! Drawing and UI screens. Shared layout constants, colours and helpers live
//! here, along with the per-frame `Layout` (panel sizes, zoom and camera);
//! each screen has its own module.

pub mod abilities;
pub mod attack_menu;
pub mod body_screen;
pub mod code_screen;
pub mod boss_picks;
pub mod consumable_ui;
pub mod customise;
pub mod death;
pub mod element_chart;
pub mod cutscene;
pub mod ending;
pub mod element_ui;
pub mod encyclopedia;
pub mod hits;
pub mod inspect;
pub mod item_ui;
pub mod keys_screen;
pub mod keywords;
pub mod main_menu;
pub mod message_log;
pub mod prefs;
pub mod ranged;
pub mod run_info;
pub mod scale;
pub mod scores_screen;
pub mod sidebar;
pub mod slot_menu;
pub mod slot_view;
pub mod sound_screen;
pub mod graft_table;
pub mod special_ui;
pub mod stairs_menu;
pub mod swap_compare;
pub mod title;
pub mod tutorial_box;
pub mod world;
pub mod wuxing;

use crate::input::{is_key_down, is_key_pressed};
use macroquad::prelude::*;

use scale::{draw_text, measure_text, mouse_position};

use crate::body::{Body, Grip, Part, PartId};
use crate::element::Element;
use crate::game::Action;
use crate::items::Gear;
use crate::touch;
use element_ui::{part_color, shown_element};

/// Base tile size at zoom 1.0. The map is drawn at `zoom` times this.
pub const CELL_W: f32 = 16.0;
pub const CELL_H: f32 = 22.0;
/// Map glyph size at zoom 1.0; scales with the zoom.
pub const FONT_SIZE: f32 = 22.0;
/// Default sidebar width; the player can drag it wider or narrower.
pub const SIDEBAR_W: f32 = 320.0;
/// Default message-log lines; the log shows as many as fit its height.
pub const LOG_LINES: usize = 6;
pub const LOG_LINE_H: f32 = 20.0;
/// Padding above and below the log's lines.
pub const LOG_PAD: f32 = 16.0;
/// Default log height.
pub const LOG_H: f32 = LOG_LINES as f32 * LOG_LINE_H + LOG_PAD;
/// Default window size: the 60x25 floor at zoom 1 plus the panels.
pub const WINDOW_W: f32 = 60.0 * CELL_W + SIDEBAR_W;
pub const WINDOW_H: f32 = 25.0 * CELL_H + LOG_H;

/// Most zoomed in: twice the base tile size.
pub const MAX_ZOOM: f32 = 2.0;
/// Zoom factor per wheel notch or +/- press. GUESS: 1.15 feels smooth
/// without needing many presses to cross the range.
pub const ZOOM_STEP: f32 = 1.15;
/// Smallest sidebar. GUESS: narrower than this and the stats lines clip.
pub const MIN_SIDEBAR_W: f32 = 240.0;
/// Smallest map area, each way, when dragging panels. GUESS.
pub const MIN_MAP_W: f32 = 240.0;
/// GUESS: tall enough for the sidebar's header and controls.
pub const MIN_MAP_H: f32 = 320.0;
/// Smallest log: two lines.
pub const MIN_LOG_H: f32 = 2.0 * LOG_LINE_H + LOG_PAD;
/// How close (px) to a panel border the mouse must be to drag it.
pub const BORDER_GRAB: f32 = 4.0;

/// The same for a finger, which is wider than a mouse's arrow. GUESS.
pub const FINGER_GRAB: f32 = 12.0;

/// A draggable panel border.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Border {
    /// Between the map and the sidebar (drag left/right).
    Sidebar,
    /// Between the map/sidebar and the message log (drag up/down).
    Log,
}

/// Clamp panel sizes so the map, sidebar and log all keep a usable size
/// in a `screen_w` x `screen_h` window. Returns `(sidebar_w, log_h)`.
pub fn clamp_panels(screen_w: f32, screen_h: f32, sidebar_w: f32, log_h: f32) -> (f32, f32) {
    let max_side = (screen_w - MIN_MAP_W).max(MIN_SIDEBAR_W);
    let max_log = (screen_h - MIN_MAP_H).max(MIN_LOG_H);
    (sidebar_w.clamp(MIN_SIDEBAR_W, max_side), log_h.clamp(MIN_LOG_H, max_log))
}

/// `(min, max)` zoom for a map of `map_w` x `map_h` tiles in an area of
/// `area_w` x `area_h` px. Most zoomed out is where the whole floor just
/// fits (never more than `MAX_ZOOM`).
pub fn zoom_limits(area_w: f32, area_h: f32, map_w: i32, map_h: i32) -> (f32, f32) {
    let fit = (area_w / (map_w.max(1) as f32 * CELL_W)).min(area_h / (map_h.max(1) as f32 * CELL_H));
    (fit.clamp(0.05, MAX_ZOOM), MAX_ZOOM)
}

/// Zoom `steps` notches in (positive) or out (negative) from `zoom`,
/// stopping at 1.0 on the way past it so the base size is easy to get
/// back to.
pub fn step_zoom(zoom: f32, steps: i32, min: f32, max: f32) -> f32 {
    let zoom = zoom.clamp(min, max);
    let new = (zoom * ZOOM_STEP.powi(steps)).clamp(min, max);
    let crosses = (zoom < 0.999 && new > 1.001) || (zoom > 1.001 && new < 0.999);
    if crosses && (min..=max).contains(&1.0) {
        1.0
    } else {
        new
    }
}

/// Screen offset of the map along one axis. If the map (`map_px` long)
/// fits in the area (`area` long) it is centred and does not move;
/// otherwise the camera centres on `focus` (px from the map's start),
/// clamped so no space shows past the map's edges.
pub fn camera_axis(area: f32, map_px: f32, focus: f32) -> f32 {
    if map_px <= area {
        ((area - map_px) / 2.0).floor()
    } else {
        (area / 2.0 - focus).clamp(area - map_px, 0.0).floor()
    }
}

/// Where everything goes this frame: panel rectangles, zoom and camera.
/// The map area is the top left, the sidebar is to its right, and the
/// message log runs along the bottom under both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub screen_w: f32,
    pub screen_h: f32,
    /// Size of the map area (it starts at 0, 0).
    pub map_area_w: f32,
    pub map_area_h: f32,
    pub sidebar_x: f32,
    pub sidebar_w: f32,
    pub log_y: f32,
    pub log_h: f32,
    pub zoom: f32,
    pub cell_w: f32,
    pub cell_h: f32,
    pub font: f32,
    /// Screen position of tile (0, 0)'s top-left corner.
    pub origin: (f32, f32),
    pub map_w: i32,
    pub map_h: i32,
}

impl Layout {
    /// Lay out a `screen_w` x `screen_h` window for a `map_w` x `map_h`
    /// floor, with the camera on `focus` (the player's tile).
    pub fn new(
        screen: (f32, f32),
        settings: &crate::settings::Settings,
        map_size: (i32, i32),
        focus: (i32, i32),
    ) -> Layout {
        let (screen_w, screen_h) = screen;
        let (map_w, map_h) = map_size;
        let (sidebar_w, log_h) = clamp_panels(screen_w, screen_h, settings.sidebar_w, settings.log_h);
        let map_area_w = (screen_w - sidebar_w).max(1.0);
        let map_area_h = (screen_h - log_h).max(1.0);
        let (zmin, zmax) = zoom_limits(map_area_w, map_area_h, map_w, map_h);
        // The saved zoom is of real pixels, so a bigger text size leaves
        // the map's tiles as they are (but see `zoom_unit`).
        let zoom = (settings.zoom / scale::zoom_unit()).clamp(zmin, zmax);
        let (cell_w, cell_h) = (CELL_W * zoom, CELL_H * zoom);
        let ox = camera_axis(map_area_w, map_w as f32 * cell_w, (focus.0 as f32 + 0.5) * cell_w);
        let oy = camera_axis(map_area_h, map_h as f32 * cell_h, (focus.1 as f32 + 0.5) * cell_h);
        Layout {
            screen_w,
            screen_h,
            map_area_w,
            map_area_h,
            sidebar_x: map_area_w,
            sidebar_w,
            log_y: map_area_h,
            log_h,
            zoom,
            cell_w,
            cell_h,
            font: (FONT_SIZE * zoom).round().max(6.0),
            origin: (ox, oy),
            map_w,
            map_h,
        }
    }

    /// The `(min, max)` zoom for this layout's map area.
    pub fn zoom_limits(&self) -> (f32, f32) {
        zoom_limits(self.map_area_w, self.map_area_h, self.map_w, self.map_h)
    }

    pub fn in_map_area(&self, x: f32, y: f32) -> bool {
        x >= 0.0 && y >= 0.0 && x < self.map_area_w && y < self.map_area_h
    }

    /// The map tile under screen point `(x, y)`, if the point is in the
    /// map area and on the map.
    pub fn tile_at(&self, x: f32, y: f32) -> Option<(i32, i32)> {
        if !self.in_map_area(x, y) {
            return None;
        }
        let tx = ((x - self.origin.0) / self.cell_w).floor() as i32;
        let ty = ((y - self.origin.1) / self.cell_h).floor() as i32;
        (tx >= 0 && ty >= 0 && tx < self.map_w && ty < self.map_h).then_some((tx, ty))
    }

    /// The rectangle (x, y, w, h) in which a panel border can be grabbed.
    pub fn border_grab(&self, border: Border) -> (f32, f32, f32, f32) {
        let near = if touch::on() { FINGER_GRAB } else { BORDER_GRAB };
        match border {
            Border::Log => (0.0, self.log_y - near, self.screen_w, 2.0 * near),
            Border::Sidebar => (self.sidebar_x - near, 0.0, 2.0 * near, self.log_y),
        }
    }

    /// The panel border within grabbing distance of `(x, y)`, if any.
    pub fn border_at(&self, x: f32, y: f32) -> Option<Border> {
        [Border::Log, Border::Sidebar].into_iter().find(|b| {
            let (left, top, w, h) = self.border_grab(*b);
            x >= left && x <= left + w && y >= top && y <= top + h
        })
    }

    /// Message-log lines that fit in the log.
    pub fn log_lines(&self) -> usize {
        ((self.log_h - LOG_PAD) / LOG_LINE_H).floor().max(1.0) as usize
    }

    /// Screen position of a tile's top-left corner.
    pub fn cell_origin(&self, pos: (i32, i32)) -> (f32, f32) {
        (self.origin.0 + pos.0 as f32 * self.cell_w, self.origin.1 + pos.1 as f32 * self.cell_h)
    }

    /// True if any of the tile shows in the map area.
    pub fn tile_visible(&self, pos: (i32, i32)) -> bool {
        let (x, y) = self.cell_origin(pos);
        x + self.cell_w > 0.0 && y + self.cell_h > 0.0 && x < self.map_area_w && y < self.map_area_h
    }

    /// Draw one character centred in a map cell, at the zoomed font size.
    pub fn draw_glyph(&self, ch: char, pos: (i32, i32), color: Color) {
        self.draw_glyph_at(ch, pos, 0.0, &[0.0], color);
    }

    /// A glyph drawn twice, 1px apart, to look bold (size 5 creatures).
    pub fn draw_glyph_bold(&self, ch: char, pos: (i32, i32), color: Color) {
        self.draw_glyph_at(ch, pos, 0.5, &[0.0, 1.0], color);
    }

    /// Draw a glyph centred in its cell, moved `back` px left, once per x
    /// offset in `shifts`.
    fn draw_glyph_at(&self, ch: char, pos: (i32, i32), back: f32, shifts: &[f32], color: Color) {
        let (x, y) = self.cell_origin(pos);
        let mut buf = [0u8; 4];
        let s: &str = ch.encode_utf8(&mut buf);
        let dims = measure_text(s, None, self.font as u16, 1.0);
        let left = x + (self.cell_w - dims.width) / 2.0 - back;
        for dx in shifts {
            draw_text(s, left + dx, y + self.cell_h * 0.75, self.font, color);
        }
    }

    /// Fill a map cell with one colour.
    pub fn fill_cell(&self, pos: (i32, i32), color: Color) {
        let (x, y) = self.cell_origin(pos);
        draw_rectangle(x, y, self.cell_w, self.cell_h, color);
    }

    /// A rectangle outline `t` px thick just inside a map cell.
    pub fn outline_cell(&self, pos: (i32, i32), t: f32, c: Color) {
        let (x, y) = self.cell_origin(pos);
        let (w, h) = (self.cell_w, self.cell_h);
        draw_rectangle(x, y, w, t, c);
        draw_rectangle(x, y + h - t, w, t, c);
        draw_rectangle(x, y, t, h, c);
        draw_rectangle(x + w - t, y, t, h, c);
    }
}

/// Cut `text` with a trailing ".." so it fits in `max_w` pixels at font
/// size `size`.
pub fn clip_text(text: &str, max_w: f32, size: f32) -> String {
    // What is said to fingers can be shorter, or longer.
    let text = &*crate::touch::worded(text);
    let w = |s: &str| measure_text(s, None, size as u16, 1.0).width;
    if w(text) <= max_w {
        return text.to_string();
    }
    let mut s = text.to_string();
    while !s.is_empty() && w(&format!("{s}..")) > max_w {
        s.pop();
    }
    if s.is_empty() {
        s
    } else {
        format!("{s}..")
    }
}

pub const WALL_COLOR: Color = Color::new(0.55, 0.55, 0.60, 1.0);
/// The rock of Caves, warmer than built walls. GUESS.
pub const CAVE_WALL_COLOR: Color = Color::new(0.64, 0.50, 0.38, 1.0);
/// Floor in view. Bright enough that the same dots dimmed (`world::DIM`)
/// on remembered tiles can still be made out.
pub const FLOOR_COLOR: Color = Color::new(0.34, 0.34, 0.41, 1.0);
/// A closed door in the tutorial: a wooden orange-brown.
pub const DOOR_COLOR: Color = Color::new(0.85, 0.6, 0.3, 1.0);
pub const TEXT_COLOR: Color = Color::new(0.85, 0.85, 0.85, 1.0);
pub const DIM_TEXT: Color = Color::new(0.55, 0.55, 0.55, 1.0);
pub const HIGHLIGHT: Color = Color::new(1.0, 0.95, 0.4, 1.0);
pub const PLAYER_COLOR: Color = Color::new(1.0, 0.95, 0.4, 1.0);
pub const ENEMY_COLOR: Color = Color::new(1.0, 0.35, 0.3, 1.0);
pub const ITEM_COLOR: Color = Color::new(0.75, 0.45, 0.85, 1.0);
/// Mulch piles and the mulch counter: an earthy brown.
pub const MULCH_COLOR: Color = Color::new(0.72, 0.52, 0.28, 1.0);
/// Weapons, armour and ammo (on the floor and in lists): a cool steel blue,
/// apart from the purple of loose parts.
pub const GEAR_COLOR: Color = Color::new(0.55, 0.78, 0.95, 1.0);
/// The stairs while guardian seals lock them: a warning orange.
pub const STAIRS_SEALED: Color = Color::new(1.0, 0.55, 0.2, 1.0);
/// The stairs once they can be taken: a bright cyan no other glyph uses.
pub const STAIRS_OPEN: Color = Color::new(0.35, 1.0, 0.95, 1.0);
pub const GOOD_COLOR: Color = Color::new(0.45, 0.85, 0.45, 1.0);
/// Good statuses (consumables: flourishing, kindled, ...) in the sidebar
/// and the hover panel: a soft mint, apart from the HP green, the warning
/// yellow of harmful statuses and the bright cyan of the open stairs.
/// GUESS.
pub const BOON_COLOR: Color = Color::new(0.5, 0.9, 0.75, 1.0);

// ---- Element colours (handoff section 10) ----
// Chosen apart from the open stairs' cyan, the sealed stairs' orange and
// mulch brown, and from the red, green and yellow the UI already uses.

/// Wood: a fresh leaf green, more yellow than `GOOD_COLOR`. GUESS.
pub const WOOD_COLOR: Color = Color::new(0.6, 0.9, 0.2, 1.0);
/// Fire: a flame red-orange, redder than the sealed stairs' orange and
/// more orange than `ENEMY_COLOR`. GUESS.
pub const FIRE_COLOR: Color = Color::new(1.0, 0.4, 0.1, 1.0);
/// Earth: a pale sand yellow, lighter than mulch brown. GUESS.
pub const EARTH_COLOR: Color = Color::new(0.93, 0.83, 0.5, 1.0);
/// Metal: a cool silver with a touch of blue, brighter than the text
/// grey. GUESS.
pub const METAL_COLOR: Color = Color::new(0.8, 0.82, 1.0, 1.0);
/// Water: a deep blue, darker than the open stairs' cyan and the gear
/// steel blue. GUESS.
pub const WATER_COLOR: Color = Color::new(0.3, 0.5, 1.0, 1.0);
/// Lightning: an electric magenta. GUESS.
pub const LIGHTNING_COLOR: Color = Color::new(1.0, 0.4, 0.9, 1.0);

/// The colour an element's word is drawn in.
pub fn element_color(e: Element) -> Color {
    match e {
        Element::Wood => WOOD_COLOR,
        Element::Fire => FIRE_COLOR,
        Element::Earth => EARTH_COLOR,
        Element::Metal => METAL_COLOR,
        Element::Water => WATER_COLOR,
        Element::Lightning => LIGHTNING_COLOR,
    }
}

pub const HOVER_COLOR: Color = Color::new(1.0, 1.0, 1.0, 0.12);
pub const PATH_COLOR: Color = Color::new(0.4, 0.7, 1.0, 0.18);
pub const PANEL_BG: Color = Color::new(0.06, 0.06, 0.08, 1.0);
pub const PANEL_BORDER: Color = Color::new(0.45, 0.45, 0.5, 1.0);
/// Panel borders at rest: faint, brightening to `HIGHLIGHT` under the
/// mouse to show they can be dragged.
pub const BORDER_FAINT: Color = Color::new(0.45, 0.45, 0.5, 0.6);
pub const SELECT_BG: Color = Color::new(0.3, 0.3, 0.45, 0.6);

/// "hand" for a part named "ape hand" on an ape: the name without the
/// species, if it starts with it.
pub fn short_part_name<'a>(part: &'a str, species: &str) -> &'a str {
    part.strip_prefix(species).map_or(part, str::trim_start)
}

/// Which hands hold a grip, for the UI: "human hand", or with several
/// hands of the same name on the body, numbered in body order: "human
/// hand 1", "human hand 1 + 2". Unknown ids are skipped.
pub fn hand_names(body: &Body, hands: &[PartId]) -> String {
    let all = body.hands();
    let mut out: Vec<String> = Vec::new();
    let mut last_name = "";
    for id in hands {
        let Some(p) = body.part(*id) else { continue };
        let same: Vec<PartId> =
            all.iter().copied().filter(|h| body.part(*h).is_some_and(|q| q.name() == p.name())).collect();
        let num = same.iter().position(|h| h == id).map(|i| i + 1);
        let label = match num {
            Some(n) if same.len() > 1 => {
                if p.name() == last_name {
                    n.to_string()
                } else {
                    format!("{} {n}", p.name())
                }
            }
            _ => p.name().to_string(),
        };
        last_name = p.name();
        out.push(label);
    }
    out.join(" + ")
}

/// What a body holds: each grip with the hands holding it, in body order.
pub fn held(body: &Body) -> Vec<(&Grip, String)> {
    body.grips.iter().map(|g| (g, hand_names(body, &g.hands))).collect()
}

/// What a body wears: each piece of armour with the part wearing it.
pub fn worn(body: &Body) -> Vec<(&Gear, &Part)> {
    body.parts.iter().flat_map(|p| p.worn().map(move |a| (a, p))).collect()
}

/// What a modal screen wants after handling a frame of input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenResult {
    /// Keep the screen open.
    Stay,
    /// Close the screen.
    Close,
    /// Perform this player action. The body screen stays open afterwards;
    /// the attack menu closes.
    Act(Action),
}

/// A filled panel with a border, for overlays.
pub fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, PANEL_BG);
    draw_rectangle_lines(x, y, w, h, 2.0, PANEL_BORDER);
}

/// Where a screen's selection is, only to tell when it moved (it makes the
/// menus' small sound).
pub fn spot(selection: impl std::fmt::Debug) -> String {
    format!("{selection:?}")
}

/// True if the mouse is inside the rectangle.
pub fn mouse_in(x: f32, y: f32, w: f32, h: f32) -> bool {
    let (mx, my) = mouse_position();
    mx >= x && mx < x + w && my >= y && my < y + h
}

/// The letter keys, a to z.
pub const LETTER_KEYS: [KeyCode; 26] = [
    KeyCode::A,
    KeyCode::B,
    KeyCode::C,
    KeyCode::D,
    KeyCode::E,
    KeyCode::F,
    KeyCode::G,
    KeyCode::H,
    KeyCode::I,
    KeyCode::J,
    KeyCode::K,
    KeyCode::L,
    KeyCode::M,
    KeyCode::N,
    KeyCode::O,
    KeyCode::P,
    KeyCode::Q,
    KeyCode::R,
    KeyCode::S,
    KeyCode::T,
    KeyCode::U,
    KeyCode::V,
    KeyCode::W,
    KeyCode::X,
    KeyCode::Y,
    KeyCode::Z,
];

/// The letter key pressed this frame, as 0 for 'a', 1 for 'b' and so on.
pub fn letter_pressed() -> Option<usize> {
    LETTER_KEYS.iter().position(|k| is_key_pressed(*k))
}

/// The digit keys 1 to 9.
pub const DIGIT_KEYS: [KeyCode; 9] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
];

/// The digit key 1 to 9 pressed this frame, as 0 for '1'.
pub fn digit_pressed() -> Option<usize> {
    DIGIT_KEYS.iter().position(|k| is_key_pressed(*k))
}

/// Whether either Shift key is held.
pub fn shift_down() -> bool {
    is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift)
}

/// True if any of `keys` was pressed this frame.
pub fn any_pressed(keys: &[KeyCode]) -> bool {
    keys.iter().any(|k| is_key_pressed(*k))
}

/// The 8 directions and their keys: arrows, numpad, and QWE / AD / ZXC.
pub const DIRECTION_KEYS: [(KeyCode, (i32, i32)); 20] = [
    (KeyCode::Up, (0, -1)),
    (KeyCode::Down, (0, 1)),
    (KeyCode::Left, (-1, 0)),
    (KeyCode::Right, (1, 0)),
    (KeyCode::Kp8, (0, -1)),
    (KeyCode::Kp2, (0, 1)),
    (KeyCode::Kp4, (-1, 0)),
    (KeyCode::Kp6, (1, 0)),
    (KeyCode::Kp7, (-1, -1)),
    (KeyCode::Kp9, (1, -1)),
    (KeyCode::Kp1, (-1, 1)),
    (KeyCode::Kp3, (1, 1)),
    (KeyCode::W, (0, -1)),
    (KeyCode::X, (0, 1)),
    (KeyCode::A, (-1, 0)),
    (KeyCode::D, (1, 0)),
    (KeyCode::Q, (-1, -1)),
    (KeyCode::E, (1, -1)),
    (KeyCode::Z, (-1, 1)),
    (KeyCode::C, (1, 1)),
];

/// The direction key tapped this frame (no held repeat).
pub fn direction_tapped() -> Option<(i32, i32)> {
    DIRECTION_KEYS.iter().find(|(k, _)| is_key_pressed(*k)).map(|(_, d)| *d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn settings(zoom: f32) -> Settings {
        Settings { zoom, ..Settings::default() }
    }

    #[test]
    fn zoom_out_stops_where_the_floor_fits() {
        // 960x550 area holds a 60x25 floor exactly at zoom 1.
        let (min, max) = zoom_limits(960.0, 550.0, 60, 25);
        assert!((min - 1.0).abs() < 1e-5);
        assert_eq!(max, MAX_ZOOM);
        // Twice the room: the floor fits at 2x, and min never passes max.
        let (min, _) = zoom_limits(1920.0, 1100.0, 60, 25);
        assert_eq!(min, MAX_ZOOM);
        let (min, _) = zoom_limits(480.0, 550.0, 60, 25);
        assert!((min - 0.5).abs() < 1e-5);
    }

    #[test]
    fn step_zoom_clamps_and_snaps_to_one() {
        assert_eq!(step_zoom(1.9, 3, 0.5, 2.0), 2.0);
        assert_eq!(step_zoom(0.6, -3, 0.5, 2.0), 0.5);
        assert_eq!(step_zoom(0.95, 1, 0.5, 2.0), 1.0);
        assert_eq!(step_zoom(1.1, -1, 0.5, 2.0), 1.0);
        assert!((step_zoom(1.0, 1, 0.5, 2.0) - ZOOM_STEP).abs() < 1e-5);
        // 1.0 out of range: no snap.
        assert!(step_zoom(1.3, -1, 1.2, 2.0) >= 1.2);
    }

    #[test]
    fn camera_centres_a_small_map_and_follows_in_a_big_one() {
        // Fits: centred, independent of focus.
        assert_eq!(camera_axis(1000.0, 800.0, 10.0), 100.0);
        assert_eq!(camera_axis(1000.0, 800.0, 790.0), 100.0);
        // Bigger: focus centred...
        assert_eq!(camera_axis(1000.0, 2000.0, 1000.0), -500.0);
        // ...but clamped at the map's start and end.
        assert_eq!(camera_axis(1000.0, 2000.0, 100.0), 0.0);
        assert_eq!(camera_axis(1000.0, 2000.0, 1990.0), -1000.0);
    }

    #[test]
    fn panels_are_clamped() {
        let (s, l) = clamp_panels(1280.0, 670.0, 10.0, 5000.0);
        assert_eq!(s, MIN_SIDEBAR_W);
        assert_eq!(l, 670.0 - MIN_MAP_H);
        let (s, l) = clamp_panels(1280.0, 670.0, 5000.0, 1.0);
        assert_eq!(s, 1280.0 - MIN_MAP_W);
        assert_eq!(l, MIN_LOG_H);
    }

    #[test]
    fn mouse_picking_inverts_drawing() {
        // Zoomed in, player near the middle of a 60x25 floor.
        let lay = Layout::new((1280.0, 670.0), &settings(2.0), (60, 25), (30, 12));
        assert_eq!(lay.cell_w, 32.0);
        for pos in [(30, 12), (25, 10), (36, 15)] {
            let (x, y) = lay.cell_origin(pos);
            assert_eq!(lay.tile_at(x + 1.0, y + 1.0), Some(pos));
            assert_eq!(lay.tile_at(x + lay.cell_w - 1.0, y + lay.cell_h - 1.0), Some(pos));
        }
        // The player's tile is (about) in the middle of the map area.
        let (px, py) = lay.cell_origin((30, 12));
        assert!((px + lay.cell_w / 2.0 - lay.map_area_w / 2.0).abs() <= 1.0);
        assert!((py + lay.cell_h / 2.0 - lay.map_area_h / 2.0).abs() <= 1.0);
        // Points in the sidebar or the log are not on the map, even where
        // zoomed-in tiles would be drawn under them.
        assert_eq!(lay.tile_at(lay.sidebar_x + 2.0, 10.0), None);
        assert_eq!(lay.tile_at(10.0, lay.log_y + 2.0), None);
    }

    #[test]
    fn camera_clamps_at_the_corner() {
        let lay = Layout::new((1280.0, 670.0), &settings(2.0), (60, 25), (0, 0));
        assert_eq!(lay.origin, (0.0, 0.0));
        assert_eq!(lay.tile_at(1.0, 1.0), Some((0, 0)));
        let lay = Layout::new((1280.0, 670.0), &settings(2.0), (60, 25), (59, 24));
        let (x, y) = lay.cell_origin((59, 24));
        assert_eq!(x + lay.cell_w, lay.map_area_w.floor());
        assert!((y + lay.cell_h - lay.map_area_h).abs() <= 1.0);
    }

    #[test]
    fn zoomed_out_floor_is_still() {
        // A big window: the floor fits at the smallest zoom, wherever the player is.
        let a = Layout::new((1600.0, 1000.0), &settings(0.1), (60, 25), (1, 1));
        let b = Layout::new((1600.0, 1000.0), &settings(0.1), (60, 25), (58, 23));
        assert_eq!(a.origin, b.origin);
        assert!(a.map_w as f32 * a.cell_w <= a.map_area_w + 0.01);
        assert!(a.map_h as f32 * a.cell_h <= a.map_area_h + 0.01);
    }

    #[test]
    fn borders_are_found() {
        let lay = Layout::new((1280.0, 670.0), &settings(1.0), (60, 25), (5, 5));
        assert_eq!(lay.border_at(lay.sidebar_x + 2.0, 100.0), Some(Border::Sidebar));
        assert_eq!(lay.border_at(100.0, lay.log_y - 3.0), Some(Border::Log));
        assert_eq!(lay.border_at(100.0, 100.0), None);
        assert_eq!(lay.log_lines(), LOG_LINES);
    }

    #[test]
    fn hand_names_number_matching_hands() {
        use crate::body::{human, IdGen};
        use crate::items::{Gear, GREATSWORD, HELMET, KNIFE};
        let mut ids = IdGen::default();
        let mut body = human(&mut ids);
        let hands = body.hands();
        assert_eq!(hands.len(), 2);
        assert_eq!(hand_names(&body, &hands[1..]), "human hand 2");
        assert_eq!(hand_names(&body, &hands), "human hand 1 + 2");
        assert_eq!(hand_names(&body, &[9999]), "");

        let knife = Gear::new(ids.next(), &KNIFE);
        body.hold(hands[0], knife).unwrap();
        let h = held(&body);
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].1, "human hand 1");
        // A two-hand sword takes both, and the knife comes back.
        let sword = Gear::new(ids.next(), &GREATSWORD);
        assert_eq!(body.hold(hands[0], sword).unwrap().len(), 1);
        assert_eq!(held(&body)[0].1, "human hand 1 + 2");

        assert!(worn(&body).is_empty());
        let head = body.parts.iter().find(|p| p.name() == "human head").unwrap().id;
        body.wear(head, Gear::new(ids.next(), &HELMET)).unwrap();
        let w = worn(&body);
        assert_eq!((w[0].0.def.name, w[0].1.name()), ("helmet", "human head"));
    }
}
