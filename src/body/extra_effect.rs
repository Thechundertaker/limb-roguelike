//! What an extra does: every `ExtraEffect` and its text.

use super::*;

/// One effect of an extra while it is on a body. Each extra's effects live
/// on its own `PartDef` (`PartDef::extra`, a list), so an extra can have
/// several. Later extras get new kinds of effect by adding a variant here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExtraEffect {
    /// Adds this much to the body's evasion.
    Evasion(f32),
    /// Adds this much to the body's speed (after the size multiplier).
    Speed(f32),
    /// Adds this much to the accuracy of every attack the body makes.
    Accuracy(f32),
    /// Adds this much to the body's vision range.
    Vision(i32),
    /// Heals this many extra HP (on the most hurt part) every
    /// `REGEN_TURNS` turns.
    Regen(i32),
    /// Every hit on the part holding it loses this much more damage.
    Protection(i32),
    /// Adds this much to the body's inventory capacity.
    Carry(i32),
    /// Adds this much evasion against ranged attacks (thrown, fired, spat).
    RangedEvasion(f32),
    /// Adds this much evasion against size 1 attackers.
    SmallEvasion(f32),
    /// Adds this much to the chance (in percent) of torsos pulling hits
    /// onto themselves.
    Redirect(i32),
    /// Adds this much grip to every grasping appendage.
    Grip(i32),
    // group A: extras that attack and move (src/creatures/effects_a.rs,
    // src/game/strike_move.rs).
    /// Each hit of this part's own attack pushes the target this many
    /// tiles straight away from the attacker, if the tiles are free.
    Knockback(i32),
    /// +N damage on the first hit of a bump made right after the body moved
    /// 2+ tiles in a straight line (a charge).
    Charge(i32),
    /// A charge's first hit also knocks the target back 1 tile.
    ChargeKnockback,
    /// Move up to `.0` tiles in one action, once every `.1` turns.
    Leap(i32, i32),
    /// This part's attack strikes once: on its first hit the part tears off
    /// (destroyed, nothing drops).
    OneShot,
    /// Each hit of this part's own attack heals its owner this many HP.
    HealOnHit(i32),
    /// The part works as a hand: it holds weapons with its own `grip`.
    Hand,
    // group B: reactive extras. They trigger when the body is hit, hits,
    // kills, is hurt, or on a timer. Body-side helpers live in
    // src/creatures/effects_b.rs, the game rules in src/game/reactive.rs.
    /// A melee attacker that hits the body (not with a held weapon) takes
    /// this much damage on the attacking part, less that part's armour.
    /// Sharp thorns may sever it like a sharp hit.
    Thorns { damage: i32, sharp: bool },
    /// Heals this many HP (on the most hurt part) each time one of the
    /// body's sharp melee hits deals damage.
    Lifesteal(i32),
    /// Heals this many HP each time the body kills, or tears a part off a
    /// foe in melee (destroys or severs it).
    Feed(i32),
    /// Heals this many HP every so many of the body's own turns, on top of
    /// the usual regeneration.
    RegenEvery(i32, u32),
    /// While the body is below this percent of its total HP (100: hurt at
    /// all), the inner effect applies too.
    WhenHurt(i32, &'static ExtraEffect),
    /// While the body stood still on its last turn, the inner effect
    /// applies too (only `Armour` so far).
    WhenStill(&'static ExtraEffect),
    /// Every hit on the body loses this much damage.
    Armour(i32),
    /// Every hit on a structural part loses this much damage (the torso is
    /// armored).
    TorsoArmour(i32),
    /// Adds this fraction to the damage of every attack (0.2 is +20%),
    /// rounded per end of the damage range.
    Damage(f32),
    /// The first hit on the body each of its turns loses this much damage.
    FirstHitArmour(i32),
    /// Sharp hits on the part holding it lose this much damage.
    SharpProtection(i32),
    /// Once: a hit on the part holding it lands on this extra instead,
    /// which drops off intact and takes no damage.
    Decoy,
    /// The head holding it can't be aimed at on turns after its owner did
    /// not attack.
    RetractingNeck,
    /// Once, below this percent of total HP, the body spins a cocoon: this
    /// many turns unable to act, then it heals half its missing HP.
    Cocoon(i32, u32),
    // group C: statuses (src/status.rs, src/game/status_fx.rs).
    /// Hostile creatures within this many tiles have the status while
    /// near (a lion's mane). The inflict's turns don't matter.
    Aura(i32, Inflict),
    /// Whatever hits this body with a head attack (a bite) gets the status.
    OnBitten(Inflict),
    /// Whatever hits this body in melee gets the status.
    OnStruck(Inflict),
    /// This body's sharp head attacks (bites) put the status on what they hit.
    BiteInflict(Inflict),
    /// Percent chance a melee attack on this body is lost: the attacker
    /// hesitates.
    Hesitate(i32),
    /// Every `cooldown` turns, when a hostile creature is within `radius`
    /// tiles, every hostile creature that near gets the status (a shriek).
    Burst(i32, u32, Inflict),
    /// The first time this body is hit, hostile creatures next to it get
    /// the status (once per part).
    ScreamWhenHit(Inflict),
    // group D1: venom (src/creatures/effects_d1.rs, src/game/venom.rs).
    /// Each hit of this part's own attack (a stinger, a scorpion's tail)
    /// puts the status on what it hits.
    StrikeInflict(Inflict),
    // group D2 (roster batch 3): multi-headed bodies
    // (src/creatures/effects_d2.rs, src/game/regrowing_heads.rs).
    /// Each head the body loses while it lives grows back as `count` new
    /// heads of the same kind, `delay` of the body's turns later, on the
    /// structural part holding this extra (growing head slots as needed),
    /// up to `cap` heads in all (a hydra's stumps).
    RegrowHeads { delay: u32, count: u32, cap: u32 },
    // group D3 (roster batch 3): one-off special extras. Body-side helpers
    // in src/creatures/effects_d3.rs, game rules in src/game/one_off_extras.rs.
    /// Once per life: when the body is killed it rises again in a fresh
    /// body at half HP and the extra burns away. On the player: the blow
    /// that would take the last head is cancelled, the heart burns away and
    /// every part heals to at least half its HP.
    AshHeart,
    /// Holds water: any hit on the head it sits on spills it, and the
    /// extra (with all its effects) is lost.
    HeadBowl,
    /// A creature with it snatches gear lying in sight, carries one item
    /// and flees with it; it drops the item when it dies. Does nothing
    /// for the player.
    ThievingCrop,
    /// A guardian creature's seal (floors handoff, section 6): the stairs
    /// stay locked while any is left on the floor. Does nothing else.
    Seal,
    /// A boss's mind (`game::boss_floor`): while the part lives, its owner
    /// thinks with `BOSS_INTELLIGENCE` more. Nobody can get one.
    BossMind,
    // Extras pass (handoff/extras-pass-handoff.md): sections 3-5. Game
    // rules in src/game/extras_pass.rs, points in src/creatures/points.rs.
    /// A charge's first hit (the one that gets `Charge`'s bonus) also puts
    /// the status on the target (boar tusks, nightmare horn).
    ChargeInflict(Inflict),
    /// Downside: other creatures notice this body from this many more
    /// tiles (they still need line of sight). Works on the player too.
    Conspicuous(i32),
    /// Downside: every hit on this extra deals this much more damage to it.
    Fragile(i32),
    /// Downside (elemental damage handoff, section 3): the bane's trigger
    /// is the element that beats the body's strongest net element. While
    /// this extra is alive, the body's affinity for the trigger is N lower
    /// (more weakness), and contact with the trigger (a hit, thorns, or a
    /// status of it) stops this extra's effects for N turns, kept off while
    /// a status of the trigger lasts.
    ElementBane(u32),
    /// Downside: each time the body uses this extra (fires its natural
    /// ranged attack, leaps with it, rises from an ash heart) the body
    /// itself gets the status (with its chance).
    OnUse(Inflict),
    // Creature batch 2 (handoff/creature-batch2-handoff.md): the 11 new
    // rules. Body-side helpers in src/creatures/rules_b2.rs, game rules in
    // src/game/grab.rs (Grab, Swallow, Sweep, BoneCrusher) and
    // src/game/natural_rules.rs (the rest).
    /// A hit of this part's own attack holds the target in place: it can't
    /// step away until it breaks free (`GRAB_BREAK_CHANCE` a turn) or this
    /// part is cut off. The held target takes `damage` a turn (0: none).
    Grab { damage: i32 },
    /// Out of sight of anything hostile it digs in: hidden until something
    /// is next to it; its first strike out of the ground gets +2 accuracy.
    Burrow,
    /// This part's attack ignores this much armour.
    BoneCrusher(i32),
    /// This part's attack hits every adjacent tile (each target rolls).
    Sweep,
    /// Once, the first time it drops under `pct`% HP (of the torso if
    /// `torso`, else of the whole body), 3 `young` spawn next to it. The
    /// young come from the part, not from who carries it (consistency
    /// audit, finding 21). On the player the young are allies (player
    /// creature rules build, section 2).
    Brood { pct: i32, torso: bool, young: crate::game::Species },
    /// Its own cut parts (only heads if `heads_only`) crawl back and
    /// reattach after `turns` turns unless taken or mulched.
    BoneKnit { turns: u32, heads_only: bool },
    /// A grab for a size 1-`max_size` target that swallows it into the
    /// torso segment holding this extra: `damage` a turn, it can only
    /// attack that segment, freed when the segment is cut off.
    Swallow { damage: i32, max_size: i32 },
    /// Walks onto loose limbs (not heads) it sees and grafts them onto
    /// open slots.
    HungryStitches,
    /// Spawns looking like a gear item until something steps next to it.
    Mimicry,
    /// Every `.0` turns, one lost limb regrows (on the player: the
    /// player's lost natural limbs).
    Moult(u32),
    /// Immune to the poison status.
    PoisonProof,
    /// Immune to the bleed status.
    BleedProof,
    // Tier 3 batch (handoff/tier3-creatures-behaviours-handoff.md).
    /// The lich: stitches loose parts into stitched horrors.
    StitchingKit,
    /// The dullahan: picks up loose heads and grafts them onto open head
    /// slots.
    HeadTaker,
    /// The rakshasa: spawns disguised as the floor's weakest species.
    Shapeshifter,
    // Creature batch 3, arthropods (corroding bite): game rule in
    // src/game/corrosion.rs.
    /// Each of this body's bites (head attacks) that lands strips this much
    /// protection from the part it hits, down to 0, for good
    /// (`Part::corroded`).
    Corrode(i32),
    // Creature batch 3, mundane animals (src/game/tongue_pull.rs).
    /// Tongue pull: the part's natural ranged hit drags the target along
    /// the line to the tile next to the user, if free. The value is the
    /// tongue's reach in tiles (its shot's range).
    TonguePull(i32),
    /// Never Frightened: shrugs off fright and ignores fear auras.
    FearProof,
    // Creature batch 3, shared rules (src/game/grips_and_rising.rs). Declared here
    // first so every category can put them on its parts.
    /// Sticky hide: a limb that strikes this body gets stuck to it, like a
    /// grab in reverse; the value is the percent chance a turn to pull free.
    StickyHide(i32),
    /// Snatch: the part's grab lifts a target of this size or smaller,
    /// carries it up to 3 tiles and drops it for fall damage.
    Snatch(i32),
    /// Telekinesis: flings a loose item or severed part lying within this
    /// many tiles at the target, for that item's damage.
    Telekinesis(i32),
    /// Rise again: this many times per creature, gets up 5 turns after dying at half
    /// health, unless the killing blow carried an element the body is weak
    /// to (damage multiplier above 1).
    RiseAgain(i32),
    /// Element-fed: hits of the body's own element heal it by the damage,
    /// while its net affinity for that element is above 0.
    ElementFed,
    /// Hollow: no head needed; cannot be head-shot, Blinded, Frightened or
    /// put to Sleep.
    Hollow,
    // Creature batch 3, humanoids (src/game/hex_and_swell.rs).
    /// Hex: the part's natural ranged hit puts one random status on the
    /// target (Slow, Weakened, AccuracyDown, Frightened or Rotting) and the
    /// log names it. The value is the hex's range in tiles.
    Hex(i32),
    /// Swell: the first time the torso drops below half its HP the body
    /// grows a size for the rest of the fight: the torso heals 2 and every
    /// attack deals 1 more.
    Swell,
    // Creature batch 3, elementals, constructs and oddities
    // (src/game/splitting.rs).
    /// Split: a sharp hit that lands while the body is above half health
    /// splits it into two copies that share its remaining health equally.
    /// Never below half health.
    Split,
    /// Weak spot: this small part can be aimed at, and destroying or
    /// severing it kills the body outright (the talos's heel vein).
    WeakSpot,
    // ---- Creature batch 3, undead (game rules in src/game/undead_rules.rs) ----
    /// Incorporeal: a hit that would land passes through half the time,
    /// unless it carries an element the body does not resist (damage
    /// multiplier 1 or more: those always land). It can't be grabbed or
    /// swallowed.
    Incorporeal,
    /// Raise dead: every `RAISE_TURNS` own turns, one corpse within
    /// `RAISE_RANGE` tiles stands up as a hostile zombie of its own
    /// species at half health, bloodless and slow.
    RaiseDead,
    /// Limb thief: a part its strike cuts off is grafted onto its own open
    /// slot at once instead of falling; killing it gives the part back.
    LimbThief,
    // ---- end creature batch 3, undead ----
    /// The body can cross deep water, and shallow water doesn't slow it.
    /// One working part is enough (`Body::moves`).
    Swims,
    /// The body can cross chasms and water while it is no bigger than this
    /// size class. One working part is enough (`Body::moves`).
    Flies(i32),
    // The celestials' rules.
    /// Halo: when this part is cut off or destroyed and its owner lives, the
    /// owner falls (src/game/halo.rs).
    Halo,
    /// Choir: this body hits harder for each other singer among its friends
    /// nearby (src/game/choir_and_mending.rs).
    Choir,
    /// Mending: every few turns the most hurt friend nearby, or the body
    /// itself, heals (src/game/choir_and_mending.rs).
    Mending,
    /// Starfall: marks a tile where a star lands two turns later
    /// (src/game/starfall.rs).
    Starfall,
    /// Eye for an eye: a melee blow that takes a part off this body hurts
    /// the part that struck (src/game/eye_for_an_eye.rs).
    EyeForAnEye,
    // The rules only alien parts have (creatures/aliens/alien_parts.rs).
    /// What stands within this many tiles is seen through walls
    /// (src/game/strange_senses.rs).
    SeesThroughWalls(i32),
    /// Every creature on the floor is known to it (src/game/strange_senses.rs).
    SensesAll,
    /// Never Blinded (src/game/strange_senses.rs).
    BlindProof,
    /// Nobody more than this many tiles off sees the body
    /// (src/game/strange_senses.rs).
    HardToSee(i32),
    /// A hit on the body for `damage` or more shakes a `young` loose, once
    /// every `every` of its turns (src/game/strange_flesh.rs).
    HatchWhenStruck { damage: i32, every: u32, young: crate::game::Species },
    /// No hit severs what hangs from this part (src/game/alien_parts.rs).
    HoldsFast,
    /// Once a floor, a blow that would kill leaves the part it struck at 1 HP
    /// (src/game/strange_flesh.rs).
    SecondPulse,
    /// This part, and whatever grows on its end, strikes from 2 tiles off
    /// (src/game/item_hits.rs, with the reach weapons).
    LongReach,
    /// This part, or whatever grows on its end, strikes any foe that steps
    /// away from its owner (src/game/strange_strikes.rs).
    StrikesLeavers,
    /// This part's hits hand one of its owner's harmful statuses to the
    /// target (src/game/strange_strikes.rs).
    PassStatus,
    /// Sharp hits by this part sever this much more often (1.0: twice as
    /// often; src/game/strange_strikes.rs).
    SeverBonus(f32),
    /// Steps through a wall one tile thick, once every so many turns
    /// (src/game/wall_step.rs).
    WallStep(u32),
    /// The body walks over water and chasms, whatever its size
    /// (`Body::moves`).
    Strides,
    /// This hand holds two things at once (src/body/gear_use.rs).
    HoldsTwo,
    // The rules of alien parts' affixes (src/game/affix_rules.rs).
    /// Every hit on this very part loses this much damage
    /// (`Body::raw_protection`).
    OwnProtection(i32),
    /// Percent chance that this part's melee attack strikes a second time.
    StrikesTwice(i32),
    /// Percent chance that a hit on the body passes through it.
    PassesThrough(i32),
    /// Hits by this part, or by what grows on its end, pull the target a
    /// tile closer.
    PullsCloser,
    /// The player's kills leave this many percent more mulch.
    MulchFromKills(i32),
    /// The player swaps a part for a loose one in one turn.
    QuickSwaps,
    /// The rule of a conqueror's special part, for its owner while the part
    /// works and against it once broken (src/game/conqueror_rules.rs).
    Conqueror(ConquerorRule),
    /// Adds this much to the body's intelligence, on any part. Never scaled
    /// by an alien part's share: the tier would then follow from itself.
    Intelligence(i32),
}

impl ExtraEffect {
    /// Short description for the UI ("+2 evasion").
    pub fn describe(self) -> String {
        let num = |x: f32| if x.fract() == 0.0 { format!("{x:+.0}") } else { format!("{x:+}") };
        match self {
            ExtraEffect::Evasion(x) => format!("{} evasion", num(x)),
            ExtraEffect::Speed(x) => format!("{} speed", num(x)),
            ExtraEffect::Accuracy(x) => format!("{} accuracy", num(x)),
            ExtraEffect::Vision(x) => format!("{x:+} vision"),
            ExtraEffect::Regen(x) => format!("{x:+} HP regeneration"),
            ExtraEffect::Protection(x) => format!("{x:+} protection on the part it grows on"),
            ExtraEffect::Carry(x) => format!("{x:+} carry capacity"),
            ExtraEffect::RangedEvasion(x) => format!("{} evasion vs ranged attacks", num(x)),
            ExtraEffect::SmallEvasion(x) => format!("{} evasion vs size 1 attackers", num(x)),
            ExtraEffect::Redirect(x) => format!("{x:+}% torso redirect"),
            ExtraEffect::Grip(x) => format!("{x:+} grip on every hand"),
            ExtraEffect::Knockback(x) => format!("its hits knock the target back {x} tile{}", if x == 1 { "" } else { "s" }),
            ExtraEffect::Charge(x) => format!("+{x} damage on a bump after 2+ straight steps"),
            ExtraEffect::ChargeKnockback => "a charging bump knocks the target back".to_string(),
            ExtraEffect::Leap(r, t) => format!("leap up to {r} tiles every {t} turns (J)"),
            ExtraEffect::OneShot => "strikes once, then tears off".to_string(),
            ExtraEffect::HealOnHit(x) => format!("each hit heals its owner {x} HP"),
            ExtraEffect::Hand => "holds gear like a hand".to_string(),
            // group B
            ExtraEffect::Thorns { damage, sharp } => {
                format!("melee attackers take {damage}{} damage", if sharp { " sharp" } else { "" })
            }
            ExtraEffect::Lifesteal(x) => format!("heals {x} HP per sharp hit it deals"),
            ExtraEffect::Feed(x) => format!("heals {x} HP per kill or part torn off"),
            ExtraEffect::RegenEvery(x, 1) => format!("heals {x} HP every turn"),
            ExtraEffect::RegenEvery(x, k) => format!("heals {x} HP every {k} turns"),
            ExtraEffect::WhenHurt(100, e) => format!("when hurt: {}", e.describe()),
            ExtraEffect::WhenHurt(pct, e) => format!("below {pct}% HP: {}", e.describe()),
            ExtraEffect::WhenStill(e) => format!("after standing still: {}", e.describe()),
            // Extras pass: negative armour (a wraith shroud) reads as more damage.
            ExtraEffect::Armour(x) if x < 0 => format!("{x:+} armour (every hit deals {} more)", -x),
            ExtraEffect::Armour(x) => format!("{x:+} armour (every hit deals {x} less)"),
            ExtraEffect::TorsoArmour(x) => format!("armored torso (hits on it deal {x} less)"),
            ExtraEffect::Damage(x) => format!("{:+.0}% damage", x * 100.0),
            ExtraEffect::FirstHitArmour(x) => format!("the first hit each turn deals {x} less"),
            ExtraEffect::SharpProtection(x) => format!("sharp hits on the part it grows on deal {x} less"),
            ExtraEffect::Decoy => "once, takes a hit meant for the part it grows on and drops off".to_string(),
            ExtraEffect::RetractingNeck => "its head can't be aimed at unless it attacked last turn".to_string(),
            ExtraEffect::Cocoon(pct, turns) => {
                format!("once, below {pct}% HP: a cocoon, {turns} turns helpless, then heals half its missing HP")
            }
            ExtraEffect::Aura(r, i) => format!("enemies within {r} tile{}: {}", if r == 1 { "" } else { "s" }, i.aura_effect()),
            ExtraEffect::OnBitten(i) => format!("whatever bites it: {}", i.describe()),
            ExtraEffect::OnStruck(i) => format!("melee attackers: {}", i.describe()),
            ExtraEffect::BiteInflict(i) => format!("sharp bites: {}", i.describe()),
            ExtraEffect::Hesitate(x) => format!("{x}% chance a melee attacker hesitates and loses its attack"),
            ExtraEffect::Burst(r, cd, i) => format!("every {cd} turns, enemies within {r} tiles: {}", i.describe()),
            ExtraEffect::ScreamWhenHit(i) => format!("when first hit, adjacent enemies: {}", i.describe()),
            // group D1
            ExtraEffect::StrikeInflict(i) => format!("its hits: {}", i.describe()),
            // group D2
            ExtraEffect::RegrowHeads { delay, count, cap } => {
                format!("each lost head grows back as {count}, {delay} turns later (up to {cap} heads)")
            }
            // group D3
            ExtraEffect::AshHeart => {
                "once, when killed: rises again at half HP and the heart burns away (on you: the killing blow is cancelled and every part heals to half)"
                    .to_string()
            }
            ExtraEffect::Seal => "Seals the stairs".to_string(),
            ExtraEffect::BossMind => format!("+{BOSS_INTELLIGENCE:.0} intelligence, and it rots once it comes off"),
            ExtraEffect::HeadBowl => "a hit on its head spills the water and loses the bowl".to_string(),
            ExtraEffect::ThievingCrop => "snatches gear off the floor and flees with it (on you: one more inventory slot)".to_string(),
            ExtraEffect::ChargeInflict(i) => format!("a charge's first hit: {}", i.describe()),
            ExtraEffect::Conspicuous(x) => format!("downside: seen from {x} more tiles away"),
            ExtraEffect::Fragile(x) => format!("downside: hits on it deal {x} more damage"),
            ExtraEffect::ElementBane(x) => {
                format!("downside: -{x} affinity for the element that beats your strongest one; that element shuts it down for {x} turns")
            }
            ExtraEffect::OnUse(i) => format!("downside: each use, you: {}", i.describe()),
            ExtraEffect::Grab { damage: 0 } => "its hits grab: the target can't step away until it breaks free".to_string(),
            ExtraEffect::Grab { damage } => format!("its hits grab: the target can't step away until it breaks free, and takes {damage} a turn"),
            ExtraEffect::Burrow => "digs in out of sight; hidden until something is next to it, +2 accuracy on its first strike".to_string(),
            ExtraEffect::BoneCrusher(x) => format!("its hits ignore {x} armour"),
            ExtraEffect::Sweep => "its attack hits every adjacent tile".to_string(),
            ExtraEffect::Brood { pct, torso, young } => {
                let (young, torso) = (young.name(), if torso { "torso " } else { "" });
                format!("once, below {pct}% {torso}HP: 3 {young}s scatter from it (on you: 3 {young} allies, free once a floor, then {} mulch)", crate::game::BROOD_MULCH)
            }
            ExtraEffect::BoneKnit { turns, heads_only } => format!("its cut {} crawl back and reattach after {turns} turns", if heads_only { "heads" } else { "parts" }),
            ExtraEffect::Swallow { damage, max_size } => format!("a bite swallows a smaller creature of size 1-{max_size} whole, one at a time: {damage} damage a turn until cut free"),
            ExtraEffect::HungryStitches => "grafts loose limbs it walks over onto itself (on you: limbs, appendages and extras you step on graft free)".to_string(),
            ExtraEffect::Mimicry => "lies on the floor looking like gear until something comes near (on you: pass for gear while you stay still)".to_string(),
            ExtraEffect::Moult(t) => format!("regrows a lost limb every {t} turns"),
            ExtraEffect::Corrode(x) => format!("corroding bite (each bite strips {x} armour from the part it hits)"),
            ExtraEffect::PoisonProof => "immune to poison".to_string(),
            ExtraEffect::BleedProof => "immune to bleeding".to_string(),
            ExtraEffect::StitchingKit => "stitches loose parts into stitched horrors (on you: stitch a horror ally from loose parts, 1 alive)".to_string(),
            ExtraEffect::HeadTaker => "grafts loose heads onto its neck (on you: a loose head you step on grafts free onto this torso)".to_string(),
            ExtraEffect::Shapeshifter => "disguised as a weaker creature until it is next to you (on you: pass for the floor's weakest creature, up to 30 turns)".to_string(),
            ExtraEffect::TonguePull(r) => format!("tongue pull: its shot, up to {r} tiles, drags the target to the tile next to it"),
            ExtraEffect::FearProof => "never frightened".to_string(),
            ExtraEffect::StickyHide(c) => format!("sticky hide: a limb that strikes it gets stuck ({c}% a turn to pull free)"),
            ExtraEffect::Snatch(s) => format!("snatch: carries a size 1-{s} target up to 3 tiles and drops it"),
            ExtraEffect::Telekinesis(r) => format!("telekinesis: flings loose items within {r} tiles"),
            ExtraEffect::RiseAgain(n) => format!("rises again {n} time{}, 5 turns after death, unless killed by an element it is weak to", if n == 1 { "" } else { "s" }),
            ExtraEffect::ElementFed => "element-fed: hits of its own element heal it".to_string(),
            ExtraEffect::Hollow => "hollow: needs no head; no head shots, never blinded, frightened or asleep".to_string(),
            ExtraEffect::Hex(r) => format!("hex: its shot, up to {r} tiles, puts a random curse on the target"),
            ExtraEffect::Swell => "swell: once, below half torso HP, grows a size, heals 2 and hits 1 harder".to_string(),
            ExtraEffect::Split => "split: a sharp hit above half health splits it into two, sharing its health".to_string(),
            ExtraEffect::WeakSpot => "weak spot: destroying this part kills its owner outright".to_string(),
            // Creature batch 3, undead.
            ExtraEffect::Incorporeal => "incorporeal: plain hits pass through half the time; elemental hits it doesn't resist always land; can't be grabbed".to_string(),
            ExtraEffect::RaiseDead => "raise dead: every 10 turns a corpse within 3 tiles rises as a slow, bloodless zombie on its side".to_string(),
            ExtraEffect::Swims => "swims".to_string(),
            ExtraEffect::Flies(n) => format!("flies up to size {n}"),
            ExtraEffect::Halo => "halo: losing it makes its owner fall (+20% damage for the rest of its life)".to_string(),
            ExtraEffect::Choir => "choir: +1 damage a hit for each other singing friend within 3 tiles, at most +2".to_string(),
            ExtraEffect::Mending => "mending: every 4 turns, the most hurt friend within 3 tiles (or itself) heals 3 HP".to_string(),
            ExtraEffect::Starfall => "starfall: every 8 turns, marks a tile where a star lands 2 turns later (4-8 damage, half next to it)".to_string(),
            ExtraEffect::EyeForAnEye => "eye for an eye: a melee blow that takes a part off its body costs the striking part 3 HP (never the last)".to_string(),
            ExtraEffect::SeesThroughWalls(n) => format!("sees through walls within {n} tiles"),
            ExtraEffect::SensesAll => "senses every creature on the floor".to_string(),
            ExtraEffect::BlindProof => "never blinded".to_string(),
            ExtraEffect::HardToSee(n) => format!("can't be seen from more than {n} tiles away"),
            ExtraEffect::HatchWhenStruck { damage, every, young } => {
                format!("a hit for {damage} or more shakes a {} loose from it, at most every {every} turns", young.name())
            }
            ExtraEffect::HoldsFast => "nothing attached to it can be cut off".to_string(),
            ExtraEffect::SecondPulse => "once a floor, a killing blow leaves you at 1 HP".to_string(),
            ExtraEffect::LongReach => "strikes from 2 tiles away".to_string(),
            ExtraEffect::StrikesLeavers => "strikes anything that steps away from it".to_string(),
            ExtraEffect::PassStatus => "its hits pass one of your harmful statuses to the target".to_string(),
            ExtraEffect::SeverBonus(x) => format!("{:+.0}% sever chance on its sharp hits", x * 100.0),
            ExtraEffect::WallStep(t) => format!("wall step: steps through a wall one tile thick, every {t} turns"),
            ExtraEffect::Strides => "walks over water and chasms".to_string(),
            ExtraEffect::HoldsTwo => "holds two things at once".to_string(),
            ExtraEffect::OwnProtection(x) => format!("hits on this part deal {x} less"),
            ExtraEffect::StrikesTwice(x) => format!("{x}% chance to strike twice"),
            ExtraEffect::PassesThrough(x) => format!("{x}% of hits pass through the body"),
            ExtraEffect::Conqueror(rule) => rule.describe().to_string(),
            ExtraEffect::PullsCloser => "its hits pull the target a tile closer".to_string(),
            ExtraEffect::MulchFromKills(x) => format!("{x:+}% mulch from kills"),
            ExtraEffect::QuickSwaps => "swapping or detaching a part takes one turn".to_string(),
            ExtraEffect::Intelligence(x) => format!("{x:+} intelligence"),
            ExtraEffect::LimbThief => "limb thief: a part its strike cuts off is stitched onto it at once".to_string(),
        }
    }

    /// Every effect in a list, joined for the UI ("+15 speed, +1 evasion"),
    /// or "no effect".
    pub fn describe_all(effects: &[ExtraEffect]) -> String {
        if effects.is_empty() {
            return "no effect".to_string();
        }
        effects.iter().map(|e| e.describe()).collect::<Vec<_>>().join(", ")
    }
}
