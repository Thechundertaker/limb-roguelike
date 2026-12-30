//! What the player can ask to do, and what it is done to.

use super::*;

/// Where a piece of gear comes from when equipping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GearSource {
    /// Index into `Game::gear`.
    Inventory(usize),
    /// Index into `Game::gear_at(player position)`.
    Floor(usize),
}

/// Something the player has or can reach: a loose part, a piece of loose
/// gear, or gear on the body (held, worn, or loaded in a launcher), by id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Part(Source),
    Gear(GearSource),
    Equipped(GearId),
    /// A potion or organ stack (consumables): only `Inventory` sources
    /// can be thrown or dropped.
    Consumable(ConsumableSource),
}

/// Where a consumable comes from (consumables, handoff section 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsumableSource {
    /// Index into `Game::consumables`.
    Inventory(usize),
    /// Index into `Game::consumables_at(player position)`.
    Floor(usize),
}

/// A ranged attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    /// Throw something carried or held (not from the floor).
    Throw(Thing),
    /// Fire a held, loaded launcher, by the launcher's id.
    Fire(GearId),
    /// A part's natural ranged attack (groundwork: none yet).
    Natural(PartId),
}

/// One ranged attack the player can make, for the UI.
#[derive(Clone, Debug)]
pub struct ShotOption {
    pub shot: Shot,
    /// "throw knife", "shoot shortbow (7 arrows)".
    pub label: String,
    /// The attack, with `range` always set.
    pub attack: Attack,
}

/// Where a loose part comes from when grafting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Index into `Game::inventory`.
    Inventory(usize),
    /// Index into `Game::items_at(player position)`.
    Floor(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Step in a direction, or bump-attack whatever stands there (see
    /// `Game::bump_attacks`).
    Move(i32, i32),
    Wait,
    /// Attack an adjacent creature with a chosen attack (index into
    /// `Body::attacks()`), optionally aimed at one of its parts.
    Attack {
        target: u32,
        attack: usize,
        aim: Option<PartId>,
    },
    /// Take the aliens' offer after Freedom, or turn it down (`endings`).
    /// Free, and the only thing to do while they wait.
    AnswerAliens {
        accept: bool,
    },
    /// Pick up every loose part on your tile that fits in the inventory.
    PickUp,
    /// Put a loose part into a slot on your body: an empty slot takes
    /// `ATTACH_COST`, an occupied one swaps for `SWAP_COST`.
    Graft {
        holder: PartId,
        slot: usize,
        source: Source,
    },
    /// Swap a part on your body (including the root, which has no slot)
    /// for a loose part. Costs `SWAP_COST`.
    Replace {
        part: PartId,
        source: Source,
    },
    /// Move a limb between upper and lower. Free: no time passes.
    SetLimbPos {
        part: PartId,
        pos: LimbPos,
    },
    /// Spend `Part::heal_cost()` mulch to heal a damaged part of yours to
    /// full. Costs `HEAL_COST`.
    HealPart {
        part: PartId,
    },
    /// Spend `Body::slot_cost()` mulch to grow a new empty slot on a part
    /// of yours. Costs `GROW_SLOT_COST`.
    GrowSlot {
        part: PartId,
        kind: Category,
    },
    /// Spend `Game::heal_all_cost_now()` mulch to heal every damaged part to
    /// full at once. Costs `HEAL_ALL_COST`.
    HealAll,
    /// Spend `body::grow_cost(kind)` mulch to grow a random basic part
    /// (`body::basic_parts`, picked with the game RNG) into an empty slot.
    /// Costs `GROW_PART_COST`.
    GrowPart {
        holder: PartId,
        slot: usize,
    },
    /// Spend `Part::upgrade_price()` mulch to turn a part of yours into a
    /// random one of its `PartDef::upgrade_options()` (game RNG). Costs
    /// `UPGRADE_PART_COST`.
    UpgradePart {
        part: PartId,
    },
    /// Turn a spare part (carried or on your tile) into its full
    /// effectiveness in mulch, whatever its HP. Costs `MULCH_PART_COST`.
    MulchPart {
        source: Source,
    },
    /// Equip gear from the inventory or straight from the floor (no free
    /// inventory slot needed). Weapons and launchers: `on` is the main
    /// hand, and more hands join as the size needs. Armour: `on` is the
    /// part to wear it. Ammo: `on` is a hand holding a launcher for that
    /// ammo; it gets loaded. Whatever it replaces goes to the inventory, or
    /// the floor if there is no room. Costs `EQUIP_COST`.
    Equip {
        source: GearSource,
        on: PartId,
    },
    /// Take off worn armour, let go of held gear, or unload a launcher's
    /// ammo, by the gear's id. It goes to the inventory, or the floor if
    /// there is no room. Costs `UNEQUIP_COST`.
    Unequip {
        gear: GearId,
    },
    /// Drop a carried part, carried gear, or equipped gear on your tile.
    /// Costs `DROP_COST`.
    Drop {
        thing: Thing,
    },
    /// Take the stairs down from the stairs tile. Refused while a guardian
    /// seal is left on the floor, or its boss lives. Costs `TURN`. Goes the
    /// first of the two ways on offer (`Game::ways_below`).
    Descend,
    /// `Descend` the way on offer that is this one.
    DescendTo(Way),
    /// `DescendTo` boss number `boss` on offer, with the floor fed to `level`
    /// (`feeding`) for its price in mulch.
    DescendFed {
        boss: usize,
        level: u32,
    },
    /// Take a part of the dead boss, as it was at its best (`boss_picks`):
    /// one of those its body began with, by id. Free.
    TakePick {
        part: PartId,
    },
    /// A ranged attack at a creature in range and in sight. Costs
    /// `SHOOT_COST`.
    Shoot {
        shot: Shot,
        target: u32,
    },
    /// Leap as far as a leaping extra allows (`ExtraEffect::Leap`) in a
    /// direction, stopping before walls and creatures. Costs `TURN`.
    Leap {
        dx: i32,
        dy: i32,
    },
    /// Step through a wall one tile thick (`wall_step`). Costs `TURN`.
    WallStep {
        dx: i32,
        dy: i32,
    },
    /// Mark an open tile in sight for a falling star (`starfall`). Costs
    /// `TURN`.
    CallStar {
        at: (i32, i32),
    },
    /// Use a keyed ability (`abilities`) of a part kind on your body.
    /// Grab, swallow and one-shot arm (or disarm) the next landed hit:
    /// free. Others cost what the rule says.
    Ability {
        part: &'static str,
        kind: AbilityKind,
    },
    /// Use a consumable, from the pack or straight off the floor (no hands
    /// needed): drink a potion, or apply an organ to `part` (required for
    /// organs, ignored for potions). Costs `USE_COST`.
    Use {
        source: ConsumableSource,
        part: Option<PartId>,
    },
    /// Item generation: spend a turn reloading every held launcher that
    /// needs it after a shot (crossbows, `Gear::reloading`). Costs `TURN`.
    Reload,
    /// Item generation ("Ammo for mulch"): spend
    /// `AmmoKind::mulch_cost` x `items::AMMO_STACK` mulch to make a stack
    /// of plain ammo for the held launcher `launcher` into the inventory.
    /// Costs `TURN`.
    MakeAmmo {
        launcher: GearId,
    },
    /// Destroy one of your own parts (not your last head), as if it were
    /// destroyed in combat: what hangs from it drops loose, its armour and
    /// held gear drop to the floor. The way to get a cursed item off.
    /// Costs `CUT_OFF_COST`.
    CutOff {
        part: PartId,
    },
    /// Take one of your own parts (not your last head, nor an alien part)
    /// off whole, and all that hangs from it: they go to the inventory, or
    /// the floor if there is no room. Costs what a swap does (`swap_cost`).
    Detach {
        part: PartId,
    },
    /// Give the part `give` to the altar you stand on: it is destroyed for
    /// good and the shrine's gift goes to your part `to`. Costs
    /// `special_rooms::OFFER_COST`.
    Offer {
        give: PartId,
        to: PartId,
    },
    /// Use the graft room's table you stand on, which works once. Costs
    /// `graft_room::OPERATION_COST`.
    Operate(Operation),
}

/// What a graft room's table can do (`graft_room`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// `Action::Replace`, but the new part keeps the old one's acceptance
    /// and acceptance slot. Free.
    CarefulGraft { part: PartId, source: Source },
    /// `Action::UpgradePart` at its normal price, but into the option of
    /// this name.
    GuidedEvolve { part: PartId, into: &'static str },
    /// Turn an empty slot into one of type `kind` for good. Free.
    Reshape { holder: PartId, slot: usize, kind: Category },
    /// Take an alien part off whole; nothing else can (`alien_parts`). Free.
    TakeOff { part: PartId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RunState {
    Playing,
    Dead,
    /// The player took the aliens' offer (`endings`).
    Won,
}

/// How a part comes off a body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// A clean cut (sharp sever roll): the part drops intact.
    Sever,
    /// The part reached 0 HP: it is gone, no loose part and no mulch.
    Destroy,
}

/// What an attack would do against a target, for the UI.
#[derive(Clone, Debug)]
pub struct AttackPreview {
    pub attack: Attack,
    pub chance: i32,
}
