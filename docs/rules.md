# Rules

How the game works, in full: every rule a player can meet and the numbers
Chig decided. Numbers marked "guess" here are marked `GUESS` in the code,
and `scripts/list-guesses.sh [path]` lists them.

Keys are in [CONTROLS.md](../CONTROLS.md), creatures and their parts in
[creatures.md](creatures.md), and where the code for each rule lives in
[code-layout.md](code-layout.md).

## Bodies, combat and mulch

### Bodies are made of parts

A body is a tree of parts. Each part has its own HP and a number of slots.
Every slot has one of the five category types below and only takes a part
of that category (the body screen shows "empty limb slot" and so on).
Starting slots match the body: a human torso has a head slot and four limb
slots; an animal's head, which holds its torso, has a structural slot (cat,
small dog and ape heads also have an extra slot, holding whiskers, ears or
a brow ridge, and a hound's head two, holding its nose and tongue); a rat's
torso also has an extra slot (holding its tail); a crab's carapace has a
head slot, ten limb slots and
an extra slot (holding its barnacles), a beetle's shell a head slot, six
limb slots and an extra slot (holding its wings). A limb that naturally ends in an
appendage comes with one built-in appendage slot (human and ape arms and
legs, hound, cat and small dog legs, crab arms); limbs with no natural end
piece (rat, beetle and crab legs) come with none. You pick the type of a
slot you buy with mulch (head, structural, limb or appendage, never extra).
The slot a part grows at 50% acceptance is always an extra slot. The body screen, the
sidebar and the death screen list the body starting from the head, then
everything attached outward from there (for a human: head, torso, then the
arms and legs on the torso). There are five categories:

- **Heads** give accuracy and vision (the best head counts). Some heads also
  have an attack, such as a headbutt or a bite.
- **Structural** parts (torsos, a crab's carapace) hold most of the slots.
  The biggest one sets the body's size. With no structural part, the biggest
  part of any kind does.
- **Limbs** are arms or legs, and each keeps its name wherever it goes (a
  human arm, a human leg, an ape arm, an ape leg, and so on). Any limb can sit
  in either an **upper** or a **lower** slot, and you can flip it between the
  two for free. The slot sets what the limb does:
  - An *upper* limb adds accuracy to the attack of the appendage on it. A
    grasping appendage on an upper limb also lets you carry things.
  - A *lower* limb adds damage to the attack of the appendage on it, and adds
    speed and evasion to the whole body.

  A limb works best in its natural slot. An arm working as a leg gives less
  speed and evasion than a real leg (a human arm gives 15 speed and 1 evasion
  against a human leg's 25 and 2; an ape arm 15 and 1.5 against an ape leg's
  22 and 2). A leg working as an arm gives less accuracy (a human leg +1
  against a human arm's +2).
- **Appendages** (hands, feet, paws, claws) provide most attacks and give the
  limb they sit on a bonus, for example a human foot makes its leg 20% better
  (more damage, speed and evasion).
- **Extras** never attack. Every animal has at least one, humans none.
  Each has its own passive effect while it is on the body (all GUESS):
  cat whiskers +2 evasion, beetle wings +10 speed, rat tail +1 accuracy
  on every attack, small dog ears +2 vision, hound nose +1 accuracy and
  +2 vision, hound tongue +1 HP regeneration
  (healed on the most hurt part every 6 turns; enemies only regenerate
  through extras), crab barnacles and the ape brow ridge +1 protection on
  the part they grow on. Any extra fits any extra slot (whiskers on a beetle shell, wings on
  a cat head). Extra slots only come from some parts' own slots and from
  acceptance; mulch never buys one, and extras can't grow slots themselves.

Stats are worked out from the parts:

- **Size class** = round(0.7 x T + 0.3 x (O + 1)), 1 to 5, where T is the
  biggest torso's size (the biggest part's with no torso) and O the mean
  size of the heads and limbs, appendages at half weight (extras don't
  count). Limbs usually run one size under their torso, hence the +1. A
  human is 3; a human with a size-1 torso grafted on is 2. Hit chance,
  speed, grab, swallow and capital letters all read it (Chig, 2026-12-19).
- **Speed** = (50 + the lower limbs' speeds, best first, at x1, x1, x0.6,
  x0.36, ... (each extra limb counts 60% of the one before)) x
  (1 - 0.1 x (size class - 3)). A limb's speed is multiplied by the best
  lower bonus among the appendages on it (a human foot +20%) and by its own
  acceptance bonus. With no lower limbs it is 50 (crawling). A human is 110
  (50 + 2 x 25 x 1.2), a human torso on four bare legs 124
  (50 + 25 + 25 + 15 + 9), and a size-5 torso on four bare human legs
  112 (size class 4: 124 x 0.9). Size 1 is x1.2. Speed from extras (wings +10) is added after
  the size multiplier. Every action, attacks included, costs energy,
  so speed also sets how often you attack.
- **Evasion** = 1 + for each lower limb, its evasion x (1 + the same bonus),
  plus any flat evasion modifiers (hound paws give +0.5 each, whiskers +2).
- **Attack accuracy** = best head accuracy, plus the limb's upper accuracy x
  (1 + the appendage's upper bonus) if the attack sits on an upper limb,
  plus accuracy from extras (a rat tail +1).
- **Attack damage** = the attack's damage range, plus the limb's lower damage
  x (1 + the appendage's lower bonus), rounded, if it sits on a lower limb.

### Combat

- **Hit chance** uses the approved formula
  `min(100, max(5, 60 + 5(Acc - Eva) + 8(Sdef - Satt)))%`. `Acc` is the
  attack's accuracy, `Eva` is the defender's evasion plus 1 for every 10
  points of speed the defender has over the attacker (minus 1 per 10 if
  slower), `Sdef` is the defender's size and `Satt` is the attack's size (a
  fist is 2). Small, quick creatures are hard to hit, and big attacks struggle
  against small targets.
- **Bump attacks** use every upper limb plus half the lower limbs, rounded
  down (three legs send one), plus each head's best attack (a bite or a
  headbutt; a three-headed cerberus bites three times, and so do you with
  grafted extra heads). A human punches with both arms, kicks with one leg and
  headbutts; a hound bites and scratches with two paws. Each attack rolls
  its own hit against a random part, weighted by part size. Each limb uses
  the best attack on it (the hand, foot or paw on it), and the lower limbs
  with the best attacks are the ones that join. Limbs with nothing to
  attack with sit it out. If nothing joins at all, the bump is the body's
  single best attack. Enemies bump you by the same rule. The sidebar shows the best of the bump's attacks
  and how many more come with it.
- **Aimed attacks** let you choose the attack and the target part. Aiming
  uses the part's size instead of the whole body's, so a small head is harder
  to hit than a torso.
- **Torso redirect.** When a hit lands, aimed or not, the defender's
  structural part may throw itself in the way and take it instead. The
  chance belongs to the torso (rat and cat torso 10%, small dog and hound
  torso 15%, human and ape torso 20%, giant beetle shell 30%, crab carapace
  35%), so a called shot at a crab's claw still often hits the carapace.
  A hit on a head is redirected onto that head's own torso (the one it
  hangs from, or the one it holds) at double the torso's chance, at most
  95%: a giant beetle's shell takes 60% of the hits on its head, a human
  torso 40%. A head with no torso next to it uses the normal rule.
- **Armored** parts take 1 less damage per hit.
- **Damage types.** Every attack is blunt or sharp (shown in the attack menu
  and the body screen). The type comes from the attacking appendage itself:
  a fist punches blunt, a claw cuts sharp. (There are no held weapons yet;
  when there are, a weapon held in the appendage will set the type.)
  - *Blunt* hits also deal 10% of the damage, rounded up (so at least 1), to
    the part the target hangs from: a punch to the hand bruises the arm too.
    A torso that hangs from a head (every animal's torso) takes the extra
    itself instead of passing it to the head, so blunt hits on the body
    don't wear the head down. A head that hangs from nothing (every
    animal's head, or a torsoless start) has nowhere to pass it, so it
    takes the extra itself too. Any other root part (your torso) spills
    nowhere. The
    spillover can destroy the part it lands on like any other damage.
  - *Sharp* hits may cut a hurt part clean off before doing damage. The
    chance is 10% of the part's missing HP percent before the hit, so a
    part at 40% HP (60% missing) is severed 6% of the time. A severed part
    takes no damage and nothing carries over. The attack menu shows the
    sever chance for each part, or the spillover for blunt attacks.
- **Destroyed parts.** A part at 0 HP is destroyed: it leaves no loose part
  and no mulch. Everything beyond it falls off (destroy an arm and its hand
  falls), and each part that falls has a 70% chance to rot into mulch on
  the spot; the rest drop intact. The log says how many rotted and how
  many dropped. If a blunt hit takes a part and its holder to 0 at once,
  both are destroyed. If a body splits in two, the piece with the most
  heads stays alive.
- **Your own limbs hold on longer.** (Chig, 2026-12-21.) Your limbs and
  appendages (arms, legs, tails, hands, feet, claws) are destroyed only at
  -2x their max HP. Your heads, torsos and extras still go at 0, and so does
  every part of every other creature, your allies included.
  - Under 1 HP a limb is **disabled**, and so is what grows on it (the hand
    on a disabled arm), though that keeps its own HP. A disabled part gives
    no stats, attacks or effects and gains no acceptance. It keeps what it
    holds, which can't be used until it works again, and its share of your
    pack; what it wears still covers the part itself.
  - Bumps, called shots and crushing grips pass disabled parts by and land
    on the rest of you. Shots, burning, falls, blunt spillover,
    poison that can kill the part and the like still wear it further down,
    and a sharp shot can still sever it.
  - It works again at 1 HP. Healing counts from where it is, so a limb at
    -max HP costs twice as much mulch to heal as one at 0.
  - Cut off, it keeps its HP: graft it back and it is still disabled. (A
    creature that grafts one gets it at 1 HP.)
- **Severing.** Only a successful sharp sever roll cuts the hit part off
  intact; it drops with the HP it had, along with everything beyond it,
  and none of it rots. The log names the sever roll when it triggers
  ("the sever roll hits (... 6.0% to sever): sliced clean off!").
- **Death** comes when your last head is lost. Losing your torso is not
  fatal: you are left as a crawling head. Enemies die the same way. Each part
  still attached when an enemy dies has a 70% chance to rot into mulch; the
  rest drop intact. A destroyed head leaves nothing; a head cut off by a
  sharp sever drops intact (the rest of the body rolls as usual). Parts
  severed before the kill always drop intact.
- **Score.** A kill scores the point value of the body the enemy spawned
  with. Parts are worth points in 0.5 steps, so scores can read 12.5.
- Your most hurt part heals 1 HP every 6 turns.

### Mulch and acceptance

- **Mulch** is what a kill's rotting parts leave behind: one pile (`*`, in
  brown) on the tile where the enemy died, worth the sum of the mulched
  parts' mulch values. Walk onto it to gather it ("You gather N mulch.").
  Your mulch is shown in the sidebar next to your score.
- **Spending mulch**, from the body screen (Tab), on the selected part:
  - `H` heals it to full HP. It costs the part's heal cost in mulch and
    takes 1 turn.
  - `N` opens the slot menu: one row per slot type (head, structural, limb,
    appendage) with its own price. Pick one with 1-4, the arrows and
    Enter, or a click; Esc or N closes it. Rows you can't afford are
    dimmed. Buying takes 1 turn and grows exactly that type. The hint line
    shows the cheapest ("N slot: from 100"). Appendages and extras can't
    grow slots, and extra slots can't be bought.
  - `Shift+H` heals every damaged part at once for the sum of their heal
    costs (shown beside the headings when anything is hurt). 1 turn.
  - `N` on an empty slot grows a random basic part that fits it, at
    once: there is no menu and no choice. The price is fixed before the
    roll (1.5 x the average mulch value of the basic parts that fit, 23
    now) and shows on the hint line, red when you can't afford it. The
    log names what grew. 1 turn.
  - `P` upgrades the selected part into a random one of its upgrade
    options (the parts of the same sort at the next mulch value up), at
    once ("evolve"). The part must be at least 10% accepted
    (`EVOLVE_MIN_ACCEPTANCE`; extras, which gain no acceptance, are let
    off). The price shows on the hint line, already discounted
    for the part's acceptance, which resets to 0%. The log names what it
    became. Evolving is grafting the new kind loose into the same place:
    the part keeps every layout slot and its acceptance slot, with what
    they hold, and swaps its own slots for the new kind's own slots. A
    part in an own slot the new kind lacks moves to a free slot of its
    type if there is one, otherwise it falls off into your pack ("Your X
    falls off."). 1 turn.
- **Mulching spare parts.** In the body screen, `Shift` + a loose part's
  letter (or right-clicking it) turns a carried part, or one on your tile,
  into mulch. It always gives the part's full effectiveness (a human part
  gives 30), whatever its HP, and takes 1 turn. The list shows what each
  spare would give.
- **Acceptance.** Each part has an acceptance meter, shown as a percentage
  in the body screen. Every time a part deals damage (the part making the
  attack) or takes damage (including blunt spillover), it moves towards
  100%. A part that reaches 50% grows a free extra slot, once per part
  (Chig 2026-12-15); an appendage instead works 10% better at 100%.
  Extras never attack and gain no acceptance. The body screen also shows the selected part's
  efficiency bonus from acceptance and its distance from a head. When an
  appendage gains acceptance, half goes to the part it is attached to until
  that part is at 100%; then the appendage gets it all.
- **Own slots and layout slots** (Chig 2026-12-15). A part's **own** slots
  travel with it: a torso's or head's natural extra slot, if it has one (a
  cat head's whiskers slot, a beetle shell's wings slot), and a limb's
  natural appendage slot. Every other slot on your body is **layout**: the
  slots you started with and every slot you bought, which belong to their
  place in the body, not to the part. A part that leaves your body keeps
  only its own slots and drops back to 0% acceptance, losing its
  acceptance slot. One rule for grafting, swapping and evolving: a part
  arriving in a place gets that place's layout plus its own slots. The
  body screen labels slots "(layout)", "(bought)" or "(accepted)"; own
  slots have no label.
- **Regrown-head slots are not permanent** (Chig 2026-12-15). With grafted
  regrowth stumps, a regrown head fills a free head slot on the torso if
  there is one; otherwise the torso grows a head slot for it, labelled
  "(regrown)". That slot belongs to the regrown head, not to your layout:
  it goes when the head comes off for any reason (cut off, destroyed,
  swapped out), is never remembered, is not a bought slot and does not
  change slot prices. Evolving the head keeps it. Swapping another part in
  for such a head takes the slot away too: the new part goes into another
  free head slot on that torso, or, with none, is not grafted and comes
  back loose with the old head (the swap screen says so). A regrown head
  in a starting or bought head slot leaves that slot in place.
- **Remembered slots.** Your body remembers its layout slots, with their
  types, by their place in the body tree. Lose the part and the slots are
  not lost: whatever you attach in that place next gets them back, and the
  same goes for everything that hung below it. Bought slots coming back
  still count towards that part's slot price. Own, acceptance and
  regrown-head slots are not remembered. Enemies don't remember slots; their bodies keep their
  full natural templates until a part comes loose.
- **Part stats.** Click a part in the body screen (body row or loose part)
  to see its full stats: size (1 to 5), max HP, damage and the rest of its
  numbers after every effectiveness bonus (acceptance, appendages on a
  limb, the upper/lower bonus), with the part's own base value in brackets
  when bonuses change it, e.g. "Damage 2-4 (1-3)". A second click on a
  loose part (or its letter) grafts it into an empty slot at once.
- **Swap comparison.** Swapping out a part you have for a loose one first
  shows both side by side: the current part's stats and the incoming
  part's stats as they would be on your body after the swap, with the
  better number of each stat highlighted, anything that would fall off,
  and a note if the swap would be refused. `Enter` / `Y` or Confirm swaps;
  `Esc` / `N` or Cancel goes back.

### Changing your body

- **Random start.** Your starting body is built from basic human parts with a
  10-point budget (a human is 10 points). It is built part by part, not from
  a template: it starts from a head, usually (85%) adds a torso hanging from
  it, then adds limbs and appendages, leaning towards limbs on the torso
  and hands or feet on limbs. Each limb is an arm or a leg (even odds) and
  usually (85%) goes in its natural slot, so now and then an arm works as a
  leg or a leg as an arm. Starts are fully random within the budget, so some
  have no lower limb at all and crawl. Each part starts with no template
  slots, only the ones it would keep if dropped (a limb's natural appendage
  slot), and every part the start buys gets exactly one slot of its own
  type grown for it, so there are no unused starting slots. Slots only grow
  on heads, torsos and limbs (a hand right on the head is fine), never on
  hands, feet or other appendages. A limb's natural appendage slot stays
  even when the start put nothing there. Random starts never include
  extras (GUESS).
- **Picking up** (G) moves every loose part on your tile into your inventory
  (12 slots). You need a grasping part that is not on a lower limb to carry
  things. Without one, you can still graft straight from the floor.
- **Grafting** a loose part into an empty slot takes 1 turn. The part must
  match the slot's type ("that slot on your human torso only takes a limb").
- **Swapping** a part you already have for a loose one takes 5 turns. The new
  part must match the type of the slot the old one sat in. The old part's
  children move onto the new part where it has free slots of their type; the old
  part and anything left over go to your inventory or the floor. A swap that
  would leave you without a head is refused.
- **Detaching** a part of your own takes it off whole, so you can keep it or
  put it somewhere else (Chig, 2026-12-30). It takes as long as a swap, 5 turns.
  The part and everything that hung from it go to your inventory or the floor
  at 0% acceptance, with the armour they wear; what a hand held goes to your
  pack. Refused for your last head, for a part whose going would take cursed
  gear off you, and for alien parts and whatever one hangs from. It is not a
  cut: no head grows back for it and losing a halo this way is no fall.
- **Flipping** a limb between upper and lower is free.

### Part value, mulch and acceptance

These rules live in `src/body.rs`; the game uses them for score, mulch and
slot buying.

- **Point values.** Every basic human part is worth 1 point, so a human is
  10. Any other part is compared with the human part of the same kind (head,
  torso, arm or leg, hand or foot, chosen by the part's natural slot):
  1 + the sum of weight x (stat - the human part's stat), with fitted
  per-category weights (`POINT_WEIGHTS_*`, GUESS-fitted 2026-12-19),
  rounded to the nearest 0.5, at least `POINT_FLOOR` 0.25 (GUESS). A body
  adds its parts in 0.25 steps.
  Stats compared: heads max HP, accuracy, vision and average attack damage;
  structural parts max HP, redirect, size and armour; arms max HP and upper
  accuracy; legs max HP and lower damage, speed and evasion; appendages max
  HP, average attack damage, their bonus in their natural slot, evasion
  modifier and grasping. A stat the part lacks (a crab head's attack)
  counts as 0. Humans
  have no extras, so every extra is worth a flat 1 point (GUESS), except
  an extra that is only a rule for creatures ("creatures only; does
  nothing for you" in its info), which is worth 0: the stitching kit,
  dullahan neck stump, shapeshifter's skin, nest mother and spiderling
  brood. (The psittacosaurus's brood sits on its torso, says the same and
  adds nothing to the torso's value.) Killing a
  creature scores the sum of its parts, with a leap, a burrow or a
  hesitate chance counted once per body however many of its parts carry
  it (four leaping legs pay for one leap).
- **Effectiveness** is 30 x point value (a healthy human part is 30).
- **Mulch.** Mulching a part gives effectiveness x HP / max HP, worked out
  to 2 decimals and then rounded (0 at 0 HP). Healing a part to full costs
  what the missing HP would give as mulch, rounded the same way.
- **Distance to head.** Walking the body from the nearest living head, each
  part adds 1, except that past the first torso on the way, further torsos
  alternate free, +1, free, ... A head is 1, a human torso 1, arms and legs
  2, hands and feet 3; in head > torso > torso > torso > arm the torsos are
  1, 1, 2 and the arm 3.
- **Buying slots.** You pick the type. A new empty slot costs
  base x 1.45^n x distance mulch, rounded, where the base is appendage 100,
  limb 150, structural 200, head 300 (Chig 2026-12-15), and n is how many
  slots of any type have already been bought on that part. A human torso's
  first limb slot is 150 (then 218, 315), an arm's first appendage slot
  200. Appendages and extras cannot grow slots; extra slots can't be
  bought.
- **Acceptance** replaces limb XP. Each part has a 0-100% meter that rises
  by one step each time the part deals or takes damage. It needs
  20 x (effectiveness / 30) x distance steps to fill: a human torso 20, an
  arm 40, a hand 60. It gives an efficiency bonus of 0.2 x acceptance,
  which multiplies every stat on the part except size (Chig): max HP (the
  part gains the extra HP as it rises), a head's accuracy and vision, a
  torso's redirect chance, a limb's upper accuracy and lower damage, speed
  and evasion, an attacking part's damage range (rounded), and an
  appendage's limb effectiveness bonuses and evasion. A penalty (a negative
  stat) shrinks instead: penalty / (1 + bonus) (Chig). When a part reaches 50% it grows a free empty extra
  slot (it does not raise the slot price), once per part: it stays through
  an evolve and is lost when the part comes off. Creatures that start with
  acceptance get none. Appendages get +10% more bonus (0.3 in all) at 100%
  instead. Extras gain no acceptance, and nothing flows up from them.
- **Damage types.** Every attack is blunt or sharp, one type per verb.
  Blunt: headbutt, punch, kick, pound, butt, lash. Sharp: bite, scratch,
  claw, gore, pinch (crab claw), nip (beetle mandibles). Spines and spikes
  that hurt attackers are sharp. Fire attacks (fire glands, fox fire, wisp
  fire, dragon fire, the bombardier gland) are all blunt, and can set the
  target burning.

Decided by Chig (2026-12-15): growing a random basic part costs 1.5 x the
average full-HP mulch value of the basic parts that fit the slot kind
(`GROW_PART_MULT`; was 3x a chosen part); an evolve costs 15 x the mulch
value difference at 0% acceptance (`UPGRADE_COST_MULT`, 5x the old 3x),
times 0.2 at 50% acceptance and 0.02 at 100%, in straight lines between;
the upgrade target is every part of the same category (and arm/leg,
hand/foot) at the next full-HP mulch value up, ties all counting and one
picked at random; the slot price bases (appendage 100, limb 150,
structural 200, head 300); and a part grows its one extra slot at 50%
acceptance (`ACCEPTED_SLOT_AT`, was 100%).

## Items

Weapons, launchers, ammo and armour. Gear is rolled ("Random items" below) and
its affixes are hidden until you equip it.

- **Inventory.** Each appendage on an upper limb gives 2 slots, 4 if it is
  grasping; a grasping appendage anywhere else gives 2. A human carries 8;
  a body with no such appendage carries nothing. Spare parts and gear share
  the slots (an ammo stack takes one). Lose a hand and what no longer fits
  drops.
- **Holding.** Weapons and launchers go in hands (grasping appendages on
  upper limbs). A weapon of size S can be held when the biggest hand's grip
  plus one per extra hand reaches S: a human hand has grip 2, so a size 3
  greatsword or bow takes both hands. A held weapon replaces the hand's own
  attack; helping hands make no attack of their own but gain acceptance
  when it hits.
- **Armour** fits one part category and takes its protection off every hit
  on that part. It stays on a severed part and is lost with a destroyed one.
- **Equipping** works from the inventory or straight from the floor (no
  free slot needed), 1 turn. U takes gear off, D drops (body screen).
- **Ranged.** T throws or fires. Anything carried or held can be thrown;
  a part deals its own attack's damage, or half its size. Launchers fire
  their loaded ammo (equip ammo onto the hand holding the launcher). Hit
  chance drops by the falloff per tile beyond the first. A thrown thing or
  fired ammo takes the damage it deals and breaks at 0; otherwise it lands
  by the target. Some parts have a natural shot of their own, and creatures
  shoot and throw too (see "Enemy minds and ranged fights").
- **Rocks.** A rock (`` ` ``) is a basic throwable: it can't be held as a
  weapon, but thrown it deals 1-3 blunt at range 1-5 (guess). Two lie
  in every room of a floor, and a thrown rock lands to be picked up
  again until it wears out (about ten throws).
- **Junk.** One rock in 40 (guess) is a piece of junk instead (Chig,
  2026-12-26). It throws just like a rock and does nothing else: it can't be
  held or stacked, slings don't fire it, and creatures leave it alone (guess).
  Your intelligence decides what you make of it, also for a piece you already
  carry: junk at tiers 1 and 2, what it might have been for at tier 3, what it
  really is at tier 4. There are twelve kinds, and none comes twice in a run
  until all have come (guess). The code and all texts are in
  `src/game/junk.rs`.
- **Where gear comes from.** A third of the rooms on each floor hold one
  random piece of gear (see "Floors"), and animals sometimes spawn wearing
  or holding gear (only animals with hands get weapons). A dead animal
  drops all of it.

## Random items

Every weapon, launcher, shield and armour is a **base** (44 of them: the
first 14 plus 30 new, in `src/items.rs`) with a rolled **material**,
**quality** and **affixes** (`src/item_roll.rs`). Ammo and rocks stay plain.

- **Worked or creature** (Chig 22). Everything lying on a floor (room gear,
  the starting head armour) is *worked*: wood, bronze, iron or steel, no
  downsides, no curses; quality plain / tempered / enchanted / masterwork
  for 0-3 affixes. Everything a creature spawns with is a *creature* item:
  bone, chitin, horn, fang, scale, hide or shell from a random creature type
  of the floor, quality common / strange / unusual / mystical. Its affixes
  are x1.5, each comes with a downside, it takes the source creature's main
  element for free, and unusual (10%) or mystical (25%) ones can be cursed.
- **Quality odds** start at 70/25/5/0 on floor 1 and move toward better
  each floor; three affixes only from floor 4. Affix numbers scale with
  P = 1 + (floor - 1) / 3.
- **75 affixes** (damage, elements, on-hit statuses, body and mulch,
  ranged, defence, status wards, 16 banes) plus *borrowed extras* on
  creature items ("of the cat": the item carries one of the source's
  extras). Every species carries one or more family tags
  (`family:` in each roster row: a griffin is a beast and a bird, a
  zombie dog undead and a beast); a bane deals +2P against any body
  of its family. Oozes and slimes have no family. 11 downsides.
- **Identification.** Base and material always show; affixes read
  "unknown enchantment" until you first hold or wear the item. A curse
  shows then too, too late: a cursed item can't be taken off, dropped,
  swapped or thrown. It comes off when the part wearing or holding it is
  cut away (Del in the body screen: Cut off) or destroyed (it drops still
  cursed), or with a Blessed potion.
- **New mechanics.** Reach 2 (whip, halberd), protection-ignoring maces,
  warhammers and picks, the scythe's sweep, held shields (protection on
  every hit, block ranged hits; the hand makes no attack), claw blades worn
  on a hand, a ring and a gauntlet on one hand, crossbow reloads (R),
  blowgun darts, bolts, slings firing floor rocks, throwing-star stacks,
  bolas (Slow) and nets (held 3 turns), and Make ammo for mulch (M).
- **Points.** Item points = base + material + affixes (downsides subtract);
  gear adds to a creature's points and threat colour, and tier 3 creatures
  pick and swap gear by item points.
- **Uniques.** Eight named items, one of each per run, a 5% chance a floor
  from floor 5 that one replaces a room's gear. Never on creatures.
- **Map colours** by quality: grey, green, blue, purple; uniques orange.
  Every affix, downside, material and quality word has a hover tooltip and
  an encyclopedia entry (Items tab).

Chig's numbers: the curse chances (10% unusual, 25% mystical) and the
quality colours (grey, green, blue, purple, orange; the exact shades are
guesses).

## Potions and organs

Two new kinds of loose thing lie on floors and drop from kills.

- **Potions** (`!`, in the colour of their look) are unidentified: each run
  gives every potion kind a random look ("murky green potion"), and what
  it does stays "Effect unknown" until you learn it. 31 kinds: good ones
  (mending, mulch, binding, regrowth, clarity, budding, blessed, and a
  tonic for each of the six elements) and bad ones (rejection, rot, venom, an
  elemental poison and an elemental curse for each element, and the gases
  ink, fear and sleep).
- **Organs** (`%`, in their creature's colour): a brain, heart, lungs,
  stomach, kidney or intestines from a named creature ("rat heart"). Each
  organ kind does one thing per run, unknown until you use one of that
  kind: elemental affinity, size, the creature's strongest extra,
  toughness (+max HP), kinship (+acceptance) or hide (+1 armour). The
  change is permanent and stays with the part; the part's info panel lists
  it ("Organs: +4 max HP, +1 armour, extras: ..."). An extra gained this
  way works like the part's own. An organ from a kill gives that
  creature's strongest extra as its body was (mutations included); one
  found lying on a floor gives its species' usual one.
- **Carrying.** Each stack takes one carry slot, shared with spare parts and
  gear ("Carried n/cap"). The same potion kind stacks to 5, but only at the
  same potency: potions of different potency don't stack (nor do organs).
  Organs stack to 5 when they are the same organ of the same species (and,
  from a kill, carry the same strongest extra). Picking up a stack tops up
  the stacks you carry first, then takes a new slot for the rest; with no
  slot free you take what fits and leave the rest.
- **Using** takes 1 turn and needs no hands, straight from the floor or
  from your pack: `Shift+E` on the map (plain `E` is a direction key) opens
  the body screen with a potion or organ shown (the first one underfoot,
  else the first carried one) and its one description line; `E` there
  drinks a potion, or for an organ asks which body part to use it on
  (click a part, or select it and press `Enter` / `E`; `Esc` cancels). On
  the body screen, a consumable's letter or a click shows it and `D` drops
  a carried one.
- **Throwing** a potion (`T`) shatters it where it hits or lands; its
  effect hits whoever it lands on (gases hit everyone within 1 tile),
  heals included. A thrown organ is just a thrown object.
- **Learning.** Drinking a potion teaches its kind, and so does seeing a
  thrown one affect something. Using an organ teaches its kind for every
  organ of that kind. An organ from a creature with a mind tier 3 head
  also reveals one unknown potion kind.
- **Depth.** Potency is 1 + (floor - 1) / 3, rounded down, and multiplies
  each effect's number. Organs keep the potency of the floor they came
  from.
- **Stairs.** Potions left behind are destroyed; organs left behind mulch
  at 50%, like parts.
- **Good statuses.** Tonics give each element's good status: Flourishing
  (wood, heals the most hurt part each turn), Kindled (fire, more damage),
  Grounded (earth, more accuracy), Ironclad (metal, less damage taken),
  Flowing (water, more speed) and Static-charged (lightning: the next 2
  hits you land within 10 turns deal +2 damage each and jump to one other
  enemy next to the target for 1 lightning damage; a miss spends nothing). They are scaled by your affinity for that
  element like the element's bad status, show in their own mint colour in
  the sidebar and hover panel, and clarity doesn't clear them.
- **Enemies.** Some clever (mind tier 3) creatures carry a potion: they
  drink a good one when it helps and throw a bad one at you when they
  are fighting you (not while your disguise fools them). Their throw
  rolls to hit like any thrown thing; a miss shatters beside you.
- **On screen.** The sidebar lists carried potions and organs under Gear,
  and hovering a tile lists what lies there with its description line.

An organ drops on 20% of kills of a floor's loner (Chig's number); the
medium and low type chances, and guardian copies counting as loners, are
guesses.

## Elements

Parts may carry one of six elements: **Wood, Fire, Earth, Metal, Water**
(the five of the Wu Xing cycle) and the rare **Lightning**. A fire drake's
fire gland is Fire, a troll's regrowth gland is Wood, a yeti's frost fur
is Water. A part's attacks, thorns and statuses carry its element; held
weapons carry none (yet).

- **The cycle.** Each element feeds the next: Wood -> Fire -> Earth ->
  Metal -> Water -> Wood. Each element beats another: Water beats Fire,
  Fire beats Metal, Metal beats Wood, Wood beats Earth, Earth beats Water.
  Lightning sits outside the cycle: strong against everything and weak to
  everything.
- **Attacks.** An attack is blunt or sharp and may also carry an element
  ("bite, sharp + fire"). Breaths, sprays, spit, glares and storm blasts are
  element-only ("breath, fire"): they never sever and never spill blunt
  damage. An element adds no damage by itself.
- **Affinity.** Each living part with an element gives the body affinity
  for it equal to the part's size. No cap.
- **Cancelling.** Elements that beat each other cancel: 3 fire and 1 water
  leave 2 fire and 0 water. Each point of Lightning takes 2 off every one of
  the five, which can go below 0 (a direct weakness): 2 fire and 1
  lightning leave fire 0 and the other four at -2.
- **Damage taken.** Against a hit of element X, each element the body has
  counts for it if that element beats X or X feeds it, and against it if X
  beats it or it feeds X; its own element is neutral, and a negative value
  is a weakness. Each point of that score takes 3% off the hit (or adds 3%
  when negative), after armour, with no cap (Chig, 2026-12-19; was 5%). A
  fractional result rounds up by chance (0.9 is 1 nine times in ten). At a
  score of 34 or more the hit heals the struck part instead ("The fire
  mends its leg by 2.").
- **Elemental hits put on their status.** Any landed hit whose attack
  carries an element has a 15% chance (guess) to put that element's status
  on the target at power 2 for 3 turns (guess); a lightning hit numbs the
  struck part for 4 turns instead. The target's affinity scales the chance, power and turns
  like any status. An attack that already carries that status (frost fur,
  a fire gland's shot) rolls only its own, and a target that already has
  the status can't get it again this way until it runs out (else a pack of
  water biters could keep it frozen solid for good).
- **A lost turn is followed by a turn of your own.** A creature (you
  included) that has just lost a turn to a stun, sleep or freezing solid
  takes no new stun or sleep, and its Freezing can't build back up to
  frozen, until it has had a turn of its own: a stun runs its course, but
  a many-armed creature with a stunning club or frosty hands can no longer
  restun or refreeze you on every one of its turns.
- **Statuses.** Each element has one status, and only that element's
  sources inflict it: Fire burns (Burning), Metal cuts (Bleeding), Earth
  mires (Muddy: less speed and evasion), Water chills (Freezing: less
  speed; it stacks, and at power 3 the creature is frozen for a turn, then
  thaws), Wood rots (Rotting: the struck part takes extra damage from every
  hit and mulch cannot heal it). A hit, thorn or status of the element that
  beats a status clears it: Water puts out Burning, Fire stops Bleeding,
  Metal clears Rotting, Wood clears Muddy, Earth clears Freezing. Affinity
  scales an element's status (chance, power and turns) on a diminishing
  curve (Chig, 2026-12-19): the first point is worth 5%, each later point
  0.5% less, down to 1% a point from the ninth on (5, 9.5, 13.5 ... 27% at
  9 points, 38% at 20). A status never heals; one scaled to nothing doesn't
  land. Auras scale the same way. Lightning's status is
  Numbed: the struck part goes dead. It makes no attack, uses no ability
  and adds nothing to speed or accuracy; a numb hand keeps its grip but
  can't swing or shoot what it holds, and a numb head sees only the tiles
  next to it. The rest of the body works on, and only one part is numb at a
  time. It ends early if the part comes off. No element clears it, and
  lightning affinity makes it rarer and shorter.
- **Poison** is its own status and may carry an element (Wood for the
  rot-breathers). Each turn it spreads its power at random over the body,
  1 damage to a random part per point (a part can be picked twice). It
  never takes a part below 1 HP, unless the poison's element beats that
  part's element: Wood poison can destroy an Earth part.
- **Banes.** A bane part (the troll's and hydra's regrowth, the yeti's
  frost fur) follows the creature's own strongest element: the element
  that beats it shuts the bane down for a few turns on contact, and while
  the bane part lives the creature is that much weaker to that element.
- **On screen.** The log draws "for 3 fire" and the element word of a
  mending line in the element's colour. The part panel shows "Fire
  affinity 2" and, on the red downside line, what that affinity makes you
  weak to. The hover panel, your sidebar, the look screen (V) and the body
  screen's summary show the body's net affinity ("Affinity fire 3, water
  -2") and a "Weak to ... Resists ..." line. Wherever a screen lists parts, a
  part's name is in its element's colour (darker while it is disabled). An
  alien part you can't read yet doesn't show its element this way.

## Enemy minds and ranged fights

Everything marked
"guess" is a proposal Chig has not confirmed; its number is marked
`GUESS` in the code (`scripts/list-guesses.sh [path]` lists them).

### Intelligence

Heads have an **intelligence** stat, shown in a head's stats. A creature's
intelligence is the sum over all its living heads, so more heads make it
smarter. An ordinary animal head is 1, a smart head is 4 (human, ape, monkey,
crow, centaur, naga, kitsune, imp, minotaur, harpy, kappa, troll, werewolf,
yeti, each of the three-headed ogre's heads), and a dragon, sphinx,
dullahan or rakshasa head is 12 and a lich's skull 14 (all guesses). The total sets a **tier**: 0 to
3 is tier 1, 4 to 11 is tier 2, 12 to 29 is tier 3, 30 and up is tier 4
(guess), which behaves as tier 3 does in everything below. The tier is
worked out from the heads a creature has right now: a hydra with five heads
is tier 2, a cerberus with three is tier 1, and a creature that loses or
regrows heads changes tier. Acceptance raises a head's intelligence like
its other stats (guess).

For you, each point of intelligence adds 2% to the acceptance every
non-head part gains (guess; a human head gives +8%). Heads no longer gain
acceptance from combat. A head gains acceptance only by mirroring: whenever
its bonus adds extra acceptance to another part, the head gains that same
extra amount. You have no tier behaviour.

### Temperament

Each species rolls one temperament at the start of a run, shared by every
creature of that species, from weights set by its type (see "Species
types"). A creature generated for a floor uses the roll of the species it
was built from, even when mutation has changed its body (guess); the loner
and guardian creatures are the exceptions (see "The creatures on a floor").

- **Skittish**: runs from you and from aggressive creatures it can see. It
  fights back only when hit, until 3 of its turns pass without being hit,
  and when cornered. Cornered means it has no way on at all: at the bend of
  a corridor it keeps running round the corner.
- **Passive, roaming**: walks to a random tile in another room, then picks
  another, so it crosses the floor instead of pacing one spot. It engages
  you or an aggressive creature within 3 tiles. When another creature
  blocks its way it walks round if that adds at most 6 steps (guess);
  otherwise it waits, and after 3 blocked turns it picks a new goal (guess).
- **Passive, territorial**: guards the room it spawned in. It engages
  anyone of another species it sees inside the room or within 1 tile of it
  (guess), so standing in the doorway counts. It chases only while it is
  itself within 4 tiles of the room (guess); past that it gives up and
  walks back in before it will engage again. Hit from afar, it fights back
  wherever that takes it until 3 turns pass without a hit (guess).
- **Aggressive**: hunts you and creatures of other species on sight, never
  its own, the nearest first (guess).

A territorial creature with no room (in the `--arena` test hall, or a
follower that came down the stairs after you) keeps the older rule: it
engages anyone within 6 tiles while it is within 8 tiles of where it
appeared (guess).

A **bound** creature never ends a move outside its room. Only backfill
creatures (see "The creatures on a floor") are bound. Whatever its
temperament, a bound creature chases, flees and roams inside its room and
stops at the room's edge, and knockback does not push it out.

A tier 2 species never rolls skittish, and a creature that becomes tier 2
during a run treats skittish as roaming (guess). Tier 3 hunts like an
aggressive creature but picks its fights (see "Tier 3 behaviours"): while
much weaker than you it keeps out of your way. A creature rallied by a
tier 3 is aggressive towards you for 20 turns. Any creature that is hit fights whoever hit it (guess); it
gives up after 8 turns without seeing them or being hit (guess). When
creatures kill each other the parts and mulch drop as usual, but you get
no score. Fights you cannot see are not logged. A creature placed by
`--arena` is always aggressive.

### Gear by tier

Every tier can spawn with gear, now including launchers, which come with
a stack of their ammo.

No creature keeps a weapon that makes it weaker. A weapon whose swing is
expected to do less (damage times hit chance) than the bare hands holding
it would is let go of: at spawn it is left lying under the creature, and
later the creature drops it on its own tile at the start of its turn, at
no cost ("The lich drops its knife: it fights better without it."), and
never takes it in hand again. A launcher it can fire is always kept, and
something it means to throw is kept until a foe is next to it. Gear a
species is given on purpose (the three-headed ogre's maul) is kept too.
Armour is never dropped, whatever its size.

- **Tier 1** uses held weapons and worn armour in melee. At range it throws
  a held throwing weapon (knife, spear) or a held launcher as a plain
  object, then charges. It never loads or fires ammo: the ammo stack it
  carries drops when it dies. Natural ranged parts fire when ready.
- **Tier 2** spawns with 4 to 8 shots for a launcher (guess), loads it
  (1 turn) and fires. It kites with launchers and natural ranged parts:
  when it has nothing ready to fire it steps back if the target is inside
  its longest range, and holds at that range, as long as it has room and is
  at least as fast as the target (guess). Out of ammo, it throws the
  launcher and fights with its natural attacks. It throws a held throwing
  weapon only with another melee weapon in hand (guess). It never picks
  anything up.
- **Tier 3** also picks up gear from the floor (your carry rules), equips
  armour onto bare parts and better weapons, gathers mulch and spends it to
  heal, and grafts loose parts it finds: 1 turn into an empty slot, 5 turns
  for a swap, only when the part has higher effectiveness and the swap
  leaves its whole body stronger (guess). It leaves heads alone (guess) and
  takes any loose part, not just those from its own kills (guess). It does
  these errands only when it has nothing to fight (guess).

You can throw a held launcher with nothing loaded from the T menu.

### Tier 3 behaviours

The first time in a run that a floor holds a living tier 3 creature that is
not your ally (on arrival, or when a follower or backfill creature joins the
floor), the log says so once, in red: "You sense a cunning mind on this
floor. Something here thinks, plans and picks its fights." It names nothing,
so a disguise holds (creature batch 4; `src/game/t3_notice.rs`).

Every tier 3 creature (the dragon, a mutated or extra-headed creature, the
tier 3 species) also does these (`src/game/tier3_ai.rs`):

- **Retreat and heal.** Below 40% of its total HP (guess), if it carries
  mulch it can heal with, it breaks off ("The dragon retreats to lick its
  wounds."), moves until you can't see it, heals with its mulch, then
  hunts again. Without mulch it fights on. Cornered, it fights.
- **Called shots.** It picks which of your parts to hit, at -2 accuracy
  (guess): a head it can kill with one hit's max damage; else the upper
  limb holding your best weapon; else your weakest limb (guess order). A
  head shot takes 2 turns: it takes aim first ("The dragon takes aim at
  your head!", in red; a red corner mark on the creature, and "aiming at
  your head" on hover), then strikes. If you are out of its reach or sight
  on the second turn, the aim is lost (guess). Other called shots are a
  normal attack ("The dragon aims at your human arm."). Melee and ranged
  (guess); in a bump only the first attack is called (guess). The torso
  can still take the hit as usual.
- **Rally.** The first time it sees you (while not too weak), every other
  creature in its room, or within 6 tiles when it is in no room (guess),
  hunts you for 20 turns, ignoring its temperament and leash ("The dragon
  calls its room to arms."; "rallied" on hover).
- **Picks its fights.** Under 0.8x your total effectiveness (guess; the
  threat colour's measure) it avoids you: it keeps out of your sight,
  doesn't rally, hunts other creatures and loots to grow. It re-checks
  every 10 of its turns (guess) and hunts you once it measures up. Hit by
  you, or cornered, it fights back.

### Line of fire

Every ranged attack (yours and theirs, natural, thrown or fired) can be
intercepted. Each creature standing on the line strictly between shooter
and target gets its own roll, checked from the shooter outward: the normal
hit chance against that creature with range falloff at its distance, plus
10% for each size step it is bigger than the target and 10% for each size
step it is bigger than the shooter, and minus the same when smaller
(guess numbers; the rule is Chig's). The first one hit takes the shot. If
none is hit, the target gets its normal roll. You can be the one in the
way.

A creature hit this way turns on the shooter, unless it is already
fighting you and the shooter is another creature. Tier 1 and 2 fire
regardless of who is in the way. Tier 3 holds fire unless every creature in
the way has under half its own total effectiveness (guess). The aim screen
warns "X in the way".

### Warnings

The sidebar has an "In range of you" section for visible enemies that can
hit you at range right now (red), and for ranged attacks that are
recharging or need loading (dim, with the turns left). Pointing at an
enemy shows each ranged attack with its range and readiness, its
intelligence tier and temperament (guess), and what it carries.

## Floors, stairs and mutation

A run is a descent
through generated floors: explore, break the guardian's seals, take the stairs
down. Every fifth floor holds a boss instead. Everything marked "guess" is a proposal Chig has not confirmed; its
number is marked `GUESS` in the code. Everything not marked is Chig's
decision; the fixed numbers are under "Numbers Chig decided" below.

### Floors

Each floor is one cluster of 12 to 20 rooms that sit against each other,
with solid rock outside. There are no corridors. The floor is built on a
120 by 120 canvas and then cropped to the rooms plus one tile of rock, so
floors differ in size (most are 55 to 90 tiles a side).

- **Rooms.** A room's box is 6 to 20 tiles wide and 6 to 20 tall. Three in
  four are rectangles; the rest are circles (ellipses when the box isn't
  square) and right-angled triangles facing any of four ways, half each.
- **Walls and doors.** Every new room goes against a room already placed
  with a wall exactly 2 tiles thick between them. Two rooms are neighbours
  when they face each other across that wall for 4 tiles or more. Doors
  are opened along a random spanning tree of the neighbours, so every room
  can be reached, and every other pair of neighbours has a 25% chance of a
  door too, so floors have a few loops. A door is a gap 2 to 4 tiles wide.
  Next to a circle or triangle it is dug through whatever rock lies
  between the two floors, where that is shortest, and never through more
  than 5 tiles (guess).
- **Pillars.** A room with 120 floor tiles or more gets 1 to 4 pillars:
  wall blocks of 1x1 to 2x2 that block sight and shots. Each keeps 2 floor
  tiles between it and the room's edge and any other pillar, so pillars
  never block a door or split a room.
- **Themes.** From floor 2 on every floor has a theme that changes its
  rooms and its creatures: see "Themes and terrain" below.
  `mapgen::generate` is the one place that picks the style.
- **The seed.** Every floor is built from the run seed, the floor number
  and the theme you picked for it, so `--seed=N` and the same choices at
  the stairs replay the same floors whatever else you did on the way down.
- **The subject code.** What the player sees of the seed (Chig, 2026-12-26):
  the seed in base 30, without look-alikes such as 0 and O, at least six
  symbols long, shown as `K7Q-4MX` (the form is a guess). New runs draw a seed
  whose code has six. It can be typed in on the main menu to play that run;
  the choices at the stairs are still the player's own. See
  `src/subject_code.rs`.
- **Start room.** You arrive in the middle of a random room. It holds no
  creatures (guess), so a floor never starts in a fight.
- **Stairs room.** The stairs down (`>`) are in the middle of the room
  farthest from the start room by walking distance (guess). It holds the
  guardian encounter and nothing else.
- **Gear.** A third of the rooms, rounded down and at least one (the
  rounding is a guess), hold one random piece of gear each. Any room can
  be one of them, the start room and the stairs room included.
- **Rocks.** Every room holds 2 rocks, the start room and the stairs
  room included, each on a floor tile of its own (never the stairs
  tile, and not on the room's gear).

The floor number is the only thing that makes the game harder. Kills no
longer raise the danger, and nothing spawns when a creature dies.

### Themes and terrain

Floor 1 is always Halls, the plain floor described above. For every later
floor you pick one of two themes at the stairs (see "Stairs"). The two
always differ, and neither is the theme of the floor you are on. The roll
depends on the run's seed, the floor number and the floors you took only.
Floor 2 is always one of the mixed themes in the first table. From floor 3
each of the two is a mixed theme two times in five, a single-type floor (the
second table) two in five, and a subtype floor (the third table) one in five
(Chig). A subtype floor comes once a run at most and never right after
another (Chig), and not before its first floor; when none is left, their
share goes to the mixed themes. Within a set the roll is even (guess).
The theme is named in the sidebar ("Floor 3: Flooded") and in the log as
you arrive. `--theme=flooded` gives every floor one theme, with no choice
at the stairs.

| Theme | Rooms | Creature groups |
| --- | --- | --- |
| Halls | As above | Anyone |
| Flooded | Pools: a shallow edge, a deep middle | Dragons and serpents, mundane animals; swimmers count three times |
| Rifts | Chasms, some right across a room with a bridge 2 or 3 wide | Mythic beasts, dinosaurs; fliers count three times |
| Crypts | Sides 6 to 12, rows of tombs | Undead, celestials |
| Wilds | Sides 12 to 20, 3 to 8 trees each | Mundane animals, mythic beasts |
| Overgrown | As Halls, about two thirds of them 25 to 45% covered in tall plants | Dinosaurs, arthropods |
| Foundry | As Halls, about half with embers: a channel 1 or 2 wide with a bridge 2 or 3 wide, or a small pit | Oddities, dragons and serpents; those with fire affinity count three times |
| Caves | Sides 8 to 20, all with rough outlines; lumps of rock instead of pillars | Arthropods, undead |
| Ruins | As Halls, with about 21 doors a floor instead of 15 and broken inner walls | Humanoids, oddities |
| Temple | Square-cornered halls, sides 8 to 20, two rows of pillars down the long side and a high altar (`¨`, solid) in the middle of one end | Celestials, humanoids |

Every category of creature has two mixed floors that fit it. Room sizes and
counts are guesses.

**Single-type floors** (Chig) have only one category: the main types, the
guardian, the refill creatures, nests and vault guards. Only creatures that
followed you down, and the parts of a mutant, can be of another. If none of
the category fits a budget, the nearest one below it does. The stairs menu
and the sidebar say so ("Only arthropods live here.").

| Theme | Rooms | Who | Special |
| --- | --- | --- | --- |
| Undergrowth | Sides 8 to 20, rough outlines, 6 to 14 grass stems each (`°`, solid); litter (tall plants) over 30 to 50% of four rooms in five, some dew pools | Arthropods | Everything starts in the litter, the deepest first, so you don't see it until you are next to it |
| Winding Deep | One chain of 12 to 16 curving halls, 6 to 9 wide and 14 to 20 long, with 3 or 4 side rooms; pools as in Flooded | Dragons and serpents | You arrive in the first hall and the stairs are in the last, with no way round. The loner starts in a side room |
| Battlefield | One open field, a grid of 12 to 20 rooms with the walls between them gone; 3 to 7 heaps of the fallen each (`§`, solid) and earthworks. The stairs room and two others keep their walls | Undead | One in four of what you kill gets up once more |
| Sacred Grove | Round rooms, sides 10 to 20, a ring of trees in each and a pool in about half | Mythic beasts | Two or three springs (`¤` on light blue) |
| Menagerie | Square-cornered pens. Bars (`\|`, pale on dark blue) in four of five walls between neighbours, and across three of five of the larger pens | Mundane animals | A different animal in every pen, 12 to 17 kinds a floor |
| Tar Pits | Valleys with sides 14 to 20 and rough outlines, curved rows of giant ribs (`»`, solid), 1 to 3 pools of tar (`-`, brown) in three of four | Dinosaurs | Tar slows whoever doesn't fly |
| Stronghold | Square-cornered rooms, three of five with rows of beds (`¬`, solid) | Humanoids | Half of those with hands start with gear. One dead end is the armoury (racks, `¶`, solid) with two extra pieces of gear |
| Laboratory | Square-cornered rooms, four of five with rows of benches (`÷`, solid), three of five with broken glass (`"`, looks only) | Elementals, constructs and oddities | Twice the usual potions, organs as usual |
| Webs | As Halls, sides 9 to 20, a grid of pillars 4 steps apart, webs (`x`, pale) between half of those side by side where a way round is left | Arthropods | Webs hold whoever steps in, creatures too |
| Warren | Rough outlines, sides 8 to 16, lumps of rock in the larger ones; low tunnels (`n`, brown) through the rock between rooms, most of them where there is no door | Mundane animals | Only bodies of size 1 and 2 fit the tunnels |
| Paradise | As Halls, sides 10 to 20, 2 to 6 trees in bloom (`¥`, pink) and beds of flowers (`"`, looks only) in most, a pool in one of four | Celestials | Calm until you hurt one or take their room's treasure |
| Charnel House | As Halls, sides 8 to 18, 2 to 6 heaps of bones (`§`, solid) in most | Undead | About ten loose limbs lie about, and any undead with a free slot stitches them on |
| Jungle | As Halls, sides 9 to 20, tall plants over about three quarters of every room, 1 to 4 giant trees in each | Dinosaurs | Bodies of size 4 and 5 flatten the plants they walk through |
| Prison | Square-cornered rooms, sides 8 to 20; three in five have rows of small cells behind bars, each with a door (`+`) that stands open | Humanoids | Two cells hold a prisoner you can free |
| Confluence | As Halls, each room's floor in the colour of its element | Elementals, constructs and oddities | A blow with no element of its own has the room's |
| Cloudtops | As Halls, sides 13 to 20, clouds (`º`, pale) over 20 to 32% of most rooms, none in the stairs room and two dead ends | Celestials | The clouds drift, and hide what is in them |
| Bramble Maze | 12 to 15 square-cornered clearings, sides 8 or 13, in a maze of lanes 3 wide with many loops between thorn hedges (`#`, green) | Mythic beasts | The loner starts far off, always knows where you are and comes for you |
| Coils | 14 to 18 round rooms in rows, 10 to 17 wide and 8 to 13 high, with walls of scales (`(`, green) | Dragons and serpents | Every 40 turns some ways between rooms close and others open |

- **Getting up again.** What you kill on a Battlefield has a 25% chance
  (Chig) to lie still for 5 turns and get up in the body its type starts
  with, at half health. What it held or wore falls the first time; only its
  last death scores or drops parts. Guardians,
  allies and whatever has risen before, by this or by a rule of its own,
  stay down. No element prevents it (guess).
- **Springs.** The first hurt one to step in, you or a creature, is healed
  as by a mending potion of that floor's strength; then the spring is plain
  shallow water. Someone unhurt leaves it as it is (guess). Creatures don't
  look for springs.
- **Bars.** Nobody gets through, by walking, leaping or being knocked back.
  Sight, shots, spells and reach weapons do, both ways (Chig). A creature
  that sees you through them walks round, and every pen has a door
  somewhere. The arrival room, the stairs room and two dead ends have none.
- **Pens.** Every room of a Menagerie has a different kind (Chig), so the
  floor has more than six: the extra ones are low and medium types. When
  the kinds run out one comes back, never next door to itself. The guardian and
  the refill creatures come from the first six.
- **Tar.** 40 slower while you stand in it, creatures too, unless you fly;
  swimming doesn't help (Chig). It neither burns nor puts out Burning, and
  creatures don't go round it. No way on ever needs it.
- **Armed creatures.** In a Stronghold every creature with hands has a 50%
  chance (Chig) to start with a piece of gear, on top of the weapons some
  kinds always bring, so about three in five have something. It drops
  when they die, and is never a weapon that would make them hit softer.
- **Webs.** A web holds whoever steps in or is shoved in, fliers too: no
  steps, leaps or stairs, but bumps, shots and everything else work. At the
  end of each turn after that there is a 40% chance to tear free (Chig), and
  once whoever it held is out the web is gone. A body with two or more working
  arthropod legs crosses freely, you too (Chig), and so does one without
  substance (guess). Whoever is Burning burns the web they step into, or are
  held by, and isn't held (Chig). Creatures it would hold walk round.
- **Calm.** Everyone in Paradise but the guardian, the loner and whoever
  followed you down is calm (Chig), and drawn in pale violet: they keep to
  their rooms, fight nobody, each other included, and nobody else attacks
  them. A blow, shot or bad potion of yours or an ally's that hits one, even if
  its armour takes it all (guess), or taking what belongs to their room, turns
  everyone who belongs to that room on you. The other rooms stay calm. A calm
  mind of tier 3 doesn't follow you down. Refill creatures are calm unless
  their room has turned.
- **Treasure.** Four rooms of a Paradise have one more piece of gear in the
  middle, on a gold stand, one quality step above what the floor rolls (Chig).
  The mulch and organs of a nest and the prizes of a vault belong to their
  rooms in the same way, and walking over the mulch takes it. Anything else
  that lies about is free to take (guess).
- **Loose limbs.** Ten lie about a Charnel House (Chig: about ten): limbs,
  hands, feet and extras of undead, a third each (guess), none in the arrival
  room, the stairs room or a special room. Any undead with a free slot stitches
  them on as a zombie does ("Hungry stitches", below), so one that lost an arm
  to you looks for another. What it stitched on drops whole when it dies.
- **Tunnels.** Only bodies of size 1 and 2 fit, you too (Chig); wings don't
  help. Every room has a door as well, and the stairs room and two dead ends
  have no tunnels. Sight and shots don't pass (guess). One that grows too big
  inside can only step back toward open ground, a knockback stops at a tunnel
  the body doesn't fit, and what is dropped in one lands on the nearest floor.
- **Trails.** Whoever is of size 4 or 5 flattens the Jungle's plants they walk
  through, you too (Chig), fliers as well (guess). Sight and shots pass over
  flattened plants (`,`), both ways, until they stand up again 20 turns later
  (Chig). Plants on other floors don't flatten.
- **Prisoners.** Two cells of a Prison, in two rooms, hold a humanoid in chains:
  as strong as the floor's medium types, at half health (Chig), with no gear
  and never with a mind of tier 3 (guess). It does nothing, and no creature
  attacks it. Its guards live in the rooms next door, not in its own. Walk into
  it to work on its chains: after three turns of that (Chig), which needn't be in
  a row (guess), it is your ally. Whoever sees you at it comes for you, as when a
  Hive calls, but for the guardian and the refill creatures (guess). A freed
  prisoner follows the rules for allies: it comes downstairs when next to you,
  and what it kills scores nothing. Killing one in its chains scores nothing
  either and gives no organ (guess).
- **Room elements.** Every room of a Confluence has one of the six elements. A
  blow or shot with no element of its own, a weapon's too and a creature's as
  well, has that of the room its attacker stands in (Chig), with all an elemental hit does: more or
  less damage by the target's affinity, healing it if it absorbs that element, and
  the 15% chance of a status. Elemental attacks keep their own. A doorway belongs
  to no room and has none, rooms joined by a door differ, and each floor has all
  six (guesses). The sidebar names the element of the room you are in, and the
  attack menu shows what your blows count as.
- **Clouds.** They block sight and shots as tall plants do, and anyone walks
  through (Chig). All of them drift the same way, along a row or a column, one
  tile every 2 turns, and come back in at the other side of their room (Chig).
  They cover plain floor only and never leave their room (guess). You don't
  remember where they were.
- **The hunter in the maze.** A Bramble Maze's loner starts in the clearing that
  is the longest walk from you. From your first turn it comes for you, wherever
  you are and however strong (Chig), and doesn't dig in or pose as gear on the
  way. A creature that hits it comes first, but the others let it pass (guess).
  It roars on your first turn, whenever it has come nearer, and every 20 turns,
  but not while you see it, and the log says whether it is far off (over 60
  steps), has your scent (over 30), is not far off (over 12) or is just behind
  the hedges (guess, all of these). This is the one creature you hear before you
  see it.
- **Shifting coils.** Every 40 turns on the floor about a third of the ways
  between rooms close and as many open elsewhere; the log warns 3 turns ahead
  (Chig). Every room can always be reached and no way closes on anyone (Chig).
  The first ways into the arrival room and the stairs room never close, and a
  special room keeps its only one. What lies in a way that closes lands on
  the nearest floor. A way that changed out of your sight looks as you
  last saw it, and a clicked walk stops there.

**Subtype floors** (Chig) are for one narrow kind of creature, by a list of
species or a family tag (`Theme::home`). Each comes at most once a run and
never right after another. All six main types are of that kind; where none
of it fits a budget or has a free letter, the category in brackets fills in.
That is rare on the first floors, but few ants, dogs or hunters are strong
enough to hunt alone deep down.

| Theme | From floor | Rooms | Who | Special |
| --- | --- | --- | --- | --- |
| Hive | 3 | 18 to 24 round cells, sides 6 to 9 | Ants, bees, wasps, termites (arthropods) | Hurt one and the next rooms come running; the guardian is a queen or king with her swarm |
| Aerie | 3 | As Rifts, a chasm in nine of ten rooms that may have one | Birds (mythic beasts) | The loner starts out over a chasm and comes to you |
| Workshop | 3 | Rectangles with straight rows of pillars | Constructs (oddities) | They stand still as statues until you are near or one is hit |
| Haunt | 3 | As Crypts | Ghosts and spirits (undead) | Everyone sees 2 tiles less far |
| Wolf Den | 3 | As Caves | Dogs, wolves, foxes and hyenas (mundane animals) | Bigger packs of weaker animals |
| Hunting Grounds | 3 | Sides 12 to 20, two thirds of them 15 to 35% covered in tall plants | Raptors and big meat-eaters (dinosaurs) | Packs roam the whole floor |
| Giants' Hall | 8 | 8 to 10 huge rooms, sides 17 to 20, doors 4 wide | Giants, trolls and cyclopes (humanoids) | One giant to a room |
| Dragon Hoard | 5 | Rough outlines, sides 12 to 20, embers in some, none in the stairs room | Dragons and drakes (serpents) | The guardian is one dragon with three extra pieces of gear in its room |

- **The alarm.** When you or an ally hurt a creature of the Hive, everything
  that belongs to its room (guess) and to the rooms that share a door with it
  comes for you, whatever its temperament, until it hasn't seen you for 20
  turns (guess). Those on their way call nobody when they are hurt (guess:
  otherwise the whole floor would come), and other creatures' blows call
  nobody. The guardian and the refill creatures are not called (guess), but
  hurting one of the guardian's swarm does call the rooms next door.
- **A Hive's groups** are bought from half a room's usual budget (guess,
  simmed), because several rooms fight at once. A nest shrinks with them.
- **The queen or king.** One ant queen, bee queen or termite king, grown up to
  the loner's budget, and workers of her kind worth half the low budget each
  (guess) for the rest of the swarm budget. All of them carry seals.
- **The loner of the Aerie** is one that flies at its size, else it starts on
  the ground. It waits over the chasm until it sees someone (guess).
- **Statues.** The low, medium and refill constructs of a Workshop stand
  still. One wakes when you are within 3 tiles in plain sight (guess: not
  through a wall), which takes its turn (guess). A hit by anyone wakes the one
  hit and those within 3 tiles of it. The loner and the guardian are awake, and so
  are a vault's guard and whoever fills in for a construct (guess). Other
  creatures neither wake a statue nor fight one.
- **The dark of the Haunt** never takes sight below 1. What the stairs show
  stays as it is.
- **Bigger packs.** In a Wolf Den low and medium types are rolled on two
  thirds of their budgets, and a room's group is bought with 90% of the
  room's budget. That gives about 1.3 times the usual number from floor 5
  on; on floor 3 hardly any dog is that cheap, so one on the full budget
  comes before another animal, and packs are little bigger. (At the whole
  room budget, half again as many, a room cost twice as much as in Halls on
  floor 3; Chig: such a floor's groups shrink.)
- **Roaming packs.** In the Hunting Grounds each room's group is a pack
  (Chig), and the loner a pack of one. It picks a room among the farther
  half, walks there, whoever is more than 3 steps ahead waiting, and picks
  another. It attacks what it sees, other packs too, and all come to the
  side of one that fights. Packs and the guardian leave each other alone. Who
  can't follow is left behind and roams alone. The guardian, nests, guards and
  refill creatures stay in their rooms, and nothing walks into the room you
  arrive in during the first 20 turns. (All but the roaming a guess.)
- **One giant to a room** (Chig), refill creatures too, and no nests. Each
  is mutated up to a vault guard's budget (halfway between the medium one
  and the loner's), and the guardian is never a swarm.
- **The hoard** (Chig) lies round the stairs from the start, on top of the
  floor's usual gear.

- **Caves** (all numbers a guess). Each side of a room's box wanders inward
  by 0 to 3 tiles, a tile more or less at a time (0 to 2 where the box is
  under 12 wide). Rooms with 120 floor tiles or more get 1 to 4 lumps of 2
  to 6 tiles, each with floor all round. The rock is drawn in a warmer
  colour.
- **Ruins** (all numbers a guess). After the usual doors, two rooms that face
  each other and have no door get one 80% of the time, also through rock up
  to 5 tiles thick, and two that have one get a second one 80% of the time
  if there is a place for it. The stairs room and two dead ends get no more
  doors. As the stairs' place is picked before, it can be a little short of
  the farthest. Rooms with 80 floor tiles or more, but not the stairs room,
  get 1 to 3 broken walls: one tile thick, 3 to 6 long, half of those of 4
  or more with a tile missing, and at least 2 tiles from the room's edge and
  everything else.
- **Temple** (all numbers a guess). The high altar is 2 to 5 tiles across,
  one tile from the end wall, in the middle. Where a door or the stairs are in
  the way it stands at the other end, or the hall has none; at least half of a
  floor's halls have one. It takes no offerings, unlike a shrine's altar. The
  pillars stand 3 tiles apart, about a quarter of the hall's width from each
  long wall, but not next to a door.

- **Creatures of the mixed themes.** Exactly three of the floor's six main
  types come from its two groups (guess); the other three, the guardian and the backfill can be
  anything. Budgets are the same as in Halls. If no creature of the groups
  fits a budget, anyone does.
- **On foot.** Every room, door and the stairs can always be reached on
  foot. Doors, the tiles beside them and the tiles around where you arrive
  are plain floor, the stairs room and at least two dead-end rooms have no
  water, chasm, plants or embers, and everyone starts on plain floor or in
  tall plants. No way on ever leads over embers.
- **Islets.** A floor may have one islet in its deep water or chasms, with
  one extra piece of gear or consumable. The rest of the loot is as usual.

| | Shallow water | Deep water | Chasm |
| --- | --- | --- | --- |
| Drawn | `-` light blue | `-` dark blue | `:` violet |
| Who can cross | Anyone | Swimmers and fliers | Fliers |
| Effect | 20 slower unless you swim or fly; puts out Burning | Puts out Burning | - |

- None of them blocks sight or shots. Tombs, trees, grass stems, heaps of
  the fallen, ribs, beds, racks, benches, lumps of rock and broken walls do,
  like pillars.
- **Tall plants** (`¦` green, all numbers a guess). Anyone walks through
  them at normal speed, but nobody sees or shoots past them, and a reach
  weapon doesn't strike through them. The end of a line never blocks, so
  whoever stands at the edge of a patch is seen from outside and sees out,
  and whoever stands deeper sees, and is seen from, only the tiles next to
  them. The same goes for you and for creatures, which may start in them.
  They don't burn. Leaps, missed throws and gas get into them. Loot lies on
  plain floor, but what is dropped in a patch stays there.
- **Embers** (`^` orange, all numbers a guess). Anyone can be on them. On
  stepping onto them, and at the end of each turn spent on them, there is a
  50% chance of Burning at power 1 for 3 turns, scaled by fire affinity as
  usual. Standing still doesn't put Burning out there. Fliers are safe, and
  what lies on them isn't harmed. Knockback, pulls and swaps can put someone
  on them. A creature that burns to death on them scores for you only if you
  put it there (or set it on fire yourself).
- **Who crosses embers.** Creatures with no fire affinity walk round, and
  cross only when nothing else leads to what they are after. A way that
  others are blocking still counts as one. Fleeing and roaming creatures
  never step onto them, and one that ends up there steps off. A clicked walk
  goes round them too, unless you click on the embers or stand on some.
- **Nobody falls.** Knockback, pulls, grabs, charges and swaps stop at the
  edge. A leap clears a gap if it lands on a tile the leaper can stand on.
- **Losing the part half way.** No damage: you may only step to tiles
  nearer to solid ground until you are back on it (guess). The same goes
  for anyone cut off on an islet.
- **Dropped things.** Parts, gear, potions, organs and mulch dropped over
  deep water or a chasm land on the nearest floor. Potions shatter where
  they hit.
- **Creatures.** Creatures that swim or fly cross on their way to you. One
  with no ranged attack doesn't wait over a gap where you can't reach it,
  and guardian creatures never leave the ground, so the seals can always be
  reached.

Who swims and flies is under "Creature rules". The code is
`src/theme.rs`, `src/mapgen.rs` and `src/mapgen/` (one file per theme),
`src/game/terrain.rs`, and the special rules in `src/game/second_life.rs`,
`springs.rs`, `pens.rs`, `garrison.rs`, `hive.rs`, `aerie.rs`, `statues.rs` and
`hunting_packs.rs` (the Haunt's dark is in `actor_vision`).

### Boss floors

Every fifth floor (5, 10, 15 and so on) is a boss floor (Chig, 2026-12-25).
The code is `src/game/boss_floor.rs` and the layout `src/mapgen/colosseum.rs`.

- **Two bosses to choose from.** The stairs above one show two bosses instead
  of two floors: each one's name, what it is and its element. They are always
  of two species, and the same two stay on offer however often you look, also
  after loading a save.
- **The floor.** Five rooms: the one you arrive in, a small room, a shrine, a
  graft room and one big round arena. The small room joins the other four
  (guess), so you can use the shrine and the graft room before the fight.
  What the arena looks like depends on the boss (below), and the stairs are at
  its far end (guess). Nobody lives there but the boss and whatever it calls: no loner,
  no refill creatures. There are rocks, but no gear, potions or organs (guess).
- **Applause.** When the boss dies you hear something like applause, far
  above (Chig). A guardian gets none.
- **The gate.** Nobody sees past the gate (`+`) to the arena. Step onto it and
  you are through, with every ally of yours next to you, and it shuts. It opens
  again when the boss is dead.
- **Followers wait.** Creatures on their way down after you don't arrive on a
  boss floor. Their countdown stands still, and they come on the floor below
  (the countdown is a guess).
- **The stairs** open when the boss dies, and only then: it carries no seal to
  cut off. One that rises again has to stay down.
- **The boss** is made from any creature worth no more than its budget, but no
  brood young, and mutated with what is left (guess). The budget is
  `BOSS_BUDGET_MULT` (2) times that of the floor's mutant guardian: 72 points
  on floor 5, 123 on floor 10. It is always one creature, with a name of its own.
- **Its heads** each have at least 30 + 10 x the floor in max HP: 80 on floor 5,
  130 on floor 10. A flat number is Chig's, so that a boss made from a weak
  creature doesn't die to one blow; these numbers are guesses. A head that has
  more keeps its own.
- **Its mind.** On every head sits a boss mind, an extra worth 30 intelligence,
  so a boss thinks at tier 4 and fights as a tier 3 creature does: called shots, better gear. The
  mind can be hit, and a boss that loses it is only as clever as its own head
  (guess). A boss never avoids you, never breaks off to heal (but for a mythic
  beast's springs), never digs in once the gate is shut and never leaves its
  arena (guess).
- **What you get.** Whatever drops from its body, as from any creature, and one
  unique item. Once you have had all eight, a masterwork item instead (guess).
  It scores double. A head of a boss that you take is an ordinary one: no
  extra HP, and the mind rots.

Each type of creature has an arena and a gimmick of its own (Chig). The code is
`src/mapgen/arenas.rs` and `src/game/boss_gimmicks/`; every number is a guess.
The log says what to look out for when the gate shuts.

- **Arthropods: a nest pit.** Eight eggs ring the pit. Every 8 turns of the
  fight one hatches into a plain arthropod, the same kind all fight, worth at
  most half of the floor's low budget. Walk into an egg to smash it, which
  takes a turn. Nothing hatches once the boss is dead.
- **Mundane animals: a fighting pit.** Bars all round and no pillars. Each time
  the boss loses a part it gets 4 faster and deals 1 more damage a hit, up to
  four times.
- **Undead: a sunken graveyard.** Rows of tombs with shallow water between
  them. Every 10 turns one of the arena's six dead climbs out by a tomb: a
  plain undead under the same limit as a hatchling. The boss itself rises once
  more after its first death, at half HP, unless a rule of its own already
  raised it.

- **Dinosaurs: a ring of pillars and giant bones.** Every 10 turns it charges
  in a straight line at where you stand, from any distance. The charge hits one
  part hard and knocks you back 2 tiles. Step aside and it runs on: it smashes
  the first pillar or bone in its way and stops there, or runs into the wall
  and is stunned for 2 turns.
- **Dragons and serpents: a hoard hall.** Four chasms or four deep pools, and
  pillars. Every 7 turns, if it sees you, it breathes a cone 7 tiles long that
  hits three of your parts. Pillars stop it.
- **Celestials: an open temple.** Two rows of pillars and no roof. Every 5
  turns stars fall in one of four patterns over the whole arena.

- **Mythic beasts: a grove.** Three springs, each among trees. Under 75% of its
  HP the boss breaks off and bathes in the nearest one, which mends its most
  hurt parts, as any spring does, and runs dry. Step into a spring to drain it
  first, hurt or not.
- **Humanoids: a gladiator arena.** Four racks, two with a weapon and two with a
  launcher and its ammo, made on that floor. From 4 tiles off the boss goes for
  a launcher, from 2 tiles or nearer for a weapon, if a rack is close enough
  and its hands do better with it. What it lets go of goes on the rack. Walk
  into a rack to take what it holds, which takes a turn.
- **Oddities: a floor with six glowing plates**, one for each element, and
  pillars. Every 6 turns the boss turns to the element of the lit plate, and
  the next one lights up. It keeps its wounds. Parts that give a status of
  another element stay as they are.

A charge, a breath and falling stars are marked one turn ahead: the tiles
light up, and a tile that is safe is never more than a step away (the boss
waits until there is one). They do more damage on deeper floors, less the
part's armour, and are of the boss's element. A dinosaur or dragon stands
still while it gets ready, and stunning or pushing it then stops the blow. No
boss flies or swims, so you can always get at it.

The boss and its helpers never fight each other, not even after a stray blow.

### Fights that drag on

A boss's arena and the aliens' places have no way out, so a fight there always
ends (Chig, 2026-12-26). The code is `src/game/drawn_out.rs`.

- **When.** After 50 turns in which neither you nor what you have to kill got
  worse off (a new lowest total HP), or after 500 turns of fighting in any case
  (guess). A side that gains 10 HP or more in a turn is measured afresh (guess).
- **What.** Every hit does at least 1 damage, whatever armour, element or
  resistance it meets, and 1 more every 10 turns. It goes for both sides and
  everyone else there: blows, shots, stars, a boss's marked blows, and being
  crushed or digested. Misses still miss, and an attack that never does
  damage (a web) still does none.
- **How you know.** Five turns before, the aliens who watch start to boo, a
  jeer every turn, from behind one-way glass (Chig). Only a mind of tier 3 or
  more can tell it is glass: to others it sounds far away or behind a wall
  (Chig). What they shout is in their script, that they boo is
  not. Hurt someone in time and they calm down. Then a thick red mist fills
  the arena (Chig), and the sidebar shows the least damage under the floor's
  name. It lasts until the fight is over.

Everywhere else armour can stop a hit completely, for good (Chig, 2026-12-23).

### Feeding the floor

When you have picked a boss at the stairs, you may feed its floor mulch
(Chig, 2026-12-25). It is always optional. The code is
`src/game/feeding.rs`, the picks are in `src/game/boss_picks.rs`.

- **Three levels.** A level costs 300 mulch times the floor's number: 1500,
  3000 or 4500 on floor 5, twice that on floor 10. It lasts for the boss floor
  and the four after it. At the next boss floor you choose again.
- **What it does to creatures.** Everything that belongs to the floor, the boss
  and later arrivals too, gets +4, +8 or +12 accuracy and +80%, +160% or +240%
  damage, but only against you and your allies. The damage is added to the roll
  of a blow, a shot, a called star or a boss's marked blow, before armour; auras, thorns, digestion
  and statuses stay as they are (guess). No creature has more health and there
  are no more of them. Your allies, aliens and whatever followed you down the stairs are
  not fed, and a part you cut off is an ordinary one.
- **What you see.** The sidebar shows the level under the floor's name, and
  creatures look redder: a quarter of the threat scale a level (guess).
- **Score.** Kills on a fed floor score 1.25, 1.5 or 2 times as much. A boss's
  own double comes on top.
- **Better gear.** Gear made on a fed floor has one affix more, whatever the
  level, up to a masterwork: what lies there and what its creatures wear and
  carry. A vault's prizes stay one step above the rest (guess). Uniques, rocks,
  ammo and the weapons a species is born with stay as they are. The rooms and
  the creatures are those you would have met unfed.
- **Picks.** A dead boss gives one pick a level from its body as it was at its
  best, whatever the fight did to it. You get the part fresh, at full HP, in
  your pack, or at your feet if the pack is full. Each part can be picked once
  (guess), and a pick takes no time (guess). Its mind is not on offer, and a
  picked head is an ordinary one.
- **Something strange.** A fed boss also wears one part a level that was never
  its own (Chig). The log says so when the gate shuts. The part dissolves when it
  comes off the boss, but is among the picks. The rest of the boss is what it
  would be unfed.
- **The corpse waits** until your last pick, and then rots or drops as any
  other, without the parts you picked (guess). You can close the screen and come
  back to it on that floor. Picks you leave behind when you take the stairs are
  gone (guess); the game shows them once more first.

### The two alien fights

Alien parts belong to someone (Chig, 2026-12-25). Wear enough of them and
their makers want to see you fight. The code is `src/game/alien_fights.rs`,
the places are in `src/mapgen/alien_places.rs`.

- **What brings them.** At 3 alien parts grafted on you, the next open stairs
  lead to **The proof**, and nowhere else. At 6 they lead to **Freedom**.
  Every kind of part counts, extras too, but not one you only carry. What
  counts is the most you have worn at once, so taking one off changes nothing
  (guess). With one part missing, the log says so once: "Something far away
  turns to look at you."
- **A stop between two floors.** It has no floor number, and the stairs behind
  it offer the same two floors or bosses as before. A boss floor is never
  skipped. The proof always comes first, and a numbered floor always lies
  between the two (guess).
- **Five aliens a run.** Two wait in The proof and the other three in Freedom,
  all at once. They are worth 2 and 3.5 times the budget of the floor's mutant
  guardian, shared among them (guess). There are never any others.
- **The places.** The proof is a bare white room with four pillars and five
  cameras. Freedom is the round hall of a saucer, with machines to hide behind
  and a glass gallery all round. You arrive at one end, the aliens stand at
  the other and come for you at once. There is no loot, no stairs and nobody
  else.
- **Who comes along.** Allies next to you do. Creatures that follow you down
  wait and arrive on the next numbered floor (guess). Feeding doesn't
  strengthen aliens, and lasts just as long.
- **When all of them are dead** every part of you heals to full, harmful
  statuses go, and the stairs open. What they wore and carried is yours, but
  their own parts dissolve.
- **Criminal chips.** Each alien leaves the chip from under its skin where it
  dies (Chig, 2026-12-26). It is junk like any other ("Junk" under
  "Items"). At tier 4 it gives the alien's name, two or three crimes, which
  no other alien of the run shares (guess), and the punishment, always death.
- **Cameras and speech.** Look at a camera, or walk into it for free, to read
  what it says. Aliens talk while they fight, and what they say is always
  true: which part they strike at next, or that a blow hurt their core. All
  of it is in their script (see "The aliens' script").
- **The offer after Freedom.** You are healed, and before the stairs open the
  aliens make you an offer. There are four, and your intelligence tier picks
  which (Chig): tier 1 becomes a weapon dropped on unruly worlds, tier 2
  serves a captain, tier 3 is sent home to rule Earth, and tier 4 joins them.
  Take it and the run ends as a victory. Turn it down and the stairs open: the
  dungeon goes on as before, and none of the five ever comes again. Nothing else
  can be done until you answer. The texts are in `src/game/endings.rs`.

### Final offer

Those who refuse may be asked again, by the conquerors this time (Chig,
2026-12-27). The code is `src/game/final_offer.rs`.

- **What brings it.** Turn down the offer after Freedom, then beat two bosses in
  a row on floors fed to level 3 (see "Feeding the floor"). A boss fed less
  starts the count again. If you wear at least 6 alien parts as you leave the
  second one (guess), the only way down is **Final offer**; with fewer, the next
  boss fed to level 3 gives another chance (guess). When the first of the two
  dies, the log says "Something far away stops laughing."
- **The bridge of a warship.** It is a stop between two floors like the others: a
  long hall with two rows of consoles and one great window (guess). Nobody
  watches there. A fight that drags on still ends in red mist, but the ship
  gives the warning instead of a crowd (guess).
- **The condemned prisoner.** One conqueror waits there, worth 3 times the
  budget of the floor's mutant guardian (guess). It hits twice as hard as its
  parts would, and its accuracy and speed grow with the floor (guess). It wears one special part, which
  no other creature has, with a rule against whoever fights it. That part breaks
  for good at 0 HP, and then the rule works against its owner. You can't take it.
  The log says in plain words what the rule does the first time it acts, and when
  it turns. The prisoner's death heals you like the other alien fights, and it
  leaves its gear and a chip with one crime on it (Chig).
- **The Sergeant** walks in once it is dead, in the colour of allies, and waits at
  the window. Walk into him to talk, which takes no time. Until you do you can do
  as you please, but there are no stairs.
- **His offer** goes by your intelligence tier at that moment (Chig), so it can
  change between two talks. Tier 1 walks ahead of the fleet, tier 2 becomes his
  second, tier 3 goes home with the empire behind it, and tier 4 rises to lead the
  empire. Take it and the run ends as a victory, with a title of its own in the
  high scores. Turn it down and the stairs open.
- **His summons.** Leave after turning him down and you find it in your pack. It
  takes no room and can't be lost. On open stairs it is one more way to go: back
  to him, as often as you like. The stairs there are open from the start and lead
  to the floors you would have had.

### The aliens' script

The names, effects and attacks of alien parts, the aliens' names and all
they say or write are in a script of their own (Chig, 2026-12-25). Spaces and
punctuation stay. The code is `src/alien_script.rs`.

- **Your mind** decides how it looks. At intelligence tier 1 every letter
  keeps shifting through random symbols. At tier 2 names and small words (up
  to 3 letters, a guess) hold still, while the rest of an effect, its numbers
  and affixes shift. At tier 3 all of it holds still. At tier 4 it is in plain
  words.
- **What holds still can be decoded.** Each letter and each digit has one
  symbol for the whole run; digits turn into capital letters. The next run
  has other symbols.
- **Acceptance** clears up the parts you wear, whatever your mind: at 40%
  acceptance 40% of the letters show as they are (in steps of 5%, a guess),
  and at 100% you read the part in full. Extras gain no acceptance, so only
  your mind helps with those.
- **Attacks** of a part you can't read are in the script too: their name in
  the log, and their name, type and damage in the attack menu and on the body
  screen. So are its abilities. A part's kind, size and HP are always plain,
  and so are the sidebar's lines on what your body can do now (speed, a leap
  that is ready; a guess).

### Special rooms

Floor 1 has one special room; every later floor has one, or two of
different kinds (even odds, a guess). Each is a dead end with exactly one
door, never the start, the stairs or the loner's room, so you can always
walk past it. A floor with too few dry dead ends gets fewer. The log says
what a room is when you first see into it, and the sidebar names it when
you point at its floor. The floor's normal creatures and loot go to the
other rooms, as many as ever.

- **Vault.** Three prizes and one guard. Take one prize (`G` on it) and
  the other two crumble; no creature can take any. Half the vaults hold
  gear: three different weapons, shields or armour, rolled one quality
  step better than usual, with their effects shown. The other half hold
  three loose parts, each one of the best three of a strong creature.
  `V` shows the prizes side by side. The guard's budget is halfway between
  the medium one and the loner's. It is territorial: it stays in its room
  unless something draws it out. A prize you can't carry stays, and so do
  the others.
- **Nest.** A group of one of the floor's low types on 1.5 times a room's
  budget. They guard their room, whatever they are like elsewhere. In it
  lie two of their organs and mulch: 100 on floor 1, growing with the low
  budget (guess).
- **Shrine.** An altar (`_`). Stand on it and press Enter to give it one
  of your parts and see another part get its gift. The part you give must
  be at least 50% accepted and can't be your last head. It is destroyed
  for good: no mulch, nothing to pick up. Its slot stays, what hung from it
  comes loose whole, and what it wore or held falls. The gift is shown
  before you pay: max HP, armour, an elemental affinity or an extra, each
  as likely (guess), about twice what an organ gives. It works once and
  takes a turn (guess).
- **Graft room.** An operating table (`¯`) and nobody guarding it. Stand on
  it and press Enter to choose one of three operations. Each takes 5 turns,
  in which creatures can reach you, and the table works once. Looking and
  backing out are free, and a refused operation doesn't use it up.
  - *Careful graft* (free): swap in a loose part of the same type. It takes
    over all the acceptance of the part it replaces, and its acceptance slot
    with the extra in it. The old part comes off as in any swap. Refused
    when nothing would carry over: extras, and parts at 0% without an
    acceptance slot. Refused for a regrown head with no other head slot to
    go to.
  - *Guided evolve* (its normal mulch): evolve a part and pick which of its
    possible results it becomes. The usual rules hold: 10% acceptance needed,
    one step up in value, acceptance back to 0%.
  - *Reshape a slot* (free): turn an empty slot into a head, structural, limb
    or appendage slot. Extra slots can't be made or changed. Your body
    remembers the new type, and forgets the slots of what grew there before.
    Slot prices don't change. A limb's own end slot becomes a slot of your
    body: it stays when the limb goes, and the next limb there brings its own
    end slot as well.

Vaults, shrines and graft rooms get no backfill creatures. The code is
`src/game/special_rooms.rs` and `src/game/graft_room.rs`, with the screens in
`src/ui/special_ui.rs` and `src/ui/graft_table.rs`.
Losses against guards and nests: `docs/balance/special-rooms.md`.

### Field of view

You see only what is in your field of view: every tile within your vision
range (your best head's vision plus vision from extras) that no wall
hides. Walls that block the view are themselves seen.

- Tiles in view are drawn at full brightness.
- Tiles you have seen before on this floor are remembered and drawn dim.
- Tiles you have never seen are black.
- Creatures are drawn only while they are in view. A remembered tile
  never shows a creature. It shows the loose parts, gear, potions, organs,
  mulch and corpses you last saw on it (and a mimic you took for gear), even if something has taken or
  dropped things there since; look again to see what is there now.
- Pointing at an unexplored tile shows "Unexplored." and nothing else. A
  remembered tile out of view says "not in view".
- Clicking to walk only finds a way over tiles you have explored, round
  embers unless you click on them. It swaps places with allies in its way.

**The stairs' view.** The stairs show everything within 3 tiles of them,
from the moment you arrive and all floor long, as if you had a second eye
there: you see what guards the stairs and cannot miss them. Walls and
pillars block this view as they block your own.

- Those tiles are drawn in view and count as explored, and creatures on
  them are drawn, can be pointed at and can be looked at closely (`V`).
- It is not your own sight. You cannot aim, throw or fire at a creature
  you see only through the stairs' view, it is not listed among the
  threats, it does not stop a clicked walk, and what happens there is
  not logged unless you see it yourself.
- Knowing where the stairs are is not knowing the way: clicking them
  walks there only once the tiles between are explored.
- The `--arena` test hall has no stairs and no such view.

Enemies see as they did before: line of sight within their own vision
(guess). Chig asked to try
this field of view and has not settled how it should work in the long
run, so it lives in one small file (`src/fov.rs`) that is easy to swap.

### Stairs

Each floor has one staircase down and none up.

- **Descending.** Stand on the stairs and press `>` or `Enter`. It takes 1
  turn. Off the stairs, or while the stairs are sealed, the key is refused
  with a message and costs no turn.
- **Two floors.** Open stairs show two floors to pick from (Chig): each
  one's theme, what it is like and who lives there, but not its special
  rooms, its loot or how hard it is (guess). `1` or `2`, a click, or
  Up / Down and `Enter` goes down; `Esc` stays, at no cost. The same two
  stay on offer however often you look, also after loading a save. The menu
  is `src/ui/stairs_menu.rs`; the roll is `theme::on_offer`.
- **Seals.** The stairs stay sealed until every seal on the floor is
  gone (see "Guardian and seals"). The `>` is orange while seals remain and
  cyan when the stairs are open. The stairs are in view from the start
  (see "The stairs' view"), so the sidebar heading "Floor N" always
  shows their state next to it ("Stairs sealed:
  2 seals left", "Stairs open"). Stepping onto the stairs logs whether
  they are sealed.
- **Parts left behind.** When you descend, every loose part lying anywhere
  on the old floor, seen or not, rots into 50% of its full mulch value,
  which is added to your mulch. The halves are summed and rounded once,
  and the log says "N parts left behind rot into M mulch." Parts you
  carry come with you.
- **Gear left behind** on the floor is destroyed. Mulch piles left lying
  are lost (guess).
- **Two bosses.** Above every fifth floor the stairs offer two bosses
  instead (see "Boss floors"), and then ask how far to feed the floor (see
  "Feeding the floor").
- **One way down.** With enough alien parts on you the stairs lead to the
  aliens first (see "The two alien fights" and "Final offer").
- **Followers.** A follower is a creature that comes down the stairs after
  you. Every creature of intelligence tier 3 that is still alive when you
  descend becomes one; nothing else follows. Each has a countdown in your
  turns: its walking distance to the stairs x 100 / its speed, rounded up
  (guess), so a speed 100 creature needs one turn per tile. The countdown
  starts once you have stood in a room other than the one you arrived in.
  At 0 the creature appears at your arrival point, or the nearest free
  tile, and the log says "The X followed you down." even if you cannot
  see it. It keeps its body, gear and mulch. If you descend again while
  it is still on its way, it keeps following, with the walk across the
  floor you just left added to its countdown.
- **Death screen.** It shows the floor you reached. Score is still kills
  only. A victory has a screen of its own, and stands out in the high scores.
  It is worth no extra score (guess).

### The creatures on a floor

Every floor generates its own creatures. Two terms:

- A **template** is one of the 102 species, used as the starting body.
- A **type** is a creature generated for one floor: a template plus
  whatever its mutation budget bought (see "Mutation"). Every copy of a
  type on a floor has the same body, name and glyph. This is not the
  prey, neutral or predator "species type" used for temperament.

Budgets are in points, the same points that parts and kills are worth (a
human is 10).

**The six main types.** Each floor rolls six:

| Types | Budget | Notes |
| --- | --- | --- |
| 3 | low | Same template budget, three different mutation budgets (below) |
| 2 | medium | |
| 1 | loner | The highest budget. The **loner** is a type that appears exactly once on the floor, alone in a room, and is always aggressive |

The low, medium and loner budgets for floors 1 to 3 are `FLOOR_BUDGETS`
in `src/game/floors.rs`. They come from the budget sim described in
`docs/balance/floor-budgets.md` and are still being tuned, so they are not quoted here.
From floor 4 on, every budget is `FLOOR_GROWTH_BASE` (floor 2's budgets
before 0.4.8 made floors 2 and 3 easier) x (1 + 25% for each floor past 2)
(guess, for playtesting): Chig's view is that player power
past floor 2 cannot be predicted and needs real play.

Each type picks a random template whose own point value is 30% to 100%
of the type's budget; the rest of the budget is spent on mutation. On deep
floors, where 30% is more than nearly any species is worth, 75% of the
strongest species' value is enough (guess). If no species fits, it takes the closest one below the budget (guess). A weak
template in the loner slot, such as a rat, still gets the whole loner
budget, so it comes out heavily mutated. On floor 1 the low types may
have little or no mutation.

The three low types have three different **mutation budgets** (Chig):
each picks its template against the low budget, then spends 0%, 50% and
100% of what is left on mutation (`LOW_MUTATION_SHARES`, guess on the
shares). The first is always a plain template, so it is the cheapest and
comes in the biggest groups.

Only the loner may reach intelligence tier 3, and only from floor 3 on
(Chig, 2026-12-21; the mutant guardian of floors 1 and 2 can't either). Any
other type that comes out at tier 3 is rolled again, up to 50 times (guess on the number).

A type behaves by the temperament its template species rolled for the
run (guess), with the usual tier rules on top. The loner is always
aggressive.

**Room encounters.** The start room is empty (guess) and the stairs room
holds only the guardian. One other room, picked at random, holds the loner.
Every remaining room holds one encounter: copies of a single type (guess:
one type per room) picked at random from the five low and medium types.
Only the loner is certain to appear; a low or medium type that no room
picked is not on the floor.

The number of copies comes from the **room budget** alone, and every
room on a floor has the same one (Chig):

- room budget = 2.5 x the low budget (`ROOM_BUDGET_MULT`, guess, from the
  sim: a room of any low type is then about as hard as one medium type).
  From floor 3 on the 2.5 grows 10% per floor past floor 2 (floor 3 2.75x,
  floor 4 3x; `ROOM_BUDGET_GROWTH`, guess), on top of the low budget's own
  growth, so deeper rooms hold bigger groups;
- copies = room budget / the type's points, rounded down, at least 1.

So a cheap type makes a bigger group than a dear one: on floor 1 a low
type comes in twos and threes, and a medium type alone. What the group then does follows its
temperament: territorial creatures guard the room, roaming ones start
there and wander, skittish ones flee, aggressive ones hunt.

**Guardian and seals.** The **guardian** is the encounter in the stairs room. Half
the time it is a single creature: one of the six main types, picked at
random and mutated further until it reaches the mutant guardian budget. The
other half it is a swarm: as many copies of a random main type as the
swarm guardian budget buys, as far as the room has space. The two budgets are
`GUARDIAN_BUDGETS` (floor 1: 12.5 mutant, 27 swarm, lowered in v0.4.6 to make floor 1 about half as deadly; floor 2: 20.5 and 46; re-searched in v0.3.4),
found by the sim so either kind is won about a third of the time; from
floor 3 they grow like the other budgets. (They were both 2x the loner,
which made a mutant guardian won 21% of the time and a swarm 61%.)

Every guardian creature carries a **seal**: an extra part that does nothing
but lock the stairs (6 HP, size 2, guess). It sits on the torso, or on
the root head of a body with no torso. Its info line reads "Seals the
stairs", and pointing at the creature shows "Guardian: carries a seal".

- The stairs open when every seal on the floor is gone. A seal goes when
  its creature dies for good, or when the seal itself is severed or destroyed, so
  you can open the stairs without killing the guardian.
- A seal crumbles when it comes off ("The seal crumbles to dust."). It
  never drops as a part, cannot be grafted, and gives no mulch (the mulch
  part is a guess).
- When the last one goes, the log says "The last seal is gone: the stairs
  are open." even if it happened out of your sight (guess).
- The seal adds nothing to the creature's points.
- Guardian creatures are territorial to the stairs room, whatever their
  template's temperament (guess). A guardian at intelligence tier 3 hunts
  and picks its fights, like every tier 3 creature.

**Backfill.** The **backfill** type is a seventh, weak type that refills
rooms you have emptied. Chig's purpose for it: if you take too long on a
floor, tier 3 creatures get slowed down and get something to kill, graft
and mulch. It uses the lowest-tier template among the floor's six (the
cheapest of them if several share that tier), with a mutation budget of
only 10% of its points (guess), so it is rarely mutated at all.

- Every 100 of your turns on a floor, one backfill creature spawns in a
  random room that is cleared and that you cannot see any tile of with
  your own eyes. It never appears on a tile the stairs' view shows.
- A room is cleared when no living main-type creature belongs to it. A
  creature belongs to the room it spawned in, wherever it has wandered
  since (guess). The start room counts as cleared from the beginning, and
  the stairs room counts once every guardian creature is dead (guess).
- At most 3 backfill creatures are alive per room.
- Backfill creatures are bound: they never leave the room they spawned
  in (see "Temperament").

**On the map.** A generated creature shows its template's letter, as a
capital when its body is size 4 or more and bold at size 5. Its colour is
still its threat colour: its strength against yours when you entered the
floor. Your allies are blue instead (Chig), also in the sidebar. Pointing at it shows its name, "Guardian: ..." or "Loner: hunts alone"
where that applies, and a "Mutated: ..." line with its three biggest
changes ("+N more" for the rest).

**One letter, one species** (Chig, 2026-12-22). When a floor picks its six
main types, a type whose letter another already has (in either case) is
picked again, up to 50 times (guess). The backfill type and a mutant guardian
keep the letter of the type they come from, and creatures that no floor
picked (followers from above, young, stitched horrors) can still share one.
A creature carrying a seal has a small gold corner at its top left.

### Mutation

A type starts as its template's body and spends the rest of its budget on
random mutations. Each try picks one of the kinds open to it at that
moment, with equal weight (guess). It stops when 20 tries in a row find
nothing affordable (guess), or when less than 0.5 points is left, which is
the cheapest part there is.

| Kind | What it does | Cost |
| --- | --- | --- |
| Part swap | One part becomes a better part of the same category from the full part catalogue (every species' parts, and the human ones). An arm stays an arm and a foot stays a foot | The point difference |
| Added part | A new slot is grown and filled with a head, a limb, an appendage or an extra from the catalogue | The part's points; the slot is free (guess) |
| Full conversion | Every part except the heads is replaced by the body of a higher-tier species, the donor: a "dragon rat" is a rat head on a dragon's torso, legs and wings | The converted body's points less the template's, plus a 0.5 surcharge (counted in the type's points). Never for the backfill type |
| Starting acceptance | Parts start with acceptance above 0% | The points the acceptance bonus adds (guess): a 1-point part at 50% has a +10% bonus and costs 0.1 |

Rules:

- **The root head never changes.** It is never swapped or upgraded, and a
  conversion keeps every head the template had.
- **Swaps are upgrades only** (guess). Nothing is ever swapped for a
  cheaper part.
- **Where added parts go** (guess). A head goes on a torso or on the root
  head; a limb on a torso; an appendage on a limb that has none, or on
  any limb once they all have one; an extra on a head or a torso. A new
  limb comes bare: its hand or foot is a later roll.
- **Extra heads.** There is no cap and no added cost, but they get
  rarer. When the category of an added part is rolled, limb, appendage
  and extra weigh 1 each and a head weighs 0.5 for a one-headed body
  (guess), halved for every head the body already has past the first.
  An added head is the creature's own kind of head half the time and any
  head in the catalogue otherwise (guess). More heads mean more intelligence, as
  for any creature.
- **No extra twice** (guess). A creature never gets a second copy of an
  extra it already has.
- **Conversion comes first or not at all** (guess). Only a template with
  no other mutation yet can be converted. The donor is picked evenly
  from the higher-tier species the budget can afford (guess). The
  template keeps its heads and its glyph letter, the heads are raised to
  the size of the donor's own head (guess), and the creature's size class
  follows its new body, so a dragon rat can be a capital `R`. After a
  conversion there are no swaps: what is left of the budget buys more of
  the donor's own kinds of limb, appendage and extra, and more of the
  template's own head (guess).
- **Acceptance is the small change.** Only when nothing else fits does
  the remainder buy starting acceptance, in steps of 25% on random
  parts, up to 75% a part (guesses). Extras never get any.
- **The guardian form** of a type keeps every part it has and mutates on from
  there. A type that had no mutation at all may still be converted as a
  guardian.

**Names.** A mutated type is named for its biggest change:

- more heads than its template: "two-headed rat";
- a conversion: the donor's name in front, "dragon rat" (and "two-headed
  dragon rat" for both);
- otherwise the costliest single swapped or added part: "horse-bodied",
  "dragon-legged", "clawed", "winged" and so on.

A type with nothing but starting acceptance keeps its species name.

An element pick goes next to the species (or donor) name: "fire rat",
"winged fire rat". A name that already holds an element word swaps it
instead (Chig, v0.3.5): a water giant fire ant is a "giant water ant", a
fire stone golem a "fire golem", a metal rock kraken a "metal kraken".
Stone and rock count as earth, iron as metal; the same element keeps the
species name. The species' own name is swapped first, then the donor's.

**Personal names** (v0.3.5, `src/names.rs`). Each floor's loner and a
mutant guardian get a name of their own after their type, "the winged fire
rat Grishak"; every other creature goes unnamed (Chig). The copies of a
swarm guardian share a name for the whole pack, "Grishak's pack" (v0.5.12),
which the hover panel and the close-up (V) show; the log keeps their
plain name. A disguised rakshasa hides its name with its species.
Names are built from syllables in a voice that fits the creature:
hollow for the dead, lofty for intelligence tier 3, hissing for
serpents and reptiles, clicking for giant bugs, shrill for birds and
other fliers, guttural for every other beast. Each name has its own
random stream (the run's seed, the floor and loner or guardian), so naming
moves no other roll and a floor's names are the same however the player
got there; no two creatures on a floor share one.

**Points.** A mutated creature is worth the real point total of its body,
so mutated kills score more. Starting acceptance is paid for from the
budget but is not counted in the points (guess), and neither is a seal.

### Known gaps

- **Many-limbed bodies.** Large budgets can produce bodies with a great
  many limbs. Nothing caps this yet.
- **Deep floors.** The budgets of floors 1 to 3 were set with the balance
  sims; past those they grow at a guessed rate.

### Numbers Chig decided

Decided by Chig, so not guesses (the
guesses are marked `GUESS` in the code; `scripts/list-guesses.sh [path]`
lists them):

| Constant | Value | Meaning |
| --- | --- | --- |
| `CANVAS` | 120 tiles | Floors are built on a 120x120 canvas, then cropped to the rooms plus 1 tile of rock |
| `ROOMS_MIN` / `ROOMS_MAX` | 12 / 20 | Rooms per floor |
| `ROOM_SIDE_MIN` / `ROOM_SIDE_MAX` | 6 / 20 tiles | Sides of a room's box |
| `SHAPED_ROOM_CHANCE` | 25% | Rooms that are circles or triangles, half each (Chig OK) |
| `WALL` | 2 tiles | Rock between neighbouring rooms |
| `FACING_MIN` | 4 tiles | How long two rooms must face each other to be neighbours |
| `DOOR_MIN` / `DOOR_MAX` | 2 / 4 tiles | Door width |
| `LOOP_DOOR_CHANCE` | 25% | Chance of a door between neighbours the spanning tree left unjoined |
| `PILLAR_ROOM_AREA` | 120 tiles | Rooms this big get pillars (Chig OK) |
| `PILLARS_MIN` / `PILLARS_MAX` | 1 / 4 | Pillar blocks per large room, each 1x1 to 2x2, 2 tiles clear all round (Chig OK) |
| `GEAR_ROOM_SHARE` | a third | Share of rooms with one piece of gear |
| `LEFT_BEHIND_MULCH` | 0.5 | Share of its full mulch value a part left on a floor gives when you descend; gear left behind is destroyed |
| Main types | 3 low, 2 medium, 1 loner | The six types per floor; the loner spawns once, alone, always aggressive |
| `TEMPLATE_MIN_SHARE` | 0.3 | A template is worth 30% to 100% of its type's budget |
| `GUARDIAN_BUDGETS` | floor 1: 17 / 43.5; floor 2: 20.5 / 46 (21 / 46 and 21.5 / 49 in v0.3.3; 17.5 / 40 and 18.5 / 47 before) | Mutant and swarm guardian budgets, from `sim_guardian_search`; the guardian is a single mutant or a swarm, 50/50 |
| `ELEMENT_STATUS_CHANCE` | 15% | Chance that a landed elemental hit puts on its element's status (`src/game/element_fx.rs`); power 2 for 3 turns, lightning numbs the struck part for 4. Checked with the elemental conversion sim: an element point now costs the player about 0.4-0.7 logit (wolf), in line with ordinary mutation |
| Status affinity curve | 5% first point, 0.5% less each, 1% floor | `STATUS_FIRST_STEP`, `STATUS_STEP_DROP`, `STATUS_MIN_STEP` (`src/element.rs`); Chig set the shape, the steps are guesses |
| `PT_AFFINITY` / `PT_LIGHTNING_AFFINITY` | 0.15 / 0.25 per point | Were 0.25 / 0.5. A body's element total is rounded up once to 0.5 steps, not per part |
| Name middle syllable | 33% | Chance a personal name gets a middle syllable between its start and end (`src/names.rs`) |
| `CONVERSION_SURCHARGE` | 0.5 | Points a full conversion pays on top of its cost (`src/mutate.rs`) |
| `POINT_WEIGHTS_*` | per category, fitted | Part prices are `1 + Σ weight x (stat - human part's stat)`, fitted on creature-side duels (v0.3.4). Torso: HP, redirect, size, armoured; slot count measured about 0 and is not priced. Arms barely fit (R² about 0) |
| `POINT_FLOOR` | 0.25 | Least a non-extra part is worth (was 0.5); body totals add in 0.25 steps |
| `SIZE_TORSO_WEIGHT` / `SIZE_APPENDAGE_WEIGHT` | 0.7 / 0.5 | Size class weights (`src/body.rs`; Chig chose the formula) |
| `ROOM_BUDGET_MULT` | 2.5 | Every room's encounter budget is this many times the low budget |
| `ROOM_BUDGET_GROWTH` | 10% a floor | From floor 3 on, the room multiplier grows this much per floor past floor 2 |
| `LOW_MUTATION_SHARES` | 0, 0.5, 1 | Share of its leftover budget each low type spends on mutation |
| `ROCKS_PER_ROOM` | 2 | Rocks in every room of each floor, the start and stairs rooms included (Chig OK) |
| `STAIRS_VISION` | 3 | How far the stairs show what is around them, all floor long (Chig OK) |
| `ROCK` | 1-3 blunt, range 1-5, durability 20 | The rock's throw stats |
| `BOSS_FLOOR_EVERY` | 5 | Every floor this divides is a boss floor |
| `BOSS_BUDGET_MULT` | 2 | A boss is worth this many times the floor's mutant guardian budget |
| `BOSS_SCORE_MULT` | 2 | Killing a boss scores this many times its points |
| `FEED_PRICE` | 300 | Mulch a feeding level costs, times the boss floor's number |
| `FED_ACCURACY` / `FED_DAMAGE` | 4 / 80% | What a feeding level adds to creatures' accuracy and damage |
| `FED_SCORE` | 1.25, 1.5, 2 | What kills score on a floor fed to level 1, 2 and 3, times their points |
| `BACKFILL_TURNS` | 100 turns | A backfill creature spawns every this many of your turns |
| `BACKFILL_MAX_PER_ROOM` | 3 | Backfill creatures alive per room at most |
| `HEAD_HALVING` | 0.5 | Each head past the first halves the chance of rolling another (12 heads is about 1 in 2,000) |

Also Chig's, where the rest of the row is a guess: a third of the rooms
get gear (how the third is rounded is the guess); each head past the first
halves the chance of rolling another (`HEAD_HALVING`; the 0.5 weight of
the first is the guess).

## Creatures

The species are the templates that each floor's creature types are built
from (see "The creatures on a floor"); a creature you meet may have more
or better parts than its species. Killing a creature scores its points
and leaves a mulch pile. Nothing spawns to replace it.

Each species has a **tier**, from 1 (the rat, cat, small dog and giant
beetle) up to 5 (the dragon). The tier no longer decides when a species
can appear: any species can be a template on any floor where its points
fit a budget. The tier still matters in three places: a full conversion
only takes a donor of a higher tier than the template, the backfill type
uses the floor's lowest-tier template, and the `--arena` test hall starts
with 2 random tier 1 creatures.

Every animal is built head-first: the head is the root of its body and the
torso hangs from the head. A blunt hit on an animal's torso keeps its 10%
extra on the torso rather than spilling onto the head, and a blunt hit on
the head takes the 10% extra on the head.

On the map a creature shows the first letter of its species (so cat and
crab are both `c`), coloured by threat on a green, yellow, red scale from
its strength against yours when you entered the floor. Pointing at it
names it in the sidebar with a threat word: weak (green side), even, or
strong (red side). A creature of size class 4 or more shows a capital
letter, and one of size class 5 is drawn bold as well.

Speed, evasion and points are worked out from the parts (a human body has
speed 110 and evasion 6).

**Species types.** Every species is prey, neutral or a predator. The type
only sets the weights for the temperament a species rolls at the start of
a run (all creatures of a species share it for that run):

| Type | Skittish | Roaming | Territorial | Aggressive |
| --- | --- | --- | --- | --- |
| prey | 60 | 25 | 10 | 5 |
| neutral | 20 | 35 | 30 | 15 |
| predator | 5 | 20 | 25 | 50 |

Each species' type is a guess set in its roster row (`Species::diet`):
plant eaters and small things that mostly get eaten are prey; omnivores,
scavengers and big or armoured grazers that stand their ground are
neutral; hunters are predators.

Every species, with its stats, parts and extras: `docs/creatures.md`
(generated: `cargo test --release dump_creature_docs -- --ignored`).

Notes on why individual creatures deviate from the design:
`src/creatures/<group folder>/NOTES.md`.

### Creature rules

What creature parts do in play. Each rule sits on a part as data
(`ExtraEffect`, `AttackDef`, `NaturalRanged`), so a mutant can roll it
and you can graft most of them; the part info panel says what a part
does, and the log and hover panel say when a rule fires.

#### Extras that attack and move

Extras can attack. An extra with an attack of its own (tusks, antlers,
forceps, a tail, a horn, a trunk) joins every bump, after the limbs and
the head. New extra effects, each shown in plain words in the part info
panel:

- **Knockback** (beetle horn): each hit of the horn pushes the target 1 tile
  straight away from the attacker, if that tile is free. A knocked-away
  target ends the bump (the rest of the attacks can't reach).
- **Charge** (curled horns +3, bull horns +5 and knockback, the boar's
  charging tusks +1 and a bleeding wound): after 2 or more
  one-tile steps in the same direction, the next bump's first hit deals the
  bonus ("The bull charges!"). Any other action (a turn, a wait, an attack,
  a leap) ends the run. The sidebar shows "Charging" when one is ready.
- **Leap** (resilin pad: up to 4 tiles every 6 turns; a giant
  grasshopper's jumping legs: 2 every 3; a frog's: 3 every 5): one action
  moves several tiles. The leap sits on the part that does it, so it is
  lost with that part, and several leaping parts on one body give one
  leap, the longest. Enemies leap to close in when that
  beats walking; you press `J`.
- **Swims** (flippers, webbed feet and hands, water gills, fish tails; for
  water creatures without any, a part they do have, such as a frog's
  legs). One working part is enough: the whole body crosses deep water and
  shallow water doesn't slow it.
- **Flies up to size N** (wings). One working part is enough, if the body's
  size class now is N or less: it crosses water and chasms. Small, insect
  and bat wings carry up to 2, ordinary feathered and leather wings 3,
  great wings 4. The roc, simurgh, ziz, dragon, bakunawa, yinglong and
  dracolich have wings of their own that carry 5, on any body. Beetle, stub
  and hopper wings don't fly. Flying doesn't dodge attacks. Neither rule
  adds to a part's price. See "Themes and terrain".
- **Reach** (sticky tongue): a natural ranged attack with range 2. Frogs
  lash from 2 tiles (or adjacent, having nothing else) and hop closer when
  out of reach; you use it from the `T` menu.
- **One-shot** (barbed stinger): stings for 4-7 once; on its first hit it
  tears off (destroyed, nothing drops). A miss keeps it.
- **Heal on hit** (unicorn horn): each hit heals its owner 2 HP.
- **Hand** (elephant trunk): the trunk holds weapons like a hand (grip 3),
  carries 2 and slams with every bump. The elephant's tusks are a second
  extra on its head and gore with every bump.

#### Reactive extras

Extras that answer being hit, hitting, killing or being hurt, or work on a
timer. "Hurt" thresholds count the body's heads and torsos only, so lost
limbs don't hide damage. Effects: thorns (melee attackers take damage),
lifesteal (heal per sharp hit), feeding (heal per kill or part torn off),
faster regeneration, low-HP triggers (curling plates, cerci, moon blood,
dorsal spines), armour rules (loose skin's first hit, acid membrane
against sharp hits, standing still behind stone wings or spines), a
detachable tail that takes one hit, a retracting neck that can't be aimed
at, and a caterpillar cocoon. Active ones show in the sidebar ("in a
cocoon (2 turns left)").

#### Statuses

Statuses work on any creature, you included: poison and bleeding (damage
each turn), slow, stun and sleep (lost turns; any key passes a stunned
turn), accuracy down and hesitation. The sidebar lists yours with turns
left, and hovering a creature shows its own. Statuses refresh rather than
stack, keeping the stronger. Besides those: **burning** (damage each turn
to a random part; a turn standing still puts it out) from fire attacks
(drake, chimera, kitsune, dragon, will-o'-wisp, bombardier beetle,
cerberus) and from touching a salamander or a phoenix; **frightened** (a
chance each turn to spend it stepping away) from the lion's and the
tyrannosaurus's roar, the harpy's shriek and the wendigo, lich and
dullahan; **weakened** (less damage a hit) from the lich's withering
hands; **exposed** (more damage from every hit) from the ooze's acid
membrane; **blinded** (less vision, and less accuracy on every attack:
half the power, rounded up, at most 4) from the rock kraken's ink gland.
Natural ranged extras (web, spray, scent, fairy dust, gaze, fire, fox
fire, spike volley) fire from the `T` menu with a cooldown or a few shots
that regrow; creatures use them when in range and sight. Auras (mane, glow
lantern, tymbal) work on enemies near the owner; bursts (shriek) and the
mandrake's root scream hit everything close.

#### Natural shots

Natural ranged parts (a web, a spit, a breath, a volley) use the same
rules as the spider's web: the enemy fires when the shot is ready and you
are in range and in sight, then it recharges; grafted onto you, the part
fires from `T`. A shot with no damage carries only its status. An enemy
fires a ready shot even at 1 tile instead of bumping.

#### Venom

A part whose own attack carries venom (`ExtraEffect::StrikeInflict`) puts
its status on whatever that attack hits in melee; its info line says so
("its hits: poisoned (1 damage a turn) for 3 turns, its attack joins every
bump"), and the log names the part ("You are poisoned by the giant wasp's
venom stinger"). It works for you too once you graft a stinger on.

#### Serpent bodies and many heads

A structural part can slither: a serpent body (snake, basilisk) or a
naga's serpent tail has its own speed and evasion, and counts as one more
leg (sorted in with any real legs, so past the second it counts x0.6,
x0.36, ...). Human and animal torsos have none, so nothing else changes.
A legless body still crawls at 50 plus whatever slithers; graft a serpent
body or tail onto yourself and it carries you the same way. The part info
panel shows "Slither speed" and "Slither evasion" and the tag
"slithering". Extra heads hang from head slots on the torso, and **every
head's best attack joins a bump** (before batch 3 only the single best
head attack did); that holds for you too with grafted extra heads. A
hydra's regrowth stumps grow each lost head back as two of the same kind,
5 of its turns later, on its torso (growing head slots as needed; on you
those grown slots last only as long as the regrown head in them), up to
9 heads; the log says when a stump starts to regrow and when the heads
come, and the hover panel (or your sidebar, if you grafted the stumps)
shows "2 heads regrowing (3 turns)". Effects on a part that is not an
extra (a snake head's venom) show as an Effect line in its info panel.

#### One-off special extras

- **Ash heart** (phoenix, torso). The first time a creature with one is
  killed, it bursts into flame and rises on the same tile in a fresh body of
  its type, mutations included, at half HP, without the heart ("The phoenix
  bursts into flame and rises from its ashes!"). A guardian keeps its seal, so
  the stairs stay shut. That kill scores nothing; the second kill
  counts as usual. Sever the heart first and it
  stays dead (and the heart drops, ready to graft). On you, the heart works
  when a cut would take your last head: the cut doesn't happen, the heart
  burns away and every part heals to at least half its HP. It must not be on
  the part being cut off.
- **Head bowl** (kappa, head). +3 accuracy while it holds water. Any hit
  that lands on the head it sits on spills it: the bowl is lost with its
  bonus ("The water in the kappa's head bowl spills!"). Works the same on
  you.
- **Thieving crop** (crow, torso). A crow with an empty crop goes for gear
  lying on the floor in sight and snatches it up (one item); carrying
  something, it flees from you while it sees you, fighting only when
  cornered. It drops what it carries when it dies (or loses the crop).
  Hovering it shows "carrying a ...". It does nothing for you.

#### Tier 3 species

Five species born at intelligence tier 3, like the dragon. Each has a rule
of its own (src/game/tier3.rs); every number is a guess. Like the dragon,
they spawn only as a floor's loner (or its guardian, or a follower): mutation
never picks one of them as a template for any other role.

- **Stitching (lich).** With nothing to fight, or while its target is 3+
  tiles away, a lich walks to loose parts it can see. Where a loose head
  has a loose torso within 3 tiles, it stands next to them and spends 5
  turns stitching them, with the loose limbs and then appendages there
  that fit the open slots, into a **stitched horror**: a new creature
  built from those very parts (their HP and acceptance kept), glyph `h`
  (`H` from size 4), tier from its head, always aggressive. A horror and
  its lich never fight each other (nor two horrors of one lich); both
  fight everything else. At most 2 horrors per lich are alive at once.
  "The lich stitches a stitched horror together." Hovering a horror shows
  "stitched by the lich"; it drops its parts like any creature and scores
  like one when you kill it.
- **Head-taking (dullahan).** The dullahan's torso has an empty head slot
  (its neck). Its own head is the root of its body, as on every creature,
  but it carries it in one hand: half the hits that land on that hand land
  on the head instead. It walks to loose heads it can see, and standing on
  one grafts it onto its neck (then any other open head slot) in a turn:
  "The dullahan grafts the rat head onto its neck." The grafted head adds
  its intelligence and joins bumps. It dies only when it has no head left.
  This is the one exception to "tier 3 never grafts heads".
- **Disguise (rakshasa).** It spawns looking like the floor's weakest type
  (lowest total effectiveness; a rat if the floor has none): that species'
  glyph, name and a green threat colour. Hover and close-up show that
  species' body, its mind and points, but one random limb is a striped
  tiger leg, and the speed shown is its real speed. Its role and mutation
  changes are hidden. It shows itself, for good, when it is next to you,
  is hit or attacks: "The rat was a rakshasa!" Any creature with the skin
  (a mutant that rolled it) does the same.
- **Ogre.** Losing one head drops it to 8 intelligence, tier 2: "The
  three-headed ogre looks confused." It then acts as tier 2. It spawns
  holding a maul in both hands, and never lets go of it for its bare
  hands (see "Gear by tier").

Picking up or mulching loose heads and torsos near a lich, or loose heads
near a dullahan, starves it.

#### Batch 2 rules

The 11 rules that came with creature batch 2 . Grab, swallow, sweep and bone-crusher touch
every melee strike and live in `src/game/grab.rs`; the rest are in
`src/game/natural_rules.rs`. The parts carry them as `ExtraEffect`s, so a
mutant can roll them and you can graft most of them; their info panel
says what they do. Every one logs what happens and shows on hover.

- **Grab** (antlion, water bug, coconut crab, hercules beetle,
  eurypterid, octopus, python, owlbear, rock kraken, Deinonychus,
  Baryonyx, Spinosaurus, Mosasaurus). A melee hit by a grabbing part
  (never one made with a held weapon) holds the target: "The giant
  coconut crab's crushing claw grabs you!". While held you can't step, leap or take
  the stairs; bumping, the attack menu, shooting and everything else still
  work. At the end of each of your turns you roll 40% (guess) to break
  each grip; the sidebar says "Held by the octopus's suckers (40% a turn
  to break free)". Some grips also hurt every turn (python and owlbear 2,
  each kraken tentacle 1) on a random part, bigger parts more often.
  Several parts can hold you at once, each rolled for separately. A grip
  also ends when the holding part is cut off or destroyed, its owner dies,
  or the two of you end up apart (a knockback does it). A held creature
  can't walk either: it fights whoever it was after if that is next to it,
  else its holder (guess). Graft a grabbing claw and your hits grab too.
- **Swallow** (sandworm). When its head bites something of size 1 to 3
  and it has a free gullet, it swallows it whole instead: "The sandworm
  swallows you!" and "SWALLOWED: attack the sandworm's gullet to cut
  free." You vanish from the map onto its tile and take 4 damage a turn.
  Every attack you make (a bump in any direction, the attack menu) goes
  at the gullet, the one part you can aim at; you can't walk, leap, take
  the stairs, shoot or pick up. Cut the gullet off or destroy it, or kill
  the worm, and you are let out onto its tile or the nearest free one ("You
  are cut free of the sandworm!"). The sidebar keeps saying how to get out.
  Creatures get swallowed the same way and fight their way out the same.
- **Sweep** (eurypterid telson, nuckelavee arms, Stegosaurus and
  Ankylosaurus tails). The sweeping part's attack also goes at everything
  else next to the attacker, each rolling its own hit, its allies too
  (guess): "The stegosaurus's thagomizer tail sweeps round!". Don't
  fight one with a crowd of your own next to it.
- **Bone-crusher** (hyena, lobster crusher claw, walrus tusks, Oviraptor,
  Tyrannosaurus). That part's hits ignore 1 armour, natural or worn
  ("The hyena's bone-crushing head crushes through 1 armour.").
- **Burrow** (mole cricket, antlion, trapdoor spider, armadillo,
  sandworm, and the digging claws of the mole, badger and pangolin). On a generated floor burrowers start dug in (guess), and one
  digs back in whenever nothing hostile can see it and nobody is next to
  it. Dug in, it is not drawn, can't be hovered and nothing can target it,
  so a burrower is the creature you find by walking next to it: "A giant
  antlion bursts from the ground!". Its first strike after surfacing gets
  +2 accuracy ("Fresh from its burrow" on hover). Break line of sight with
  one and it may vanish again. Nothing digs in while it is held, swallowed
  or holding something. A burrower of size 5 or more (the sandworm) does
  not wait: dug in, it moves under the floor toward prey it senses within
  its sight range, walls or not, and surfaces next to it (guess: size 5,
  normal sight range). It does nothing grafted onto you.
- **Brood** (wolf spider, Psittacosaurus, Maiasaura). The first time it is
  under its threshold (the wolf spider at 50% of its torso's HP, the
  dinosaurs at 30% of their whole body), 3 young scatter onto free tiles
  next to it: "Spiderlings scatter from the giant wolf spider!" (the young
  are the brood part's own: spiderlings from a spiderling brood, hatchlings
  from the dinosaurs' parts, whoever carries it). The young are tiny, weak and
  worth few points, share the parent's temperament and room, and never
  fight their parent. They never spawn any other way and are not counted
  in any group. It works once per creature and never for you: the part's
  info says "creatures only; does nothing for you", and as an extra it is
  worth 0 points.
- **Bone knit** (skeleton; the amphisbaena's heads only). A part cut off
  it doesn't stay down: it crawls a tile a turn back towards its owner and
  knits on again in its old slot once 5 turns have passed and it is next
  to it ("The skeleton's ... crawls back and knits on again!").
  Hovering the part on the floor shows "crawling back to the skeleton (3
  turns)". Pick it up, mulch it or graft it first and it is yours. Torsos
  never crawl. Grafted onto you, your own cut parts crawl back to you.
- **Hungry stitches** (zombie). With no foe next to it, a zombie walks to
  the nearest loose limb, appendage or extra it can see within 6 tiles
  (guess) and grafts it into an open slot: "The zombie stitches the rat
  leg onto itself." Never heads or torsos. Leave loose parts lying round a
  zombie and it grows; pick them up or mulch them to starve it.
- **Mimicry** (mimic). It spawns passing for a piece of gear: drawn with
  that gear's glyph and hovered as that gear, but the name is slightly
  wrong ("shrot sword", "shortboww"). That misspelling is the giveaway.
  It can't be targeted while hidden and comes out as soon as anything is
  next to it: "The short sword was a mimic!".
- **Moult** (giant lobster). Every 30 of its turns, if it has lost a limb,
  one lost limb regrows at full HP in its old slot (or any free limb
  slot): "The giant lobster moults and regrows its giant lobster arm!".
  Hover shows "Moulting: a lost limb regrows in N turns". Graft the
  moulting shell and it regrows your own lost natural limbs the same way
  (your starting body's limbs, and ones it regrew), never removed grafts.
- **Poison-proof and bleed-proof** (mongoose; the skeleton, lich,
  gargoyle, golem and will-o'-wisp are both). The
  status just doesn't take: "The mongoose shrugs off the poison." Grafted,
  it protects you too.

#### Batch 3 shared rules

Six rules shared by the fantastic categories, each carried by a part (so
the player can graft it), played in `src/game/grips_and_rising.rs` (tests in
`src/tests/b3_rules_tests.rs`):

- **Sticky hide** (kelpie). A bare limb that lands a melee hit on the
  body sticks to it, like a grab in reverse: "Your human hand sticks to
  the kelpie's sticky hide!" The attacker is held (can't step away) until
  it pulls free, the hide's chance each turn ("You pull free of ...").
  A held weapon doesn't stick.
- **Snatch** (roc). A landed melee hit of the part (or of an extra on it)
  lifts a target of the given size class or smaller, carries it up to 3
  tiles in a straight line to a free tile and drops it for 2-4 damage on
  one part: "The roc's talon snatches you up, carries you 3 tiles and
  drops you!"
- **Telekinesis** (poltergeist). A shot that flings the most damaging
  loose part or gear lying within its reach (and in sight) at a target
  within reach, for that item's thrown damage; the item lands where it
  hits. Creatures use it like a natural shot; grafted, it is in your
  shot menu ("fling knife (telekinesis)") while something lies in reach.
  A creature whose only attack it is keeps 3 tiles from its foe while
  nothing lies in reach, and its steps then cost half a turn more, so it
  can be caught.
- **Rise again** (revenant). A creature that dies with a rise left leaves
  its corpse where it fell (drawn as its grey glyph): nothing drops, rots
  or scores, though its gear falls. 5 turns later it gets up at half
  health in a fresh body of its type ("The revenant rises again!"); a
  guardian keeps its seal meanwhile. A
  killing blow of an element its body is weak to (damage multiplier above
  1: a strike's element, burning counts as fire, an elemental poison)
  keeps it down: "The fire keeps the revenant from rising again." Only the
  last death drops parts and scores. A player who would die lies stunned
  for 5 turns instead, every part back to at least half.
- **Element-fed**. A hit of an element the body has net affinity for
  (above 0) heals the part it lands on by its damage: "The fire mends its
  core by 3." A lightning part or an opposing element that cancels the
  affinity switches it off.
- **Hollow** (living armour). The hollow part keeps the body alive with
  no head (it also holds the body together when a part is cut, and sees
  for it: its own vision, else 6). No head shots, and never blinded,
  frightened or put to sleep.

Golem, elemental and jotun (found by name,
`mutate::RANDOM_ELEMENT_NAMES`) pick their element when they spawn,
for free: lightning 5%, the other five equally (the mutation pick's
odds). Every part that can take it does, and the name says it: stone,
iron, wood, fire, water or lightning golem; "earth elemental", "metal
jotun". A golem whose element word is swapped later keeps the golem
words ("iron golem", never "metal golem").

Sticky hide, telekinesis, element-fed and hollow join the mutation pool
at the rare weight; rise again and snatch stay out of it (and a species
with them is never a conversion donor). The five that don't stack
(all but snatch) are paid for once per body.

#### Corroding bite, hex and swell

- **Corroding bite** (giant rust mite; the mutation-only "corrosive
  fangs"). Each bite (a melee attack by a head or by a part on a head,
  never a held weapon) that lands strips 1 protection from the part it
  hits, down to 0, for good: "Your human head corrodes (protection 2 to
  1)." It works even when armour stops the bite's damage, and after the
  bite's damage was worked out. The part shows the "corroded" tag and its
  protection drops wherever it is shown; worn armour on the part counts,
  so a helmet is eaten away too. Game side in `src/game/corrosion.rs`;
  mutation rolls it at the rare weight.
- **Hex** (witch; `src/game/hex_and_swell.rs`). The hex is a natural shot (5
  tiles, 3 charges, 1-2 wood). A hit puts one random curse on the target,
  named in the log ("The witch's hex curses you: slowed."): slow (30, 3
  turns), weakened (1, 3), distracted (accuracy -2, 3), frightened (30%,
  3) or rotting (1, 3). Mutation rolls it at the rare weight.
- **Swell** (spriggan; `src/game/hex_and_swell.rs`). The first time the torso
  drops below half its HP (after a strike, a shot or a turn's status
  damage), the torso becomes a copy one size larger, so the body's size
  class goes up a step, it heals 2, and every hit it lands deals 1 more.
  Once per body (the grown torso remembers it). Works on a player who
  grafts it. Mutation rolls it at the rare weight.

#### Tongue pull and fear-proof

- **Tongue pull** (chameleon). Its tongue is a natural shot (lash, 3
  tiles, every 3 turns). A hit from 2 or more tiles away drags the target
  along the line to the tile next to the chameleon, if that tile is free:
  "The chameleon's tongue drags you in." A held or swallowed target stays
  put ("can't drag you in"). Grafted, it is one of your shots (its own
  ability key) and drags creatures to you.
- **Fear-proof** (honey badger's fearless heart). Never frightened: "The
  honey badger shrugs off the fear." Fear auras don't reach it either.

Both join the mutation pool at the rare weight of the mutation-only
extras.

#### Split and weak spot

- **Split** (quicksilver ooze, devouring blob). A sharp hit that lands
  while the body is above half its health splits it in two: each part
  keeps half its HP (rounded up) and the copy, on a free tile next to
  it, gets the rest (rounded down, at least 1). Each half is worth half
  the points and neither splits again; no free tile, no split. "The
  quicksilver ooze splits in two!" Blunt and elemental hits never split
  it. Grafted, it does nothing for you.
- **Weak spot** (the talos's heel vein). A small part tagged "weak
  spot" in the attack menu. Destroy or sever it and its owner falls
  dead at once: "The talos's weak spot is gone: it falls!" Weak spot
  joins the mutation pool at the rare weight; Split does not.

#### Incorporeal, raise dead and limb thief

- **Incorporeal** (shade, duppy, fetch, ghost, onryo, spectre, edimmu,
  grim reaper, legion; also the banshee and wraith). A plain hit has a 50%
  chance to pass through for no harm: "The blow passes through the
  ghost." A hit with an element always lands unless the ghost resists
  that element by the affinity chart (multiplier below 1), in which case
  it may pass too. It can't be grabbed or swallowed. Joins the mutation
  pool at the rare weight.
- **Raise dead** (barrow king, koschei). Every 10 turns, if something died
  within 3 tiles, it stands up again as a "zombie" of its kind at half HP,
  30 slower, aggressive, on the raiser's side; a raised creature is
  poison- and bleed-proof and leaves no corpse to raise again. Kept out
  of the mutation pool.
- **Limb thief** (jikininki, grim reaper). A limb it cuts off is stitched
  onto its own body if it has a free slot: "The jikininki stitches the
  ape arm and the ape hand onto itself!" (heads, torsos and seals are not
  taken). Stolen parts drop when it dies. Kept out of the mutation pool.

#### Halo, choir, mending, starfall and eye for an eye

The celestials' rules. All five join the mutation pool at the rare weight,
and the numbers are guesses. Among the celestials, the halo is the stray
halo's and the angels' (angel, guardian angel, virtue, archangel, dominion,
seraph); the choir is the putto, lac bird, kalavinka, pleiad, gandharva and
seraph; the moon rabbit, aralez, hamsa, fravashi, virtue and solar barque
mend; the comet, apkallu, watcher and living orrery call stars down; and the
haetae, dominion, norn and throne take an eye for an eye.

- **Halo.** A body that lives through losing its halo, cut off or
  destroyed, falls: +20% damage for the rest of its life ("Its halo gone,
  the X falls"). It falls once, however many halos it had. A halo you cut
  off yourself doesn't count.
- **Choir.** +1 damage a hit for each other singing friend within 3 tiles,
  at most +2. A friend is anyone it would not attack: your allies for you;
  for a creature its own kind and whoever its temperament leaves alone, as
  long as the two aren't fighting.
- **Mending.** Every 4 turns the most hurt friend within 3 tiles, itself
  included, heals 3 HP on its most hurt part.
- **Starfall.** Every 8 turns it marks a tile, and 2 turns later a star
  lands there: 4-8 damage to whoever stands on it and half that on the 8
  tiles round it, less the armour of the part hit. The star has the part's
  element, spares only its owner, and falls even if the owner is dead. The
  marked tiles are drawn on the map. A creature marks whoever it is
  fighting. You call one down on any open tile in sight, from the throw /
  fire menu or with its key.
- **Eye for an eye.** A melee blow that takes a part off a body that lives
  costs the part that struck 3 HP, whatever its armour, but never its last
  HP. With a weapon that is the hand holding it. Shots don't set it off.

## Sound

The game has dry, physical sounds and its menus have retro beeps; there is
no music (Chig). A blow is put together from what touched (teeth, blade,
point, blow, lash or something soft), the attack's element and what came of
it (a miss, armour, a part destroyed or cut off), pitched by the attack's
size. A sound follows the log: creatures you can't see are silent,
and nothing is ever told by sound alone.

Each of the nine creature groups has one voice, pitched by the creature's
size (Chig). It is heard when a creature first comes for you in plain sight,
when one blow takes a quarter or more off a part (GUESS), when it dies, and
when it howls, sings or curses at someone. The young sound like what they
grow into, and one in disguise like what it passes for. You also hear things
you pick up, equip, drink, break or use on yourself, what you do to your
body, parts being accepted, your own steps by what you walk on (every second
one while you hold the key), and what happens to the floor: seals, stairs,
springs, altars, vaults and the Hive's alarm.

Aliens have a voice of their own, and you hear them talk. Their rays, the
reactor chest's burst, a step through a wall, a shuddering core and a body
that dissolves have sounds too, and so do the aliens' two places: the door
as you arrive, the cameras you read, their offer and what follows your
answer (GUESS, which of these are heard).

Every floor has a quiet background that repeats, chosen by the floor's theme
alone, so it tells you nothing the map doesn't. The 36 themes share fifteen of
them (GUESS), and the aliens' two places have one each. It fades over at the stairs, plays on under the main menu, and
stops when you die. The game is silent while you are in another window.

Of a busy turn at most six sounds are heard, those that concern you first.
Without a sound device the game plays on in silence.

## Tutorial and hints

A player's first run starts in the tutorial (`src/first_run.rs`). Its stairs
lead to floor 1, with the same character, healed, and all they carry; there
the game asks whether to keep contextual hints on. Skipping it, from the menu
on Esc, asks first, and the next run then starts on floor 1. From then on the
main menu has a Tutorial button. Only the first tutorial played to its end
leads on to floor 1, and not while there is a saved run: otherwise it ends in
the main menu. A run that came from it has the floors of its subject code but
not its starting body.

The tutorial is a hand-built `Game` of seven small rooms (`src/game/tutorial.rs`): each
step has a text, a check that it is done and a door that then opens. Its
dice are seeded, dying restarts the room, and whatever a step needs (mulch,
a part) is given again if it was used up. It is never saved or scored.

Contextual hints (`src/hints.rs`) are one-line tips in the message log the
first time something happens in a real run: at most one a turn, each once
ever. The `Hints` toggle in the bottom right corner of the main menu (`H`)
turns them off. The settings file remembers the toggle (`hints`), the hints
already shown (`hints_seen`), that the first run's tutorial was played or
skipped (`tutorial_offered`) and that a tutorial was finished
(`tutorial_completed`); deleting it resets all four.

## Saving

There is one suspend save, so death stays final. The run is written to
`save.dat` when you quit from the menu or close the window, and each time
you take the stairs (after the new floor is made). Loading it with
Continue on the main menu deletes the file, and so do dying, winning and
starting a new run. Going down is permanent: only the current floor is saved.
`--arena` fights are never saved.

The ten best runs are in `scores.txt`. A run whose seed was asked for, by its
subject code or `--seed=` (a guess), goes on a list of its own instead (Chig),
`scores-seeded.txt`. Both are plain text.

`save.dat` and the high scores sit next to the
game's executable, or in the settings folder if that one can't be written.
A save from another version of the game gives a warning and can be loaded
anyway; one that can't be read gives an error and stays until you delete
it. On a phone the run is also saved once you have done nothing for a second
and on leaving the app, what took no turn included, since the system may end
it at any moment.

The file is a short text header (version, floor, score, turn, checksum)
and the whole `Game` as MessagePack with field names (`src/save.rs`). A
save from an older version therefore still loads if fields were only
removed, or added with `#[serde(default)]`. Parts, gear and species are
saved by name.
