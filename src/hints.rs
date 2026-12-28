//! Contextual hints: a one-line tip in the message log the first time
//! something happens in a real run. Each shows once ever; which ones have
//! been shown is kept in the settings file (`Settings::hints_seen`), and the
//! main menu's "Hints" toggle turns them all off.
//!
//! The hints only read the game, so they never change how a run plays. The
//! main loop asks `HintWatch::next` once a frame.

use crate::body::{Category, EVOLVE_MIN_ACCEPTANCE};
use crate::game::{Game, Way};
use crate::map::Tile;
use crate::theme::Theme;

/// What every hint's log line starts with (`ui::world::log_color`).
pub const PREFIX: &str = "Hint: ";

macro_rules! hints {
    ($($name:ident, $key:literal, $text:literal;)*) => {
        /// Every hint, the most pressing first: that is the order they are
        /// given in when several are due.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Hint { $($name),* }

        impl Hint {
            pub const ALL: &'static [Hint] = &[$(Hint::$name),*];

            /// Its name in the settings file. Never change one: the hint
            /// would show again.
            pub fn key(self) -> &'static str {
                match self { $(Hint::$name => $key),* }
            }

            /// The tip, under about 90 characters.
            pub fn text(self) -> &'static str {
                match self { $(Hint::$name => $text),* }
            }
        }
    };
}

hints! {
    Enemy, "enemy", "Walk into a creature to attack it. F or right-click to aim, V or middle-click to inspect.";
    Disabled, "disabled", "A limb under 1 HP is disabled. Tab, select it, then H heals it with mulch.";
    Sever, "sever", "Severed parts can be grafted. Stand on one and press Tab to put it on your body.";
    Status, "status", "You have a status, listed in the sidebar. Move the mouse over its name to see what it does.";
    LoosePart, "loose_part", "A loose part. Stand on it: G or Tab takes or grafts it, Tab then right-click mulches it.";
    Mulch, "mulch", "The brown * is mulch. Walk or click onto it, then spend it in Tab: H heals, N grows slots.";
    Gear, "gear", "Gear on the floor. Stand on it: G picks it up, Tab then its letter or two clicks equips it.";
    Consumable, "consumable", "A potion or organ. Stand on it: Shift+E uses it, G takes it, T throws a carried potion.";
    Seal, "seal", "That guardian carries a seal. The stairs stay sealed until every seal is gone.";
    Stairs, "stairs", "The > leads down, once unsealed. Stand on it and press > or Enter. There is no way back up.";
    StairsChoice, "stairs_choice", "These stairs lead to two floors. Press > to see both, then pick one. Looking is free.";
    BossChoice, "boss_choice", "These stairs lead to two bosses. Press > to see both, then pick one. Looking is free.";
    Gate, "gate", "A boss waits past this gate, which shuts behind you until it is dead. Heal and graft first.";
    CunningMind, "cunning_mind", "Some creatures plan: they retreat, heal and follow you down. V or middle-click to inspect.";
    Follower, "follower", "Something is coming down the stairs after you. Move on, or get ready for a fight.";
    Evolve, "evolve", "A part of yours is 10% accepted. Tab, select it, then P upgrades it for mulch.";
    ExtraSlot, "extra_slot", "A half accepted part grew an extra slot. Tab shows it; graft a loose extra (~) into it.";
    RunInfo, "run_info", "You learned what something does. I lists all you know this run, and the creatures you saw.";
    Water, "water", "Water: shallows slow you, and only swimmers and fliers cross the deep. It puts out fire.";
    Chasm, "chasm", "A chasm. Only fliers cross it, but a leap can clear it. There is always a way round on foot.";
    Plants, "plants", "Tall plants hide what stands deep in them, you too. No shot passes, but you can walk in.";
    Embers, "embers", "Embers can set you Burning. There is always a way round. Most creatures keep off them.";
    Spring, "spring", "A spring. It heals the first hurt one to step in, you or a creature, then runs dry.";
    Bars, "bars", "Bars stop everyone, but not sight or shots: yours or theirs. Every pen has a door somewhere.";
    Tar, "tar", "Tar makes you 40 slower while you stand in it, and creatures too, unless they fly.";
    Web, "web", "Webs hold whoever steps in, creatures too. Arthropod legs cross them, and fire burns them.";
    Tunnel, "tunnel", "A low tunnel. Only bodies of size 1 and 2 fit through, and they can come out behind you.";
    Cloud, "cloud", "Clouds hide what stands deep in them, you too, and drift. Walk along to stay hidden.";
    MazeHunter, "maze_hunter", "The roar is a creature that always knows where you are. The log tells how near it is.";
    Coils, "coils", "Ways here close and open every 40 turns. You are warned first. All rooms stay in reach.";
    Calm, "calm", "Pale ones are calm until you hurt one or take their treasure. Then their room attacks.";
    Charnel, "charnel", "Undead here stitch on the loose limbs they find. Take or mulch them before they do.";
    Trail, "trail", "Something big flattened these plants. You can see along its trail until they grow back.";
    Prisoner, "prisoner", "A prisoner. Walk into it for 3 turns to break its chains, and it will fight for you.";
    RoomElement, "room_element", "This room has an element. Blows that have none of their own take it, yours and theirs.";
    Riser, "riser", "A grey corpse will get up again where it lies, at half health. Be ready, or be gone.";
    Hive, "hive", "Hurt one here and the rooms next door come too. Pick where you fight, or strike and fall back.";
    Statue, "statue", "Those statues are creatures. They wake within 3 tiles, or at a hit: pick them off one by one.";
    Dark, "dark", "It is dark: everyone sees 2 tiles less far. The sidebar shows how far you see (Vision).";
    RoamingPack, "roaming_pack", "Packs roam this floor and attack what they see. Tall plants hide you; a doorway thins them out.";
    Crossing, "crossing", "A part of yours swims or flies. Point at water or a chasm to see if you can cross it.";
    Vault, "vault", "A vault. Beat or lure out its guard, stand on one prize and press G. V compares the three.";
    Altar, "altar", "An altar. Stand on it and press Enter to give it a part that is at least 50% accepted.";
    Table, "table", "An operating table. Stand on it and press Enter to see its three operations. It works once.";
    Ability, "ability", "Your body has an ability. B, or its number key, uses or sets it. Click a row in B to change it.";
}

/// The hints that have been shown, as a set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen(u64);

impl Seen {
    pub fn has(self, h: Hint) -> bool {
        self.0 & (1 << h as u64) != 0
    }

    pub fn add(&mut self, h: Hint) {
        self.0 |= 1 << h as u64;
    }

    /// From the settings file; names it doesn't know are dropped.
    pub fn parse(text: &str) -> Seen {
        let mut seen = Seen::default();
        for name in text.split(',') {
            if let Some(h) = Hint::ALL.iter().find(|h| h.key() == name.trim()) {
                seen.add(*h);
            }
        }
        seen
    }

    pub fn serialize(self) -> String {
        Hint::ALL.iter().filter(|h| self.has(**h)).map(|h| h.key()).collect::<Vec<_>>().join(",")
    }
}

/// Whether the player sees a tile that `is` what a hint is about.
fn sees_tile(game: &Game, is: impl Fn(Tile) -> bool) -> bool {
    let map = &game.map;
    (0..map.height).any(|y| (0..map.width).any(|x| is(map.tile(x, y)) && game.player_sees((x, y))))
}

/// Whether the player stands on open stairs whose two ways down are such ones.
fn on_way_down(game: &Game, are: impl Fn(Way) -> bool) -> bool {
    game.on_stairs() && game.stairs_open() && game.ways_below().is_some_and(|two| are(two[0]))
}

/// Watches one run for things worth a hint.
pub struct HintWatch {
    /// Log lines already looked at.
    log_read: usize,
    /// Something was cut off while this run was watched.
    severed: bool,
    /// The turn of the last hint: at most one a turn, so they can be read.
    last: Option<u64>,
}

impl HintWatch {
    /// Start watching `game` from here on (a loaded run's old log lines
    /// are not news).
    pub fn new(game: &Game) -> HintWatch {
        HintWatch { log_read: game.log.len(), severed: false, last: None }
    }

    /// The hint to show now, if one is due that isn't in `seen`.
    pub fn next(&mut self, game: &Game, seen: Seen) -> Option<Hint> {
        let new = game.log.get(self.log_read..).unwrap_or_default();
        self.severed |= new.iter().any(|l| l.contains(" is severed"));
        self.log_read = game.log.len();
        if self.last == Some(game.player_turns) {
            return None;
        }
        let hint = Hint::ALL.iter().copied().find(|h| !seen.has(*h) && self.due(*h, game))?;
        self.last = Some(game.player_turns);
        Some(hint)
    }

    fn due(&self, hint: Hint, game: &Game) -> bool {
        let me = game.player();
        let parts = &me.body.parts;
        match hint {
            Hint::Enemy => !game.visible_enemies().is_empty(),
            Hint::Disabled => parts.iter().any(|p| p.disabled && p.hp < 1),
            Hint::Sever => self.severed,
            Hint::Status => !me.status.list.is_empty(),
            Hint::LoosePart => game.floor.iter().any(|(pos, _)| game.player_sees(*pos)),
            Hint::Mulch => game.mulch_piles.iter().any(|(pos, _)| game.player_sees(*pos)),
            // Rocks lie in every room and say little about gear.
            Hint::Gear => game.floor_gear.iter().any(|(pos, g)| !g.is_litter() && game.player_sees(*pos)),
            Hint::Consumable => game.floor_consumables.iter().any(|(pos, _)| game.player_sees(*pos)),
            Hint::Seal => {
                let seen = game.visible_enemies();
                game.actors.iter().any(|a| seen.contains(&a.id) && a.body.parts.iter().any(|p| p.is_seal()))
            }
            Hint::Stairs => game.stairs.is_some_and(|s| game.player_sees(s)),
            Hint::StairsChoice => on_way_down(game, |way| matches!(way, Way::Floor(_))),
            Hint::BossChoice => on_way_down(game, |way| matches!(way, Way::Boss(_))),
            Hint::Gate => sees_tile(game, |t| t == Tile::Gate),
            Hint::CunningMind => game.rules.t3_noticed,
            Hint::Follower => !game.followers.is_empty(),
            Hint::Evolve => parts.iter().any(|p| {
                p.category() != Category::Extra && p.acceptance >= EVOLVE_MIN_ACCEPTANCE && p.upgrade_price().is_some()
            }),
            Hint::ExtraSlot => parts.iter().any(|p| p.accepted_slot),
            Hint::RunInfo => !game.lore.known_potions.is_empty() || !game.lore.known_organs.is_empty(),
            Hint::Water => sees_tile(game, Tile::is_water),
            Hint::Chasm => sees_tile(game, |t| t == Tile::Chasm),
            Hint::Plants => sees_tile(game, |t| t == Tile::Plants),
            Hint::Embers => sees_tile(game, |t| t == Tile::Embers),
            Hint::Spring => sees_tile(game, |t| t == Tile::Spring),
            Hint::Bars => sees_tile(game, |t| t == Tile::Bars),
            Hint::Tar => sees_tile(game, |t| t == Tile::Tar),
            Hint::Web => sees_tile(game, |t| t == Tile::Web),
            Hint::Tunnel => sees_tile(game, |t| matches!(t, Tile::Tunnel | Tile::Filter)),
            Hint::Cloud => sees_tile(game, |t| t == Tile::Cloud),
            Hint::MazeHunter => game.has_heard_hunter(),
            Hint::Coils => game.theme == Theme::Coils,
            Hint::Calm => game.actors.iter().any(|a| a.is_calm() && game.player_sees(a.pos)),
            Hint::Charnel => {
                game.theme == Theme::CharnelHouse && game.floor.iter().any(|(pos, _)| game.player_sees(*pos))
            }
            Hint::Trail => sees_tile(game, |t| t == Tile::Trampled),
            Hint::RoomElement => game.room_element(game.player().pos).is_some(),
            Hint::Prisoner => game.actors.iter().any(|a| a.in_chains() && game.player_sees(a.pos)),
            Hint::Riser => game.rules.rl3.risers.iter().any(|r| game.player_sees(r.pos)),
            Hint::Hive => game.actors.iter().any(|a| game.hive_dweller(a) && game.player_sees(a.pos)),
            Hint::Statue => game.actors.iter().any(|a| a.rules.statue && game.player_sees(a.pos)),
            Hint::Dark => game.theme == Theme::Haunt,
            Hint::RoamingPack => game.actors.iter().any(|a| game.in_hunting_pack(a) && game.player_sees(a.pos)),
            Hint::Crossing => me.body.moves().swims || me.body.wing_limit().is_some(),
            Hint::Vault => game.special.iter().any(|s| s.seen && s.prizes.iter().any(|(p, _)| game.player_sees(*p))),
            Hint::Altar => sees_tile(game, |t| t == Tile::Altar),
            Hint::Table => sees_tile(game, |t| t == Tile::Table),
            Hint::Ability => !game.ability_rows().is_empty(),
        }
    }
}
