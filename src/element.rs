//! Elemental damage (handoff/elemental-damage-build-handoff.md): the five
//! Wu Xing elements plus Lightning, the cycles between them, body
//! affinity and the damage multiplier an element's hit takes.
//!
//! Generative cycle: Wood -> Fire -> Earth -> Metal -> Water -> Wood.
//! Destructive cycle (A beats B): Water > Fire, Fire > Metal, Metal > Wood,
//! Wood > Earth, Earth > Water. Lightning is rare, strong against
//! everything and weak to everything.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Element {
    Wood,
    Fire,
    Earth,
    Metal,
    Water,
    Lightning,
}

/// How many elements there are (the length of an affinity table).
pub const ELEMENT_COUNT: usize = 6;

impl Element {
    /// Every element, in table order (`index`).
    pub const ALL: [Element; ELEMENT_COUNT] =
        [Element::Wood, Element::Fire, Element::Earth, Element::Metal, Element::Water, Element::Lightning];
    /// The five cycle elements (all but Lightning).
    pub const FIVE: [Element; 5] = [Element::Wood, Element::Fire, Element::Earth, Element::Metal, Element::Water];

    pub fn index(self) -> usize {
        self as usize
    }

    /// "fire", for log lines and panels.
    pub fn name(self) -> &'static str {
        match self {
            Element::Wood => "wood",
            Element::Fire => "fire",
            Element::Earth => "earth",
            Element::Metal => "metal",
            Element::Water => "water",
            Element::Lightning => "lightning",
        }
    }

    /// The element this one feeds in the generative cycle (Lightning
    /// feeds nothing).
    pub fn feeds(self) -> Option<Element> {
        Some(match self {
            Element::Wood => Element::Fire,
            Element::Fire => Element::Earth,
            Element::Earth => Element::Metal,
            Element::Metal => Element::Water,
            Element::Water => Element::Wood,
            Element::Lightning => return None,
        })
    }

    /// The element this one beats in the destructive cycle (Lightning
    /// beats nothing through the cycle; its strength is handled apart).
    pub fn beats(self) -> Option<Element> {
        Some(match self {
            Element::Water => Element::Fire,
            Element::Fire => Element::Metal,
            Element::Metal => Element::Wood,
            Element::Wood => Element::Earth,
            Element::Earth => Element::Water,
            Element::Lightning => return None,
        })
    }

    /// The cycle element that beats this one (None for Lightning).
    pub fn beaten_by(self) -> Option<Element> {
        Element::FIVE.into_iter().find(|e| e.beats() == Some(self))
    }
}

/// Each Lightning affinity point takes this much off every one of the five
/// (Chig: 2 fire + 1 lightning -> fire 0, the others -2).
pub const LIGHTNING_DRAIN: f32 = 2.0;
/// Each point of S takes this share off a hit's damage (multiplier =
/// 1 - 0.03 S, no cap; hits heal past 33.3). Was 0.05 (Chig, 2026-12-19:
/// damage 3% per point, linear).
pub const SCORE_STEP: f32 = 0.03;
/// The first affinity point's worth on a status or aura (Chig 2026-12-19:
/// 5% for the first point, each later point worth less). GUESS.
pub const STATUS_FIRST_STEP: f32 = 0.05;
/// How much less each later point is worth on a status. GUESS.
pub const STATUS_STEP_DROP: f32 = 0.005;
/// The least a point is worth on a status (reached at point 9). GUESS.
pub const STATUS_MIN_STEP: f32 = 0.01;

/// The share a status or aura loses (or gains, for a weakness) at |S| =
/// `s` points: point k is worth max(1%, 5% - 0.5% (k-1)), so 5, 9.5,
/// 13.5 ... 27% at 9 points, then +1% a point. Smooth for fractional S.
pub fn status_reduction(s: f32) -> f32 {
    let s = s.max(0.0);
    // Points until the step reaches its floor (9 with the default numbers).
    let knee = (STATUS_FIRST_STEP - STATUS_MIN_STEP) / STATUS_STEP_DROP + 1.0;
    let curve = |x: f32| STATUS_FIRST_STEP * x - STATUS_STEP_DROP / 2.0 * x * (x - 1.0);
    if s <= knee {
        curve(s)
    } else {
        curve(knee) + STATUS_MIN_STEP * (s - knee)
    }
}

/// A status's multiplier at score `s`: below 1 for a resist (never below
/// 0), above 1 for a weakness.
fn status_mult_at(s: f32) -> f32 {
    if s >= 0.0 {
        (1.0 - status_reduction(s)).max(0.0)
    } else {
        1.0 + status_reduction(-s)
    }
}

/// An affinity value per element, indexed by `Element::index`. Raw
/// affinity is the plain sum over a body's living, attached parts; net
/// affinity is what is left after opposing elements cancel (`net`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Affinity(pub [f32; ELEMENT_COUNT]);

impl Affinity {
    pub fn get(&self, e: Element) -> f32 {
        self.0[e.index()]
    }

    pub fn add(&mut self, e: Element, v: f32) {
        self.0[e.index()] += v;
    }

    /// Net affinity from raw affinity (handoff section 3):
    /// 1. for each destructive pair (B beats E), c = min(A[B], A[E]) on the
    ///    raw values;
    /// 2. N[e] = max(0, A[e] - sum of c over the pairs that include e);
    /// 3. each Lightning point takes `LIGHTNING_DRAIN` off every one of the
    ///    five (may go below 0); N[Lightning] = A[Lightning].
    pub fn net(&self) -> Affinity {
        let mut cut = [0.0f32; ELEMENT_COUNT];
        for b in Element::FIVE {
            let e = b.beats().unwrap();
            let c = self.get(b).max(0.0).min(self.get(e).max(0.0));
            cut[b.index()] += c;
            cut[e.index()] += c;
        }
        let mut out = Affinity::default();
        let drain = self.get(Element::Lightning) * LIGHTNING_DRAIN;
        for e in Element::FIVE {
            let i = e.index();
            out.0[i] = (self.0[i] - cut[i]).max(0.0) - drain;
        }
        out.0[Element::Lightning.index()] = self.get(Element::Lightning);
        out
    }

    /// The score S of an incoming hit of element `x` against this (net)
    /// affinity (handoff section 4). Positive S resists, negative S is a
    /// weakness.
    pub fn score(&self, x: Element) -> f32 {
        if x == Element::Lightning {
            return -Element::FIVE.iter().map(|e| self.get(*e).max(0.0)).sum::<f32>();
        }
        let mut s = 0.0;
        for e in Element::FIVE {
            let n = self.get(e);
            if n <= 0.0 || e == x {
                continue;
            }
            if e.beats() == Some(x) || x.feeds() == Some(e) {
                s += n;
            } else if x.beats() == Some(e) || e.feeds() == Some(x) {
                s -= n;
            }
        }
        let own = self.get(x);
        if own < 0.0 {
            s += own;
        }
        s
    }

    /// The damage multiplier for a hit of element `x`: 1 - 0.03 S, no caps.
    /// At 0 or below the hit heals instead (handoff section 4).
    pub fn damage_multiplier(&self, x: Element) -> f32 {
        1.0 - SCORE_STEP * self.score(x)
    }

    /// The multiplier on a status or aura of element `x` (power, turns
    /// and apply chance): 1 - R(S) for a resist, 1 + R(-S) for a weakness,
    /// on the diminishing curve of `status_reduction`. Never below 0 (a
    /// status never heals).
    pub fn status_multiplier(&self, x: Element) -> f32 {
        // Lightning affinity resists Lightning's own status (Chig,
        // 2026-12-21), unlike the five, which are neutral to their own.
        let own = if x == Element::Lightning { self.get(x) } else { 0.0 };
        status_mult_at(self.score(x) + own)
    }

    /// The multiplier on element `x`'s good status: as `status_multiplier`,
    /// but Lightning affinity makes more of Lightning's, not less (Chig,
    /// 2026-12-21).
    pub fn good_status_multiplier(&self, x: Element) -> f32 {
        let own = if x == Element::Lightning { self.get(x) } else { 0.0 };
        status_mult_at(self.score(x) - own)
    }

    /// The cycle element with the highest net value above 0, if any (ties
    /// go to the first in table order). Banes key off this.
    pub fn strongest(&self) -> Option<Element> {
        let mut best: Option<(Element, f32)> = None;
        for e in Element::FIVE {
            let v = self.get(e);
            if v > 0.0 && best.is_none_or(|(_, b)| v > b) {
                best = Some((e, v));
            }
        }
        best.map(|(e, _)| e)
    }
}

/// Scales `value` by `mult`, keeping the fraction as a chance to round up
/// (handoff section 4: 0.9 -> 90% 1, 10% 0). `roll` is called only when
/// there is a fraction, with the percent chance to round up (1-99), and
/// returns whether it did; so hits that need no rounding spend no random
/// roll. A result at or below 0 is returned as is (the caller decides
/// whether that heals or blocks).
pub fn scale_round(value: i32, mult: f32, mut roll: impl FnMut(i32) -> bool) -> i32 {
    let x = value as f32 * mult;
    let neg = x < 0.0;
    let a = x.abs();
    let whole = a.floor();
    let pct = ((a - whole) * 100.0).round() as i32;
    let mut r = whole as i32;
    if pct >= 100 || (pct > 0 && roll(pct)) {
        r += 1;
    }
    if neg {
        -r
    } else {
        r
    }
}

impl crate::body::Body {
    /// Raw affinity: each living part with an element adds its size to
    /// that element (handoff section 3). No cap.
    pub fn raw_affinity(&self) -> Affinity {
        let mut a = Affinity::default();
        for p in self.parts.iter().filter(|p| p.hp > 0 && !p.disabled) {
            if let Some(e) = p.def.element {
                // An alien part's element works as far as the rest of it.
                let share = p.def.alien.map_or(1.0, |s| s.fraction());
                a.add(e, p.def.size as f32 * share);
            }
        }
        // Item generation: worn armour and held shields add their elements.
        for e in self.gear_affinity() {
            a.add(e, crate::item_body::GEAR_AFFINITY);
        }
        a
    }

    /// Net affinity after opposites cancel (`Affinity::net`), without the
    /// bane adjustment. Banes key their trigger element off this, so a
    /// bane never moves its own trigger.
    pub fn base_net_affinity(&self) -> Affinity {
        self.raw_affinity().net()
    }

    /// The body's main element: its strongest net one, else Lightning if it
    /// has any, which only drains the other five.
    pub fn main_element(&self) -> Option<Element> {
        let lightning = || (self.raw_affinity().get(Element::Lightning) > 0.0).then_some(Element::Lightning);
        self.base_net_affinity().strongest().or_else(lightning)
    }

    /// The element that shuts this body's banes down (handoff section 3,
    /// Chig's ElementBane rule): the one that beats the body's strongest
    /// net element, computed live from `base_net_affinity`. A troll (Wood)
    /// is shut down by Metal, a yeti (Water) by Earth. None when the body
    /// has no net element above 0 (GUESS: then a bane can't be shut down
    /// and lowers nothing).
    pub fn bane_trigger(&self) -> Option<Element> {
        self.base_net_affinity().strongest()?.beaten_by()
    }

    /// The bane total of the body's living parts: the sum of N over every
    /// `ElementBane(N)` (ElementBane) extra.
    pub fn bane_total(&self) -> u32 {
        self.parts
            .iter()
            .filter(|p| p.hp > 0)
            .flat_map(|p| p.extras())
            .map(|e| if let crate::body::ExtraEffect::ElementBane(n) = e { n } else { 0 })
            .sum()
    }

    /// Net affinity after opposites cancel (`Affinity::net`), with each
    /// living bane part lowering the trigger element (`bane_trigger`) by
    /// its N (more weakness to it). The one place every damage, status and
    /// UI rule reads affinity from.
    pub fn net_affinity(&self) -> Affinity {
        let mut n = self.base_net_affinity();
        let bane = self.bane_total();
        if bane > 0 {
            if let Some(t) = n.strongest().and_then(Element::beaten_by) {
                n.add(t, -(bane as f32));
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::Element::*;
    use super::*;

    fn aff(vals: &[(Element, f32)]) -> Affinity {
        let mut a = Affinity::default();
        for (e, v) in vals {
            a.add(*e, *v);
        }
        a
    }

    #[test]
    fn cycles_match_the_chart() {
        assert_eq!(Wood.feeds(), Some(Fire));
        assert_eq!(Water.feeds(), Some(Wood));
        assert_eq!(Water.beats(), Some(Fire));
        assert_eq!(Earth.beats(), Some(Water));
        assert_eq!(Fire.beaten_by(), Some(Water));
        assert_eq!(Wood.beaten_by(), Some(Metal));
        assert_eq!(Lightning.beats(), None);
    }

    #[test]
    fn opposites_cancel() {
        // Chig: 3 fire + 1 water = 2 fire, 0 water.
        let n = aff(&[(Fire, 3.0), (Water, 1.0)]).net();
        assert_eq!(n.get(Fire), 2.0);
        assert_eq!(n.get(Water), 0.0);
        // Chig: 2 fire + 1 lightning -> fire 0, the others -2.
        let n = aff(&[(Fire, 2.0), (Lightning, 1.0)]).net();
        assert_eq!(n.get(Fire), 0.0);
        assert_eq!(n.get(Wood), -2.0);
        assert_eq!(n.get(Water), -2.0);
        assert_eq!(n.get(Lightning), 1.0);
        // Generative neighbours don't cancel.
        let n = aff(&[(Fire, 2.0), (Earth, 3.0)]).net();
        assert_eq!((n.get(Fire), n.get(Earth)), (2.0, 3.0));
    }

    #[test]
    fn each_relation_row() {
        let fire = aff(&[(Fire, 4.0)]);
        // Same element is neutral (Chig F1).
        assert_eq!(fire.score(Fire), 0.0);
        // Water beats fire: the fire body is weak to water.
        assert_eq!(fire.score(Water), -4.0);
        // Fire beats metal: resists metal.
        assert_eq!(fire.score(Metal), 4.0);
        // Wood feeds fire: resists wood.
        assert_eq!(fire.score(Wood), 4.0);
        // Fire feeds earth: weak to earth.
        assert_eq!(fire.score(Earth), -4.0);
        // Lightning is strong against everything.
        assert_eq!(fire.score(Lightning), -4.0);
        assert!((fire.damage_multiplier(Water) - 1.12).abs() < 1e-6);
        // Statuses: 5 + 4.5 + 4 + 3.5 = 17% at 4 points.
        assert!((fire.status_multiplier(Water) - 1.17).abs() < 1e-5);
        assert!((fire.status_multiplier(Metal) - 0.83).abs() < 1e-5);
        // A negative affinity is a direct weakness.
        let drained = aff(&[(Lightning, 1.0)]).net();
        assert_eq!(drained.score(Fire), -2.0);
    }

    #[test]
    fn healing_past_thirty_four() {
        let a = aff(&[(Fire, 33.0)]);
        assert!(a.damage_multiplier(Metal) > 0.0);
        let a = aff(&[(Fire, 34.0)]);
        assert!(a.damage_multiplier(Metal) <= 0.0);
        assert_eq!(scale_round(4, a.damage_multiplier(Metal), |_| false), 0);
        let a = aff(&[(Fire, 50.0)]);
        assert_eq!(scale_round(4, a.damage_multiplier(Metal), |_| false), -2);
        // A status never heals: it bottoms out at 0.
        assert_eq!(aff(&[(Fire, 200.0)]).status_multiplier(Metal), 0.0);
    }

    #[test]
    fn status_curve_diminishes() {
        // Chig's example: 5%, 9.5%, 13.5%; 27% at 9, then 1% a point.
        for (s, want) in [(0.0, 0.0), (1.0, 0.05), (2.0, 0.095), (3.0, 0.135), (9.0, 0.27), (20.0, 0.38), (34.0, 0.52)]
        {
            assert!((status_reduction(s) - want).abs() < 1e-5, "{s}: {}", status_reduction(s));
        }
        // Fractional points sit between their neighbours.
        let half = status_reduction(1.5);
        assert!(half > 0.05 && half < 0.095);
    }

    #[test]
    fn rounding_rolls_only_on_a_fraction() {
        let mut rolls = 0;
        assert_eq!(
            scale_round(4, 1.5, |_| {
                rolls += 1;
                true
            }),
            6
        );
        assert_eq!(
            scale_round(3, 1.0, |_| {
                rolls += 1;
                true
            }),
            3
        );
        assert_eq!(rolls, 0);
        // 11 fire vs a 2 wood hit: 2 x 0.67 = 1.34.
        let a = aff(&[(Fire, 11.0)]);
        let mut seen = 0;
        let r = scale_round(2, a.damage_multiplier(Wood), |p| {
            seen = p;
            true
        });
        assert_eq!((r, seen), (2, 34));
        assert_eq!(scale_round(2, a.damage_multiplier(Wood), |_| false), 1);
    }

    #[test]
    fn strongest_element() {
        assert_eq!(aff(&[(Wood, 1.0), (Fire, 3.0)]).net().strongest(), Some(Fire));
        assert_eq!(Affinity::default().strongest(), None);
    }
}
