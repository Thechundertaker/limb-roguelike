//! Budgets, group sizes and drop chances by depth.

use super::*;

/// A floor's row of a budget table and what to multiply it by: its own
/// row as it stands, or past the table `base` grown by `BUDGET_GROWTH` for
/// each floor past floor 2.
pub(super) fn budget_row<T: Copy>(table: &[T], base: T, depth: u32) -> (T, f32) {
    match table.get(depth.saturating_sub(1) as usize) {
        Some(row) => (*row, 1.0),
        None => (base, 1.0 + BUDGET_GROWTH * (depth as f32 - 2.0)),
    }
}

/// The budgets for a floor: (low, medium, loner).
pub fn budgets(depth: u32) -> (f32, f32, f32) {
    let (b, grow) = budget_row(&FLOOR_BUDGETS, FLOOR_GROWTH_BASE, depth);
    (b.0 * grow, b.1 * grow, b.2 * grow)
}

/// The guardian budgets on a floor: (mutant, swarm).
pub fn guardian_budgets(depth: u32) -> (f32, f32) {
    let (b, grow) = budget_row(&GUARDIAN_BUDGETS, GUARDIAN_GROWTH_BASE, depth);
    (b.0 * grow, b.1 * grow)
}

/// The first floor whose loner may be intelligence tier 3 (Chig,
/// 2026-12-21: no tier 3 creatures on floors 1 and 2). No other creature
/// a floor is made with ever is.
pub const SMART_LONER_DEPTH: u32 = 3;

/// The budget halfway (`GUARD_SHARE`) from a floor's medium one to its
/// loner's: a vault's guard's, and in a Giants' Hall everyone's who stands
/// for a room's whole group.
pub fn between((_, medium, loner): (f32, f32, f32)) -> f32 {
    medium + (loner - medium) * super::super::special_rooms::GUARD_SHARE
}

/// Main creature types on a floor, and how many of them come from the
/// groups that fit its theme (Chig: about half; GUESS: exactly three).
pub const MAIN_KINDS: usize = 6;
pub const THEMED_KINDS: usize = 3;

/// A floor's creature types: 3 low, 2 medium, the loner, then the
/// backfill type (the lowest-tier template among them, barely mutated).
/// The six main types each have a letter of their own; the backfill type,
/// like a mutant guardian, keeps the letter of the one it comes from. On a
/// floor of two groups `THEMED_KINDS` of the six come from those; on one
/// for a single group or kin they all do (`Theme::home`). A Menagerie has
/// more low and medium types after the backfill (`pens`).
pub fn roll_kinds(theme: Theme, depth: u32, rng: &mut Rng) -> Vec<Kind> {
    roll_kinds_with(budgets(depth), theme, depth, rng)
}

/// `roll_kinds` for explicit (low, medium, loner) budgets, so the budget
/// sim can try other numbers through the game's own code.
pub fn roll_kinds_with((low, medium, loner): (f32, f32, f32), theme: Theme, depth: u32, rng: &mut Rng) -> Vec<Kind> {
    let mut kinds: Vec<Kind> = Vec::new();
    let home = theme.home();
    let alone = between((low, medium, loner));
    // Which of the six fit a theme of two groups. No other rolls here.
    let mut themed = [false; MAIN_KINDS];
    if matches!(home, Home::Half(..)) {
        let mut open: Vec<usize> = (0..MAIN_KINDS).collect();
        for _ in 0..THEMED_KINDS {
            themed[open.remove(rng.index(open.len()))] = true;
        }
    }
    // One letter, one species (Chig, 2026-12-22): each type avoids the
    // letters of the ones before it.
    let mut add = |role, budget, share, smart| {
        let taken: Vec<char> = kinds.iter().map(Kind::letter).collect();
        let from = if themed[kinds.len()] { home } else { home.others() };
        let mut roll = |budget| mutate::make_kind_with(role, budget, share, smart, &taken, from, rng);
        let kind = match (theme, home) {
            (Theme::WolfDen, Home::Kin(dogs, _)) if role != Role::Loner => {
                // On floor 3 hardly a dog is that cheap: one on the whole
                // budget comes before other animals. GUESS.
                let weak = roll(budget * WOLF_DEN_SHARE);
                if dogs.has(weak.species) {
                    weak
                } else {
                    roll(budget)
                }
            }
            (Theme::Aerie, _) if role == Role::Loner => {
                // One that flies, to start out over a chasm (Chig).
                let mut kind = roll(budget);
                for _ in 0..super::super::aerie::FLIER_ROLLS {
                    if kind.proto.moves().flies {
                        break;
                    }
                    kind = roll(budget);
                }
                kind
            }
            _ => roll(budget),
        };
        kinds.push(kind);
    };
    for share in LOW_MUTATION_SHARES {
        add(Role::Low, low, share, false);
    }
    for (role, budget, n) in [(Role::Medium, medium, 2), (Role::Loner, loner, 1)] {
        for _ in 0..n {
            let smart = role == Role::Loner && depth >= SMART_LONER_DEPTH;
            add(role, budget, 1.0, smart);
        }
    }
    if theme == Theme::GiantsHall {
        // Each is alone in its room, so it is worth a room (Chig).
        for k in kinds.iter_mut().filter(|k| k.role != Role::Loner) {
            *k = mutate::grown(k, alone, false, rng);
        }
    }
    let weakest = kinds
        .iter()
        .map(|k| k.species)
        // Tier 3 batch item 12: a natural tier 3 species is never backfill.
        .filter(|s| !mutate::natural_tier3(*s))
        .min_by(|a, b| a.tier().cmp(&b.tier()).then(mutate::species_points(*a).total_cmp(&mutate::species_points(*b))))
        .unwrap_or(kinds[0].species);
    let budget = mutate::species_points(weakest) * (1.0 + BACKFILL_MUTATION);
    kinds.push(mutate::generate(weakest, Role::Backfill, budget, rng));
    if theme == Theme::Menagerie {
        super::super::pens::add_pen_kinds(&mut kinds, (low, medium), theme, rng);
    }
    kinds
}

/// What the guardian encounter will be.
#[derive(Clone, Debug)]
// One a floor: the size gap costs nothing.
#[allow(clippy::large_enum_variant)]
pub enum GuardianPlan {
    /// One copy of a main type mutated up to the guardian budget.
    Mutant(Kind),
    /// As many copies of a main type as the guardian budget buys.
    Swarm(Kind, usize),
    /// A Hive's: one ruler and so many workers.
    Court(Kind, Kind, usize),
}

/// Roll the guardian encounter from a floor's types: 50/50 a mutant or a
/// swarm of a random main type (Chig), of the first six. In a Giants' Hall
/// it is never a swarm, in a Dragon Hoard always one dragon, and in a Hive a
/// queen or king with a swarm (Chig).
pub fn roll_guardian(theme: Theme, kinds: &[Kind], depth: u32, rng: &mut Rng) -> GuardianPlan {
    roll_guardian_with(theme, kinds, guardian_budgets(depth), depth, rng)
}

/// `roll_guardian` for explicit (mutant, swarm) budgets (the budget sim).
pub fn roll_guardian_with(
    theme: Theme,
    kinds: &[Kind],
    (mutant, swarm): (f32, f32),
    depth: u32,
    rng: &mut Rng,
) -> GuardianPlan {
    if theme == Theme::Hive {
        return super::super::hive::court(kinds, swarm, depth, rng);
    }
    let mut main: Vec<&Kind> = kinds
        .iter()
        .take(MAIN_KINDS)
        .filter(|k| k.role.is_main() && !matches!(k.role, Role::Guardian | Role::Guard))
        .collect();
    let alone = matches!(theme, Theme::GiantsHall | Theme::DragonHoard);
    if let (Theme::DragonHoard, Home::Kin(dragons, _)) = (theme, theme.home()) {
        main.retain(|k| dragons.has(k.species));
        if main.is_empty() {
            return mutant_guardian(&dragon(dragons, kinds, mutant, rng), mutant, depth, rng);
        }
    }
    let base = main[rng.index(main.len())];
    if alone || rng.percent(50) {
        mutant_guardian(base, mutant, depth, rng)
    } else {
        swarm_guardian(base, swarm)
    }
}

/// A plain dragon for the guardian of a Dragon Hoard none of whose types is
/// one: worth at most `budget`, and with a letter of its own if it can.
pub(super) fn dragon(dragons: Kin, kinds: &[Kind], budget: f32, rng: &mut Rng) -> Kind {
    let mut all: Vec<Species> =
        Species::ALL.into_iter().filter(|s| dragons.has(*s) && mutate::species_points(*s) <= budget).collect();
    let taken: Vec<char> = kinds.iter().map(Kind::letter).collect();
    let own = |s: &Species| !taken.contains(&s.glyph().to_ascii_lowercase());
    if all.iter().any(own) {
        all.retain(own);
    }
    Kind::plain(all[rng.index(all.len())], Role::Loner)
}

/// One copy of `base` mutated further up to `budget`. Before
/// `SMART_LONER_DEPTH`, one that grows into tier 3 (extra heads) is
/// rerolled, as the floor's types are, and in the end left as it was.
pub fn mutant_guardian(base: &Kind, budget: f32, depth: u32, rng: &mut Rng) -> GuardianPlan {
    for _ in 0..mutate::REROLLS {
        let guardian = mutate::mutate_further(base, budget, rng);
        if depth >= SMART_LONER_DEPTH || !mutate::is_smart(&guardian) {
            return GuardianPlan::Mutant(guardian);
        }
    }
    GuardianPlan::Mutant(Kind { role: Role::Guardian, ..base.clone() })
}

/// As many copies of `base` as `budget` buys (at least one).
pub fn swarm_guardian(base: &Kind, budget: f32) -> GuardianPlan {
    let copies = (budget / base.points.max(0.5)).floor().max(1.0) as usize;
    GuardianPlan::Swarm(Kind { role: Role::Guardian, ..base.clone() }, copies)
}

/// Every room on a floor has the same encounter budget (Chig,
/// 2026-12-15): the low budget times `room_budget_mult`.
pub fn room_budget(depth: u32) -> f32 {
    budgets(depth).0 * room_budget_mult(depth)
}

/// The share of the room budget a theme's groups are bought from.
pub fn group_share(theme: Theme) -> f32 {
    match theme {
        Theme::Hive => super::super::hive::HIVE_ROOM_SHARE,
        Theme::WolfDen => WOLF_DEN_ROOM_SHARE,
        _ => 1.0,
    }
}

/// The room multiplier on a floor: `ROOM_BUDGET_MULT`, growing by
/// `ROOM_BUDGET_GROWTH` per floor past floor 2.
pub fn room_budget_mult(depth: u32) -> f32 {
    ROOM_BUDGET_MULT * (1.0 + ROOM_BUDGET_GROWTH * depth.saturating_sub(2) as f32)
}

/// How many copies of a type a room's encounter has: the room budget
/// over the type's points, rounded down, at least one (Chig: the room
/// budget alone decides).
pub fn room_copies(room_budget: f32, points: f32) -> usize {
    ((room_budget / points.max(0.5)).floor() as usize).max(1)
}

/// `room_copies` on a floor of `theme`: in a Giants' Hall nobody comes in a
/// group (Chig).
pub fn group_size(theme: Theme, group_budget: f32, points: f32) -> usize {
    if theme == Theme::GiantsHall {
        1
    } else {
        room_copies(group_budget, points)
    }
}

/// Full mulch value of one organ from `species`: its tier times
/// `ORGAN_MULCH_PER_TIER` (GUESS).
pub fn organ_mulch_value(species: Species) -> u32 {
    species.tier() * ORGAN_MULCH_PER_TIER
}

/// "a rat heart", "an oily red potion": a consumable's name with its
/// article, for log lines.
pub(crate) fn with_article(name: &str) -> String {
    format!("{} {name}", article(name))
}

/// "a" or "an" for a name, by how it sounds: a unicorn, an uktena.
pub(crate) fn article(name: &str) -> &'static str {
    let name = name.to_lowercase();
    // These start with a "y" sound ("unique", but not "uninjured").
    let you = ["eu", "ewe", "unic", "uniq", "uraeus", "utahraptor"].iter().any(|s| name.starts_with(s));
    if name.starts_with(['a', 'e', 'i', 'o', 'u']) && !you {
        "an"
    } else {
        "a"
    }
}

/// Organ drop chance (percent) on a kill, by the creature's floor role
/// (consumables handoff, section 3): the loner `DROP_LONER`, the two
/// medium types and a vault's guard (GUESS) `DROP_MEDIUM`, the three low types `DROP_LOW`, backfill
/// and prisoners (GUESS) nothing. Guardian creatures (a mutant or a swarm copy) count as the loner
/// (GUESS). Creatures with no floor role (the player, arena creatures,
/// brood young and other mid-fight spawns) drop none.
pub fn organ_drop_chance(role: Option<Role>) -> i32 {
    use crate::consumables::{DROP_LONER, DROP_LOW, DROP_MEDIUM};
    match role {
        Some(Role::Loner | Role::Guardian | Role::FloorBoss) => DROP_LONER,
        Some(Role::Medium | Role::Guard) => DROP_MEDIUM,
        Some(Role::Low) => DROP_LOW,
        Some(Role::Backfill | Role::Prisoner) | None => 0,
    }
}

/// The temperament a floor role has whatever its species rolled.
pub(in crate::game) fn fixed_temperament(role: Role) -> Option<Temperament> {
    match role {
        Role::Loner | Role::FloorBoss => Some(Temperament::Aggressive),
        Role::Guardian | Role::Guard => Some(Temperament::Territorial),
        Role::Low | Role::Medium | Role::Backfill | Role::Prisoner => None,
    }
}
