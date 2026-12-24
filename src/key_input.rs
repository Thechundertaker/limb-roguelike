//! Reading the keyboard and the mouse.

use super::*;

/// The 8-direction key pressed (or held) this frame: arrows, numpad, or
/// QWE / AD / ZXC.
pub(super) fn direction_pressed() -> Option<(i32, i32)> {
    ui::DIRECTION_KEYS.iter().find(|(key, _)| is_key_pressed(*key) || key_repeat(*key)).map(|(_, d)| *d)
}

/// `shift` is whether Shift is held: Shift+Period is '>', the stairs
/// key, not a wait.
pub(super) fn wait_pressed(shift: bool) -> bool {
    let keys: &[KeyCode] =
        if shift { &[KeyCode::S, KeyCode::Kp5] } else { &[KeyCode::S, KeyCode::Period, KeyCode::Kp5] };
    keys.iter().any(|k| is_key_pressed(*k) || key_repeat(*k))
}

/// Whether the player asked for the stairs this frame: '>' (typed, so it
/// works on keyboard layouts where it is not Shift+Period, or Shift+Period
/// itself), or Enter while standing on the stairs. Enter anywhere else does
/// nothing, so it cannot waste a turn.
pub(super) fn stairs_pressed(typed_stairs: bool, shift: bool, on_stairs: bool) -> bool {
    let key = shift && is_key_pressed(KeyCode::Period);
    let enter = on_stairs && ui::any_pressed(&[KeyCode::Enter, KeyCode::KpEnter]);
    typed_stairs || key || enter
}

/// The keys known by the character they type, which is on another key on
/// some keyboard layouts.
#[derive(Clone, Copy, Default)]
pub(super) struct Typed {
    /// '>'
    pub(super) stairs: bool,
    /// '?'
    pub(super) help: bool,
}

/// Read every character typed this frame. Called every frame, whatever
/// screen is open, so characters typed in a menu are not left waiting to
/// fire on the map later.
pub(super) fn typed_keys(shift: bool) -> Typed {
    let mut typed = Typed::default();
    while let Some(c) = get_char_pressed() {
        typed.stairs |= c == '>';
        typed.help |= c == '?';
    }
    // With Period (or Slash) held the key itself is read (`stairs_pressed`
    // for Period); counting the character too could act twice if they
    // arrive a frame apart.
    typed.stairs &= !is_key_down(KeyCode::Period);
    typed.help &= !is_key_down(KeyCode::Slash);
    typed.help |= shift && is_key_pressed(KeyCode::Slash);
    typed
}

thread_local! {
    static HELD_SINCE: std::cell::RefCell<std::collections::HashMap<KeyCode, f64>> = Default::default();
}

/// Forget keys that are no longer held, every frame, so a key released
/// while a menu was open cannot fire a stale repeat later.
pub(super) fn refresh_key_repeat() {
    HELD_SINCE.with(|held| held.borrow_mut().retain(|k, _| is_key_down(*k)));
}

/// Held-key repeat: after 0.3 s, fire every 0.08 s.
pub(super) fn key_repeat(key: KeyCode) -> bool {
    let now = get_time();
    HELD_SINCE.with(|held| {
        let mut held = held.borrow_mut();
        if !is_key_down(key) {
            held.remove(&key);
            return false;
        }
        let since = *held.entry(key).or_insert(now);
        if now - since > 0.3 {
            held.insert(key, now - 0.3 + 0.08);
            return true;
        }
        false
    })
}

/// The map tile under the mouse, through the zoom and camera.
pub(super) fn mouse_tile(game: &Game, lay: &Layout) -> Option<(i32, i32)> {
    let (mx, my) = mouse_position();
    lay.tile_at(mx, my).filter(|&(x, y)| game.map.in_bounds(x, y))
}
