//! Creature rule hooks, in one place.
//!
//! Where the shared game code gives several creature rules a say at the
//! same moment, it calls one `rules_*` function here, and that function
//! calls each rule in turn. A new rule adds its call to the hook points it
//! needs in this file. Order matters (rules that roll the RNG or log must
//! keep their place): append, unless the rule must come earlier.
//!
//! Hook points (where the shared code calls it; what `true` means):
//! - `rules_status_immune`: `aura_power`, before an aura counts; true: no aura of that kind reaches it.
//! - `rules_shrug_status`: `inflict_on_part`, before a status lands; true: the victim shrugs it off.
//! - `rules_ai_act`: `enemy_act`, after the ally check, before the plan; true: the rule took the turn.
//! - `rules_before_hit`: `resolve_strike`, right after the hit roll succeeds; true: the hit doesn't land.
//! - `rules_before_strike`: `strike_with`, notes taken before a strike, for `rules_after_strike`.
//! - `rules_after_strike`: `strike_with`, after every strike, hit or miss.
//! - `rules_after_hit`: `strike_with`, after a strike that dealt damage (after the extras pass).
//! - `rules_after_shot`: `fire_natural`, after every natural shot, hit or miss.
//! - `rules_tick`: the end of each actor's own turn (player and enemies), before `end_turn_effects`.
//! - `rules_before_cut` / `rules_after_cut`: `cut_inner`, notes taken before a part comes off, used after it if the body lives.
//! - `rules_player_rises`: `cut_inner`, before anything drops; true: the cut is undone (someone gets up).
//! - `rules_on_death`: `cut_inner`, just before a dead creature is removed from `actors`.
//! - `rules_on_add`: `add_creature`, after a new creature is pushed onto `actors`.
//!
//! Single-rule hooks buried in unique code stay where they are, with a
//! "creature batch" comment beside them.
//! Rule state lives in `rule_state.rs`.

use super::natural_rules::B2CutInfo;
use super::*;
use crate::status::StatusKind;

/// What the rules note about a body before a part is cut off
/// (`rules_before_cut`), handed back to `rules_after_cut`.
pub(super) struct CutNotes {
    /// Group D2: the regrowing heads.
    d2: Vec<(PartId, &'static body::PartDef)>,
    /// Creature batch 2: bone knit, moult.
    b2: B2CutInfo,
    /// The halos it could fall without.
    halos: Vec<PartId>,
}

/// What the rules note about a strike before it is resolved
/// (`rules_before_strike`), handed back to `rules_after_strike`.
pub(super) struct StrikeNotes {
    eye: Option<super::eye_for_an_eye::EyeNote>,
    conqueror: super::conqueror_rules::ConquerorNote,
}

/// No aura of this kind reaches `who`.
pub(super) fn rules_status_immune(who: &Actor, kind: StatusKind) -> bool {
    if kind == StatusKind::Frightened && super::tongue_pull::b3t_fear_proof(&who.body) {
        return true; // creature batch 3: fear-proof
    }
    if kind == StatusKind::Blinded && who.body.blind_proof() {
        return true;
    }
    super::grips_and_rising::hollow_never_takes(&who.body, kind) // creature batch 3: hollow
}

impl Game {
    /// The victim shrugs off a status of this kind (and may say so).
    pub(super) fn rules_shrug_status(&mut self, victim: usize, kind: StatusKind) -> bool {
        self.proof_against(victim, kind) // creature batch 2: poison-proof and bleed-proof bodies
            || self.b3t_shrugs_fear(victim, kind) // creature batch 3: fear-proof
            || self.hollow_shrugs(victim, kind) // creature batch 3: hollow
            || self.undead_shrugs(victim, kind) // creature batch 3, undead: bloodless raised dead
            || self.shrugs_blindness(victim, kind) // never blinded
    }

    /// A creature rule takes the enemy's turn. Leaves `mute` set for the
    /// crow's errand (the caller clears it when this returns false).
    pub(super) fn rules_ai_act(&mut self, idx: usize) -> bool {
        // Boss gimmicks: it readies a blow, goes to bathe or changes weapon.
        if self.boss_goes_its_way(idx) {
            return true;
        }
        // Under the trial: it fetches what the forge makes.
        if self.fetch_forged(idx) {
            return true;
        }
        // Creature batch 3, undead: raise dead.
        if self.undead_act(idx) {
            return true;
        }
        // Creature batch 2 (rulesb): hidden creatures wait, burrowers dig in,
        // zombies go for loose limbs.
        if self.act_by_nature(idx) {
            return true;
        }
        // Thieving crows (group D3) go for gear before anything else.
        // (Nothing it does out of the player's sight is logged.)
        self.mute = !self.sees(0, self.actors[idx].pos);
        self.thief_act(idx)
    }

    /// A hit that was rolled doesn't land after all.
    pub(super) fn rules_before_hit(&mut self, att: usize, def: usize, atk: &Attack) -> bool {
        // Creature batch 3, undead: a hit may pass through an incorporeal body.
        self.hit_passes_through(att, def, atk) || self.hit_phases_through(att, def, atk)
    }

    /// What the rules need to know before a strike at the actor at `def`.
    pub(super) fn rules_before_strike(&self, att: usize, def: usize, atk: &Attack) -> StrikeNotes {
        StrikeNotes { eye: self.eye_before(def, atk), conqueror: self.conqueror_before_strike(att, def, atk) }
    }

    /// After every strike, by actor ids. `dealt` is None for a miss.
    pub(super) fn rules_after_strike(
        &mut self,
        att_id: u32,
        def_id: u32,
        atk: &Attack,
        dealt: Option<i32>,
        notes: StrikeNotes,
    ) {
        self.brood_after_strike(att_id, def_id); // creature batch 2: burrow bonus spent, brood
        self.swell_after_strike(att_id, def_id); // creature batch 3 humanoids: swell
        self.eye_after(att_id, def_id, atk, notes.eye); // eye for an eye
        self.conqueror_after_strike(att_id, def_id, dealt, notes.conqueror);
    }

    /// After a strike that dealt damage, by actor ids.
    pub(super) fn rules_after_hit(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        // group A: knockback, heal on hit, one-shot parts.
        self.after_hit(att_id, def_id, atk);
        // creature batch 2 (rulesa): a grabbing part holds, a worm's head swallows.
        self.grab_after_hit(att_id, def_id, atk);
        // creature batch 3: a snatch carries off, a sticky hide holds on.
        self.snatch_after_hit(att_id, def_id, atk);
        self.pull_closer(att_id, def_id, atk);
    }

    /// After a natural shot; `hit` is the id of whoever it hit.
    pub(super) fn rules_after_shot(&mut self, att_id: u32, part: PartId, hit: Option<u32>) {
        self.b3t_after_shot(att_id, part, hit); // creature batch 3: tongue pull
        self.hex_after_shot(att_id, part, hit); // creature batch 3 humanoids: hex, swell
    }

    /// The end of a turn of the actor at `idx` (index 0 is always the player).
    pub(super) fn rules_tick(&mut self, idx: usize) {
        if idx != 0 {
            self.note_limbs(idx); // alien parts healed or knocked out since its last turn
        }
        self.tick_reactive(idx); // group B: stillness, cocoons
        self.tick_regrowing_heads(idx); // group D2: regrowing heads
        self.tick_natural_rules(idx); // creature batch 2: brood, bone knit, moult
        if idx == 0 {
            // Creature batch 3: rise again. The risers' clock runs on the
            // player's turns.
            self.tick_risers();
        }
        self.tick_swell(idx); // creature batch 3 humanoids: swell
        self.tick_mending(idx); // mending
        self.call_star(idx); // starfall
        self.tick_conqueror(idx); // last: it may kill
    }

    /// What the rules need to know about the body before `killer` takes `part` off.
    pub(super) fn rules_before_cut(&self, idx: usize, part: PartId, killer: &str) -> CutNotes {
        CutNotes {
            d2: self.d2_heads(idx),                  // group D2: regrowing heads
            b2: self.parts_about_to_fall(idx, part), // creature batch 2: bone knit, moult
            halos: self.halos_at_risk(idx, killer),
        }
    }

    /// After a cut the body survived.
    pub(super) fn rules_after_cut(&mut self, idx: usize, notes: CutNotes) {
        // group D2: regrowing heads
        self.d2_after_cut(idx, notes.d2);
        // Item generation: moulting armour. Not a creature rule, but it
        // reads the batch 2 notes and has always run between these two.
        self.worn_gear_after_cut(idx, &notes.b2);
        self.remember_lost_limbs(idx, notes.b2); // creature batch 2: bone knit, moult
        self.ogre_lost_heads(idx); // tier 3 batch: "The ogre looks confused."
        self.fall_without_halo(idx, &notes.halos);
        self.fury_grows(idx); // boss gimmicks
    }

    /// Whoever this cut would kill gets up instead (the cut is undone).
    pub(super) fn rules_player_rises(&mut self, idx: usize, part: PartId, how: Cut) -> bool {
        // group D3: an ash heart saves the player from this cut, or lets a
        // creature rise after it.
        if self.player_rises_from_ashes(idx, part, how) {
            return true;
        }
        // Creature batch 3: rise again keeps the player up, or lets a
        // creature get up later.
        self.player_rises_again(idx, part, how) || self.pulses_again(idx, part, how)
    }

    /// A creature has died and is about to be removed from `actors`.
    pub(super) fn rules_on_death(&mut self, idx: usize) {
        self.note_corpse(idx); // creature batch 3: a corpse for Raise dead
    }

    /// A new creature was just pushed onto `actors` at `idx`, with id `id`.
    pub(super) fn rules_on_add(&mut self, idx: usize, id: u32) {
        self.mimic_on_spawn(idx); // creature batch 2: mimics pass for gear
        self.tier3_on_add(id); // tier 3 batch: an ogre's maul, a rakshasa's disguise
        self.hand_out_weapon(id); // creature batch 3 humanoids: given weapons
    }
}
