// ---- rulesa ----
// Creature batch 2, body side of Grab, Bone-crusher, Sweep and Swallow
// (game side in src/game/grab.rs).

/// The effects of the part `src` itself (an attack's source part).
/// Extras an organ gave it count (`Part::extras`).
fn effects_of_source(body: &crate::body::Body, src: crate::body::PartId) -> Vec<crate::body::ExtraEffect> {
    body.part(src).map_or_else(Vec::new, |p| p.extras().collect())
}

/// Damage a turn of the grab made by part `src`'s hits, if it grabs.
pub fn grab_damage_of(body: &crate::body::Body, src: crate::body::PartId) -> Option<i32> {
    effects_of_source(body, src).iter().find_map(|e| match e {
        crate::body::ExtraEffect::Grab { damage } => Some(*damage),
        _ => None,
    })
}

/// Armour ignored by part `src`'s attacks (`BoneCrusher`).
pub fn bone_crush_of(body: &crate::body::Body, src: crate::body::PartId) -> i32 {
    effects_of_source(body, src)
        .iter()
        .map(|e| if let crate::body::ExtraEffect::BoneCrusher(n) = e { *n } else { 0 })
        .sum()
}

/// Whether part `src`'s attack sweeps every adjacent tile.
pub fn sweeps_all_around(body: &crate::body::Body, src: crate::body::PartId) -> bool {
    effects_of_source(body, src).contains(&crate::body::ExtraEffect::Sweep)
}

/// Whether an attack by `src` is a head's (the head itself, or jaws and
/// the like sitting on a head): the attack that can swallow.
pub fn is_head_attack(body: &crate::body::Body, src: crate::body::PartId) -> bool {
    use crate::body::Category;
    body.part(src).is_some_and(|p| p.category() == Category::Head)
        || body.parent(src).is_some_and(|p| p.category() == Category::Head)
}

/// Every torso segment that can hold a swallowed creature, as
/// (segment, damage a turn, biggest size class): a structural part whose
/// own def has `Swallow`, or that holds an extra with it.
pub fn swallow_segments(body: &crate::body::Body) -> Vec<(crate::body::PartId, i32, i32)> {
    use crate::body::{Category, ExtraEffect};
    let mut out: Vec<(crate::body::PartId, i32, i32)> = Vec::new();
    for p in &body.parts {
        for e in p.extras() {
            let ExtraEffect::Swallow { damage, max_size } = e else { continue };
            let seg = if p.category() == Category::Structural {
                Some(p.id)
            } else {
                body.parent(p.id).filter(|h| h.category() == Category::Structural).map(|h| h.id)
            };
            if let Some(seg) = seg.filter(|s| !out.iter().any(|(o, _, _)| o == s)) {
                out.push((seg, damage, max_size));
            }
        }
    }
    out
}
// ---- end rulesa ----

// ---- rulesb ----
// Body-side helpers for burrow, brood, bone knit, hungry stitches,
// mimicry, moult and poison-proof (game side: src/game/natural_rules.rs).
// Self-contained: its own imports in its own module.
pub use rulesb_section::*;
mod rulesb_section {
    use crate::body::{Body, Category, ExtraEffect};
    use crate::rng::Rng;

    /// Every extra effect on the body.
    fn body_effects(body: &Body) -> impl Iterator<Item = ExtraEffect> + '_ {
        body.parts.iter().flat_map(|p| p.extras())
    }

    /// It digs in out of sight (`ExtraEffect::Burrow`).
    pub fn digs_in(body: &Body) -> bool {
        body_effects(body).any(|e| e == ExtraEffect::Burrow)
    }

    /// Size class from which a burrower travels under the floor instead
    /// of waiting where it dug in (the sandworm). GUESS.
    pub const TUNNEL_SIZE: i32 = 5;

    /// It moves while buried: a burrower of size class `TUNNEL_SIZE`
    /// or more.
    pub fn moves_buried(body: &Body) -> bool {
        digs_in(body) && body.size_class() >= TUNNEL_SIZE
    }

    /// Its brood: (threshold percent, torso only, the young).
    pub fn brood_rule(body: &Body) -> Option<(i32, bool, crate::game::Species)> {
        body_effects(body).find_map(|e| match e {
            ExtraEffect::Brood { pct, torso, young } => Some((pct, torso, young)),
            _ => None,
        })
    }

    /// Its bone knit: (turns, heads only).
    pub fn bone_knit_rule(body: &Body) -> Option<(u32, bool)> {
        body_effects(body).find_map(|e| match e {
            ExtraEffect::BoneKnit { turns, heads_only } => Some((turns, heads_only)),
            _ => None,
        })
    }

    /// It grafts loose limbs onto itself.
    pub fn grafts_loose_limbs(body: &Body) -> bool {
        body_effects(body).any(|e| e == ExtraEffect::HungryStitches)
    }

    /// It sits on the floor looking like gear.
    pub fn looks_like_gear(body: &Body) -> bool {
        body_effects(body).any(|e| e == ExtraEffect::Mimicry)
    }

    /// Its moult period in turns (the shortest, if several).
    pub fn moult_period(body: &Body) -> Option<u32> {
        body_effects(body)
            .filter_map(|e| match e {
                ExtraEffect::Moult(t) => Some(t.max(1)),
                _ => None,
            })
            .min()
    }

    pub fn is_poison_proof(body: &Body) -> bool {
        body_effects(body).any(|e| e == ExtraEffect::PoisonProof)
    }

    pub fn is_bleed_proof(body: &Body) -> bool {
        body_effects(body).any(|e| e == ExtraEffect::BleedProof)
    }

    /// (HP, max HP) the brood threshold reads: its torso's (the first
    /// structural part) when `torso`, else the whole body's, measured
    /// against `full`, the body's total max HP when it spawned (parts it
    /// lost since still count; parts it gained raise it). None with no
    /// torso left.
    pub fn brood_threshold_hp(body: &Body, torso: bool, full: Option<i32>) -> Option<(i32, i32)> {
        if torso {
            return body.parts.iter().find(|p| p.category() == Category::Structural).map(|p| (p.hp, p.max_hp()));
        }
        let hp = body.parts.iter().map(|p| p.hp.max(0)).sum();
        let max: i32 = body.parts.iter().map(|p| p.max_hp()).sum();
        Some((hp, full.map_or(max, |f| f.max(max))))
    }

    /// A slightly wrong spelling of an item's name, the mimic's giveaway:
    /// two neighbouring letters swapped ("lnog sword") or one letter
    /// doubled ("shortboww"). Never the name itself.
    pub fn misspell(name: &str, rng: &mut Rng) -> String {
        let chars: Vec<char> = name.chars().collect();
        let letters: Vec<usize> = (0..chars.len()).filter(|i| chars[*i].is_alphabetic()).collect();
        if letters.is_empty() {
            return format!("{name}e");
        }
        // Swappable pairs: two different letters side by side.
        let pairs: Vec<usize> = (0..chars.len().saturating_sub(1))
            .filter(|i| chars[*i].is_alphabetic() && chars[i + 1].is_alphabetic() && chars[*i] != chars[i + 1])
            .collect();
        let mut out = chars.clone();
        if !pairs.is_empty() && rng.percent(50) {
            let i = pairs[rng.range(0, pairs.len() as i32 - 1) as usize];
            out.swap(i, i + 1);
        } else {
            let i = letters[rng.range(0, letters.len() as i32 - 1) as usize];
            out.insert(i, chars[i]);
        }
        out.into_iter().collect()
    }
}
