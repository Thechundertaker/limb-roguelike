//! What fingers do, turned into keys, clicks and the wheel. Works on plain
//! numbers in the window's own pixels, so it can be tested without a window.

use macroquad::prelude::KeyCode;

use super::buttons::Press;
use super::strips::Placed;

type Point = (f32, f32);

/// GUESS: seconds a finger rests before it looks instead of taps.
const HOLD: f64 = 0.35;
/// How far a finger may slip and still tap, as a share of the window's
/// height: about 1.5 mm on a phone. GUESS.
const SLIP: f32 = 0.022;
/// How far a finger drags for a notch of the wheel, likewise. GUESS.
const NOTCH: f32 = 0.05;
/// How much two fingers spread for a notch of zoom. GUESS: as much as the
/// map then grows (`ui::ZOOM_STEP`), so it stays under the fingers.
const PINCH: f32 = crate::ui::ZOOM_STEP;

/// What a finger beside the buttons does on the open screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Style {
    /// The map: a tap clicks, a finger that rests points without clicking,
    /// two fingers zoom.
    Look,
    /// A menu over the map: the row under the finger lights up, and lifting
    /// it there clicks, so a small row can be hit by sliding onto it.
    #[default]
    Point,
    /// A full screen: a tap clicks, a drag is the wheel, a finger that rests
    /// points.
    Scroll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
    /// The system took the finger away: nothing it was doing counts.
    Lost,
}

/// One thing a finger did.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub phase: Phase,
    pub finger: u64,
    pub at: Point,
}

/// What the fingers came to this frame, as `input` hands it out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    pub pressed: Vec<KeyCode>,
    pub down: Vec<KeyCode>,
    pub typed: Vec<char>,
    /// The left button was pressed.
    pub click: bool,
    /// The left button is held: only while something is dragged that can be
    /// (`Gestures::handles`).
    pub holding: bool,
    pub wheel: (f32, f32),
    /// Where the mouse is, if anywhere.
    pub pointer: Option<Point>,
    /// The button that shows and hides the letters was pressed.
    pub letters: bool,
}

#[derive(Clone, Copy, Debug)]
enum Doing {
    Button(Press),
    /// Dragging a handle: the mouse with its button held.
    Handle,
    /// A tap so far.
    Tap,
    /// It rested, and points.
    Pointing,
    /// It drags, and turns the wheel. What is left over is less than a notch.
    Scrolling,
    /// One of two fingers that zoom.
    Pinching,
    /// Nothing more until it lifts.
    Spent,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    start: Point,
    at: Point,
    since: f64,
    doing: Doing,
}

/// What is on the screen that a finger can meet.
pub struct Scene<'a> {
    pub style: Style,
    pub height: f32,
    pub buttons: &'a [Placed],
    /// Rectangles (x, y, w, h) that are dragged like with a mouse.
    pub handles: &'a [(f32, f32, f32, f32)],
}

#[derive(Default)]
pub struct Gestures {
    fingers: Vec<Finger>,
    pointer: Option<Point>,
    /// The pointer goes away next frame: the tap that put it there is over.
    lift: bool,
    /// Drags not yet handed out as notches of the wheel.
    due: Point,
    /// How far apart the two fingers were at the last notch of zoom.
    spread: f32,
}

fn inside((x, y): Point, (rx, ry, w, h): (f32, f32, f32, f32)) -> bool {
    x >= rx && x < rx + w && y >= ry && y < ry + h
}

fn apart(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Take a whole notch off `due`, if there is one: screens read only which
/// way the wheel turned, so there is at most one a frame.
fn notch(due: &mut f32, size: f32) -> f32 {
    if due.abs() < size {
        return 0.0;
    }
    let way = due.signum();
    *due -= way * size;
    way
}

impl Gestures {
    /// The buttons under a finger.
    pub fn held(&self) -> Vec<Press> {
        let held = |f: &Finger| if let Doing::Button(press) = f.doing { Some(press) } else { None };
        self.fingers.iter().filter_map(held).collect()
    }

    /// Take in what happened since the last frame.
    pub fn update(&mut self, events: &[Event], now: f64, scene: &Scene) -> Frame {
        let mut frame = Frame::default();
        if std::mem::take(&mut self.lift) {
            self.pointer = None;
        }
        for event in events {
            match event.phase {
                Phase::Down => self.down(event, now, scene, &mut frame),
                Phase::Move => self.moved(event, scene),
                Phase::Up => self.up(event, scene, &mut frame),
                Phase::Lost => self.fingers.retain(|f| f.id != event.finger),
            }
        }
        self.rest(now, scene);
        self.zoom(&mut frame);
        if scene.style == Style::Scroll {
            let size = scene.height * NOTCH;
            frame.wheel = (notch(&mut self.due.0, size), notch(&mut self.due.1, size));
        }
        for finger in &self.fingers {
            match finger.doing {
                Doing::Button(Press::Key(key, shift)) => {
                    frame.down.push(key);
                    if shift {
                        frame.down.push(KeyCode::LeftShift);
                    }
                }
                Doing::Handle => frame.holding = true,
                _ => {}
            }
        }
        frame.pointer = self.pointer;
        frame
    }

    fn down(&mut self, event: &Event, now: f64, scene: &Scene, frame: &mut Frame) {
        self.fingers.retain(|f| f.id != event.finger);
        let mut doing = Doing::Tap;
        if let Some(placed) = scene.buttons.iter().find(|b| inside(event.at, b.rect)) {
            doing = Doing::Button(placed.button.press);
            press(placed.button.press, frame);
        } else if scene.handles.iter().any(|h| inside(event.at, *h)) {
            doing = Doing::Handle;
            frame.click = true;
            self.point(event.at);
        } else if let Some(other) = self.other_on_map(scene) {
            other.doing = Doing::Pinching;
            let from = other.at;
            self.spread = apart(from, event.at);
            self.point(((from.0 + event.at.0) / 2.0, (from.1 + event.at.1) / 2.0));
            doing = Doing::Pinching;
        } else if scene.style == Style::Point {
            self.point(event.at);
        } else {
            self.pointer = None;
        }
        let finger = Finger { id: event.finger, start: event.at, at: event.at, since: now, doing };
        self.fingers.push(finger);
    }

    /// The finger already on the map, when a second one lands to zoom.
    fn other_on_map(&mut self, scene: &Scene) -> Option<&mut Finger> {
        if scene.style != Style::Look {
            return None;
        }
        self.fingers.iter_mut().find(|f| matches!(f.doing, Doing::Tap | Doing::Pointing | Doing::Spent))
    }

    fn point(&mut self, at: Point) {
        self.pointer = Some(at);
        self.lift = false;
    }

    fn moved(&mut self, event: &Event, scene: &Scene) {
        let Some(finger) = self.fingers.iter_mut().find(|f| f.id == event.finger) else { return };
        let step = (event.at.0 - finger.at.0, event.at.1 - finger.at.1);
        finger.at = event.at;
        let slipped = apart(finger.start, event.at) > scene.height * SLIP;
        let start = finger.start;
        match (finger.doing, scene.style) {
            (Doing::Handle | Doing::Pointing, _) | (Doing::Tap, Style::Point) => self.point(event.at),
            (Doing::Tap, Style::Scroll) if slipped => {
                finger.doing = Doing::Scrolling;
                self.due = (event.at.0 - start.0, event.at.1 - start.1);
                // The list it started on is the one that scrolls.
                self.point(start);
            }
            (Doing::Tap, Style::Look) if slipped => finger.doing = Doing::Spent,
            (Doing::Scrolling, _) => {
                self.due.0 += step.0;
                self.due.1 += step.1;
            }
            _ => {}
        }
    }

    fn up(&mut self, event: &Event, scene: &Scene, frame: &mut Frame) {
        let Some(i) = self.fingers.iter().position(|f| f.id == event.finger) else { return };
        let finger = self.fingers.remove(i);
        let click = match finger.doing {
            Doing::Tap => true,
            // On a menu over the map, a finger that rested still picks.
            Doing::Pointing => scene.style == Style::Point,
            Doing::Pinching => {
                // The one left doesn't tap when it lifts too.
                self.fingers.iter_mut().filter(|f| matches!(f.doing, Doing::Pinching)).for_each(|f| {
                    f.doing = Doing::Spent;
                });
                self.pointer = None;
                false
            }
            Doing::Handle | Doing::Scrolling => {
                self.lift = true;
                false
            }
            Doing::Button(_) | Doing::Spent => false,
        };
        if click {
            frame.click = true;
            self.pointer = Some(event.at);
            self.lift = true;
        }
    }

    /// Fingers that have rested long enough point.
    fn rest(&mut self, now: f64, scene: &Scene) {
        if scene.style == Style::Point {
            return;
        }
        let rested = self.fingers.iter_mut().find(|f| matches!(f.doing, Doing::Tap) && now - f.since >= HOLD);
        if let Some(finger) = rested {
            finger.doing = Doing::Pointing;
            let at = finger.at;
            self.point(at);
        }
    }

    fn zoom(&mut self, frame: &mut Frame) {
        let two: Vec<Point> =
            self.fingers.iter().filter(|f| matches!(f.doing, Doing::Pinching)).map(|f| f.at).collect();
        let &[a, b] = two.as_slice() else { return };
        let now = apart(a, b);
        if self.spread <= 0.0 {
            self.spread = now;
        } else if now >= self.spread * PINCH {
            self.spread *= PINCH;
            frame.wheel.1 = 1.0;
        } else if now <= self.spread / PINCH {
            self.spread /= PINCH;
            frame.wheel.1 = -1.0;
        }
    }
}

fn press(press: Press, frame: &mut Frame) {
    match press {
        Press::Key(key, _) => frame.pressed.push(key),
        Press::Char(c) => frame.typed.push(c),
        Press::Letters => frame.letters = true,
        Press::Nothing => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::touch::buttons::Button;

    const HEIGHT: f32 = 1000.0;

    /// Plays events against a screen with a button at the top left and a
    /// handle at the top right.
    struct Hand {
        gestures: Gestures,
        style: Style,
        buttons: Vec<Placed>,
        now: f64,
    }

    impl Hand {
        fn new(style: Style) -> Hand {
            let button = Button::shifted(KeyCode::H, "Shift+H", "heal all");
            let buttons = vec![Placed { rect: (0.0, 0.0, 100.0, 100.0), button }];
            Hand { gestures: Gestures::default(), style, buttons, now: 0.0 }
        }

        fn frame(&mut self, wait: f64, events: &[(Phase, u64, Point)]) -> Frame {
            self.now += wait;
            let events: Vec<Event> = events.iter().map(|&(phase, finger, at)| Event { phase, finger, at }).collect();
            let handles = [(900.0, 0.0, 100.0, 100.0)];
            let scene = Scene { style: self.style, height: HEIGHT, buttons: &self.buttons, handles: &handles };
            self.gestures.update(&events, self.now, &scene)
        }
    }

    const AT: Point = (500.0, 500.0);

    #[test]
    fn a_tap_clicks_once_where_the_finger_lifts() {
        for style in [Style::Look, Style::Point, Style::Scroll] {
            let mut hand = Hand::new(style);
            assert!(!hand.frame(0.0, &[(Phase::Down, 1, AT)]).click);
            let up = hand.frame(0.1, &[(Phase::Up, 1, (505.0, 500.0))]);
            assert!(up.click && up.pointer == Some((505.0, 500.0)), "{style:?}");
            assert_eq!(hand.frame(0.1, &[]), Frame::default(), "{style:?}");
        }
    }

    #[test]
    fn a_tap_within_one_frame_counts() {
        let mut hand = Hand::new(Style::Look);
        assert!(hand.frame(0.0, &[(Phase::Down, 1, AT), (Phase::Up, 1, AT)]).click);
        let key = hand.frame(0.0, &[(Phase::Down, 1, (5.0, 5.0)), (Phase::Up, 1, (5.0, 5.0))]);
        assert_eq!(key.pressed, [KeyCode::H]);
    }

    #[test]
    fn a_resting_finger_looks_and_does_not_click() {
        for style in [Style::Look, Style::Scroll] {
            let mut hand = Hand::new(style);
            assert_eq!(hand.frame(0.0, &[(Phase::Down, 1, AT)]).pointer, None);
            assert_eq!(hand.frame(0.5, &[]).pointer, Some(AT));
            assert_eq!(hand.frame(0.1, &[(Phase::Move, 1, (600.0, 500.0))]).pointer, Some((600.0, 500.0)));
            assert!(!hand.frame(0.1, &[(Phase::Up, 1, (600.0, 500.0))]).click);
            // What it found stays to be read until the next touch.
            assert_eq!(hand.frame(5.0, &[]).pointer, Some((600.0, 500.0)));
            assert_eq!(hand.frame(0.1, &[(Phase::Down, 1, AT)]).pointer, None);
        }
    }

    #[test]
    fn a_finger_slides_onto_a_row_of_a_menu() {
        let mut hand = Hand::new(Style::Point);
        assert_eq!(hand.frame(0.0, &[(Phase::Down, 1, AT)]).pointer, Some(AT));
        hand.frame(1.0, &[(Phase::Move, 1, (500.0, 700.0))]);
        let up = hand.frame(0.1, &[(Phase::Up, 1, (500.0, 700.0))]);
        assert!(up.click && up.pointer == Some((500.0, 700.0)));
    }

    #[test]
    fn a_drag_turns_the_wheel_and_does_not_click() {
        let mut hand = Hand::new(Style::Scroll);
        hand.frame(0.0, &[(Phase::Down, 1, AT)]);
        let mut frames = vec![hand.frame(0.05, &[(Phase::Move, 1, (500.0, 340.0))])];
        frames.extend((0..5).map(|_| hand.frame(0.02, &[])));
        // 160 px up are three notches of 50, one a frame, over the list it began on.
        assert_eq!(frames.iter().map(|f| f.wheel.1).sum::<f32>(), -3.0);
        assert!(frames.iter().all(|f| f.wheel.1.abs() <= 1.0 && f.pointer == Some(AT)));
        assert!(!hand.frame(0.1, &[(Phase::Up, 1, (500.0, 340.0))]).click);
    }

    #[test]
    fn a_swipe_over_the_map_does_nothing() {
        let mut hand = Hand::new(Style::Look);
        hand.frame(0.0, &[(Phase::Down, 1, AT)]);
        hand.frame(0.05, &[(Phase::Move, 1, (700.0, 500.0))]);
        assert_eq!(hand.frame(0.05, &[(Phase::Up, 1, (700.0, 500.0))]), Frame::default());
    }

    #[test]
    fn a_button_is_held_with_its_shift_while_a_second_finger_taps() {
        let mut hand = Hand::new(Style::Look);
        let first = hand.frame(0.0, &[(Phase::Down, 1, (5.0, 5.0))]);
        assert_eq!((first.pressed, first.down), (vec![KeyCode::H], vec![KeyCode::H, KeyCode::LeftShift]));
        let second = hand.frame(0.5, &[(Phase::Down, 2, AT), (Phase::Up, 2, AT)]);
        assert!(second.click && second.pressed.is_empty() && second.down.contains(&KeyCode::H));
        // It slid off the button: still that button.
        assert!(hand.frame(0.1, &[(Phase::Move, 1, AT)]).down.contains(&KeyCode::H));
        assert!(hand.frame(0.1, &[(Phase::Up, 1, AT)]).down.is_empty());
    }

    #[test]
    fn two_fingers_zoom_the_map_and_do_not_click() {
        let mut hand = Hand::new(Style::Look);
        hand.frame(0.0, &[(Phase::Down, 1, (400.0, 500.0))]);
        assert_eq!(hand.frame(0.05, &[(Phase::Down, 2, (600.0, 500.0))]).pointer, Some(AT));
        assert_eq!(hand.frame(0.05, &[(Phase::Move, 2, (640.0, 500.0))]).wheel.1, 1.0);
        assert_eq!(hand.frame(0.05, &[]).wheel.1, 0.0);
        assert_eq!(hand.frame(0.05, &[(Phase::Move, 2, (580.0, 500.0))]).wheel.1, -1.0);
        assert!(!hand.frame(0.05, &[(Phase::Up, 1, (400.0, 500.0))]).click);
        assert!(!hand.frame(0.05, &[(Phase::Up, 2, (580.0, 500.0))]).click);
    }

    #[test]
    fn a_handle_is_dragged_like_with_a_mouse() {
        let mut hand = Hand::new(Style::Look);
        let down = hand.frame(0.0, &[(Phase::Down, 1, (950.0, 50.0))]);
        assert!(down.click && down.holding && down.pointer == Some((950.0, 50.0)));
        let moved = hand.frame(0.1, &[(Phase::Move, 1, (800.0, 50.0))]);
        assert!(!moved.click && moved.holding && moved.pointer == Some((800.0, 50.0)));
        assert!(!hand.frame(0.1, &[(Phase::Up, 1, (800.0, 50.0))]).holding);
    }

    #[test]
    fn a_finger_the_system_takes_does_nothing() {
        let mut hand = Hand::new(Style::Point);
        hand.frame(0.0, &[(Phase::Down, 1, AT)]);
        assert!(!hand.frame(0.1, &[(Phase::Lost, 1, AT)]).click);
        assert!(!hand.frame(0.1, &[(Phase::Up, 1, AT)]).click);
    }
}
