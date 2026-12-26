//! Plays what a turn sounded like (`game::cues`), the menus' beeps and the
//! floor's background (`background`).
//! Physical sounds for the game, retro ones for menus, no music (Chig,
//! 2026-12-23). The rules never call this: they only note cues, and the
//! main loop hands them over, so tests and sims stay silent. The pitch of
//! each sound varies a little, from dice of its own: the run's (`Game::rng`)
//! must roll the same whether or not there is sound.
//!
//! Until `start` is called, and on a computer with no sound device, every
//! function here does nothing.

mod background;

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Cursor;

use kira::effect::filter::FilterBuilder;
use kira::sound::static_sound::StaticSoundData;
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Panning, PlaybackRate, Tween};

use background::Background;

use crate::creatures::roster::Group;
use crate::element::Element;
use crate::game::alien_sounds::Strange;
use crate::game::cues::{
    Change, Contact, Cue, Ground, Handling, Loss, Moment, Nearness, Outcome, Place, Release, Sound, Warning,
};
use crate::rng::Rng;
use crate::theme::Theme;

// ---- The clips ----

/// The clips, each with the files of its takes in `assets/sounds/` (where
/// each came from: `SOURCES.md` there).
macro_rules! clips {
    ($($name:ident: $($file:literal)*;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        enum Clip { $($name),* }

        impl Clip {
            #[cfg(test)]
            const ALL: &[Clip] = &[$(Clip::$name),*];

            fn takes(self) -> &'static [&'static [u8]] {
                match self {
                    $(Clip::$name => &[$(include_bytes!(concat!("../assets/sounds/", $file, ".ogg"))),*]),*
                }
            }
        }
    };
}

clips! {
    Teeth: "teeth-1" "teeth-2" "teeth-3" "teeth-4";
    Blade: "blade-1" "blade-2" "blade-3";
    Point: "point-1" "point-2" "point-3" "point-4";
    Blow: "blow-1" "blow-2" "blow-3" "blow-4";
    Lash: "lash-1" "lash-2" "lash-3" "lash-4";
    Soft: "soft-1" "soft-2" "soft-3" "soft-4";
    Miss: "miss-1" "miss-2" "miss-3" "miss-4";
    Armour: "armour-1" "armour-2" "armour-3" "armour-4";
    Shield: "shield-1" "shield-2" "shield-3" "shield-4";
    Sever: "sever-1" "sever-2" "sever-3" "sever-4";
    Break: "break-1" "break-2" "break-3" "break-4";
    Bow: "bow-1" "bow-2" "bow-3" "bow-4";
    Crossbow: "crossbow-1" "crossbow-2" "crossbow-3";
    Spit: "spit-1" "spit-2" "spit-3" "spit-4";
    Wood: "wood-1" "wood-2" "wood-3" "wood-4";
    Fire: "fire-1" "fire-2" "fire-3" "fire-4";
    Earth: "earth-1" "earth-2" "earth-3" "earth-4";
    Metal: "metal-1" "metal-2" "metal-3" "metal-4";
    Water: "water-1" "water-2" "water-3" "water-4";
    Lightning: "lightning-1" "lightning-2" "lightning-3" "lightning-4";
    WarnAim: "warn-aim-1" "warn-aim-2";
    WarnMind: "warn-mind-1" "warn-mind-2";
    WarnHeart: "warn-heart-1" "warn-heart-2" "warn-heart-3";
    WarnLimb: "warn-limb-1" "warn-limb-2" "warn-limb-3" "warn-limb-4";
    WarnStatus: "warn-status-1" "warn-status-2" "warn-status-3";
    Handle: "handle-1" "handle-2" "handle-3";
    EquipMetal: "equip-metal-1" "equip-metal-2" "equip-metal-3";
    EquipSoft: "equip-soft-1" "equip-soft-2" "equip-soft-3";
    Reload: "reload-1" "reload-2";
    Drink: "drink-1" "drink-2" "drink-3" "drink-4";
    Shatter: "shatter-1" "shatter-2" "shatter-3" "shatter-4";
    Eat: "eat-1" "eat-2" "eat-3" "eat-4";
    Flesh: "flesh-1" "flesh-2" "flesh-3" "flesh-4";
    Grow: "grow-1" "grow-2" "grow-3" "grow-4";
    Evolve: "evolve-1" "evolve-2" "evolve-3";
    Heal: "heal-1" "heal-2" "heal-3" "heal-4";
    HalfAccepted: "accept-half-1" "accept-half-2";
    Accepted: "accept-whole-1" "accept-whole-2" "accept-whole-3" "accept-whole-4";
    StepStone: "step-stone-1" "step-stone-2" "step-stone-3" "step-stone-4" "step-stone-5";
    StepWater: "step-water-1" "step-water-2" "step-water-3" "step-water-4";
    StepPlants: "step-plants-1" "step-plants-2" "step-plants-3" "step-plants-4" "step-plants-5";
    StepEmbers: "step-embers-1" "step-embers-2" "step-embers-3" "step-embers-4" "step-embers-5";
    StepTar: "step-tar-1" "step-tar-2" "step-tar-3" "step-tar-4";
    StepGlass: "step-glass-1" "step-glass-2" "step-glass-3" "step-glass-4" "step-glass-5";
    StepEarth: "step-earth-1" "step-earth-2" "step-earth-3" "step-earth-4";
    Tunnel: "tunnel-1" "tunnel-2" "tunnel-3";
    Seal: "seal-1" "seal-2" "seal-3";
    StairsOpen: "stairs-open-1" "stairs-open-2";
    Descend: "descend-1" "descend-2";
    Spring: "spring-1" "spring-2";
    Shrine: "shrine-1" "shrine-2";
    Crumble: "crumble-1" "crumble-2" "crumble-3";
    Alarm: "alarm-1" "alarm-2" "alarm-3";
    WebCatch: "web-catch-1" "web-catch-2" "web-catch-3";
    WebTear: "web-tear-1" "web-tear-2" "web-tear-3";
    ParadiseTurns: "paradise-turns-1" "paradise-turns-2";
    Stitch: "stitch-1" "stitch-2" "stitch-3";
    PlantsCrush: "plants-crush-1" "plants-crush-2" "plants-crush-3";
    ChainWork: "chain-work-1" "chain-work-2";
    ChainBreak: "chain-break-1" "chain-break-2";
    CoilsTense: "coils-warn-1" "coils-warn-2";
    CoilsShift: "coils-shift-1" "coils-shift-2";
    MazeRoar: "maze-roar-1" "maze-roar-2" "maze-roar-3";
    ArthropodCall: "voice-arthropod-notice-1" "voice-arthropod-notice-2";
    ArthropodHurt: "voice-arthropod-hurt-1" "voice-arthropod-hurt-2" "voice-arthropod-hurt-3" "voice-arthropod-hurt-4";
    ArthropodDie: "voice-arthropod-die-1" "voice-arthropod-die-2" "voice-arthropod-die-3";
    MundaneCall: "voice-mundane-notice-1" "voice-mundane-notice-2";
    MundaneHurt: "voice-mundane-hurt-1" "voice-mundane-hurt-2" "voice-mundane-hurt-3";
    MundaneDie: "voice-mundane-die-1" "voice-mundane-die-2";
    DinosaurCall: "voice-dinosaur-notice-1" "voice-dinosaur-notice-2";
    DinosaurHurt: "voice-dinosaur-hurt-1" "voice-dinosaur-hurt-2" "voice-dinosaur-hurt-3";
    DinosaurDie: "voice-dinosaur-die-1" "voice-dinosaur-die-2";
    MythicBeastCall: "voice-mythic-notice-1" "voice-mythic-notice-2";
    MythicBeastHurt: "voice-mythic-hurt-1" "voice-mythic-hurt-2" "voice-mythic-hurt-3";
    MythicBeastDie: "voice-mythic-die-1" "voice-mythic-die-2";
    HumanoidCall: "voice-humanoid-notice-1" "voice-humanoid-notice-2";
    HumanoidHurt: "voice-humanoid-hurt-1" "voice-humanoid-hurt-2" "voice-humanoid-hurt-3";
    HumanoidDie: "voice-humanoid-die-1" "voice-humanoid-die-2";
    OddityCall: "voice-oddity-notice-1" "voice-oddity-notice-2";
    OddityHurt: "voice-oddity-hurt-1" "voice-oddity-hurt-2" "voice-oddity-hurt-3";
    OddityDie: "voice-oddity-die-1" "voice-oddity-die-2" "voice-oddity-die-3";
    SerpentCall: "voice-serpent-notice-1" "voice-serpent-notice-2";
    SerpentHurt: "voice-serpent-hurt-1" "voice-serpent-hurt-2" "voice-serpent-hurt-3" "voice-serpent-hurt-4";
    SerpentDie: "voice-serpent-die-1" "voice-serpent-die-2";
    UndeadCall: "voice-undead-notice-1" "voice-undead-notice-2";
    UndeadHurt: "voice-undead-hurt-1" "voice-undead-hurt-2" "voice-undead-hurt-3";
    UndeadDie: "voice-undead-die-1" "voice-undead-die-2";
    CelestialCall: "voice-celestial-notice-1" "voice-celestial-notice-2" "voice-celestial-notice-3";
    CelestialHurt: "voice-celestial-hurt-1" "voice-celestial-hurt-2" "voice-celestial-hurt-3" "voice-celestial-hurt-4";
    CelestialDie: "voice-celestial-die-1" "voice-celestial-die-2" "voice-celestial-die-3";
    AlienCall: "voice-alien-notice-1" "voice-alien-notice-2" "voice-alien-notice-3";
    AlienHurt: "voice-alien-hurt-1" "voice-alien-hurt-2" "voice-alien-hurt-3" "voice-alien-hurt-4";
    AlienDie: "voice-alien-die-1" "voice-alien-die-2" "voice-alien-die-3";
    AlienSpeech: "alien-speak-1" "alien-speak-2" "alien-speak-3" "alien-speak-4";
    AlienCore: "alien-core-1" "alien-core-2";
    AlienDissolve: "alien-dissolve-1" "alien-dissolve-2";
    AlienRay: "alien-ray-1" "alien-ray-2" "alien-ray-3";
    AlienReactor: "alien-reactor-1";
    AlienPhase: "alien-phase-1" "alien-phase-2";
    AlienWatched: "alien-watched-1";
    AlienCamera: "alien-camera-1" "alien-camera-2";
    AlienHatch: "alien-hatch-1";
    AlienGlass: "alien-glass-1";
    MenuMove: "menu-move";
    MenuChoose: "menu-choose";
    MenuRefused: "menu-refused";
}

fn contact_clip(c: Contact) -> Clip {
    match c {
        Contact::Teeth => Clip::Teeth,
        Contact::Blade => Clip::Blade,
        Contact::Point => Clip::Point,
        Contact::Blow => Clip::Blow,
        Contact::Lash => Clip::Lash,
        Contact::Soft => Clip::Soft,
    }
}

fn element_clip(e: Element) -> Clip {
    match e {
        Element::Wood => Clip::Wood,
        Element::Fire => Clip::Fire,
        Element::Earth => Clip::Earth,
        Element::Metal => Clip::Metal,
        Element::Water => Clip::Water,
        Element::Lightning => Clip::Lightning,
    }
}

/// A group's voice. The young have one of the others (`cues`).
fn voice_clip(group: Group, moment: Moment) -> Clip {
    match (group, moment) {
        (Group::Arthropod | Group::Young, Moment::Call) => Clip::ArthropodCall,
        (Group::Arthropod | Group::Young, Moment::Hurt) => Clip::ArthropodHurt,
        (Group::Arthropod | Group::Young, Moment::Die) => Clip::ArthropodDie,
        (Group::Mundane, Moment::Call) => Clip::MundaneCall,
        (Group::Mundane, Moment::Hurt) => Clip::MundaneHurt,
        (Group::Mundane, Moment::Die) => Clip::MundaneDie,
        (Group::Dinosaur, Moment::Call) => Clip::DinosaurCall,
        (Group::Dinosaur, Moment::Hurt) => Clip::DinosaurHurt,
        (Group::Dinosaur, Moment::Die) => Clip::DinosaurDie,
        (Group::MythicBeast, Moment::Call) => Clip::MythicBeastCall,
        (Group::MythicBeast, Moment::Hurt) => Clip::MythicBeastHurt,
        (Group::MythicBeast, Moment::Die) => Clip::MythicBeastDie,
        (Group::Humanoid, Moment::Call) => Clip::HumanoidCall,
        (Group::Humanoid, Moment::Hurt) => Clip::HumanoidHurt,
        (Group::Humanoid, Moment::Die) => Clip::HumanoidDie,
        (Group::Oddity, Moment::Call) => Clip::OddityCall,
        (Group::Oddity, Moment::Hurt) => Clip::OddityHurt,
        (Group::Oddity, Moment::Die) => Clip::OddityDie,
        (Group::Serpent, Moment::Call) => Clip::SerpentCall,
        (Group::Serpent, Moment::Hurt) => Clip::SerpentHurt,
        (Group::Serpent, Moment::Die) => Clip::SerpentDie,
        (Group::Undead, Moment::Call) => Clip::UndeadCall,
        (Group::Undead, Moment::Hurt) => Clip::UndeadHurt,
        (Group::Undead, Moment::Die) => Clip::UndeadDie,
        (Group::Celestial, Moment::Call) => Clip::CelestialCall,
        (Group::Celestial, Moment::Hurt) => Clip::CelestialHurt,
        (Group::Celestial, Moment::Die) => Clip::CelestialDie,
    }
}

fn alien_voice_clip(moment: Moment) -> Clip {
    match moment {
        Moment::Call => Clip::AlienCall,
        Moment::Hurt => Clip::AlienHurt,
        Moment::Die => Clip::AlienDie,
    }
}

/// The aliens' other sounds, each with its volume in decibels, all GUESSes.
fn alien_clip(sound: Strange) -> (Clip, f32) {
    match sound {
        Strange::Speaks => (Clip::AlienSpeech, -3.0),
        Strange::Shudders => (Clip::AlienCore, 0.0),
        Strange::Dissolves => (Clip::AlienDissolve, -3.0),
        Strange::Ray => (Clip::AlienRay, 0.0),
        Strange::Reactor => (Clip::AlienReactor, -2.0),
        Strange::WallStep => (Clip::AlienPhase, 0.0),
        Strange::Watched => (Clip::AlienWatched, 0.0),
        Strange::Camera => (Clip::AlienCamera, 0.0),
        Strange::Hatch => (Clip::AlienHatch, 0.0),
        Strange::Applause => (Clip::AlienGlass, 0.0),
        Strange::FarApplause => (Clip::AlienGlass, -14.0),
    }
}

/// How much under the blow that caused it a cry is. GUESS.
fn voice_volume(moment: Moment) -> f32 {
    match moment {
        Moment::Call | Moment::Hurt => -4.0,
        Moment::Die => -2.0,
    }
}

/// The clips heard at once for a sound, each with its volume in decibels.
/// The volumes are GUESSes, all of them.
fn layers(sound: Sound) -> Vec<(Clip, f32)> {
    let loss_clip = |l| match l {
        Loss::Severed => (Clip::Sever, 0.0),
        Loss::Destroyed => (Clip::Break, 0.0),
    };
    match sound {
        Sound::Blow { contact, element, outcome, loss } => {
            let element = element.map(element_clip);
            let contact = contact.map(contact_clip);
            let mut out = Vec::new();
            match outcome {
                Outcome::Miss => out.push(contact.map_or((element.unwrap_or(Clip::Miss), -9.0), |_| (Clip::Miss, 0.0))),
                Outcome::Armour => {
                    out.push((Clip::Armour, 0.0));
                    out.extend(contact.map(|c| (c, -8.0)));
                }
                Outcome::Shield => out.push((Clip::Shield, 0.0)),
                Outcome::Landed => {
                    // An element is most of what is heard of its attack.
                    out.extend(contact.map(|c| (c, if element.is_some() { -4.0 } else { 0.0 })));
                    out.extend(element.map(|e| (e, 0.0)));
                    out.extend(loss.map(loss_clip));
                }
            }
            out
        }
        Sound::Lost(l) => vec![loss_clip(l)],
        Sound::Shot(r) => vec![match r {
            Release::Bow => (Clip::Bow, 0.0),
            Release::Crossbow => (Clip::Crossbow, 0.0),
            Release::Sling => (Clip::Crossbow, -4.0),
            Release::Throw => (Clip::Miss, 2.0),
            Release::Spit => (Clip::Spit, 0.0),
            // Noted as a `Sound::Voice` instead.
            Release::Voice => return Vec::new(),
        }],
        Sound::Warning(w) => vec![match w {
            Warning::Aim => (Clip::WarnAim, 0.0),
            Warning::Mind => (Clip::WarnMind, 0.0),
            Warning::LastHead => (Clip::WarnHeart, 0.0),
            Warning::Disabled => (Clip::WarnLimb, 0.0),
            Warning::Status => (Clip::WarnStatus, 0.0),
        }],
        Sound::Voice(group, moment) => vec![(voice_clip(group, moment), voice_volume(moment))],
        Sound::AlienVoice(moment) => vec![(alien_voice_clip(moment), voice_volume(moment))],
        Sound::Alien(s) => vec![alien_clip(s)],
        Sound::Handling(h) => vec![match h {
            Handling::Handle => (Clip::Handle, 0.0),
            Handling::EquipMetal => (Clip::EquipMetal, 0.0),
            Handling::EquipSoft => (Clip::EquipSoft, 0.0),
            Handling::Reload => (Clip::Reload, 0.0),
            Handling::Drink => (Clip::Drink, 0.0),
            Handling::Shatter => (Clip::Shatter, 0.0),
            Handling::Eat => (Clip::Eat, 0.0),
            Handling::Mulch => (Clip::Flesh, -6.0),
        }],
        Sound::Change(c) => match c {
            Change::Graft => vec![(Clip::Flesh, 0.0)],
            Change::Swap => vec![(Clip::Sever, 0.0), (Clip::Flesh, -4.0)],
            Change::Grow => vec![(Clip::Grow, 0.0)],
            Change::Evolve => vec![(Clip::Evolve, 0.0)],
            Change::Heal => vec![(Clip::Heal, 0.0)],
            Change::HalfAccepted => vec![(Clip::HalfAccepted, 0.0)],
            Change::Accepted => vec![(Clip::Accepted, 0.0)],
        },
        // Barely there. The clips are quiet too.
        Sound::Step(g) => vec![match g {
            Ground::Stone => (Clip::StepStone, -5.0),
            Ground::Water => (Clip::StepWater, -10.0),
            Ground::Plants => (Clip::StepPlants, -5.0),
            Ground::Embers => (Clip::StepEmbers, -5.0),
            Ground::Tar => (Clip::StepTar, -10.0),
            Ground::Glass => (Clip::StepGlass, -5.0),
            Ground::Earth => (Clip::StepEarth, -5.0),
            Ground::Tunnel => (Clip::Tunnel, -5.0),
        }],
        Sound::Place(p) => vec![match p {
            Place::SealBreaks => (Clip::Seal, 0.0),
            Place::StairsOpen => (Clip::StairsOpen, 0.0),
            Place::Descend => (Clip::Descend, 0.0),
            Place::Spring => (Clip::Spring, 0.0),
            Place::Shrine => (Clip::Shrine, 0.0),
            Place::Crumble | Place::GateShuts => (Clip::Crumble, 0.0),
            Place::Alarm => (Clip::Alarm, 0.0),
            Place::WebCatches => (Clip::WebCatch, 0.0),
            Place::WebTears => (Clip::WebTear, 0.0),
            Place::ParadiseTurns => (Clip::ParadiseTurns, 0.0),
            Place::Stitch => (Clip::Stitch, 0.0),
            Place::PlantsCrushed => (Clip::PlantsCrush, 0.0),
            Place::ChainWorked => (Clip::ChainWork, 0.0),
            Place::ChainBreaks => (Clip::ChainBreak, 0.0),
            Place::CoilsTense => (Clip::CoilsTense, 0.0),
            Place::CoilsShift => (Clip::CoilsShift, 0.0),
            Place::MazeRoar(near) => (Clip::MazeRoar, roar_volume(near)),
        }],
        Sound::Refused => vec![(Clip::MenuRefused, 0.0)],
    }
}

/// Decibels the roar in a Bramble Maze loses on its way: it comes from no
/// direction, so this and the log are all that tells how near it is. GUESS.
fn roar_volume(near: Nearness) -> f32 {
    match near {
        Nearness::Far => -16.0,
        Nearness::Nearing => -10.0,
        Nearness::Near => -5.0,
        Nearness::Close => 0.0,
    }
}

/// How the pitch of a sound follows its size. None for one that is always
/// played as recorded; the pitch of the others varies a little too.
fn rate(sound: Sound, size: i32) -> Option<f64> {
    match sound {
        Sound::Refused | Sound::Warning(_) => None,
        Sound::Voice(..) | Sound::AlienVoice(_) | Sound::Alien(Strange::Speaks) => Some(voice_rate(size)),
        _ => Some(size_rate(size)),
    }
}

/// Whether a sound on the player is one they feel from the inside.
fn is_inside(sound: Sound) -> bool {
    matches!(sound, Sound::Blow { .. } | Sound::Lost(_))
}

// ---- A turn's sounds ----

/// Seconds between two sounds of a turn. GUESS.
const STEP: f64 = 0.06;
/// Extra seconds of quiet after a part is cut off. GUESS.
const SEVER_GAP: f64 = 0.12;
/// All of a turn's sounds start within this many seconds. GUESS.
const TURN_LENGTH: f64 = 0.4;
/// Most sounds of one turn. GUESS.
const MOST: usize = 6;
/// Decibels louder when the same sound was made more than once. GUESS.
const AGAIN: f32 = 2.0;

/// A cue picked to be heard, when (seconds from now), and whether it
/// stands for several like it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Planned {
    cue: Cue,
    at: f64,
    again: bool,
}

/// How much a cue matters when there are too many: lower goes first.
fn rank(cue: &Cue) -> u32 {
    match cue.sound {
        Sound::Warning(_) | Sound::Refused => 0,
        Sound::Place(_) => 1,
        Sound::Step(_) => 5,
        _ if cue.on_player => 1,
        _ if cue.by_player => 2,
        Sound::Alien(Strange::Shudders | Strange::Dissolves) => 2,
        Sound::Lost(_) | Sound::Blow { loss: Some(_), .. } => 3,
        Sound::Voice(_, Moment::Call | Moment::Die) | Sound::AlienVoice(Moment::Call | Moment::Die) => 3,
        _ => 4,
    }
}

/// Which of a turn's cues are heard, and when: the same sound once, the
/// ones that matter most, in the order things happened.
fn plan(cues: &[Cue]) -> Vec<Planned> {
    let mut picked: Vec<Planned> = Vec::new();
    for cue in cues {
        match picked.iter_mut().find(|p| p.cue.sound == cue.sound && p.cue.on_player == cue.on_player) {
            Some(p) => {
                p.again = true;
                // Told apart only by whose it is: the player's counts.
                p.cue.by_player |= cue.by_player;
            }
            None => picked.push(Planned { cue: *cue, at: 0.0, again: false }),
        }
    }
    let mut order: Vec<usize> = (0..picked.len()).collect();
    order.sort_by_key(|i| (rank(&picked[*i].cue), *i));
    order.truncate(MOST);
    order.sort_unstable();
    let mut at: f64 = 0.0;
    let mut out = Vec::new();
    for i in order {
        let mut p = picked[i];
        p.at = at.min(TURN_LENGTH);
        at += STEP;
        if matches!(p.cue.sound, Sound::Lost(Loss::Severed) | Sound::Blow { loss: Some(Loss::Severed), .. }) {
            at += SEVER_GAP;
        }
        out.push(p);
    }
    out
}

/// The pitch of an attack of `size` (1 to 5): 1 is high and light, 5 low
/// and heavy, and 2 (a fist) as recorded. GUESS.
fn size_rate(size: i32) -> f64 {
    2f64.powf((2 - size.clamp(1, 5)) as f64 * 0.17)
}

/// The pitch of the voice of a creature of `size` (1 to 5), as recorded at
/// 3. GUESS.
fn voice_rate(size: i32) -> f64 {
    2f64.powf((3 - size.clamp(1, 5)) as f64 * 0.14)
}

/// Steps closer together than this many seconds are a walk with the key
/// held down (or a clicked one), of which every second step is heard.
/// GUESS.
const WALK: f64 = 0.25;

/// The player's steps: when the last one was, and whether it was heard.
#[derive(Default)]
struct Steps {
    at: f64,
    heard: bool,
}

impl Steps {
    /// A step at `now`: whether it is heard.
    fn step(&mut self, now: f64) -> bool {
        self.heard = !(self.heard && now - self.at < WALK);
        self.at = now;
        self.heard
    }
}

/// Decibels off for the distance. GUESS: a creature next to you is at full
/// volume, one at the edge of sight still clearly heard.
fn distance_gain(offset: (i32, i32)) -> f32 {
    let d = offset.0.abs().max(offset.1.abs());
    -((d - 1).max(0) as f32).min(12.0)
}

/// -1 (left) to 1 (right). GUESS: only slightly to the side.
fn side(offset: (i32, i32)) -> f32 {
    (offset.0 as f32 / 10.0).clamp(-1.0, 1.0) * 0.5
}

/// A volume from 0 to 100 in decibels: 50 sounds about half as loud.
fn decibels(volume: u32) -> f32 {
    if volume == 0 {
        return Decibels::SILENCE.0;
    }
    40.0 * (volume.min(100) as f32 / 100.0).log10()
}

// ---- Playing ----

/// The player's volumes, 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volumes {
    pub all: u32,
    pub effects: u32,
    pub background: u32,
}

impl Default for Volumes {
    /// GUESS: a little under full, so there is room to go up.
    fn default() -> Volumes {
        Volumes { all: 70, effects: 100, background: 100 }
    }
}

/// The menus' sounds. The third, "no", is `Sound::Refused`: the rules say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beep {
    Move,
    Choose,
}

/// One clip on its way out.
#[derive(Clone, Copy)]
struct Voice {
    clip: Clip,
    due: f64,
    gain: f32,
    rate: f64,
    pan: f32,
    /// Through the player's own body: duller.
    inside: bool,
    /// A warning or a menu's beep, which the next turn doesn't drop.
    keep: bool,
}

struct Player {
    manager: AudioManager<DefaultBackend>,
    effects: TrackHandle,
    /// Blows to the player: a part of `effects`, muffled.
    inside: TrackHandle,
    background: Background,
    volumes: Volumes,
    /// The player is in another window: nothing is heard.
    away: bool,
    /// Clips decoded so far, and the take last played of each.
    decoded: HashMap<(Clip, usize), StaticSoundData>,
    last_take: HashMap<Clip, usize>,
    waiting: Vec<Voice>,
    steps: Steps,
    rng: Rng,
}

/// What blows to the player lose: everything much above this many hertz.
/// GUESS.
const INSIDE_CUTOFF: f64 = 2200.0;

impl Player {
    fn new(seed: u64) -> Option<Player> {
        let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).ok()?;
        let mut effects = manager.add_sub_track(TrackBuilder::new()).ok()?;
        let inside =
            effects.add_sub_track(TrackBuilder::new().with_effect(FilterBuilder::new().cutoff(INSIDE_CUTOFF))).ok()?;
        let background = Background::new(manager.add_sub_track(TrackBuilder::new()).ok()?);
        Some(Player {
            manager,
            effects,
            inside,
            background,
            volumes: Volumes::default(),
            away: false,
            decoded: HashMap::new(),
            last_take: HashMap::new(),
            waiting: Vec::new(),
            steps: Steps::default(),
            rng: Rng::new(seed),
        })
    }

    fn apply_volumes(&mut self) {
        let all = if self.away { 0 } else { self.volumes.all };
        self.manager.main_track().set_volume(Decibels(decibels(all)), Tween::default());
        self.effects.set_volume(Decibels(decibels(self.volumes.effects)), Tween::default());
        self.background.track.set_volume(Decibels(decibels(self.volumes.background)), Tween::default());
    }

    /// A take of `clip`, not the one played last if there are others.
    fn take(&mut self, clip: Clip) -> Option<StaticSoundData> {
        let takes = clip.takes();
        let i = match self.last_take.get(&clip) {
            Some(last) if takes.len() > 1 => (last + 1 + self.rng.index(takes.len() - 1)) % takes.len(),
            _ => self.rng.index(takes.len()),
        };
        self.last_take.insert(clip, i);
        if let Some(data) = self.decoded.get(&(clip, i)) {
            return Some(data.clone());
        }
        let data = decode(takes[i])?;
        self.decoded.insert((clip, i), data.clone());
        Some(data)
    }

    fn queue(&mut self, p: Planned, now: f64) {
        let Cue { sound, size, on_player, offset, .. } = p.cue;
        let rate = rate(sound, size).map_or(1.0, |r| r * (1.0 + self.rng.range(-40, 40) as f64 / 1000.0));
        let gain = distance_gain(offset) + if p.again { AGAIN } else { 0.0 };
        for (clip, volume) in layers(sound) {
            self.waiting.push(Voice {
                clip,
                due: now + p.at,
                gain: gain + volume,
                rate,
                pan: side(offset),
                inside: on_player && is_inside(sound),
                keep: matches!(sound, Sound::Warning(_)),
            });
        }
    }

    fn play_due(&mut self, now: f64) {
        let (due, waiting) = std::mem::take(&mut self.waiting).into_iter().partition(|v| v.due <= now);
        self.waiting = waiting;
        for v in due {
            let Some(data) = self.take(v.clip) else { continue };
            let data = data.volume(Decibels(v.gain)).playback_rate(PlaybackRate(v.rate)).panning(Panning(v.pan));
            let track = if v.inside { &mut self.inside } else { &mut self.effects };
            // Too many sounds at once: this one is skipped.
            let _ = track.play(data);
        }
    }
}

fn decode(file: &'static [u8]) -> Option<StaticSoundData> {
    StaticSoundData::from_cursor(Cursor::new(file)).ok()
}

thread_local! {
    static PLAYER: RefCell<Option<Player>> = const { RefCell::new(None) };
}

fn with(f: impl FnOnce(&mut Player)) {
    PLAYER.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            f(p);
        }
    });
}

/// Open the sound device. Without one the game is silent. `seed` is for
/// the small changes of pitch only.
pub fn start(volumes: Volumes, seed: u64) {
    PLAYER.with(|p| *p.borrow_mut() = Player::new(seed));
    set_volumes(volumes);
}

pub fn set_volumes(v: Volumes) {
    with(|p| {
        p.volumes = v;
        p.apply_volumes();
    });
}

/// The floor whose background is heard, or None for silence. Meant to be
/// called every frame: only a change does anything.
pub fn set_floor(theme: Option<Theme>) {
    with(|p| p.background.set(theme));
}

/// The player acted: what is left of the turn before is dropped, except
/// its warnings and the menus' beeps, and this turn's sounds follow.
pub fn turn(cues: &[Cue], now: f64) {
    with(|p| {
        p.waiting.retain(|v| v.keep);
        for planned in plan(cues) {
            if !matches!(planned.cue.sound, Sound::Step(_)) || p.steps.step(now) {
                p.queue(planned, now);
            }
        }
    });
}

/// A menu sound, at once.
pub fn beep(b: Beep) {
    let clip = match b {
        Beep::Move => Clip::MenuMove,
        Beep::Choose => Clip::MenuChoose,
    };
    with(|p| p.waiting.push(Voice { clip, due: 0.0, gain: 0.0, rate: 1.0, pan: 0.0, inside: false, keep: true }));
}

/// A sample blow, for the Sound screen.
pub fn sample(now: f64) {
    let blow = Sound::Blow { contact: Some(Contact::Teeth), element: None, outcome: Outcome::Landed, loss: None };
    turn(&[Cue { sound: blow, size: 2, actor: 0, on_player: false, by_player: true, offset: (0, 0) }], now);
}

/// Play what is due. Call it every frame. `focused`: whether the player is
/// in the game's window; while they aren't, nothing is heard.
pub fn update(now: f64, focused: bool) {
    with(|p| {
        if p.away == focused {
            p.away = !focused;
            p.apply_volumes();
        }
        p.background.update();
        p.play_due(now);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blow(contact: Contact, outcome: Outcome, loss: Option<Loss>) -> Sound {
        Sound::Blow { contact: Some(contact), element: None, outcome, loss }
    }

    fn cue(sound: Sound, on_player: bool, by_player: bool) -> Cue {
        Cue { sound, size: 2, actor: u32::from(!on_player), on_player, by_player, offset: (0, 0) }
    }

    #[test]
    fn every_counted_group_has_a_voice_of_its_own() {
        let mut heard = Vec::new();
        for group in Group::COUNTED {
            for moment in [Moment::Call, Moment::Hurt, Moment::Die] {
                let clip = voice_clip(group, moment);
                assert!(!heard.contains(&clip), "{group:?} borrows {clip:?}");
                heard.push(clip);
            }
        }
    }

    #[test]
    fn every_clip_decodes_and_is_short() {
        for clip in Clip::ALL {
            assert!(!clip.takes().is_empty(), "{clip:?}");
            for file in clip.takes() {
                let data = decode(file).unwrap_or_else(|| panic!("{clip:?} doesn't decode"));
                let secs = data.frames.len() as f32 / data.sample_rate as f32;
                // The long ones are far apart.
                let most = match clip {
                    Clip::AlienWatched | Clip::AlienGlass | Clip::MazeRoar => 4.5,
                    Clip::AlienReactor | Clip::CoilsTense | Clip::CoilsShift => 3.0,
                    _ => 2.6,
                };
                assert!((0.02..=most).contains(&secs), "{clip:?}: {secs} s");
                let peak = data.frames.iter().map(|f| f.left.abs().max(f.right.abs())).fold(0.0, f32::max);
                // Decoding may overshoot full volume by a hair.
                assert!((0.02..=1.1).contains(&peak), "{clip:?}: peak {peak}");
            }
        }
    }

    #[test]
    fn a_blow_is_built_from_layers() {
        let clips = |s| layers(s).into_iter().map(|l| l.0).collect::<Vec<_>>();
        assert_eq!(clips(blow(Contact::Teeth, Outcome::Landed, None)), [Clip::Teeth]);
        assert_eq!(clips(blow(Contact::Blade, Outcome::Landed, Some(Loss::Severed))), [Clip::Blade, Clip::Sever]);
        assert_eq!(clips(blow(Contact::Blade, Outcome::Miss, None)), [Clip::Miss]);
        assert_eq!(clips(blow(Contact::Blow, Outcome::Armour, None)), [Clip::Armour, Clip::Blow]);
        let fire = |contact, outcome| Sound::Blow { contact, element: Some(Element::Fire), outcome, loss: None };
        assert_eq!(clips(fire(Some(Contact::Teeth), Outcome::Landed)), [Clip::Teeth, Clip::Fire]);
        // A breath is only its element, also when it misses.
        assert_eq!(clips(fire(None, Outcome::Landed)), [Clip::Fire]);
        assert_eq!(clips(fire(None, Outcome::Miss)), [Clip::Fire]);
    }

    #[test]
    fn a_turn_plays_in_order_and_the_same_sound_once() {
        let bite = blow(Contact::Teeth, Outcome::Landed, None);
        let kick = blow(Contact::Blow, Outcome::Landed, None);
        let got =
            plan(&[cue(kick, false, true), cue(bite, true, false), cue(kick, false, true), cue(bite, false, true)]);
        let short: Vec<_> = got.iter().map(|p| (p.cue.sound, p.cue.on_player, p.again)).collect();
        assert_eq!(short, [(kick, false, true), (bite, true, false), (bite, false, false)]);
        assert_eq!(got.iter().map(|p| (p.at * 1000.0).round() as i32).collect::<Vec<_>>(), [0, 60, 120]);
    }

    #[test]
    fn a_busy_turn_keeps_what_matters_and_stays_short() {
        use Contact::*;
        let mut cues: Vec<Cue> =
            [Teeth, Blade, Point, Lash].map(|c| cue(blow(c, Outcome::Landed, None), false, false)).to_vec();
        cues.push(cue(blow(Blow, Outcome::Landed, Some(Loss::Severed)), false, false));
        cues.extend([Teeth, Blade].map(|c| cue(blow(c, Outcome::Miss, None), false, true)));
        cues.extend([Teeth, Blade, Point].map(|c| cue(blow(c, Outcome::Landed, None), true, false)));
        cues.push(cue(Sound::Warning(Warning::LastHead), true, false));
        let got = plan(&cues);
        assert_eq!(got.len(), MOST);
        // All that touches the player is in, others' blows are out.
        assert_eq!(got.iter().filter(|p| p.cue.on_player).count(), 4);
        assert_eq!(got.iter().filter(|p| p.cue.by_player).count(), 2);
        assert!(got.iter().any(|p| matches!(p.cue.sound, Sound::Warning(_))));
        assert!(got.windows(2).all(|w| w[0].at < w[1].at) && got.iter().all(|p| p.at <= TURN_LENGTH));
        // Quiet follows a cut.
        let cut = cue(blow(Blade, Outcome::Landed, Some(Loss::Severed)), false, true);
        let after = plan(&[cut, cues[0]])[1].at;
        assert!((after - STEP - SEVER_GAP).abs() < 1e-9);
    }

    #[test]
    fn bigger_is_lower_and_further_is_quieter() {
        assert_eq!(size_rate(2), 1.0);
        assert!((1..5).all(|s| size_rate(s) > size_rate(s + 1)));
        assert_eq!(distance_gain((1, -1)), 0.0);
        assert!(distance_gain((6, 0)) < distance_gain((2, 0)));
        assert!(side((-4, 0)) < 0.0 && side((4, 9)) > 0.0 && side((40, 0)) <= 0.5);
    }

    #[test]
    fn a_held_key_makes_every_second_step_heard() {
        let mut s = Steps::default();
        let heard =
            |s: &mut Steps, from: f64, gap: f64| (0..4).map(|i| s.step(from + i as f64 * gap)).collect::<Vec<_>>();
        assert_eq!(heard(&mut s, 10.0, 0.08), [true, false, true, false]);
        assert_eq!(heard(&mut s, 20.0, 0.5), [true; 4]);
    }

    #[test]
    fn a_big_creature_has_a_deep_voice_and_steps_give_way() {
        assert!((1..5).all(|s| voice_rate(s) > voice_rate(s + 1)));
        let mut cues = vec![cue(Sound::Step(Ground::Stone), true, true)];
        cues.extend(
            [Contact::Teeth, Contact::Blade, Contact::Point].map(|c| cue(blow(c, Outcome::Landed, None), true, false)),
        );
        cues.extend([Contact::Teeth, Contact::Blade].map(|c| cue(blow(c, Outcome::Landed, None), false, false)));
        cues.push(cue(Sound::Voice(Group::Undead, Moment::Die), false, false));
        let got = plan(&cues);
        assert_eq!(got.len(), MOST);
        assert!(!got.iter().any(|p| matches!(p.cue.sound, Sound::Step(_))));
        assert!(!is_inside(Sound::Step(Ground::Stone)));
    }

    #[test]
    fn volumes_go_from_silence_to_full() {
        assert_eq!(decibels(0), Decibels::SILENCE.0);
        assert_eq!(decibels(100), 0.0);
        assert!(decibels(70) > -7.0 && decibels(10) < -30.0);
    }

    #[test]
    fn without_a_device_nothing_happens() {
        // `start` was never called on this thread.
        beep(Beep::Move);
        turn(&[], 0.0);
        set_floor(Some(Theme::Halls));
        update(1.0, true);
        set_volumes(Volumes::default());
    }
}
