//! The sound of a floor: one quiet loop, chosen by the floor's theme and by
//! nothing else, so that it never hints at a creature the player can't see.
//! No music (Chig, 2026-12-23).

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::track::TrackHandle;
use kira::Tween;

use super::decode;
use crate::theme::{Theme, TrialFloor};

/// The loops, each with its file in `assets/sounds/`. They end where they
/// begin, so the whole file repeats without a seam.
macro_rules! loops {
    ($($name:ident: $file:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Loop { $($name),* }

        impl Loop {
            #[cfg(test)]
            const ALL: &[Loop] = &[$(Loop::$name),*];

            fn file(self) -> &'static [u8] {
                match self {
                    $(Loop::$name => include_bytes!(concat!("../../assets/sounds/", $file, ".ogg"))),*
                }
            }
        }
    };
}

loops! {
    Halls: "floor-halls";
    Woods: "floor-woods";
    Tombs: "floor-tombs";
    Fire: "floor-fire";
    Water: "floor-water";
    Depth: "floor-depth";
    Caves: "floor-caves";
    Insects: "floor-insects";
    Machines: "floor-machines";
    Chamber: "floor-chamber";
    Saucer: "floor-saucer";
    Garden: "floor-garden";
    Jungle: "floor-jungle";
    Prison: "floor-prison";
    Confluence: "floor-confluence";
    Sky: "floor-sky";
    Coils: "floor-coils";
}

/// Which loop a floor has. GUESS: which themes share one.
fn floor_loop(theme: Theme) -> Loop {
    match theme {
        Theme::Colosseum
        | Theme::Halls
        | Theme::Ruins
        | Theme::Temple
        | Theme::Stronghold
        | Theme::Menagerie
        | Theme::GiantsHall => Loop::Halls,
        Theme::Wilds | Theme::Overgrown | Theme::SacredGrove | Theme::HuntingGrounds | Theme::BrambleMaze => {
            Loop::Woods
        }
        Theme::Crypts | Theme::Haunt | Theme::Battlefield | Theme::CharnelHouse => Loop::Tombs,
        Theme::Foundry | Theme::DragonHoard | Theme::TarPits => Loop::Fire,
        Theme::Flooded | Theme::WindingDeep => Loop::Water,
        Theme::Rifts | Theme::Aerie => Loop::Depth,
        Theme::Caves | Theme::WolfDen | Theme::Warren => Loop::Caves,
        Theme::Undergrowth | Theme::Hive | Theme::Webs => Loop::Insects,
        Theme::Workshop | Theme::Laboratory => Loop::Machines,
        Theme::Paradise => Loop::Garden,
        Theme::Jungle => Loop::Jungle,
        Theme::Prison => Loop::Prison,
        Theme::Confluence => Loop::Confluence,
        Theme::Cloudtops => Loop::Sky,
        Theme::Coils => Loop::Coils,
        Theme::TheProof => Loop::Chamber,
        Theme::Freedom | Theme::FinalOffer => Loop::Saucer,
        Theme::Trial(TrialFloor::Core) => Loop::Chamber,
        Theme::Trial(_) => Loop::Machines,
    }
}

/// How long a loop takes to fade in or out. GUESS.
const FADE: Tween = Tween {
    start_time: kira::StartTime::Immediate,
    duration: Duration::from_millis(1500),
    easing: kira::Easing::Linear,
};

/// Decode a loop on a thread of its own: it takes longer than a frame. If
/// the thread can't start, the receiver finds its sender gone.
fn decode_aside(wanted: Loop) -> Receiver<StaticSoundData> {
    let (send, receive) = channel();
    let work = move || {
        if let Some(data) = decode(wanted.file()) {
            // Nobody listens any more when the floor changed meanwhile.
            let _ = send.send(data);
        }
    };
    let _ = thread::Builder::new().name("floor sound".to_string()).spawn(work);
    receive
}

/// The loop being heard, and the one on its way.
pub(super) struct Background {
    pub(super) track: TrackHandle,
    wanted: Option<Loop>,
    decoding: Option<Receiver<StaticSoundData>>,
    playing: Option<StaticSoundHandle>,
}

impl Background {
    pub(super) fn new(track: TrackHandle) -> Background {
        Background { track, wanted: None, decoding: None, playing: None }
    }

    /// Change to the loop of `theme`, or to silence. A loop that two floors
    /// share plays on.
    pub(super) fn set(&mut self, theme: Option<Theme>) {
        let wanted = theme.map(floor_loop);
        if wanted == self.wanted {
            return;
        }
        self.wanted = wanted;
        if let Some(mut old) = self.playing.take() {
            old.stop(FADE);
        }
        self.decoding = wanted.map(decode_aside);
    }

    /// Start the loop once it is decoded.
    pub(super) fn update(&mut self) {
        let Some(decoding) = &self.decoding else { return };
        match decoding.try_recv() {
            Ok(data) => {
                self.playing = self.track.play(data.loop_region(..).fade_in_tween(FADE)).ok();
                self.decoding = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.decoding = None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_loop_decodes_is_quiet_and_repeats_without_a_jump() {
        for l in Loop::ALL {
            let data = decode_aside(*l).recv().unwrap_or_else(|_| panic!("{l:?} doesn't decode"));
            let secs = data.frames.len() as f32 / data.sample_rate as f32;
            assert!((20.0..=30.0).contains(&secs), "{l:?}: {secs} s");
            let samples: Vec<f32> = data.frames.iter().map(|f| f.left).collect();
            let loudness = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
            assert!((0.005..=0.1).contains(&loudness), "{l:?}: {loudness}");
            // From the last sample to the first is no bigger a step than
            // those within the loop.
            let biggest = samples.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
            let seam = (samples[0] - samples[samples.len() - 1]).abs();
            assert!(seam <= biggest, "{l:?}: a jump of {seam}, at most {biggest} inside");
        }
    }

    #[test]
    fn every_loop_has_a_floor() {
        for l in Loop::ALL {
            let mut themes = Theme::ALL.iter().chain(&Theme::NEVER_ROLLED);
            assert!(themes.any(|t| floor_loop(*t) == *l), "{l:?}");
        }
    }
}
