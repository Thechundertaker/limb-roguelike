//! Floor themes (themed floors handoff, 2026-12-22): which look a floor
//! has, who lives there and how often the stairs offer it. `mapgen` builds
//! the rooms and terrain of each (one file per theme), `game::floors` picks
//! the creatures. A new theme is a row in `themes!`, the match arms the
//! compiler then asks for, and a file in `src/mapgen/`.

mod trial;
pub use trial::TrialFloor;

use crate::creatures::families::families;
use crate::creatures::roster::Group;
use crate::game::Species;
use crate::item_roll::CreatureFamily;
use crate::map::Moves;
use crate::rng::Rng;

/// One row per theme: its variant, its name and its set.
macro_rules! themes {
    ($($(#[$doc:meta])* $theme:ident, $name:literal, $set:ident;)*) => {
        /// What a floor looks like and who lives there.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        #[derive(serde::Serialize, serde::Deserialize)]
        pub enum Theme {
            $($(#[$doc])* $theme,)*
            /// A boss floor (`game::boss_floor`): four rooms and an arena.
            /// Never rolled, so not in `ALL`.
            Colosseum,
            /// The stops where the player fights aliens
            /// (`game::alien_fights`). Never rolled either.
            TheProof,
            Freedom,
            FinalOffer,
            /// A floor under the trial (`TrialFloor`). Never rolled either.
            Trial(TrialFloor),
        }

        impl Theme {
            /// Every theme the stairs can roll.
            pub const ALL: [Theme; [$($name),*].len()] = [$(Theme::$theme),*];

            pub fn name(self) -> &'static str {
                match self {
                    $(Theme::$theme => $name,)*
                    Theme::Colosseum => "Colosseum",
                    Theme::TheProof => "The proof",
                    Theme::Freedom => "Freedom",
                    Theme::FinalOffer => "Final offer",
                    Theme::Trial(floor) => floor.name(),
                }
            }

            /// Which part of the roll at the stairs it belongs to.
            pub fn set(self) -> Set {
                match self {
                    $(Theme::$theme => Set::$set,)*
                    Theme::Colosseum => Set::Boss,
                    Theme::TheProof | Theme::Freedom | Theme::FinalOffer => Set::Stop,
                    Theme::Trial(_) => Set::Trial,
                }
            }
        }
    };
}

themes! {
    /// The plain floor, open to every creature. Floor 1 always (Chig).
    #[default]
    Halls, "Halls", Mixed;
    /// Pools with a shallow edge and a deep middle.
    Flooded, "Flooded", Mixed;
    /// Chasms across the rooms.
    Rifts, "Rifts", Mixed;
    /// Small rooms with rows of tombs.
    Crypts, "Crypts", Mixed;
    /// Big open rooms with a few trees.
    Wilds, "Wilds", Mixed;
    /// Halls with thick patches of tall plants.
    Overgrown, "Overgrown", Mixed;
    /// Halls with glowing channels and pits of embers.
    Foundry, "Foundry", Mixed;
    /// Rooms of rough outline with lumps of rock in them.
    Caves, "Caves", Mixed;
    /// Halls with many openings and broken inner walls.
    Ruins, "Ruins", Mixed;
    /// Square halls with two rows of pillars and an altar at one end.
    Temple, "Temple", Mixed;
    /// Grass stems, litter that hides whoever starts in it, dew pools.
    Undergrowth, "Undergrowth", Single;
    /// One chain of long curving halls, the stairs at its far end.
    WindingDeep, "Winding Deep", Single;
    /// A field with hardly a wall, where some of the killed get up again.
    Battlefield, "Battlefield", Single;
    /// Round rooms with rings of trees, and springs that heal once.
    SacredGrove, "Sacred Grove", Single;
    /// An old zoo: pens with bars between them, a different animal in each.
    Menagerie, "Menagerie", Single;
    /// Wide valleys with giant bones, and tar that slows walkers.
    TarPits, "Tar Pits", Single;
    /// A lived-in fort: barracks, an armoury, and half of its people armed.
    Stronghold, "Stronghold", Single;
    /// Rows of benches and broken glass, and twice the usual potions.
    Laboratory, "Laboratory", Single;
    /// Halls with webs strung between their pillars.
    Webs, "Webs", Single;
    /// Chambers in the earth, with low tunnels that only small bodies fit.
    Warren, "Warren", Single;
    /// Gardens in bloom, whose creatures are calm until wronged.
    Paradise, "Paradise", Single;
    /// Heaps of bones and loose limbs, which the undead stitch on.
    CharnelHouse, "Charnel House", Single;
    /// Tall plants nearly everywhere, which big bodies flatten as they go.
    Jungle, "Jungle", Single;
    /// Rows of barred cells and the rooms of their guards.
    Prison, "Prison", Single;
    /// Rooms that each lend their element to blows that have none.
    Confluence, "Confluence", Single;
    /// Wide halls open to the sky, with clouds that drift through them.
    Cloudtops, "Cloudtops", Single;
    /// A maze of thorns, where the creature that hunts alone comes for you.
    BrambleMaze, "Bramble Maze", Single;
    /// Rooms with walls of scales, whose doors close and open.
    Coils, "Coils", Single;
    /// Many small round cells, whose creatures call the next rooms.
    Hive, "Hive", Subtype;
    /// Chasms in nearly every room, the loner over one of them.
    Aerie, "Aerie", Subtype;
    /// Straight rows of pillars, creatures that stand still as statues.
    Workshop, "Workshop", Subtype;
    /// Crypts in the dark.
    Haunt, "Haunt", Subtype;
    /// Caves full of dogs, in bigger packs of weaker ones.
    WolfDen, "Wolf Den", Subtype;
    /// Wide rooms with tall plants, where packs roam the whole floor.
    HuntingGrounds, "Hunting Grounds", Subtype;
    /// A few huge rooms with one giant in each.
    GiantsHall, "Giants' Hall", Subtype;
    /// Big caves with embers; one dragon lies on a hoard by the stairs.
    DragonHoard, "Dragon Hoard", Subtype;
}

/// The dogs of the Wolf Den (Chig).
pub const DOGS: &[Species] = &[
    Species::SmallDog,
    Species::Hound,
    Species::Fox,
    Species::Wolf,
    Species::Hyena,
    Species::Cerberus,
    Species::Barghest,
    Species::Hellhound,
    Species::CuSith,
    Species::TeumessianFox,
    Species::Fenrir,
    Species::Werewolf,
    Species::SkeletalHound,
    Species::ZombieDog,
];

/// The raptors and big meat-eaters of the Hunting Grounds (Chig).
pub const HUNTERS: &[Species] = &[
    Species::Microraptor,
    Species::Sinosauropteryx,
    Species::Oviraptor,
    Species::Velociraptor,
    Species::Dilophosaurus,
    Species::Herrerasaurus,
    Species::Utahraptor,
    Species::Allosaurus,
    Species::Ceratosaurus,
    Species::Tyrannosaurus,
    Species::Spinosaurus,
    Species::Giganotosaurus,
    Species::Archaeopteryx,
    Species::Eoraptor,
    Species::Sinornithosaurus,
    Species::Masiakasaurus,
    Species::Majungasaurus,
    Species::Carcharodontosaurus,
    Species::Saurornithoides,
    Species::Dromaeosaurus,
    Species::Tarbosaurus,
];

/// Themes that share a part of the roll for what the stairs offer (Chig).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    /// Halls and the themes that suit two creature groups.
    Mixed,
    /// Only one creature group lives there.
    Single,
    /// One narrow kind of creature lives there. At most once a run, never
    /// two running (Chig).
    Subtype,
    /// Every fifth floor, whatever the roll (Chig).
    Boss,
    /// A stop between two floors, for whoever wears enough alien parts (Chig).
    Stop,
    /// The floors under the trial.
    Trial,
}

impl Set {
    /// How often each comes up (Chig: two in five mixed, two in five
    /// single-type, one in five subtype). One with nothing to offer gives its share to `Mixed`.
    pub const SHARES: [(Set, usize); 3] = [(Set::Mixed, 2), (Set::Single, 2), (Set::Subtype, 1)];
}

/// Creatures at home in a theme's terrain, who come up more often there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtHome {
    Swimmers,
    Fliers,
    /// Creatures with fire affinity.
    Fiery,
}

/// A narrow kind of creature, for a subtype floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kin {
    Species(&'static [Species]),
    Family(CreatureFamily),
}

/// Who lives in a Hive: ants, bees, wasps and termites.
pub const HIVE_KIN: &[Species] = &[
    Species::GiantAnt,
    Species::GiantFireAnt,
    Species::GiantBulletAnt,
    Species::GiantArmyAnt,
    Species::GiantVelvetAnt,
    Species::GiantAntQueen,
    Species::GiantTermite,
    Species::GiantTermiteKing,
    Species::GiantBee,
    Species::GiantBeeQueen,
    Species::GiantWasp,
    Species::GiantHornet,
];

impl Kin {
    pub fn has(self, s: Species) -> bool {
        match self {
            Kin::Species(list) => list.contains(&s),
            Kin::Family(f) => families(s).contains(&f),
        }
    }
}

/// Who a floor's creature types are picked from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Home {
    Anyone,
    /// Three of the six main types come from these two groups
    /// (`floors::THEMED_KINDS`), the rest from anyone.
    Half([Group; 2], Option<AtHome>),
    /// Everything the floor is made with is of this group (Chig): the main
    /// types, the guardian, the refill creatures, nests and vault guards.
    Only(Group),
    /// Everything is of this kin, or of the wider group where none of it
    /// fits a budget or has a free letter (Chig).
    Kin(Kin, Group),
}

impl Home {
    /// Whom to pick from when nobody here has a free letter: None if a
    /// letter is shared instead.
    pub fn wider(self) -> Option<Home> {
        match self {
            Home::Anyone | Home::Only(_) => None,
            Home::Half(..) => Some(Home::Anyone),
            Home::Kin(_, group) => Some(Home::Only(group)),
        }
    }

    /// Who may stand in for a main type or join them: a vault's guard, and
    /// the main types that needn't fit a `Half` theme.
    pub fn others(self) -> Home {
        match self {
            Home::Half(..) => Home::Anyone,
            home => home,
        }
    }
}

impl Theme {
    /// The themes that aren't in `ALL`.
    pub const NEVER_ROLLED: [Theme; 4 + TrialFloor::ALL.len()] = {
        let mut all = [Theme::Colosseum; 4 + TrialFloor::ALL.len()];
        (all[1], all[2], all[3]) = (Theme::TheProof, Theme::Freedom, Theme::FinalOffer);
        let mut i = 0;
        while i < TrialFloor::ALL.len() {
            all[4 + i] = Theme::Trial(TrialFloor::ALL[i]);
            i += 1;
        }
        all
    };

    /// The theme with this name, whatever its case, spaces and hyphens (the
    /// `--theme=` flag).
    pub fn parse(name: &str) -> Option<Theme> {
        let plain = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
        Theme::ALL.into_iter().chain(Theme::NEVER_ROLLED).find(|t| plain(t.name()) == plain(name))
    }

    /// The first floor it can be. Floor 2 has mixed floors only, and dragons
    /// and giants are too strong for the first few (Chig).
    pub fn first_floor(self) -> u32 {
        match (self, self.set()) {
            (Theme::DragonHoard, _) => 5,
            (Theme::GiantsHall, _) => 8,
            (_, Set::Mixed) => 2,
            (_, Set::Single | Set::Subtype) => 3,
            // The first boss is the first who can give alien parts.
            (_, Set::Boss | Set::Stop | Set::Trial) => crate::game::boss_floor::BOSS_FLOOR_EVERY,
        }
    }

    /// The log line for arriving on such a floor.
    pub fn arrival(self) -> &'static str {
        match self {
            Theme::Halls => "Halls: bare stone rooms.",
            Theme::Flooded => "Flooded: water stands in the rooms. Only swimmers and fliers cross the deep parts.",
            Theme::Rifts => "Rifts: chasms split the rooms. Only fliers cross them.",
            Theme::Crypts => "Crypts: small rooms, rows of tombs.",
            Theme::Wilds => "Wilds: wide open rooms, a few trees.",
            Theme::Overgrown => "Overgrown: tall plants fill the rooms. Whatever stands deep in them is hidden.",
            Theme::Foundry => "Foundry: embers glow in the rooms. Stepping on them can set you Burning.",
            Theme::Caves => "Caves: rough rock, no straight walls.",
            Theme::Ruins => "Ruins: broken walls, and many ways into every room.",
            Theme::Temple => "Temple: tall halls, rows of pillars, stone altars.",
            Theme::Undergrowth => "Undergrowth: grass as thick as trees. Things lie in wait in the litter.",
            Theme::WindingDeep => "Winding Deep: one long chain of halls, and the stairs are at its far end.",
            Theme::Battlefield => "Battlefield: an open field of the fallen. Some of what you kill gets up once more.",
            Theme::SacredGrove => "Sacred Grove: rings of trees. A few springs heal the first hurt one to step in.",
            Theme::Menagerie => {
                "Menagerie: iron bars, and a different animal in every pen. Sight and shots pass the bars."
            }
            Theme::TarPits => "Tar Pits: giant bones in wide valleys. The tar slows whoever wades in.",
            Theme::Stronghold => "Stronghold: beds, racks and boots on stone. Half of those with hands are armed.",
            Theme::Laboratory => "Laboratory: rows of benches, broken glass, and potions all over.",
            Theme::Webs => "Webs: threads as thick as rope between the pillars. They hold whoever steps in.",
            Theme::Warren => "Warren: chambers in packed earth, and tunnels too low for anyone but the small.",
            Theme::Paradise => {
                "Paradise: gardens in bloom, and nobody minds you. Hurt one, or take their treasure, and they will."
            }
            Theme::CharnelHouse => "Charnel House: heaps of bones, and loose limbs that the dead stitch on.",
            Theme::Jungle => "Jungle: you can't see past the next leaf. Something big has left trails through it.",
            Theme::Prison => "Prison: rows of barred cells. In two of them somebody rattles their chains.",
            Theme::Confluence => "Confluence: every room glows with an element of its own, and so do your fists.",
            Theme::Cloudtops => {
                "Cloudtops: wide halls open to the sky. Clouds drift through, and hide what is in them."
            }
            Theme::BrambleMaze => "Bramble Maze: thorns on every side. Something in here already knows where you are.",
            Theme::Coils => "Coils: the walls are scales, and warm. They move: a way in may not be a way out.",
            Theme::Hive => "The walls hum. This is a hive: hurt one, and the next rooms come running.",
            Theme::Aerie => "Wind blows up from below. This is an aerie: ledges over chasms, and birds.",
            Theme::Workshop => "Rows of pillars, rows of statues. This is a workshop, and they are not all statues.",
            Theme::Haunt => "The light fails, and something whispers. This is a haunt: nobody sees far here.",
            Theme::WolfDen => "Howls from every side. This is a wolf den, and its packs are big.",
            Theme::HuntingGrounds => {
                "Tracks everywhere, and tall plants. These are hunting grounds: packs roam the whole floor."
            }
            Theme::GiantsHall => "Everything here is built for something far bigger than you. This is a giants' hall.",
            Theme::Colosseum => "Colosseum: a shrine, a graft room, and a gate that shuts behind you.",
            Theme::DragonHoard => "Embers glow, and gold glints by the stairs. This is a dragon's hoard.",
            Theme::TheProof => "The proof: a bare white room with no way out. Something in the walls is watching.",
            Theme::Freedom => {
                "Freedom: this is no dungeon. The hall hums, and shapes crowd behind the glass all round it."
            }
            Theme::FinalOffer => {
                "Final offer: the bridge of a warship. Nobody is watching. At the far end stands one of them, condemned."
            }
            Theme::Trial(floor) => floor.arrival(),
        }
    }

    /// What it is like, in one short line (the choice at the stairs).
    pub fn looks(self) -> &'static str {
        match self {
            Theme::Halls => "Bare stone rooms.",
            Theme::Flooded => "Water stands in the rooms.",
            Theme::Rifts => "Chasms split the rooms.",
            Theme::Crypts => "Small rooms, rows of tombs.",
            Theme::Wilds => "Wide open rooms, a few trees.",
            Theme::Overgrown => "Tall plants to hide in, or be hunted from.",
            Theme::Foundry => "Glowing embers that can set you burning.",
            Theme::Caves => "Rough rock, no straight walls.",
            Theme::Ruins => "Broken walls, many ways in.",
            Theme::Temple => "Pillared halls with stone altars.",
            Theme::Undergrowth => "Grass like trees, litter to hide in.",
            Theme::WindingDeep => "One long chain of halls, no shortcuts.",
            Theme::Battlefield => "An open field where some dead get up.",
            Theme::SacredGrove => "Rings of trees, springs that heal once.",
            Theme::Menagerie => "Barred pens, a new animal in each.",
            Theme::TarPits => "Giant bones, tar that slows you.",
            Theme::Stronghold => "A fort where half of them are armed.",
            Theme::Laboratory => "Benches, glass, twice the potions.",
            Theme::Webs => "Webs between pillars that hold you.",
            Theme::Warren => "Earth chambers, tunnels for the small.",
            Theme::Paradise => "Gardens, treasure, and calm creatures.",
            Theme::CharnelHouse => "Bone heaps, loose limbs, undead who use them.",
            Theme::Jungle => "Plants all over, trails where big ones went.",
            Theme::Prison => "Barred cells. Two hold someone to free.",
            Theme::Confluence => "Each room lends blows its element.",
            Theme::Cloudtops => "Wide halls, clouds that drift and hide.",
            Theme::BrambleMaze => "A maze of thorns, and one hunter after you.",
            Theme::Coils => "Walls of scales that move every 40 turns.",
            Theme::Hive => "Small round cells. Hurt one, and more come.",
            Theme::Aerie => "Ledges over chasms in nearly every room.",
            Theme::Workshop => "Rows of pillars, statues that wake.",
            Theme::Haunt => "Tombs in the dark. Nobody sees far.",
            Theme::WolfDen => "Caves with big packs of weak dogs.",
            Theme::HuntingGrounds => "Wide rooms, tall plants, roaming packs.",
            Theme::GiantsHall => "A few huge rooms, one giant in each.",
            Theme::DragonHoard => "Caves with embers, gear by the stairs.",
            Theme::Colosseum => "A round arena with one boss in it.",
            Theme::TheProof => "White light comes up from below.",
            Theme::Freedom => "The steps are metal, and they hum.",
            Theme::FinalOffer => "The steps are swept clean. No one laughs.",
            // No stairs ever offer these, so nobody reads it.
            Theme::Trial(_) => "",
        }
    }

    /// Who lives there (`home`), in one short line. "Many" where two groups
    /// give about half of the floor's creatures.
    pub fn dwellers(self) -> &'static str {
        match self {
            Theme::Halls => "Any creature",
            Theme::Flooded => "Many dragons, serpents and mundane animals",
            Theme::Rifts => "Many mythic beasts and dinosaurs",
            Theme::Crypts => "Many undead and celestials",
            Theme::Wilds => "Many mundane animals and mythic beasts",
            Theme::Overgrown => "Many dinosaurs and arthropods",
            Theme::Foundry => "Many oddities, dragons and serpents",
            Theme::Caves => "Many arthropods and undead",
            Theme::Ruins => "Many humanoids and oddities",
            Theme::Temple => "Many celestials and humanoids",
            Theme::Undergrowth => "Only arthropods live here.",
            Theme::WindingDeep => "Only dragons and serpents live here.",
            Theme::Battlefield => "Only undead live here.",
            Theme::SacredGrove => "Only mythic beasts live here.",
            Theme::Menagerie => "Only mundane animals live here.",
            Theme::TarPits => "Only dinosaurs live here.",
            Theme::Stronghold => "Only humanoids live here.",
            Theme::Laboratory => "Only elementals and oddities live here.",
            Theme::Webs => "Only arthropods live here.",
            Theme::Warren => "Only mundane animals live here.",
            Theme::Paradise => "Only celestials live here.",
            Theme::CharnelHouse => "Only undead live here.",
            Theme::Jungle => "Only dinosaurs live here.",
            Theme::Prison => "Only humanoids live here.",
            Theme::Confluence => "Only elementals and oddities live here.",
            Theme::Cloudtops => "Only celestials live here.",
            Theme::BrambleMaze => "Only mythic beasts live here.",
            Theme::Coils => "Only dragons and serpents live here.",
            Theme::Hive => "Ants, bees, wasps and termites.",
            Theme::Aerie => "Birds of every sort live here.",
            Theme::Workshop => "Constructs live here.",
            Theme::Haunt => "Ghosts and spirits live here.",
            Theme::WolfDen => "Dogs, wolves and foxes live here.",
            Theme::HuntingGrounds => "Raptors and big meat-eaters live here.",
            Theme::GiantsHall => "Giants, trolls and cyclopes live here.",
            Theme::DragonHoard => "Dragons and drakes live here.",
            Theme::Colosseum => "One boss, and whatever it calls.",
            Theme::TheProof => "Something down there knows you.",
            Theme::Freedom => "They are waiting for you.",
            Theme::FinalOffer => "Someone else has asked for you.",
            Theme::Trial(_) => "",
        }
    }

    /// What this theme adds to the seed of a floor's random streams, so the
    /// two floors on offer don't share a layout. Floor 1 is always the same
    /// one and adds nothing. Taken from the name, so that new themes don't
    /// change the old ones' floors.
    pub fn salt(self, depth: u32) -> u64 {
        if depth <= 1 {
            return 0;
        }
        self.name().bytes().fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3))
    }

    /// Who lives there. Chig: every group has exactly two mixed themes (and
    /// is happy with these pairs), and floors of its own.
    pub fn home(self) -> Home {
        match self {
            Theme::Halls
            | Theme::Colosseum
            | Theme::TheProof
            | Theme::Freedom
            | Theme::FinalOffer
            | Theme::Trial(_) => Home::Anyone,
            Theme::Flooded => Home::Half([Group::Serpent, Group::Mundane], Some(AtHome::Swimmers)),
            Theme::Rifts => Home::Half([Group::MythicBeast, Group::Dinosaur], Some(AtHome::Fliers)),
            Theme::Crypts => Home::Half([Group::Undead, Group::Celestial], None),
            Theme::Wilds => Home::Half([Group::Mundane, Group::MythicBeast], None),
            Theme::Overgrown => Home::Half([Group::Dinosaur, Group::Arthropod], None),
            Theme::Foundry => Home::Half([Group::Oddity, Group::Serpent], Some(AtHome::Fiery)),
            Theme::Caves => Home::Half([Group::Arthropod, Group::Undead], None),
            Theme::Ruins => Home::Half([Group::Humanoid, Group::Oddity], None),
            Theme::Temple => Home::Half([Group::Celestial, Group::Humanoid], None),
            Theme::Undergrowth => Home::Only(Group::Arthropod),
            Theme::WindingDeep => Home::Only(Group::Serpent),
            Theme::Battlefield => Home::Only(Group::Undead),
            Theme::SacredGrove => Home::Only(Group::MythicBeast),
            Theme::Menagerie => Home::Only(Group::Mundane),
            Theme::TarPits => Home::Only(Group::Dinosaur),
            Theme::Stronghold => Home::Only(Group::Humanoid),
            Theme::Laboratory => Home::Only(Group::Oddity),
            Theme::Webs => Home::Only(Group::Arthropod),
            Theme::Warren => Home::Only(Group::Mundane),
            Theme::Paradise => Home::Only(Group::Celestial),
            Theme::CharnelHouse => Home::Only(Group::Undead),
            Theme::Jungle => Home::Only(Group::Dinosaur),
            Theme::Prison => Home::Only(Group::Humanoid),
            Theme::Confluence => Home::Only(Group::Oddity),
            Theme::Cloudtops => Home::Only(Group::Celestial),
            Theme::BrambleMaze => Home::Only(Group::MythicBeast),
            Theme::Coils => Home::Only(Group::Serpent),
            Theme::Hive => Home::Kin(Kin::Species(HIVE_KIN), Group::Arthropod),
            Theme::Aerie => Home::Kin(Kin::Family(CreatureFamily::Bird), Group::MythicBeast),
            Theme::Workshop => Home::Kin(Kin::Family(CreatureFamily::Construct), Group::Oddity),
            Theme::Haunt => Home::Kin(Kin::Family(CreatureFamily::Spirit), Group::Undead),
            Theme::WolfDen => Home::Kin(Kin::Species(DOGS), Group::Mundane),
            Theme::HuntingGrounds => Home::Kin(Kin::Species(HUNTERS), Group::Dinosaur),
            Theme::GiantsHall => Home::Kin(Kin::Family(CreatureFamily::Giant), Group::Humanoid),
            Theme::DragonHoard => Home::Kin(Kin::Family(CreatureFamily::Dragon), Group::Serpent),
        }
    }

    /// The floor's own rule in full, for the encyclopedia.
    pub fn special_rule(self) -> Option<&'static str> {
        match self {
            Theme::Undergrowth => Some("Its creatures start out in the litter, the tall plants, where you can't see them until you stand next to them."),
            Theme::WindingDeep => Some("Every hall opens into the next one only, so you meet them in order. A few side rooms hang off the chain, and the creature that hunts alone starts in one of them."),
            Theme::Battlefield => Some("One in four of what you kill lies still for 5 turns and gets up once more, at half health. Only its last death scores or drops parts. Guardians stay down."),
            Theme::SacredGrove => Some("Two or three springs lie about it. Each heals the first hurt one to step in, you or a creature, as a mending potion of that floor would, and then runs dry."),
            Theme::Menagerie => Some("Every pen holds a different animal, a dozen or more of them, and no two pens side by side the same one. Nobody gets through the bars, but everyone sees and shoots through them. Every pen has a door somewhere."),
            Theme::TarPits => Some("Whoever wades in tar is 40 slower, swimmers too. Only fliers aren't. There is always a way round it."),
            Theme::Stronghold => Some("Half of the creatures with hands start with gear, on top of the weapons some kinds always bring, and drop it when they die. One room at a dead end is the armoury, with two extra pieces of gear."),
            Theme::Laboratory => Some("Twice as many potions lie about as on other floors. Organs are as common as anywhere."),
            Theme::Webs => Some("A web holds whoever steps in, creatures too, with a 40% chance a turn to tear free. Two working arthropod legs walk over them. Fire burns them: whoever is Burning passes."),
            Theme::Warren => Some("Low tunnels join its rooms, and only bodies of size 1 and 2 fit through, yours included. Doors still lead to every room."),
            Theme::Paradise => Some("Its creatures are calm, and fight nobody, until you hurt one or take the treasure of their room. Then everyone who belongs to that room comes for you, and the other rooms stay calm. Four rooms have a piece of gear lying in the open, better than what lies about elsewhere. What lies in a nest or a vault is their room's treasure too. The guardian and the creature that hunts alone are never calm."),
            Theme::CharnelHouse => Some("About ten loose limbs, hands, feet and extras lie about. Any undead with a free slot goes for one it sees within 6 tiles and stitches it on, unless somebody it fights stands next to it. One you cut a limb off can do the same. What it stitched on drops whole when it dies. Take them first, or mulch them."),
            Theme::Jungle => Some("Whoever is of size 4 or 5 flattens the tall plants they walk through, you too. Sight and shots pass over such a trail, both ways, until the plants stand up again 20 turns later. Smaller creatures leave no trail."),
            Theme::Prison => Some("Two cells hold a prisoner in chains, at half health, and no other creature minds it. Walk into it for three turns to break its chains, and it is your ally: it follows you, fights for you, and comes down the stairs if it stands next to you. Whoever sees you at the chains comes for you. Its guards are in the rooms next door."),
            Theme::Confluence => Some("Each room has an element, and its floor the element's colour. A blow or a shot with no element of its own, from a hand, a weapon or a creature, has that of the room its attacker stands in, with all that element does. Elemental attacks keep their own. A doorway has none."),
            Theme::Cloudtops => Some("Clouds hide what is in them, as tall plants do, and nobody shoots through one. They all drift the same way, a tile every 2 turns, and come back in at the other side of their room. Walk along with one and you stay hidden. The room with the stairs has none."),
            Theme::BrambleMaze => Some("The creature that hunts alone always knows where you are. It starts far off and comes for you from your first turn, however weak or strong you are. You hear it roar, and the log tells how near it is. The other creatures let it pass."),
            Theme::Coils => Some("Every 40 turns the coils shift: about a third of the ways between rooms close, and as many open elsewhere. The log warns you 3 turns ahead. Every room can still be reached, and nothing closes on anyone standing in the way. The first ways into the room you arrive in and the room with the stairs never close, and a special room keeps its one way in."),
            Theme::Hive => Some("Hurt one, and everything that belongs to its room and the rooms next door comes for you. Those who come call nobody else. The guardian is a queen or a king with a swarm of workers, who all carry seals. They stay by the stairs, but hurting one of them calls the rooms next door."),
            Theme::Aerie => Some("The creature that hunts alone starts out over a chasm, where you can't reach it on foot, and comes for you once it sees you."),
            Theme::Workshop => Some("Its constructs stand still as statues until you are within 3 tiles in plain sight, or something hits one. A hit also wakes those within 3 tiles of it. The guardian, a vault's guard and the creature that hunts alone are awake."),
            Theme::Haunt => Some("Everyone sees 2 tiles less far, you included, but always at least 1. The stairs show what is around them as usual."),
            Theme::WolfDen => Some("Its packs are bigger than elsewhere, of weaker animals."),
            Theme::HuntingGrounds => Some("Its creatures don't keep to rooms. They cross the floor in packs, wait for their stragglers, and attack what they see, other packs too. The guardian stays at the stairs, and nothing walks into the room you arrive in for the first 20 turns."),
            Theme::GiantsHall => Some("There is one giant to a room, never a group, and each is as strong as a room's whole group would be. The guardian is always a single one."),
            Theme::Colosseum => Some("Nothing lives there but the boss and what it calls. Its heads are tougher than others of their kind, and it thinks. The gate to its arena shuts behind you and the allies next to you, and the gate and the stairs open when it dies. It scores double and leaves a unique item, or a masterwork once you have found them all. Feed the floor mulch at the stairs and its creatures hit harder until the next boss floor, for more score, better gear and picks from the boss's body. Whatever follows you down waits for the next floor."),
            Theme::DragonHoard => Some("The guardian is always one dragon, and three pieces of gear lie in its room."),
            _ => None,
        }
    }
}

impl AtHome {
    /// How many times a creature that moves like this, with fire affinity
    /// or without, counts in a themed pick: those at home in the terrain
    /// come up more often.
    pub fn weight(self, moves: Moves, fiery: bool) -> usize {
        let at_home = match self {
            AtHome::Swimmers => moves.swims,
            AtHome::Fliers => moves.flies,
            AtHome::Fiery => fiery,
        };
        if at_home {
            AT_HOME_WEIGHT
        } else {
            1
        }
    }
}

/// Swimmers in Flooded, fliers in Rifts and creatures with fire affinity in
/// Foundry count this many times. GUESS.
pub const AT_HOME_WEIGHT: usize = 3;

/// The two floors the stairs offer as floor `depth`, below a floor that
/// looks like `above`: always different, and neither is `above` (Chig:
/// never the same twice in a row). `taken`: the run's floors so far
/// (`Game::themes_taken`), for the subtype floors. They depend on these
/// only, on a random stream of their own, so looking again shows the same
/// two.
pub fn on_offer(seed: u64, depth: u32, above: Theme, taken: &[(u32, Theme)]) -> [Theme; 2] {
    // `Rng`'s first roll follows its seed too closely for floors and
    // seeds that lie side by side: a few are thrown away.
    let mut rng = Rng::new(seed.wrapping_mul(0xD1B5_4A32_D192_ED03).wrapping_add(depth as u64 * 0x2000_0003));
    for _ in 0..8 {
        rng.next_u64();
    }
    let open: Vec<Theme> = Theme::ALL
        .into_iter()
        .filter(|t| *t != above && t.first_floor() <= depth)
        .filter(|t| t.set() != Set::Subtype || (above.set() != Set::Subtype && !taken.iter().any(|(_, was)| was == t)))
        .collect();
    let first = roll(&open, &mut rng);
    let rest: Vec<Theme> = open.into_iter().filter(|t| *t != first).collect();
    [first, roll(&rest, &mut rng)]
}

/// One of the `open` themes: its set by share, then evenly within the set.
fn roll(open: &[Theme], rng: &mut Rng) -> Theme {
    let of = |set: Set| open.iter().copied().filter(|t| t.set() == set).collect::<Vec<Theme>>();
    let mut at = rng.index(Set::SHARES.iter().map(|(_, share)| share).sum());
    let mut themes = Vec::new();
    for (set, share) in Set::SHARES {
        if at < share {
            themes = of(set);
            break;
        }
        at -= share;
    }
    if themes.is_empty() {
        themes = of(Set::Mixed);
    }
    themes[rng.index(themes.len())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stairs_offer_two_different_floors_and_never_the_same_again() {
        for seed in 0..500 {
            for depth in 2..12 {
                for above in Theme::ALL {
                    let two = on_offer(seed, depth, above, &[]);
                    assert_ne!(two[0], two[1], "seed {seed} floor {depth}");
                    assert!(!two.contains(&above), "seed {seed} floor {depth}");
                    assert_eq!(two, on_offer(seed, depth, above, &[]));
                    assert!(two.iter().all(|t| t.first_floor() <= depth), "seed {seed} floor {depth}: {two:?}");
                }
            }
        }
    }

    /// Chig: floor 2 mixed only, then two in five mixed, two in five
    /// single-type and one in five subtype. The second floor on offer is rolled among the
    /// rest, evenly too.
    #[test]
    fn each_set_comes_up_as_often_as_decided() {
        // Rolls in 12,000 for each share of the set.
        let rolls = 12_000 / Set::SHARES.iter().map(|(_, share)| share).sum::<usize>();
        for place in 0..2 {
            let mut sets = [0; 3];
            let mut each = [0; Theme::ALL.len()];
            for seed in 0..12_000 {
                assert_eq!(on_offer(seed, 2, Theme::Halls, &[])[place].set(), Set::Mixed);
                let t = on_offer(seed, 9, Theme::Halls, &[])[place];
                sets[Set::SHARES.iter().position(|(s, _)| *s == t.set()).unwrap()] += 1;
                each[Theme::ALL.iter().position(|x| *x == t).unwrap()] += 1;
            }
            for ((set, share), n) in Set::SHARES.into_iter().zip(sets) {
                assert!((share * rolls * 9 / 10..share * rolls * 11 / 10).contains(&n), "{set:?}: {n} of 12000");
            }
            for (t, n) in Theme::ALL.into_iter().zip(each) {
                let of_set = Theme::ALL.into_iter().filter(|x| *x != Theme::Halls && x.set() == t.set()).count();
                let share = Set::SHARES.iter().find(|(set, _)| *set == t.set()).unwrap().1;
                let want = share * rolls / of_set;
                assert!(
                    t == Theme::Halls || (want * 8 / 10..want * 12 / 10).contains(&n),
                    "{}: {n}, not {want}",
                    t.name()
                );
            }
        }
    }

    /// Chig's rule: every category of creature has two mixed floors that fit
    /// it. A floor only it lives on comes on top.
    #[test]
    fn every_creature_group_has_exactly_two_mixed_themes() {
        for g in Group::COUNTED {
            let fits = |t: &Theme| matches!(t.home(), Home::Half(two, _) if two.contains(&g));
            assert_eq!(Theme::ALL.iter().filter(|t| fits(t)).count(), 2, "{}", g.name());
            let own = Theme::ALL.iter().filter(|t| t.set() == Set::Single && t.home() == Home::Only(g)).count();
            assert_eq!(own, 2, "{}", g.name());
        }
        for t in Theme::ALL {
            let fits = match t.set() {
                Set::Mixed => matches!(t.home(), Home::Anyone | Home::Half(..)),
                Set::Single => matches!(t.home(), Home::Only(_)),
                Set::Subtype => matches!(t.home(), Home::Kin(..)),
                Set::Boss | Set::Stop | Set::Trial => false,
            };
            assert!(fits, "{}", t.name());
        }
    }

    #[test]
    fn themes_are_found_by_name() {
        for t in Theme::ALL.into_iter().chain(Theme::NEVER_ROLLED) {
            assert_eq!(Theme::parse(&t.name().to_lowercase()), Some(t));
            assert_eq!(Theme::parse(&t.name().replace(' ', "-")), Some(t));
        }
        assert_eq!(Theme::parse("moon"), None);
    }
}
