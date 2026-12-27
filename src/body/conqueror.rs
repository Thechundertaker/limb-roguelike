//! What sets a conqueror's special parts apart: a rule each against whoever
//! fights its owner, which turns on the owner once the part breaks (Chig).
//! `game::conqueror_rules` carries the rules out.

use super::*;

/// The rule of one special part (`creatures::conqueror_parts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConquerorRule {
    /// Limbs it disables strike their own body.
    Claims,
    /// The ship fires where its owner's enemy stands.
    Bombards,
    /// The owner's other parts take less damage.
    Shields,
    /// This part's hits do more to a part that is badly hurt.
    Executes,
    /// The owner's enemy can't get away from it.
    Leashes,
    /// The owner heals by some of the damage it does.
    TakesTribute,
    /// The owner's enemy can't strike with the same part two turns running.
    BindsByOath,
    /// Some of the hits on the owner land on the attacker as well.
    Mirrors,
}

/// Whom a conqueror's rule works for now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleSide {
    /// The part works, for its owner.
    Owner,
    /// The part is broken, and its rule has turned on its owner.
    Enemy,
}

impl ConquerorRule {
    #[cfg(test)]
    pub const ALL: [ConquerorRule; 8] = {
        use ConquerorRule::*;
        [Claims, Bombards, Shields, Executes, Leashes, TakesTribute, BindsByOath, Mirrors]
    };

    /// What it does and what it does once broken, for the part's stats.
    pub fn describe(self) -> &'static str {
        match self {
            Self::Claims => "limbs it disables fight for its owner; once broken, it strikes its owner",
            Self::Bombards => "the ship fires on its owner's enemy; once broken, on its owner",
            Self::Shields => "its owner's other parts take a third less damage; once broken, a third more",
            Self::Executes => "hits twice as hard on parts below half HP; once broken, its owner's own take double",
            Self::Leashes => "its owner's enemy can't get more than 3 tiles away; once broken, it trips its owner",
            Self::TakesTribute => {
                "heals its owner by half the damage they do; once broken, whoever hurts its owner heals instead"
            }
            Self::BindsByOath => {
                "its owner's enemy can't attack with the same part two turns in a row; once broken, its owner can't"
            }
            Self::Mirrors => "every third hit on its owner hurts the attacker too; once broken, the other way round",
        }
    }
}

impl Part {
    /// The rule of a conqueror's special part, whatever state it is in.
    pub fn conqueror_rule(&self) -> Option<ConquerorRule> {
        self.def.extra.iter().find_map(|e| if let ExtraEffect::Conqueror(rule) = e { Some(*rule) } else { None })
    }

    /// Whether the part is hurt and can heal. A broken one never does.
    pub fn can_mend(&self) -> bool {
        self.hp < self.max_hp() && !self.broken
    }

    /// Break a special part that has run out of HP, and keep it broken
    /// whatever has healed it since.
    pub(super) fn break_if_spent(&mut self) {
        self.broken |= self.hp < 1 && self.conqueror_rule().is_some();
        if self.broken {
            self.hp = 0;
        }
    }
}

impl Body {
    /// The body's part with this rule and whom the rule works for, if it
    /// works for anyone: not while the part hangs from a limb that is
    /// disabled.
    pub fn conqueror_part(&self, rule: ConquerorRule) -> Option<(&Part, RuleSide)> {
        self.parts.iter().filter(|p| p.conqueror_rule() == Some(rule)).find_map(|p| match (p.broken, p.disabled) {
            (true, _) => Some((p, RuleSide::Enemy)),
            (false, false) => Some((p, RuleSide::Owner)),
            (false, true) => None,
        })
    }

    /// Whom this rule works for on this body, if it has it.
    pub fn conqueror_side(&self, rule: ConquerorRule) -> Option<RuleSide> {
        self.conqueror_part(rule).map(|(_, side)| side)
    }

    /// The limbs under 1 HP: a claiming hand can take these.
    pub fn limbs_down(&self) -> Vec<PartId> {
        self.parts.iter().filter(|p| p.category() == Category::Limb && p.hp < 1).map(|p| p.id).collect()
    }

    /// The best blow a disabled limb would strike, by itself or with what
    /// grows on its end and what that holds.
    pub fn claimed_attack(&self, limb: PartId) -> Option<Attack> {
        let whole = self.as_if_whole()?;
        let on_limb = |a: &Attack| a.source == limb || whole.parent(a.source).is_some_and(|p| p.id == limb);
        whole.attacks().into_iter().filter(on_limb).max_by(|a, b| a.average_damage().total_cmp(&b.average_damage()))
    }
}
