//! `Actor`: the player or a creature on the map.

use super::*;

/// Facts worked out from the roster data.
impl Species {
    /// The size class of a freshly spawned one (`Body::size_class`).
    pub fn size_class(self) -> i32 {
        self.body(&mut IdGen::default()).size_class()
    }

    /// The first letter of the last word of its name (Chig: small dog =
    /// d, giant stag beetle = b), a capital for size class 4 or more.
    /// Creatures sharing a letter are told apart by threat colour and
    /// their name on hover.
    pub fn glyph(self) -> char {
        let letter = self.name().split_whitespace().last().and_then(|w| w.chars().next()).unwrap_or('?');
        if self.size_class() >= 4 {
            letter.to_ascii_uppercase()
        } else {
            letter.to_ascii_lowercase()
        }
    }

    /// Size class 5 creatures are drawn bold as well as capital.
    pub fn bold(self) -> bool {
        self.size_class() >= 5
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Actor {
    pub id: u32,
    pub species: Option<Species>,
    pub pos: (i32, i32),
    pub energy: i32,
    pub body: Body,
    /// Score for killing it: the point value of the body it spawned with.
    pub points: f32,
    /// Threat colour, 0.0 green to 1.0 red (`threat_level`), fixed when it
    /// spawns from its total effectiveness against the player's at the
    /// start of the floor. 0.5 for the player.
    pub threat: f32,
    /// Turns this enemy has taken, for regeneration extras (a hound's
    /// nose). The player counts `Game::player_turns` instead.
    pub turns: u64,
    /// Straight steps and last leap, for charges and leaps (group A).
    pub motion: Motion,
    /// State for reactive extras (group B): stillness, cocoons, first hits.
    pub reactive: Reactive,
    /// Statuses and natural-attack recharges (group C, `status_fx`).
    pub status: StatusSet,
    /// Creature rule state: d2, d3, grab, b2, t3, rl3, ud3 (`rule_state`).
    pub rules: ActorRules,
    /// What it carries and remembers as an enemy (`ai`).
    pub mind: Mind,
    /// The name of its generated type ("two-headed rat"), when that is
    /// not just its species' name.
    #[serde(with = "crate::save::by_name")]
    pub label: Option<crate::names::Name>,
    /// Its personal name, then its whole name with its type in front
    /// ("Grishak", "winged fire rat Grishak"): floor loners and mutant
    /// guardians only (`names`).
    #[serde(with = "crate::save::by_name")]
    pub given: Option<(&'static str, &'static str)>,
    /// The name of the swarm guardian it is one of ("Grishak's pack"),
    /// shared by every copy (`names::pack_name`).
    #[serde(default, with = "crate::save::by_name")]
    pub pack: Option<crate::names::Name>,
    /// Its type's glyph and whether it is drawn bold, when generated
    /// (a dragon rat is a capital R).
    pub look: Option<(char, bool)>,
    /// What it is on its floor. None for the player and arena creatures.
    pub role: Option<Role>,
    /// What mutation changed on its type (`Kind::changes`).
    pub changes: Vec<String>,
    /// Its type's body, kept by creatures with an ash heart so they rise
    /// from their ashes as their own type.
    pub proto: Option<std::sync::Arc<Body>>,
    /// A potion an enemy carries (consumables: 25% of mind tier 3).
    pub potion: Option<crate::consumables::Consumable>,
    /// Where the run screen lists it, once the player has seen it (`journal`).
    #[serde(default)]
    pub seen: Option<journal::Seen>,
    /// Feeding the floor gives it nothing: it followed the player down,
    /// or is an alien (`feeding`).
    #[serde(default)]
    pub unfed: bool,
}

pub const PLAYER_ID: u32 = 0;

impl Actor {
    /// An actor with nothing but a place and a body: no energy, no points,
    /// yellow threat and every other state at its default.
    pub(super) fn blank(id: u32, species: Option<Species>, pos: (i32, i32), body: Body) -> Actor {
        Actor {
            id,
            species,
            pos,
            energy: 0,
            body,
            points: 0.0,
            threat: 0.5,
            turns: 0,
            motion: Motion::default(),
            reactive: Reactive::default(),
            status: StatusSet::default(),
            rules: ActorRules::default(),
            mind: Mind::default(),
            label: None,
            given: None,
            pack: None,
            look: None,
            role: None,
            changes: Vec::new(),
            proto: None,
            potion: None,
            seen: None,
            unfed: false,
        }
    }

    pub fn is_player(&self) -> bool {
        self.id == PLAYER_ID
    }

    /// The player's ally (build handoff section 2): brood young of the
    /// player's own brood, a horror the player stitched, or a prisoner they
    /// freed.
    pub fn allied(&self) -> bool {
        !self.is_player()
            && (self.rules.b2.parent == Some(PLAYER_ID)
                || self.rules.t3.stitched_by == Some(PLAYER_ID)
                || self.rules.freed)
    }
    pub fn name(&self) -> &'static str {
        // Tier 3 batch: a disguised rakshasa passes for another species.
        if let Some(d) = &self.rules.t3.disguise {
            return d.species.name();
        }
        self.given.map_or_else(|| self.type_name(), |(_, full)| full)
    }
    /// The name of what it is, without a personal name: its generated
    /// type or its species ("you" for the player).
    pub fn type_name(&self) -> &'static str {
        self.label.unwrap_or_else(|| self.species.map_or("you", Species::name))
    }
    pub fn glyph(&self) -> char {
        if let Some(d) = &self.rules.t3.disguise {
            return d.species.glyph();
        }
        self.look.map_or_else(|| self.species.map_or('@', Species::glyph), |l| l.0)
    }
    /// Drawn bold (size class 5).
    pub fn bold(&self) -> bool {
        if let Some(d) = &self.rules.t3.disguise {
            return d.species.bold();
        }
        self.look.map_or_else(|| self.species.is_some_and(Species::bold), |l| l.1)
    }
}
