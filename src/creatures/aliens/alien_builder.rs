//! Aliens are no species: the run's seed builds five of them from the alien
//! parts (Chig). A body grows part by part from its core, and `Alien::body`
//! cuts it to the strength a fight asks for. Also `fit_alien_parts`, which
//! puts alien parts on a boss.
//!
//! All numbers are GUESS.

use super::alien_parts::*;
use super::conqueror_parts::OATH_CROWN;
use crate::body::*;
use crate::names::{self, Voice};
use crate::rng::Rng;

/// The fewest and the most parts of an alien.
pub const ALIEN_PARTS_WORN: (usize, usize) = (8, 14);
/// A part fitted onto a boss is a head this often, in percent (Chig).
const HEAD_CHANCE: i32 = 1;
/// Sets the builder's dice apart from the run's own.
const BUILD_SEED: u64 = 0x5A0C_E12B_77D1_3F49;
/// Name numbers for `names::unique`, clear of those the floors use.
pub(super) const NAME_SLOTS: u32 = 0xA11E_0000;
/// Tries at a body that can fight before the last one is taken as it is.
const TRIES: usize = 500;

/// The machines among the alien parts; the rest is flesh.
static MACHINES: &[&PartDef] = &[
    &VISOR_DOME,
    &BRAIN_JAR,
    &SAUCER_HULL,
    &REACTOR_CHEST,
    &STILT_LEG,
    &HOVER_POD,
    &FOLDING_ARM,
    &RAY_EMITTER,
    &SURGEONS_HAND,
    &PROBE_FINGER,
    &CLOAK_SKIN,
    &TRANSLATOR,
];

/// One of the run's aliens.
#[derive(Clone, Debug)]
pub struct Alien {
    /// Its name, in the aliens' own language.
    pub name: &'static str,
    /// Its whole body, in the order it grew: the core first, and every part
    /// after the one that holds it.
    pub(super) grown: Body,
}

/// The run's five aliens (Chig: two for one fight, three for another), each
/// with a core of another kind: the same ones whenever they are asked for.
pub fn aliens_of_run(seed: u64) -> Vec<Alien> {
    let mut rng = Rng::new(seed ^ BUILD_SEED);
    // `Rng`'s first rolls follow its seed closely (see `theme::on_offer`).
    for _ in 0..8 {
        rng.next_u64();
    }
    let mut cores = Category::ALL;
    for i in (1..cores.len()).rev() {
        cores.swap(i, rng.index(i + 1));
    }
    let mut names: Vec<&'static str> = Vec::new();
    let mut aliens = Vec::new();
    // Each core of another kind.
    for (i, core) in cores.into_iter().enumerate() {
        let name = crate::mutate::intern(&names::unique(Voice::Alien, seed, NAME_SLOTS + i as u32, &names));
        names.push(name);
        aliens.push(Alien { name, grown: grow(core, &[], &mut rng) });
    }
    aliens
}

impl Alien {
    /// Its body for a fight, worth about `budget` points: as many of its
    /// parts as that pays for, and if it pays for more than all of them,
    /// tougher ones. Also returns what it is worth.
    pub fn body(&self, budget: f32) -> (Body, f32) {
        let (least, most) = ALIEN_PARTS_WORN;
        let worth = |n: usize| self.grown.cut_to(n).total_points();
        let parts = (least..=most).rev().find(|n| worth(*n) <= budget).unwrap_or(least);
        let mut body = self.grown.cut_to(parts);
        let points = body.total_points();
        let tougher = (budget / points).max(1.0);
        body.toughen_with_core(tougher);
        (body, points * tougher)
    }
}

/// A body grown at random from a core of this kind, tried again until it can
/// fight.
///
/// `special` are the parts of a conqueror that it must have. They are among
/// the first it grows, so it has them at any strength, and never its core,
/// which can't be a torso if one of them is.
pub(super) fn grow(core: Category, special: &[&'static PartDef], rng: &mut Rng) -> Body {
    let mut body = grow_once(core, special, rng);
    for _ in 0..TRIES {
        if can_fight(&body.cut_to(ALIEN_PARTS_WORN.0)) {
            break;
        }
        body = grow_once(core, special, rng);
    }
    body
}

fn grow_once(core: Category, special: &[&'static PartDef], rng: &mut Rng) -> Body {
    let mut ids = IdGen::default();
    let mut body = Body::default();
    let root = body.add(alien_piece(&body, core, &mut ids, rng), None);
    body.core = Some(root);
    let spine = special.iter().find(|d| d.category == Category::Structural);
    let torso = match spine {
        Some(spine) => body.add(Part::new(ids.next(), spine, spine.natural), Some(root)),
        None if core == Category::Structural => root,
        None => body.add(alien_piece(&body, Category::Structural, &mut ids, rng), Some(root)),
    };
    for def in special.iter().filter(|d| d.category != Category::Structural) {
        let holder = holder_of_special(&mut body, def, torso, &mut ids, rng);
        body.add(Part::new(ids.next(), def, def.natural), Some(holder));
    }
    while body.parts.len() < ALIEN_PARTS_WORN.1 {
        // It may have more slots for extras than there are different extras.
        let extras = ALIEN_PARTS.iter().any(|d| fits_alien(&body, Category::Extra, d));
        let open: Vec<_> = free_slots(&body).into_iter().filter(|s| extras || s.1 != Category::Extra).collect();
        let (holder, kind) = if open.is_empty() {
            let more = [Category::Limb, Category::Limb, Category::Head, Category::Extra];
            (torso, more[rng.index(more.len() - usize::from(!extras))])
        } else {
            open[rng.index(open.len())]
        };
        let piece = alien_piece(&body, kind, &mut ids, rng);
        body.add(piece, Some(holder));
    }
    body
}

/// Where a conqueror's special part goes: a hand on an arm and a crown on a
/// head, grown for it if there is none, and anything else on the torso.
fn holder_of_special(body: &mut Body, def: &'static PartDef, torso: PartId, ids: &mut IdGen, rng: &mut Rng) -> PartId {
    let crown = std::ptr::eq(def, &OATH_CROWN);
    let hand = def.category == Category::Appendage;
    if !crown && !hand {
        return torso;
    }
    let fits = |p: &Part| {
        if crown {
            p.category() == Category::Head
        } else {
            p.pos == LimbPos::Upper && p.category() == Category::Limb && p.free_slot(Category::Appendage).is_some()
        }
    };
    if let Some(p) = body.parts.iter().find(|p| fits(p)) {
        return p.id;
    }
    let grown = if crown {
        alien_piece(body, Category::Head, ids, rng)
    } else {
        let arm = |d: &PartDef| {
            d.category == Category::Limb && d.natural == LimbPos::Upper && d.slots.contains(&Category::Appendage)
        };
        piece(ids, rng, true, arm)
    };
    body.add(grown, Some(torso))
}

fn free_slots(body: &Body) -> Vec<(PartId, Category)> {
    let free = |p: &Part| {
        let open = p.slots.iter().zip(&p.slot_kinds).filter(|(s, _)| s.is_none());
        open.map(|(_, kind)| (p.id, *kind)).collect::<Vec<_>>()
    };
    body.parts.iter().flat_map(free).collect()
}

/// A part of this kind for an alien's own body.
fn alien_piece(body: &Body, kind: Category, ids: &mut IdGen, rng: &mut Rng) -> Part {
    piece(ids, rng, true, |d| fits_alien(body, kind, d))
}

/// Whether a template is one for a part of this kind on an alien's own body:
/// never a grafting claw, as aliens don't graft (Chig), and no extra it
/// already has, as they don't add up.
fn fits_alien(body: &Body, kind: Category, def: &PartDef) -> bool {
    def.category == kind && !std::ptr::eq(def, &GRAFTING_CLAW) && !(kind == Category::Extra && has(body, def))
}

/// Whether the body wears a part made from this template of `ALIEN_PARTS`.
fn has(body: &Body, def: &PartDef) -> bool {
    body.parts.iter().any(|p| std::ptr::eq(without_affixes(p.def), def))
}

/// A part from one of the templates that fit, with affixes of its own.
fn piece(ids: &mut IdGen, rng: &mut Rng, on_alien: bool, fits: impl Fn(&PartDef) -> bool) -> Part {
    let pool: Vec<&'static PartDef> = ALIEN_PARTS.iter().copied().filter(|d| fits(d)).collect();
    let def = pool[rng.index(pool.len())];
    Part::new(ids.next(), affixed(def, roll_affixes(def, on_alien, rng)), def.natural)
}

/// Whether a body has something to strike with, two legs, a way to get at
/// someone who keeps away, and both flesh and machine in it.
fn can_fight(body: &Body) -> bool {
    let legs = body.parts.iter().filter(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower).count();
    let reaches = |p: &Part| {
        let closes =
            |e: &ExtraEffect| matches!(e, ExtraEffect::Leap(..) | ExtraEffect::LongReach | ExtraEffect::WallStep(_));
        p.def.ranged.is_some() || p.def.extra.iter().any(closes)
    };
    let machine = |p: &Part| is_machine(without_affixes(p.def));
    body.attacks().iter().any(|a| a.range.is_none())
        && legs >= 2
        && body.parts.iter().any(reaches)
        && body.parts.iter().any(machine)
        && !body.parts.iter().all(machine)
}

/// Whether a template of `ALIEN_PARTS` is a machine rather than flesh.
fn is_machine(def: &PartDef) -> bool {
    MACHINES.iter().any(|m| std::ptr::eq(*m, def))
}

/// Fit `n` alien parts onto a boss's body, each into a free slot of its kind
/// or a new one, and return their ids. Each is a head 1 time in 100, else any
/// other kind alike (Chig). Never the same extra twice, as they don't add up.
pub fn fit_alien_parts(body: &mut Body, n: usize, ids: &mut IdGen, rng: &mut Rng) -> Vec<PartId> {
    const OTHERS: [Category; 4] = [Category::Structural, Category::Limb, Category::Appendage, Category::Extra];
    let mut fitted = Vec::new();
    for _ in 0..n {
        let kind = if rng.percent(HEAD_CHANCE) { Category::Head } else { OTHERS[rng.index(OTHERS.len())] };
        let Some(holder) = holder_for(body, kind, rng) else { break };
        let part = piece(ids, rng, false, |d| d.category == kind && !(kind == Category::Extra && has(body, d)));
        fitted.push(body.add(part, Some(holder)));
    }
    fitted
}

/// Which part gets a new part of this kind: one with a free slot for it, else
/// one that parts of its kind usually hang from.
fn holder_for(body: &Body, kind: Category, rng: &mut Rng) -> Option<PartId> {
    let open: Vec<PartId> = body.parts.iter().filter(|p| p.free_slot(kind).is_some()).map(|p| p.id).collect();
    let of = |k: Category| body.parts.iter().filter(|p| p.category() == k).map(|p| p.id).collect::<Vec<_>>();
    let usual = if kind == Category::Appendage { Category::Limb } else { Category::Structural };
    let trunk = || of(Category::Structural).into_iter().chain(of(Category::Head)).collect();
    let choices = [open, of(usual), trunk()].into_iter().find(|c: &Vec<PartId>| !c.is_empty())?;
    Some(choices[rng.index(choices.len())])
}
