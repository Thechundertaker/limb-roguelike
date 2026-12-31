//! The floors under the trial: a chain of them, one way, that no roll at the
//! stairs ever offers. Each has a main machine, and stopping that opens its
//! stairs (Chig). Their rooms are built in `mapgen::trial`, their rules played
//! in `game::trial`.

/// One of the chain's floors, in the order they come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TrialFloor {
    /// Belts carry sealed crates in from the dark.
    Receiving,
    /// Shelves of loose parts, and porters who want them back.
    ColdStores,
    /// Gear rolls off the line, between channels of molten metal.
    Megaforge,
    /// Strips of floor crush what is on them, on a steady beat.
    MulchWorks,
    /// A guardian that gains parts until the press stops.
    GuardianWorks,
    /// Every room is changed into a piece of another floor again and again.
    SetShop,
    /// Lightning jumps between coils on a beat, until its generators stop.
    PowerPlant,
    /// The healthier the player, the stronger what each room holds.
    OddsRoom,
    /// Those who watch, and cameras that call guards.
    Gallery,
    /// The heart of it, and the last fight.
    Core,
}

impl TrialFloor {
    pub const ALL: [TrialFloor; 10] = [
        TrialFloor::Receiving,
        TrialFloor::ColdStores,
        TrialFloor::Megaforge,
        TrialFloor::MulchWorks,
        TrialFloor::GuardianWorks,
        TrialFloor::SetShop,
        TrialFloor::PowerPlant,
        TrialFloor::OddsRoom,
        TrialFloor::Gallery,
        TrialFloor::Core,
    ];

    /// The floor its stairs lead to.
    pub fn next(self) -> Option<TrialFloor> {
        let at = TrialFloor::ALL.iter().position(|f| *f == self)?;
        TrialFloor::ALL.get(at + 1).copied()
    }

    pub fn name(self) -> &'static str {
        match self {
            TrialFloor::Receiving => "Receiving",
            TrialFloor::ColdStores => "Cold Stores",
            TrialFloor::Megaforge => "Megaforge",
            TrialFloor::MulchWorks => "Mulch Works",
            TrialFloor::SetShop => "Set Shop",
            TrialFloor::GuardianWorks => "Guardian Works",
            TrialFloor::PowerPlant => "Power Plant",
            TrialFloor::OddsRoom => "Odds Room",
            TrialFloor::Gallery => "Gallery",
            TrialFloor::Core => "Core",
        }
    }

    /// The log line for arriving there. GUESS on the words.
    pub fn arrival(self) -> &'static str {
        match self {
            TrialFloor::Receiving => "Receiving: conveyor belts rumble out of the dark, carrying sealed crates.",
            TrialFloor::ColdStores => {
                "Cold Stores: frost-rimmed shelves of labelled limbs, kept in pristine shape. Somebody is counting them."
            }
            TrialFloor::Megaforge => {
                "The Megaforge: a towering hammer falls, molten metal runs in channels, and fresh gear tumbles off the line."
            }
            TrialFloor::MulchWorks => {
                "Mulch Works: grinders and filters. Whole strips of the floor slam down on a steady beat."
            }
            TrialFloor::SetShop => "The Set Shop: half-built caves, crypts and jungles dangle on ropes and rails.",
            TrialFloor::GuardianWorks => {
                "Guardian Works: this is where they're assembled and sealed. One is still on the line."
            }
            TrialFloor::OddsRoom => "The Odds Room: spinning counters line every wall, and every tally is about you.",
            TrialFloor::Gallery => "The Gallery: tiered seats loom behind dark glass, and none of them are empty.",
            TrialFloor::Core => "The Core: a single white chamber around the heart of it all. Someone is already waiting.",
            TrialFloor::PowerPlant => "The Power Plant: three roaring generators, with arcs of lightning snapping between tall coils.",
        }
    }

    /// Its main machine.
    pub fn machine(self) -> &'static str {
        match self {
            TrialFloor::Receiving => "belt drive",
            TrialFloor::ColdStores => "cooling plant",
            TrialFloor::Megaforge => "great hammer",
            TrialFloor::MulchWorks => "main grinder",
            TrialFloor::SetShop => "scene changer",
            TrialFloor::GuardianWorks => "seal press",
            TrialFloor::PowerPlant => "generator",
            TrialFloor::OddsRoom => "odds engine",
            TrialFloor::Gallery => "broadcast desk",
            TrialFloor::Core => "core",
        }
    }

    /// What else happens when that stops. GUESS on the words.
    pub fn standstill(self) -> &'static str {
        match self {
            TrialFloor::Receiving => "The belts empty out and groan to a halt.",
            TrialFloor::ColdStores => "Nobody will come for the stock now, though it is already starting to thaw.",
            TrialFloor::Megaforge => "The line grinds still, and the molten channels dull.",
            TrialFloor::MulchWorks => "The crushers hang frozen overhead.",
            TrialFloor::SetShop => "The half-built sets hang motionless.",
            TrialFloor::GuardianWorks => "It won't gain another part.",
            TrialFloor::OddsRoom => "Every counter drops to zero.",
            TrialFloor::Gallery => "Every camera slumps dark.",
            // Nothing stops it but the choice.
            TrialFloor::Core => "",
            TrialFloor::PowerPlant => "Silence settles in the dark.",
        }
    }
}
