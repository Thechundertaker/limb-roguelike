//! The Gallery: the seats of those who watch the trial. They run and barely
//! fight, but every camera that sees the player calls a guard, until the
//! broadcast desk is stopped (Chig's floor, Claude's numbers). They are built
//! from the run's alien parts, have no names, leave no chips and are no part of
//! the alien fights. Numbers are GUESS.

use super::super::ai_act::Plan;
use super::super::*;
use crate::creatures::alien_builder::aliens_of_run;
use crate::creatures::trial_machines::TrialMachine;

/// How far a camera sees, and the turns it needs after calling somebody.
pub const CAMERA_SIGHT: i32 = 6;
pub const CAMERA_REST: u64 = 25;
/// The most guards that are on their way at a time.
const GUARDS_MOST: usize = 4;
/// Watchers in a room, and how tough they are beside a fighter of their kind.
const WATCHERS: (i32, i32) = (1, 3);
const WATCHER_TOUGH: f32 = 0.35;
pub(in crate::game) const WATCHER: &str = "bored watcher";

impl Game {
    /// Seat some of those who watch in a room.
    pub(super) fn seat_watchers(&mut self, room: usize) {
        let aliens = aliens_of_run(self.seed);
        for _ in 0..self.rng.range(WATCHERS.0, WATCHERS.1) {
            let Some(at) = self.find_tile(room).filter(|t| !self.occupied(*t)) else { continue };
            let alien = &aliens[self.rng.index(aliens.len())];
            let (mut body, _) = alien.body(0.0);
            body = body.reissued(&mut self.ids);
            body.toughen_with_core(WATCHER_TOUGH);
            let id = self.place_creature(None, body, Vec::new(), at);
            if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
                a.points *= WATCHER_TOUGH;
                a.label = Some(WATCHER);
                a.look = Some((alien_fighters::ALIEN_GLYPH, false));
                a.mind.room = Some(room);
                a.rules.watcher = true;
                a.unfed = true;
            }
        }
    }

    /// Hook in `plan`: one who only watches runs from the player, and strikes
    /// when it has nowhere to go.
    pub(in crate::game) fn watcher_plan(&self, idx: usize) -> Option<Plan> {
        let a = &self.actors[idx];
        if !a.rules.watcher || a.allied() {
            return None;
        }
        let me = self.actors[0].pos;
        if self.actors[0].swallowed() || !self.sees(idx, me) || self.overlooks(idx, 0) {
            return Some(Plan::Idle);
        }
        let cornered = distance(a.pos, me) == 1 && self.step_away(idx, &[me]).is_none();
        Some(if cornered { Plan::Fight(0) } else { Plan::Flee(vec![me]) })
    }

    /// Whether a camera here sees the player now.
    fn camera_sees(&self, at: (i32, i32)) -> bool {
        let me = self.actors[0].pos;
        distance(at, me) <= CAMERA_SIGHT && self.map.line_of_sight(me, at)
    }

    pub(crate) fn cameras_tick(&mut self) {
        if !self.machine_runs() || self.actors[0].swallowed() {
            return;
        }
        let now = self.floor_turns;
        self.rules.trial.floor.cameras.retain(|(_, until)| *until > now);
        let resting: Vec<(i32, i32)> = self.rules.trial.floor.cameras.iter().map(|c| c.0).collect();
        let awake = |t: &(i32, i32)| !resting.contains(t) && self.camera_sees(*t);
        let Some(at) = self.map.tiles_of(Tile::Camera).into_iter().find(awake) else { return };
        let guard = TrialMachine::CameraGuard.name();
        let coming = self.actors.iter().filter(|a| a.name() == guard && a.rules.alarmed > 0).count();
        if coming >= GUARDS_MOST {
            return;
        }
        self.rules.trial.floor.cameras.push((at, now + CAMERA_REST));
        if self.send_machine(TrialMachine::CameraGuard) {
            self.message("A camera turns to look at you, and somewhere a guard is told.".to_string());
            self.cue_own(Sound::Alien(alien_sounds::Strange::Camera));
        }
    }

    /// What a camera here is to the player.
    pub(in crate::game) fn gallery_camera_note(&self) -> Option<String> {
        self.under_the_trial()?;
        Some(if self.machine_runs() {
            format!("It sees {CAMERA_SIGHT} tiles far. Each time it sees you it calls a guard.")
        } else {
            "It looks at nothing.".to_string()
        })
    }
}
