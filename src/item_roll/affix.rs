//! Affixes, wards and downsides.

use super::*;

/// Statuses a ward affix makes the wearer immune to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ward {
    /// of Clotting.
    Bleed,
    /// of the Antidote.
    Poison,
    /// of Courage.
    Fear,
    /// of Waking: Sleep and Stun.
    Sleep,
}

impl Ward {
    pub const ALL: [Ward; 4] = [Ward::Bleed, Ward::Poison, Ward::Fear, Ward::Sleep];

    /// Whether this ward blocks `kind`.
    pub fn blocks(self, kind: StatusKind) -> bool {
        match self {
            Ward::Bleed => kind == StatusKind::Bleed,
            Ward::Poison => kind == StatusKind::Poison,
            Ward::Fear => kind == StatusKind::Frightened,
            Ward::Sleep => matches!(kind, StatusKind::Sleep | StatusKind::Stun),
        }
    }
}

/// Every affix (handoff "Affixes", numbered as there).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Affix {
    // Damage and accuracy (weapons and launchers).
    Keen,
    Balanced,
    Weighted,
    Piercing,
    Crushing,
    Savage,
    Headhunter,
    LimbCutter,
    GiantSlayer,
    Swift,
    /// Weapons: the attack takes the element. Armour: +1 affinity point.
    Element(Element),
    // On-hit statuses (weapons and launchers).
    Serrated,
    Venomous,
    Stunning,
    Crippling,
    Dazzling,
    Dread,
    Sundering,
    Sapping,
    Lulling,
    Souring,
    Rotting,
    // Body and mulch.
    Grafters,
    Bonding,
    Harvesting,
    Leeching,
    Severing,
    Grasping,
    Capacious,
    Lifebound,
    Regrowing,
    Moulting,
    // Ranged (thrown weapons and launchers).
    Returning,
    FarFlying,
    True,
    Volley,
    Pinning,
    Unbreaking,
    QuickLoading,
    Ricochet,
    // Defence (armour).
    Sturdy,
    Padded,
    Mailed,
    Thorned,
    Evasive,
    Fleet,
    Watchful,
    Focused,
    Slippery,
    Hushed,
    Deflecting,
    Ward(Ward),
    /// +2P damage against a body with that family tag (Chig 29).
    Bane(CreatureFamily),
    /// Creature items only: the item carries the effects of one of the
    /// source creature's extras (index into `ALL_PARTS`).
    Borrowed(#[serde(with = "crate::save::part_index")] u16),
}

/// Which kind of item an affix goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fits {
    /// Melee weapons and launchers.
    Weapon,
    /// Melee weapons, launchers and armour (shields included).
    WeaponOrArmour,
    /// Armour and shields; `Some` = only armour on that category.
    Armour(Option<crate::body::Category>),
    /// Thrown weapons.
    Thrown,
    /// Thrown weapons and launchers.
    Ranged,
    /// Launchers only.
    Launcher,
}

impl Affix {
    /// Every affix that can roll, in pool order, except borrowed extras
    /// and banes (added by the generator).
    pub fn pool() -> Vec<Affix> {
        use Affix::*;
        let mut v =
            vec![Keen, Balanced, Weighted, Piercing, Crushing, Savage, Headhunter, LimbCutter, GiantSlayer, Swift];
        v.extend(crate::element::Element::ALL.map(Affix::Element));
        v.extend([
            Serrated, Venomous, Stunning, Crippling, Dazzling, Dread, Sundering, Sapping, Lulling, Souring, Rotting,
        ]);
        v.extend([
            Grafters, Bonding, Harvesting, Leeching, Severing, Grasping, Capacious, Lifebound, Regrowing, Moulting,
        ]);
        v.extend([Returning, FarFlying, True, Volley, Pinning, Unbreaking, QuickLoading, Ricochet]);
        v.extend([Sturdy, Padded, Mailed, Thorned, Evasive, Fleet, Watchful, Focused, Slippery, Hushed, Deflecting]);
        v.extend(self::Ward::ALL.map(Affix::Ward));
        v
    }

    pub(super) fn fits_kind(self) -> Fits {
        use crate::body::Category as C;
        use Affix::*;
        match self {
            Keen | Balanced | Weighted | Savage | Headhunter | LimbCutter | GiantSlayer | Swift => Fits::Weapon,
            Serrated | Venomous | Stunning | Crippling | Dazzling | Dread | Sundering | Sapping | Lulling | Souring
            | Rotting | Grafters | Harvesting | Leeching | Severing | Bane(_) => Fits::Weapon,
            Piercing | Crushing => Fits::Weapon,
            Element(_) | Bonding | Borrowed(_) => Fits::WeaponOrArmour,
            Grasping => Fits::Armour(Some(C::Appendage)),
            Moulting => Fits::Armour(Some(C::Structural)),
            Watchful | Focused => Fits::Armour(Some(C::Head)),
            Fleet => Fits::Armour(None),
            Capacious | Lifebound | Regrowing | Sturdy | Padded | Mailed | Thorned | Evasive | Slippery | Hushed
            | Deflecting | Ward(_) => Fits::Armour(None),
            Returning => Fits::Thrown,
            FarFlying | True | Pinning | Unbreaking | Ricochet => Fits::Ranged,
            Volley | QuickLoading => Fits::Launcher,
        }
    }

    /// Whether this affix can roll on `def`.
    pub fn fits(self, def: &GearDef) -> bool {
        let melee = def.melee.is_some() && def.launcher.is_none();
        let launcher = def.launcher.is_some();
        let armour = (def.armour.is_some() && !def.worn_weapon) || def.shield.is_some();
        let thrown = def.throw.is_some() && def.ammo.is_none();
        let kind_ok = match self.fits_kind() {
            Fits::Weapon => melee || launcher || (thrown && def.melee.is_none() && def.net_turns == 0),
            Fits::WeaponOrArmour => melee || launcher || armour,
            Fits::Armour(None) => armour,
            Fits::Armour(Some(c)) => def.armour.is_some_and(|a| a.fits == c && !def.worn_weapon),
            Fits::Thrown => thrown,
            Fits::Ranged => thrown || launcher,
            Fits::Launcher => launcher,
        };
        if !kind_ok {
            return false;
        }
        match self {
            // Piercing needs a sharp weapon, Crushing a blunt one (a
            // creature material can still turn it).
            Affix::Piercing => def.melee.is_some_and(|m| m.kind == DamageType::Sharp),
            Affix::Crushing => def.melee.is_some_and(|m| m.kind == DamageType::Blunt),
            // Fleet on limbs and appendages only.
            Affix::Fleet => def
                .armour
                .is_some_and(|a| matches!(a.fits, crate::body::Category::Limb | crate::body::Category::Appendage)),
            // A swing affix on a launcher that can't swing does nothing.
            Affix::Swift | Affix::Savage | Affix::Headhunter | Affix::LimbCutter | Affix::Weighted => {
                def.melee.is_some()
            }
            _ => true,
        }
    }

    /// On-hit status and its chance at P = 1 for worked items.
    pub fn on_hit(self) -> Option<(StatusKind, i32)> {
        Some(match self {
            Affix::Serrated => (StatusKind::Bleed, 20),
            Affix::Venomous => (StatusKind::Poison, 20),
            Affix::Stunning => (StatusKind::Stun, 10),
            Affix::Crippling => (StatusKind::Slow, 20),
            Affix::Dazzling => (StatusKind::Blinded, 20),
            Affix::Dread => (StatusKind::Frightened, 20),
            Affix::Sundering => (StatusKind::Exposed, 20),
            Affix::Sapping => (StatusKind::Weakened, 20),
            Affix::Lulling => (StatusKind::Sleep, 10),
            Affix::Souring => (StatusKind::AccuracyDown, 20),
            Affix::Rotting => (StatusKind::Rotting, 20),
            _ => return None,
        })
    }

    /// Whether the affix name goes before the item ("Keen spear") or after
    /// it ("helmet of Clotting").
    pub fn is_suffix(self) -> bool {
        matches!(self, Affix::Ward(_) | Affix::Borrowed(_))
    }

    /// The affix's name on `def` (`source`: the creature a borrowed extra
    /// comes from).
    pub fn name(self, def: &GearDef, source: Option<Species>) -> String {
        use Affix::*;
        let armour = def.melee.is_none() && def.launcher.is_none() && def.throw.is_none();
        let s = match self {
            Keen => "Keen",
            Balanced => "Balanced",
            Weighted => "Weighted",
            Piercing => "Piercing",
            Crushing => "Crushing",
            Savage => "Savage",
            Headhunter => "Headhunter",
            LimbCutter => "Limb-cutter",
            GiantSlayer => "Giant-slayer",
            Swift => "Swift",
            Element(e) if armour => {
                return format!(
                    "of the {}",
                    match e {
                        crate::element::Element::Wood => "Grove",
                        crate::element::Element::Fire => "Hearth",
                        crate::element::Element::Earth => "Mountain",
                        crate::element::Element::Metal => "Forge",
                        crate::element::Element::Water => "Deep",
                        crate::element::Element::Lightning => "Storm",
                    }
                )
            }
            Element(e) => match e {
                crate::element::Element::Wood => "Verdant",
                crate::element::Element::Fire => "Burning",
                crate::element::Element::Earth => "Earthen",
                crate::element::Element::Metal => "Gilded",
                crate::element::Element::Water => "Tidal",
                crate::element::Element::Lightning => "Storm",
            },
            Serrated => "Serrated",
            Venomous => "Venomous",
            Stunning => "Stunning",
            Crippling => "Crippling",
            Dazzling => "Dazzling",
            Dread => "Dread",
            Sundering => "Sundering",
            Sapping => "Sapping",
            Lulling => "Lulling",
            Souring => "Souring",
            Rotting => "Rotting",
            Grafters => "Grafter's",
            Bonding => "Bonding",
            Harvesting => "Harvesting",
            Leeching => "Leeching",
            Severing => "Severing",
            Grasping => "Grasping",
            Capacious => "Capacious",
            Lifebound => "Lifebound",
            Regrowing => "Regrowing",
            Moulting => "Moulting",
            Returning => "Returning",
            FarFlying => "Far-flying",
            True => "True",
            Volley => "Volley",
            Pinning => "Pinning",
            Unbreaking => "Unbreaking",
            QuickLoading => "Quick-loading",
            Ricochet => "Ricochet",
            Sturdy => "Sturdy",
            Padded => "Padded",
            Mailed => "Mailed",
            Thorned => "Thorned",
            Evasive => "Evasive",
            Fleet => "Fleet",
            Watchful => "Watchful",
            Focused => "Focused",
            Slippery => "Slippery",
            Hushed => "Hushed",
            Deflecting => "Deflecting",
            Ward(w) => match w {
                self::Ward::Bleed => "of Clotting",
                self::Ward::Poison => "of the Antidote",
                self::Ward::Fear => "of Courage",
                self::Ward::Sleep => "of Waking",
            },
            Bane(f) => return format!("{}-bane", f.title()),
            Borrowed(_) => return format!("of the {}", source.map_or("beast", |s| s.name())),
        };
        s.to_string()
    }

    /// The keyword name used for hover tooltips and the encyclopedia
    /// ("Keen", "of Clotting", "Bane", "Element", "Borrowed").
    pub fn keyword(self) -> &'static str {
        use Affix::*;
        match self {
            Element(_) => "elemental affix",
            Bane(_) => "bane",
            Borrowed(_) => "borrowed extra",
            Ward(self::Ward::Bleed) => "of Clotting",
            Ward(self::Ward::Poison) => "of the Antidote",
            Ward(self::Ward::Fear) => "of Courage",
            Ward(self::Ward::Sleep) => "of Waking",
            Keen => "Keen",
            Balanced => "Balanced",
            Weighted => "Weighted",
            Piercing => "Piercing",
            Crushing => "Crushing",
            Savage => "Savage",
            Headhunter => "Headhunter",
            LimbCutter => "Limb-cutter",
            GiantSlayer => "Giant-slayer",
            Swift => "Swift",
            Serrated => "Serrated",
            Venomous => "Venomous",
            Stunning => "Stunning",
            Crippling => "Crippling",
            Dazzling => "Dazzling",
            Dread => "Dread",
            Sundering => "Sundering",
            Sapping => "Sapping",
            Lulling => "Lulling",
            Souring => "Souring",
            Rotting => "Rotting",
            Grafters => "Grafter's",
            Bonding => "Bonding",
            Harvesting => "Harvesting",
            Leeching => "Leeching",
            Severing => "Severing",
            Grasping => "Grasping",
            Capacious => "Capacious",
            Lifebound => "Lifebound",
            Regrowing => "Regrowing",
            Moulting => "Moulting",
            Returning => "Returning",
            FarFlying => "Far-flying",
            True => "True",
            Volley => "Volley",
            Pinning => "Pinning",
            Unbreaking => "Unbreaking",
            QuickLoading => "Quick-loading",
            Ricochet => "Ricochet",
            Sturdy => "Sturdy",
            Padded => "Padded",
            Mailed => "Mailed",
            Thorned => "Thorned",
            Evasive => "Evasive",
            Fleet => "Fleet",
            Watchful => "Watchful",
            Focused => "Focused",
            Slippery => "Slippery",
            Hushed => "Hushed",
            Deflecting => "Deflecting",
        }
    }

    /// What it does at P = 1 on a worked item (tooltips, encyclopedia).
    pub fn describe(self) -> String {
        use Affix::*;
        let s = match self {
            Keen => "+P damage.",
            Balanced => "+P accuracy.",
            Weighted => "+1 attack size.",
            Piercing => "Sharp hits ignore P protection.",
            Crushing => "Blunt hits ignore P protection.",
            Savage => "+2P damage against a part under half HP.",
            Headhunter => "+2P damage against heads.",
            LimbCutter => "+2P damage against limbs and appendages.",
            GiantSlayer => "+2P damage against a body bigger than yours.",
            Swift => "Attacks with it cost 75% of a turn.",
            Element(e) => {
                return format!(
                    "{}: on a weapon the attack hits as {} (damage against affinity, its status chance); on armour +1 {} affinity.",
                    e.name(),
                    e.name(),
                    e.name()
                )
            }
            Serrated => "20% x P chance a hit makes the target Bleed (power P).",
            Venomous => "20% x P chance a hit Poisons the target (power P).",
            Stunning => "10% x P chance a hit Stuns the target.",
            Crippling => "20% x P chance a hit Slows the target (power P).",
            Dazzling => "20% x P chance a hit Blinds the target (power P).",
            Dread => "20% x P chance a hit Frightens the target (power P).",
            Sundering => "20% x P chance a hit leaves the target Exposed (power P).",
            Sapping => "20% x P chance a hit Weakens the target (power P).",
            Lulling => "10% x P chance a hit puts the target to Sleep.",
            Souring => "20% x P chance a hit lowers the target's accuracy (power P).",
            Rotting => "20% x P chance a hit starts Rotting the struck part (power P).",
            Grafters => "A part it severs always drops intact, never mulched.",
            Bonding => "The holding or wearing part gains acceptance twice as fast.",
            Harvesting => "Kills with it give +25% x P mulch.",
            Leeching => "Each hit heals 1 HP on your most hurt part.",
            Severing => "+10% x P chance a hit that brings a limb or appendage to 0 severs it whole.",
            Grasping => "+1 grip on the appendage wearing it.",
            Capacious => "+2 carry slots.",
            Lifebound => "+2P max HP on the worn part.",
            Regrowing => "The worn part heals 1 HP every 6 turns.",
            Moulting => "The next lost limb regrows after 30 turns, once per floor.",
            Returning => "Lands back in your hand when thrown.",
            FarFlying => "+2 max range.",
            True => "Range falloff halved.",
            Volley => "Fires 2 ammo a shot.",
            Pinning => "A target it hits can't move on its next turn.",
            Unbreaking => "Thrown or fired things take no damage.",
            QuickLoading => "Loading costs no turn.",
            Ricochet => "A shot that kills carries on to the next foe in line.",
            Sturdy => "+P protection.",
            Padded => "+2P protection against blunt hits.",
            Mailed => "+2P protection against sharp hits.",
            Thorned => "Half the melee hits on the wearer deal P damage back to the attacker.",
            Evasive => "+P evasion.",
            Fleet => "+5P speed.",
            Watchful => "+2 vision.",
            Focused => "+1 accuracy on every attack.",
            Slippery => "25% x P chance each turn to break a grab.",
            Hushed => "Creatures notice you 1 tile later.",
            Deflecting => "10% x P of ranged hits miss.",
            Ward(self::Ward::Bleed) => "Immune to Bleed.",
            Ward(self::Ward::Poison) => "Immune to Poison.",
            Ward(self::Ward::Fear) => "Immune to Frightened.",
            Ward(self::Ward::Sleep) => "Immune to Sleep and Stun.",
            Bane(f) => return format!("+2P damage against {} creatures.", f.name()),
            Borrowed(i) => {
                return format!(
                    "Carries the effect of {} while held or worn: {}.",
                    crate::game::floors::with_article(borrowed_def(i).map_or("creature extra", |d| d.name)),
                    borrowed_def(i).map_or_else(|| "no effect".to_string(), |d| ExtraEffect::describe_all(d.extra))
                )
            }
        };
        s.to_string()
    }

    /// Item points an affix adds (Chig 19; GUESS: 1 each, borrowed extras
    /// their part's points), before the creature multiplier.
    pub fn points(self) -> f32 {
        match self {
            Affix::Borrowed(i) => borrowed_def(i).map_or(1.0, |d| d.point_value().max(0.5)),
            _ => 1.0,
        }
    }
}

/// The extra part a borrowed affix carries.
pub fn borrowed_def(index: u16) -> Option<&'static PartDef> {
    ALL_PARTS.get(index as usize).copied()
}

// ---- Downsides ----

/// Creature items carry one per affix (Chig 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Downside {
    /// Durability halved.
    Fragile,
    /// Creatures notice the carrier 2 tiles further off.
    Conspicuous,
    /// -P accuracy.
    Clumsy,
    /// Size +1.
    Heavy,
    /// -5P speed.
    Sluggish,
    /// Takes +50% damage from one element.
    ElementBane(Element),
    /// The holding or wearing part loses 1% acceptance a turn.
    Rejecting,
    /// 1 HP every 10 turns from the holding or wearing part.
    Draining,
    /// Each kill with it eats 10 mulch.
    Hungry,
    /// Wakes sleeping creatures within 5 tiles when used.
    Loud,
    /// 10% of your hits with it make you Bleed.
    BleedingEdge,
}

impl Downside {
    pub fn pool() -> Vec<Downside> {
        use Downside::*;
        let mut v = vec![Fragile, Conspicuous, Clumsy, Heavy, Sluggish];
        v.extend(Element::ALL.map(ElementBane));
        v.extend([Rejecting, Draining, Hungry, Loud, BleedingEdge]);
        v
    }

    /// Whether it can go on `def`: kill and hit downsides only on weapons.
    pub fn fits(self, def: &GearDef) -> bool {
        let weapon = def.melee.is_some() || def.launcher.is_some() || (def.throw.is_some() && def.ammo.is_none());
        match self {
            Downside::Hungry | Downside::Loud => weapon,
            Downside::BleedingEdge => def.melee.is_some() && !def.worn_weapon || def.worn_weapon,
            _ => true,
        }
    }

    pub fn name(self) -> String {
        match self {
            Downside::Fragile => "Fragile".into(),
            Downside::Conspicuous => "Conspicuous".into(),
            Downside::Clumsy => "Clumsy".into(),
            Downside::Heavy => "Heavy".into(),
            Downside::Sluggish => "Sluggish".into(),
            Downside::ElementBane(e) => format!("{}-bane", {
                let n = e.name();
                n[..1].to_uppercase() + &n[1..]
            }),
            Downside::Rejecting => "Rejecting".into(),
            Downside::Draining => "Draining".into(),
            Downside::Hungry => "Hungry".into(),
            Downside::Loud => "Loud".into(),
            Downside::BleedingEdge => "Bleeding edge".into(),
        }
    }

    /// The keyword for tooltips ("element-bane" for every element).
    pub fn keyword(self) -> &'static str {
        match self {
            Downside::Fragile => "Fragile",
            Downside::Conspicuous => "Conspicuous",
            Downside::Clumsy => "Clumsy",
            Downside::Heavy => "Heavy",
            Downside::Sluggish => "Sluggish",
            Downside::ElementBane(_) => "Element-bane",
            Downside::Rejecting => "Rejecting",
            Downside::Draining => "Draining",
            Downside::Hungry => "Hungry",
            Downside::Loud => "Loud",
            Downside::BleedingEdge => "Bleeding edge",
        }
    }

    pub fn describe(self) -> String {
        match self {
            Downside::Fragile => "Durability halved.".into(),
            Downside::Conspicuous => "Creatures notice you from 2 tiles further.".into(),
            Downside::Clumsy => "-P accuracy.".into(),
            Downside::Heavy => "One size heavier.".into(),
            Downside::Sluggish => "-5P speed.".into(),
            Downside::ElementBane(e) => format!("You take +50% damage from {}.", e.name()),
            Downside::Rejecting => "The holding or wearing part loses 1% acceptance a turn.".into(),
            Downside::Draining => "The holding or wearing part loses 1 HP every 10 turns.".into(),
            Downside::Hungry => "Each kill with it eats 10 mulch.".into(),
            Downside::Loud => "Using it wakes sleeping creatures within 5 tiles.".into(),
            Downside::BleedingEdge => "10% of your hits with it make you Bleed.".into(),
        }
    }

    /// A short note on what `count` copies of it do at `level`
    /// (`Gear::downside_level`), for item panels and hover lists:
    /// "Clumsy (-2 accuracy)".
    pub fn short(self, count: usize, level: f32) -> String {
        let what = match self {
            Downside::Fragile if count > 1 => format!("durability /{}", 1 << count),
            Downside::Fragile => "durability halved".into(),
            Downside::Conspicuous => "creatures notice you further off".into(),
            Downside::Clumsy => format!("-{} accuracy", round(level)),
            Downside::Heavy => format!("+{count} size"),
            Downside::Sluggish => format!("-{} speed", crate::game::fmt_points(5.0 * level)),
            Downside::ElementBane(e) => format!("+50% {} damage taken", e.name()),
            Downside::Rejecting => "its part loses acceptance".into(),
            Downside::Draining => "its part loses HP".into(),
            Downside::Hungry => format!("{} mulch a kill", 10 * count),
            Downside::Loud => "wakes sleepers when used".into(),
            Downside::BleedingEdge => "your hits can make you Bleed".into(),
        };
        format!("{} ({what})", self.name())
    }

    /// Item points a downside takes off (GUESS).
    pub const POINTS: f32 = 0.5;
}
