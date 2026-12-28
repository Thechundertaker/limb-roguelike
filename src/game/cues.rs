//! What the player could hear, for the window code to play (`audio`).
//! Only a record, like `hits`: nothing here rolls a die or changes how a
//! run plays, and tests and sims never play it.
//!
//! A sound follows the log. What the log leaves out (`Game::mute`) makes
//! none, nor does a creature that hides or that the player sees only
//! through the stairs' view, so sound never tells more than the map and
//! the log do (Chig, 2026-12-23: creatures you can't see are silent). Two
//! sounds have no line of their own: the player's steps, and the voice of a
//! creature that comes for them, which only one in plain sight has.

use super::alien_sounds::Strange;
use super::*;
use crate::creatures::roster::Group;
use crate::item_roll::Material;
use crate::items::AmmoKind;
use crate::map::Tile;

/// How an attack touches: what its sound is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Contact {
    Teeth,
    Blade,
    Point,
    Blow,
    Lash,
    Soft,
}

/// What a blow came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    Miss,
    /// Armour took all of it.
    Armour,
    /// A shield (or Deflecting gear) stopped a shot.
    Shield,
    Landed,
}

/// How a part was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Loss {
    Severed,
    Destroyed,
}

/// What a shot leaves from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Release {
    Bow,
    Crossbow,
    Sling,
    Throw,
    Spit,
    /// A howl, a song, a curse: the creature's own voice.
    Voice,
}

/// What a creature gives voice to. There is one voice for each creature
/// group, pitched by size (Chig, 2026-12-23).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Moment {
    /// It comes for the player, or uses its voice as a weapon.
    Call,
    Hurt,
    Die,
}

/// What the player (or a creature in sight) does with a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Handling {
    /// Picked up or put down.
    Handle,
    EquipMetal,
    EquipSoft,
    Reload,
    Drink,
    Shatter,
    Eat,
    Mulch,
}

/// What happens to the player's own body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Change {
    Graft,
    /// A part torn off, and another put in its place.
    Swap,
    /// A new slot, or a part growing out of one.
    Grow,
    Evolve,
    Heal,
    HalfAccepted,
    Accepted,
}

/// What the player walks on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ground {
    Stone,
    Water,
    Plants,
    Embers,
    Tar,
    Glass,
    /// Packed earth, all over the Warren.
    Earth,
    /// The squeeze through a low tunnel.
    Tunnel,
}

/// What happens to the floor and what stands on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    SealBreaks,
    StairsOpen,
    Descend,
    Spring,
    Shrine,
    /// The prizes left in a vault.
    Crumble,
    /// The Hive calls the next rooms.
    Alarm,
    /// A boss's arena shuts behind the player.
    GateShuts,
    /// Someone steps into a web, and tears free of it.
    WebCatches,
    WebTears,
    /// A calm room of Paradise turns on the player.
    ParadiseTurns,
    /// A creature stitches a loose limb on.
    Stitch,
    /// Something big flattens the Jungle's plants.
    PlantsCrushed,
    /// The player works on a prisoner's chains, and breaks them.
    ChainWorked,
    ChainBreaks,
    /// The Coils are about to move, and move.
    CoilsTense,
    CoilsShift,
    /// The hunter of a Bramble Maze, out of sight.
    MazeRoar(Nearness),
}

/// How near something heard is, the farthest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Nearness {
    Far,
    Nearing,
    Near,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Warning {
    /// A tier 3 creature takes aim at the player's head.
    Aim,
    /// The first tier 3 mind of the run is on the floor.
    Mind,
    /// The player's last head is badly hurt.
    LastHead,
    /// One of the player's limbs stopped working.
    Disabled,
    /// The player caught a harmful status.
    Status,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// A blow, with everything that is heard at once. `contact` is None
    /// for a pure element (a breath, a glare).
    Blow {
        contact: Option<Contact>,
        element: Option<Element>,
        outcome: Outcome,
        loss: Option<Loss>,
    },
    /// A part lost to something other than a blow (poison, thorns).
    Lost(Loss),
    Shot(Release),
    Warning(Warning),
    Voice(Group, Moment),
    /// The voice of an alien, which is in no group.
    AlienVoice(Moment),
    Alien(Strange),
    Handling(Handling),
    Change(Change),
    Step(Ground),
    Place(Place),
    /// The game says no to what the player tried.
    Refused,
}

impl Sound {
    /// Whether it comes out of a creature's mouth: one of them a turn.
    fn is_voice(self) -> bool {
        matches!(self, Sound::Voice(..) | Sound::AlienVoice(_) | Sound::Alien(Strange::Speaks))
    }
}

/// One sound of a turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub sound: Sound,
    /// The attack's size, or that of the creature whose voice it is, 1 to 5
    /// (2 where there is neither).
    pub size: i32,
    /// Whom it happens to, and whether that is the player.
    pub actor: u32,
    pub on_player: bool,
    /// The player did it.
    pub by_player: bool,
    /// Tiles from the player (x, y).
    pub offset: (i32, i32),
}

/// GUESS: the player's last head is "badly hurt" at this share of its max
/// HP or less.
const LAST_HEAD_LOW: f32 = 0.34;

/// GUESS: a creature cries out when one blow takes this share of a part's
/// max HP or more. Every scratch would be too much.
const CRY_SHARE: f32 = 0.25;

/// How a melee attack with this verb touches. None for a verb it doesn't
/// know; a test checks that every attack in the game has one.
pub fn verb_contact(verb: &str) -> Option<Contact> {
    Some(match verb {
        "bite" | "nip" | "nibble" | "chew" | "chomp" | "snap" | "peck" | "beak" | "bill" | "frostbite"
        | "latch onto" => Contact::Teeth,
        "claw" | "claw at" | "scratch" | "rake" | "slash" | "slice" | "tear" | "maul" | "shred" | "shear" | "snip"
        | "pinch" | "chop" | "hack" | "cleave" | "hew" | "reap" | "scythe" | "swipe" => Contact::Blade,
        "sting" | "stab" | "pierce" | "gore" | "impale" | "jab" | "poke" | "prick" | "spear" | "spike" | "thrust"
        | "lunge" | "hook" | "pick" | "probe" => Contact::Point,
        "kick" | "punch" | "pound" | "stomp" | "stamp" | "slam" | "bash" | "smash" | "club" | "hammer" | "headbutt"
        | "butt" | "ram" | "barge" | "bump" | "box" | "buffet" | "crush" | "strike" | "hit" | "rap" | "shove"
        | "shovel" | "scoop" | "clang" | "fling" => Contact::Blow,
        "lash" | "whip" | "flail" | "flick" | "slap" | "sweep" | "swing" | "whirl" => Contact::Lash,
        "engulf" | "squeeze" | "coil" | "wrap" | "smother" | "choke" | "clutch" | "grasp" | "grip" | "clamp"
        | "seize" | "snatch" | "cage" | "entangle" | "dissolve" | "touch" | "wither" | "surge" | "scorch" | "singe"
        | "sear" | "flare" | "chill" | "shock" | "zap" | "jolt" | "crackle" => Contact::Soft,
        _ => return None,
    })
}

/// What a natural shot with this verb leaves with: something thrown or
/// spat, or (`Some(None)`) nothing, for what has its sound where it lands
/// (a breath, a tongue). None for a verb it doesn't know; a test checks that
/// every natural shot is known.
pub fn verb_release(verb: &str) -> Option<Option<Release>> {
    Some(match verb {
        "hurl" | "hurl a bone at" | "hurl fire at" | "throw" | "fling" | "dart" | "shoot" | "blast" => {
            Some(Release::Throw)
        }
        "sling" => Some(Release::Sling),
        "spit" | "spray" | "sprinkle" | "spout" | "squirt" | "squirt ink" | "web" | "jet" | "douse" => {
            Some(Release::Spit)
        }
        "lash" | "flick" | "snap" => None,
        "breathe" | "breathe fire at" | "burn" | "scorch" | "roast" | "bolt" | "firebolt" | "frostbolt" | "spark"
        | "surge" => None,
        "exhale" | "inhale" => None,
        "howl" | "wail" | "roar" | "sing" | "pipe" | "glare" | "gaze" | "hex" => Some(Release::Voice),
        _ => return None,
    })
}

/// How an attack touches. What flies lands by its damage type, since its
/// verb is how it was sent; what does neither (a howl, a pure element)
/// touches nothing.
fn contact(atk: &Attack) -> Option<Contact> {
    let by_kind = match atk.damage_type {
        DamageType::Elemental => return None,
        DamageType::Sharp => Contact::Point,
        DamageType::Blunt if atk.damage.1 > 0 => Contact::Blow,
        DamageType::Blunt => Contact::Soft,
    };
    if atk.range.is_none() {
        return Some(verb_contact(atk.verb).unwrap_or(by_kind));
    }
    if atk.weapon.is_none() && matches!(verb_release(atk.verb), Some(None | Some(Release::Voice))) {
        // A tongue or a long neck reaches; a voice or a look doesn't.
        return match atk.verb {
            "lash" | "flick" | "snap" => verb_contact(atk.verb),
            // The visor's beam, which has no element to be heard by.
            "burn" => Some(Contact::Soft),
            _ => None,
        };
    }
    Some(by_kind)
}

/// Whose voice a species has: its group's, and the young have that of what
/// they grow into (GUESS).
fn voice_of(species: Species) -> Group {
    match species {
        Species::Spiderling | Species::YoungLocust => Group::Arthropod,
        Species::Hatchling => Group::Dinosaur,
        _ => species.group(),
    }
}

/// Whose voice an actor has. One that passes for something else sounds like
/// that.
fn voice_of_actor(a: &Actor) -> Group {
    let shown = a.rules.t3.disguise.as_ref().map(|d| d.species).or(a.species);
    shown.map_or(Group::Humanoid, voice_of)
}

/// What the player hears underfoot on a tile of such a floor.
fn ground(tile: Tile, theme: Theme) -> Ground {
    match tile {
        Tile::Shallow | Tile::Deep | Tile::Spring => Ground::Water,
        Tile::Plants | Tile::Trampled => Ground::Plants,
        Tile::Embers => Ground::Embers,
        Tile::Tar => Ground::Tar,
        Tile::Glass => Ground::Glass,
        Tile::Tunnel | Tile::Filter => Ground::Tunnel,
        _ if theme == Theme::Warren => Ground::Earth,
        _ => Ground::Stone,
    }
}

/// How a thing sounds when it is put on, taken up or put away.
pub(super) fn equip_sound(gear: &Gear) -> Handling {
    match gear.roll.material {
        Some(Material::Bronze | Material::Iron | Material::Steel) => Handling::EquipMetal,
        _ => Handling::EquipSoft,
    }
}

impl Game {
    /// Whether what happens to the actor at `idx` may be heard now.
    fn heard(&self, idx: usize) -> bool {
        let a = &self.actors[idx];
        !self.mute && (a.is_player() || self.player_sees(a.pos) && !self.out_of_sight(a))
    }

    fn push_cue(&mut self, idx: usize, by_player: bool, size: i32, sound: Sound) {
        let (a, me) = (&self.actors[idx], self.actors[0].pos);
        let offset = (a.pos.0 - me.0, a.pos.1 - me.1);
        self.cues.push(Cue { sound, size, actor: a.id, on_player: idx == 0, by_player, offset });
    }

    /// A blow by the actor at `att` on the one at `def`.
    pub(super) fn cue_blow(
        &mut self,
        att: usize,
        def: usize,
        atk: &Attack,
        element: Option<Element>,
        outcome: Outcome,
    ) {
        if self.heard(def) {
            // A miss has no element to feel, unless that is all there is.
            let contact = contact(atk);
            let element = element.filter(|_| outcome != Outcome::Miss || contact.is_none());
            if contact.is_none() && element.is_none() {
                return;
            }
            self.push_cue(def, att == 0, atk.size, Sound::Blow { contact, element, outcome, loss: None });
        }
    }

    /// The actor at `idx` lost a part: heard with the blow that did it, if
    /// that was heard just before.
    pub(super) fn cue_loss(&mut self, idx: usize, how: Cut) {
        if !self.heard(idx) {
            return;
        }
        let lost = if how == Cut::Sever { Loss::Severed } else { Loss::Destroyed };
        let id = self.actors[idx].id;
        // What the blow set off (a status, a cry) may have been heard in
        // between.
        for cue in self.cues.iter_mut().rev().take(4).filter(|c| c.actor == id) {
            if let Sound::Blow { outcome: Outcome::Landed, loss: loss @ None, .. } = &mut cue.sound {
                *loss = Some(lost);
                return;
            }
        }
        self.push_cue(idx, false, 2, Sound::Lost(lost));
    }

    /// The actor at `att` lets a shot go (`verb_release`).
    pub(super) fn cue_shot(&mut self, att: usize, atk: &Attack) {
        if !self.heard(att) {
            return;
        }
        let grips = &self.actors[att].body.grips;
        let launcher = atk.weapon.and_then(|id| grips.iter().find(|g| g.gear.id == id)).and_then(|g| g.gear.launcher());
        let release = match (launcher.map(|l| l.ammo), atk.verb) {
            (Some(AmmoKind::Arrow), _) => Release::Bow,
            (Some(AmmoKind::Bolt), _) => Release::Crossbow,
            (Some(AmmoKind::Stone), _) => Release::Sling,
            (Some(AmmoKind::Dart), _) => Release::Spit,
            (None, _) if atk.weapon.is_some() => Release::Throw,
            (None, verb) => match verb_release(verb) {
                Some(Some(release)) => release,
                Some(None) => return self.cue_alien_part(att, atk.source, Strange::Ray),
                None => Release::Throw,
            },
        };
        if release == Release::Voice {
            // The player howls with the voice of whatever the part is from.
            let part = self.actors[att].body.part(atk.source).filter(|_| att == 0).map(|p| p.def);
            self.push_voice(att, part.and_then(crate::mutate::part_owner), Moment::Call);
            return;
        }
        self.push_cue(att, att == 0, atk.size, Sound::Shot(release));
    }

    /// The creature at `idx` gives voice, if it can be heard: once a turn,
    /// and its death is heard instead of anything before it.
    pub(crate) fn cue_voice(&mut self, idx: usize, moment: Moment) {
        let a = &self.actors[idx];
        let sound = self.alien_voice(idx, moment).unwrap_or(Sound::Voice(voice_of_actor(a), moment));
        self.cue_voice_as(idx, a.shown_body().size_class(), sound);
    }

    /// `cue_voice` with this sound, which is one of a voice.
    pub(super) fn cue_voice_as(&mut self, idx: usize, size: i32, sound: Sound) {
        let a = &self.actors[idx];
        if a.is_player() || !self.heard(idx) {
            return;
        }
        let id = a.id;
        let own = |c: &Cue| c.actor == id && c.sound.is_voice();
        if matches!(sound, Sound::Voice(_, Moment::Die) | Sound::AlienVoice(Moment::Die)) {
            self.cues.retain(|c| !own(c));
        } else if self.cues.iter().any(own) {
            return;
        }
        self.push_cue(idx, false, size, sound);
    }

    /// The actor at `idx` sounds like `species`, or else like what it is.
    fn push_voice(&mut self, idx: usize, species: Option<Species>, moment: Moment) {
        let a = &self.actors[idx];
        let group = species.map_or_else(|| voice_of_actor(a), voice_of);
        let size = a.shown_body().size_class();
        self.push_cue(idx, idx == 0, size, Sound::Voice(group, moment));
    }

    /// The creature at `idx` is after the player. Heard once, the first
    /// time the player can see it.
    pub(crate) fn cue_hunt(&mut self, idx: usize) {
        if !self.actors[idx].mind.called && self.heard(idx) {
            self.actors[idx].mind.called = true;
            self.cue_voice(idx, Moment::Call);
        }
    }

    /// A blow took `dmg` off a part of the creature at `idx` that has at
    /// most `max_hp`.
    pub(super) fn cue_cry(&mut self, idx: usize, dmg: i32, max_hp: i32) {
        if dmg as f32 >= max_hp as f32 * CRY_SHARE {
            self.cue_voice(idx, Moment::Hurt);
        }
    }

    /// Something heard where the actor at `idx` is, if that can be heard.
    pub(super) fn cue_at(&mut self, idx: usize, sound: Sound) {
        if self.heard(idx) {
            self.push_cue(idx, idx == 0, 2, sound);
        }
    }

    /// The player's own doing, or something they are always told of.
    pub(super) fn cue_own(&mut self, sound: Sound) {
        self.cue_at(0, sound);
    }

    /// A potion breaks on `tile`, which the player sees.
    pub(super) fn cue_shatter(&mut self, tile: (i32, i32)) {
        let me = &self.actors[0];
        if !self.mute {
            let offset = (tile.0 - me.pos.0, tile.1 - me.pos.1);
            self.cues.push(Cue {
                sound: Sound::Handling(Handling::Shatter),
                size: 2,
                actor: me.id,
                on_player: offset == (0, 0),
                by_player: false,
                offset,
            });
        }
    }

    /// The player took a step, onto the tile they are on now.
    pub(super) fn cue_step(&mut self) {
        let me = self.player();
        let ground = ground(self.map.tile(me.pos.0, me.pos.1), self.theme);
        if !self.moves(me).flies || ground == Ground::Tunnel {
            self.cue_own(Sound::Step(ground));
        }
    }

    /// Something the player must not miss. Call it where the log says so.
    pub(super) fn cue_warning(&mut self, warning: Warning) {
        if !self.mute {
            self.push_cue(0, false, 2, Sound::Warning(warning));
        }
    }

    /// Say no to something the player tried.
    pub fn refuse(&mut self, why: String) {
        self.message(why);
        self.push_cue(0, true, 2, Sound::Refused);
    }

    /// Whether the player is down to one head, and that one badly hurt.
    pub(crate) fn last_head_low(&self) -> bool {
        let mut heads = self.player().body.parts.iter().filter(|p| p.category() == Category::Head);
        match (heads.next(), heads.next()) {
            (Some(head), None) => head.hp as f32 <= head.max_hp() as f32 * LAST_HEAD_LOW,
            _ => false,
        }
    }
}
