# Potions, items and organs (v0.5.11)

Measured 2026-12-23. The rows the 0.5.11 changes touch (last section) were
measured again after them; the rest are from 0.5.10.

The sim player (a human, half accepted from floor 2) meets one medium or
loner type of floors 1 to 3 at a time, 5 tiles off, on the same seeds with
and without the thing measured. Bare it wins 80 to 82%. "Points" is how
many plain 1 point extras on the player shift the odds as much; one point
is about +3 to 4% wins. Errors are twice the standard error: about 1 for
potions and organs (4,800 fights each), 1.5 for items (2,400).

Regenerate with `cargo test --release sim_potions -- --ignored --nocapture`
(also `sim_potion_luck`, `sim_tonics`, `sim_gear`, `sim_affixes`,
`sim_found_gear`, `sim_organs`, `sim_carriers`; code in `src/sim/items.rs`).
`SIM_ROWS="shield,spear"` measures only the rows it names.

**Limits.** One enemy at a time, a human body, no healing between turns, and
a player who bumps with everything. Effects outside a fight (mulch, carry
slots, stealth, escaping) show as 0 without being worthless. The player
starts 5 tiles off, so long range is under-rated.

## Potions

Two random ones, as a floor rolls them. The aim was a shift under 3.

| Use | Win % change |
| --- | --- |
| Known: good ones drunk in time, bad ones thrown | +4.3 |
| Unknown, thrown | +1.2 |
| Unknown, drunk as the fight starts | -5.9 |
| Unknown, drunk when nearly dead | -7.9 |

Each kind alone, known and used well (potency 1, then 2):

| Kind | P1 | P2 | | Kind (thrown) | P1 | P2 |
| --- | --- | --- | --- | --- | --- | --- |
| fire tonic | +6.1 | +9.1 | | rot | +6.2 | +6.2 |
| metal tonic | +5.8 | +9.1 | | bleeding | +3.6 | +6.7 |
| water tonic | +5.2 | +8.2 | | fear | +4.7 | +3.7 |
| wood tonic | +3.6 | +6.4 | | muddy | +4.4 | +7.4 |
| lightning tonic | +2.8 | +5.4 | | freezing | +3.7 | +5.2 |
| binding | +1.8 | +3.5 | | numbing | +2.8 | +2.8 |
| mending | +1.4 | +3.0 | | burning, sleep | +2.6 | +5.4, +2.6 |
| earth tonic | +1.2 | +2.5 | | venom, ink | +2.2 | +2.7, +2.3 |
| clarity | -0.7 | -0.7 | | elemental poisons | +1.4 to +2.0 | +3.2 to +3.8 |
| budding | -0.4 | -0.4 | | rejection | +1.2 | +1.2 |
| mulch, regrowth, blessed | 0 | 0 | | rotting | +0.5 | +1.0 |

In points at P1 the good statuses are worth: Kindled 1.9, Ironclad 1.8,
Flowing 1.6, Flourishing 1.0, Static charge 0.8, Grounded 0.3. A body all of
the tonic's element gains no clear amount more from it.

**The bleeding potion** bleeds 8 turns, all on one part. Drunk with nothing
near on floors 1 to 3 it costs 4 mulch to heal and nothing after. At its old
20 turns it destroyed the 16 HP torso every time. At P2 (floor 4 on) it does
up to 16 damage, so an unimproved human torso is at risk again.

Every other kind drunk in safety costs little once healed (the poisons about 70 mulch),
except rot, whose limb the sim player doesn't graft back.

**Clever enemies.** A creature of mind tier 3 with a random potion costs a
human 6.1, 11.0 and 13.3 points of win % at P1, P2 and P3. Only 25% carry
one, so a type is 1.5, 2.8 and 3.3 harder on average.

## Items

Plain, in points, next to `Gear::points`:

| Item | Measured | Priced | | Item | Measured | Priced |
| --- | --- | --- | --- | --- | --- | --- |
| shield | 1.7 | 2.0 | | throwing stars | 1.7 | 1.1 |
| tower shield | 2.1 | 4.0 | | plate | 1.3 | 4.5 |
| sling | 2.6 | 2.7 | | short sword, club, scimitar, pick | 1.2 to 1.3 | 1.5 to 1.8 |
| hand crossbow | 2.4 | 2.7 | | hatchet, flail | 1.4 | 1.8 to 2.0 |
| cuirass, mail shirt | 2.3 | 2.5 | | shortbow, crossbow, rapier, blowgun | 0.8 to 0.9 | 2.0 to 3.6 |
| mace, great helm | 1.8 | 1.8, 3.5 | | helmet, javelin, staff sling | 0.6 to 0.7 | 1.9 to 3.0 |
| spear, warhammer, quarterstaff | 1.1 to 1.2 | 3.3, 3.6, 2.4 | | greatsword, battleaxe | 0.9 | 4.1, 4.3 |

Worth nothing or less: trident -0.4, whip -0.6, greaves -0.7, and about 0 for
the knife, claw blades, bolas, net, cap, bracer, gauntlet, boots, mask and
ring. A two-handed weapon takes the place of two punches in a bump. A human can't use
the maul, halberd, scythe, longbow, barding, tail sheath or wing guard.

- **Affixes** are priced 1 point each at P1. On a short sword and a cuirass
  most measure 0 to 0.5, so a masterwork floor 1 item adds 1.3 points and a
  plain one 0.9. Out of line upward: Thorned 2.3 (it answers half the
  melee hits on the wearer), Volley 1.7 and Pinning 1.2 on a bow, Returning
  1.3 on a javelin.
- **Materials** are close to their prices on a sword and a cuirass, but hide
  armour is worth 1.2 (priced 0.5) and shell -0.2 (priced 0.5).
- **Creature gear.** A creature that spawns armed is 5.0 to 6.4 harder in
  win %, about 1.5 plain points, at any depth; its gear is priced 3.2 points
  on floor 1, 3.9 on floor 4 and 5.3 on floor 7.

## Organs

On the torso, in points: size 1.8, hide 1.5, strongest extra 0.6, toughness
0.6, affinity and kinship 0. On the head or a hand at most 0.6.

| Floor | Mulch from kills | Organs from kills | Organs lying about | Potions lying about |
| --- | --- | --- | --- | --- |
| 1 | 1,160 | 2.0 | 3.6 | 5.3 |
| 2 | 1,920 | 2.3 | 3.7 | 5.5 |
| 3 | 2,880 | 2.2 | 3.6 | 5.7 |

(If everything on the floor is killed, refills not counted.) At about 0.8 of
a point each on the torso, a floor's organs come to about 4 to 5 points. A
third arm and hand, about 200 mulch, is worth 1.8, so organs don't make mulch
moot.

Every kill rolls its role's chance, whatever is left of the body: loners left
an organ in 18% of kills (set at 20%), medium types 9 to 11% (10%), low types
5% (5%).

## What 0.5.11 changed (Chig, 2026-12-23)

| Change | Before | After |
| --- | --- | --- |
| Bleeding potion 20 -> 8 turns | lone head every time | 4 mulch to heal |
| Shield protection 2 -> 1 | 5.8 points | 1.7 |
| Tower shield protection 3 -> 2 | 5.5 | 2.1 |
| Spear, quarterstaff, warhammer +2 damage | -0.3, -0.2, 0.6 | 1.1, 1.2, 1.2 |
| Greatsword, battleaxe +4 damage | -0.1, -0.1 | 0.9, 0.9 |
| Every kill rolls for an organ | 0.7 to 0.9 a floor | 2.0 to 2.3 |
| Thorned answers half the hits | 4.5 | 2.3 |

Affinity high enough to turn hits into healing: `affinity-healing.md`.
