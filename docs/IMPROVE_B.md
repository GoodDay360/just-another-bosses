# Improve pass B: neutral, passive and bespoke bosses

Scope: 14 bosses in group B — neutral brain (`iron_golem`, `enderman`, `spider`,
`cave_spider`, `drowned`, `wolf`), passive brain (`piglin`, `zombified_piglin`,
`polar_bear`, `snow_golem`, `copper_golem`, `sniffer`) and bespoke (`zombie`,
`skeleton`). Only their folders were changed. `src/common/**`, `src/lib.rs`, the
registries, `docs/BOSSES.md`, Warden and Wither were not touched.

Shared behaviour already on the branch and relied on here: `common::undead` sun
immunity (verified for drowned, zombified piglin, zombie, skeleton), `common::rise`
(`RiftRise` prelude and `play_rise`), the shared brains' `Rising` state, and
`common::tuning` (+35% damage, +20% cadence for non-reference bosses).

Every boss now has two phases. All one-phase bosses were converted: 35% / 65%
health, the second phase rising out of a rift after a 7 s silence with the title
"The Rift Opens" and its new name. Phase 1 is a smaller teaser moveset; phase 2
adds the rest and keeps each kit's below-half escalation. Iron Golem and Polar Bear
already had two phases and keep their phase definitions (Polar Bear keeps its own
`RisingWinter` prelude); their fights were tuned.

## Uniqueness audit

### Lane charges, rolls, leaps (the "dashing used by every boss" complaint)

| Boss | Was | Now | Counterplay |
| --- | --- | --- | --- |
| Polar Bear | Ice Charge (lane charge) | **Kept** as the group's only body lane charge (16 / 11.5 Physical + Cold, wider lane and crash) | leave the tracked lane; shield facing the bear |
| Wolf | Frenzy Run (cover-limited lane charge) | **Frenzy**: howl shockwave circle (11 Physical + push) then Speed II + Strength I for 6 s on her and nearby pack wolves; no lane, no dash | step out of the circle, then kite/defend until the buffs lapse |
| Zombie | Court Charge (lane charge + crash) | **Hollow Cleave**: stationary 150° front scepter-blade arc, 17 Physical (second 170° arc below half); echoed by courtiers | get behind/out of the sector, shield facing him, punish the settle |
| Snow Golem | Powder Roll (rolling lane + crash) | **Avalanche**: marked ring band around itself (inner 2.8, outer 7.8), 13 Physical + shove; safe hugging inside or beyond it | hug inside or stay beyond the outer ring; shield facing the Warden |
| Sniffer | Burrow Dig (lane plow turning up relics/pod) | **Burrow Dig, reworked**: stays rooted and erupts a tracked 4.2-block circle under the prey; surfaces 2 relics + 1 root pod | leave the big circle, grab relics, leave the pod's circle; shield facing the Rootkeeper |
| Zombified Piglin | Frenzy Leap (leap onto landing circle) | **Butcher's Haunt**: 3 (4 below half) spectral golden swords circle him and plunge in turn onto tracked circles, 10.5 Physical | step off each locking circle in turn; shield; punish after the last blade |
| Spider | Pounce (leap onto locked circle) | **Silk Reel**: 150° silk lash arc (16 Physical, blockable) that hooks and drags caught players toward her; second lash below half | get behind/out of the arc or shield facing her |
| Wolf | Pounce (arc flight lane + landing circle beyond mark) | **Kept** as the group's only leap | leave the flight lane and the landing circle |

Other lane-shaped moves stay non-charge and mechanically distinct: Drowned's
Trident Return is a throw that hits going out and coming back (shield either end);
Iron Golem's Vine Grasp is a creeping vine lane that drags and slows (no body
movement); Piglin's Golden Lanes are three parallel tracking gold floods (no body
movement); Snow Golem's Ice Lance is a cover-limited spike lane; Skeleton's Bone
Shot / Knockback Shot are arrow projectiles along a lane; Wolf's Pack Circle lanes
come from shadow wolves that only lunge from behind.

### Ability table (all 14 bosses)

| Boss | Ability | Shape / mechanic | Counterplay |
| --- | --- | --- | --- |
| Iron Golem | Fist Slam | Front lane slam, 1-2 beats, 17 Physical | step off strip; shield facing |
| Iron Golem | Plate Break | Tracked disc, iron slab falls, 14 Soul | step out of circle |
| Iron Golem | Shield Wall | Ring band burst 11 Physical, then wall holds; hits from the front refunded | flank behind it while it cannot turn |
| Iron Golem | Vine Grasp | Vine lane catches, 13 Physical + drag + Slowness | step off lane; shield facing |
| Iron Golem | Ironhide (signature) | 4 plates, armor falls at 75/50/25% of each phase; last plate exposed | strip plates, punish exposed |
| Enderman | Staring Tether | Line-of-sight tether on tracked circle, 12 Soul + Blindness | break line of sight (cover, pillar, water) |
| Enderman | Blink Strike | Blink behind prey, crossing strips, 14 Physical | leave the X / shield at landing circle |
| Enderman | Pillar Take | Obsidian pillars on marks, 13 Physical, stay as cover | leave marks; use pillars as Gaze cover |
| Enderman | Rift Step | Delayed rift mark, blink + burst, 11 Soul | leave the rift mark |
| Enderman | Rift Bloom | Ring of petal circles, 12 Soul; centre and outside safe | stand in the gaps/centre/outside |
| Spider | Web Bridges (signature) | Climbs bridge between anchors, drops on circle, 18 Physical; cut anchor drops her stunned | strike a supporting anchor hitbox |
| Spider | Web Snare | Burst + tightening root patch, 10 Soul | leave patch before it snaps |
| Spider | Silk Reel | 150° lash arc + pull, 16 Physical | behind/out of arc or shield facing |
| Spider | Brood Sac | Sacs hatch cave spiderlings | keep clear, cull broodlings |
| Spider | Web Burst | Close ring lash + shove, 13 Physical | back away |
| Cave Spider | Venom Bite | 120° fang arc, 15 Physical + venom charge | shield facing / leave arc |
| Cave Spider | Venom Spray | 58° 10-block cone, 10 Soul + venom charge | leave cone |
| Cave Spider | Ceiling Drop | Silk hang then drop on circle, 16 Physical + venom | step off circle; shield overhead |
| Cave Spider | Egg Sacs | Breakable hanging sacs; hatch for 8 Soul + spiderlings | break sacs; leave circles |
| Cave Spider | Toxic Veil | Burst 9 Soul + lingering venom mist | leave mist |
| Cave Spider | Venom Brood (signature) | Venom charges (max 4); 4th bursts for 9 Soul | milk cleanses; let charges fade |
| Drowned | Anchor Toss (signature: Anchor Chain) | Anchor on circle 10 Physical; hooked drag + slam 15 Physical; sever hitbox | leave circles; strike the anchor hitbox to daze him |
| Drowned | Undertow Pull | 115° 11-block cone, 10 Soul + drag | leave cone |
| Drowned | Trident Return | 16-block lane out 11 / back 15 Physical | shield facing him for throw, far end for return; leave lane |
| Drowned | Bilge Burst | Circle around him, 12 Soul + shove | leave circle |
| Drowned | Barnacle Mines | Armed trigger 1.9 / blast 2.9 rings, 13 Soul | stay out of trigger rings |
| Wolf | Pack Circle (signature) | Shadows lunge only from behind with no wall, 12 Physical; watched/walled fade | keep shadows watched or back to a wall; shield |
| Wolf | Savage Bite | 115° fang arc, 14 Physical, 2-3 bites | shield facing / leave arc |
| Wolf | Alpha Howl | Expanding ring, 12 Physical + calls 2/3 wolves | leave ring; AoE the pack |
| Wolf | Pounce | Arc flight lane 12 + landing circle beyond mark 16 Physical | leave lane and landing circle |
| Wolf | Frenzy | Shockwave circle 11 Physical + Speed II/Strength I for 6 s | leave circle; kite until buffs lapse |
| Piglin | Coin Toll (The Toll) | Tracked disc 13 Physical + ring of coins | step off disc; grab coins for Speed vs armor |
| Piglin | Golden Lanes | 3 parallel tracking flood lanes, 14 Physical | stand between lanes; shield |
| Piglin | Gilded Cage | Ring band around self 13 Physical + shove + coins | stay outside band; shield |
| Piglin | Debt Chain | Lane chain hook 13 Physical + pull + Slowness | step off lane; shield; don't get dragged in |
| Zombified Piglin | Reaping Arc | Cone 15.5 Physical, 35/50% back-swing | behind/out of cone; shield |
| Zombified Piglin | Butcher's Haunt | Spectral swords orbit, then dive in turn on tracked circles, 10.5 Physical | step off each locking circle; shield; punish settle |
| Zombified Piglin | Grave Miasma | Cloud pulsing 9.5 Soul + Wither | leave marked circle |
| Zombified Piglin | Wrath Unbound (Wrath Meter) | Meter-triggered Soul eruption 14.5 + Speed/Strength | stop hitting before meter full; leave disc; punish after |
| Polar Bear | Snow Quake | Disc around self 13.5 Physical + launch + Cold | leave circle; shield |
| Polar Bear | Ice Charge | Tracked lane charge 16 / crash 11.5 Physical + Cold | leave lane; shield facing bear |
| Polar Bear | Blizzard Aura | Ring field pulsing 7.5 Soul + 3x Cold | leave ring |
| Polar Bear | Ice Armor | +10 armor/+5 toughness, cold builds faster | fire melts it; use Soul |
| Polar Bear | Hibernate | Heals 2.5/s for 4.5 s | any damage interrupts -> dazed opening |
| Polar Bear | The Long Winter (signature) | Cold aura 8 blocks, Cold meter, frozen at 100 | milk clears; fire warms; leave aura |
| Snow Golem | Whiteout (signature) | Blind storm, teleport, 2 decoys + phantom throws; closing circles 9.5 Physical | read the real sound cue; dodge circles; overhead shield |
| Snow Golem | Snowball Volley | Scattered falling circles, 7.5 Physical each | keep moving off marks; overhead shield |
| Snow Golem | Ice Lance | Cover-limited spike lane 12.5 Physical; two lanes below half | step off lane; cover; fire weakness |
| Snow Golem | Avalanche | Ring band burst 13 Physical + shove | hug inside inner ring or stay beyond outer; shield |
| Snow Golem | Snowbound Sentinels | Delayed snowman circles 9.5 Physical | leave circles as they swell; shield |
| Copper Golem | Clockwork Storm (signature) | Every beat (1.75 s) lightning marks on fighters + rods, 8.5 Soul | move on the beat; break rods |
| Copper Golem | Bell Toll | 3 expanding rings 12.5 Physical + hastens storm | shield facing / already outside |
| Copper Golem | Rod Grid | Plants 4 breakable rods that conduct storm marks, 8.5 Soul | break rods; leave spark circles |
| Copper Golem | Arc Discharge | 2 ring pulses 10.5 Soul | leave ring between pulses |
| Copper Golem | Magnet Pull | Drag ring around self, no damage | leave ring before pull |
| Copper Golem | Hour Hand | Sweeping half-disc corridor 12.5 Physical | stand behind/edge; shield facing |
| Sniffer | Buried Things / Burrow Dig (signature) | Tracked circle eruption 13 Physical, surfaces 2 relics + 1 root pod (9.5 Soul) | leave circle; grab relics; leave pod circle; shield |
| Sniffer | Root Eruption | Staggered cluster 12.5 Physical | step off marks; shield |
| Sniffer | Ancient Stomp | Big disc 13.5 Physical + slow-turn opening | leave ring; shield; punish opening |
| Sniffer | Seed Pods | Scattered staggered pods 9.5 Soul | leave marks |
| Sniffer | Primordial Wave | Expanding ring 9.5 Soul, cover stops it | get past edge or behind solid cover |
| Zombie | Hollow Cleave | 150° (170° below half second) scepter arc, 17/14 Physical | behind/out of sector; shield; punish settle |
| Zombie | Hollow Scepter | Expanding ring/annulus 18 (second 14) Physical | hug inside inner edge or stand past outer; shield |
| Zombie | Soul Pull | Seen-radius disc yanks in (cover blocks), foot disc bursts 14 Soul | break line of sight; leave burst disc |
| Zombie | Audience | Interruptible 40-tick channel raising teal courtiers that echo Cleave/Scepter | damage during channel shatters it; read teal echoes |
| Zombie | Sovereign's Fall | Falling obsidian sun on 9.2-block ring, 15 Soul centre to 6.75 rim | walk out of ring; re-arms each phase at half |
| Skeleton | Stuck Arrow Volley | 5 fanned circles, 12 Physical; misses become stuck arrows | leave marks; break stuck arrows; overhead shield |
| Skeleton | Bone Shot | Narrow cover-limited lane 18 Physical; miss sticks | step off lane/cover; shield |
| Skeleton | Knockback Shot | Wide lane 10 Physical + big shove/lift; miss sticks | stand off-line/behind cover; shield |
| Skeleton | Wheel | 8/10 spinning radial lanes 13 (second 11) Physical | stand in gaps; below half turns half a gap |
| Skeleton | Endless Quiver (signature) | Missed arrows stick as breakable hitboxes, then self-fire for 12 Physical | break arrow before refire; cover; shield |

## Per-boss changes

### Neutral brain (`common::neutral`)

All six converted to two phases with 35/65 shares, 7 s rift delay for the new
phase-2 converts (Iron Golem keeps 25/75 and 4 s), `tease` pools for phase 1,
`early` pools for phase 2, LOCK 9/8 -> 7, first cooldown 60 -> 46, shortened
wind-ups/settles, and raised cadence rates.

- **Iron Golem — The Iron Warden** (2 phases kept: 25% "The Iron Warden" /
  75% "The Iron Warden", "Forged Anew", delay 4 s). Fist Slam 13 -> 17 Physical,
  lane and reach +25%, wind-up 14+4 -> 11+3; Plate Break 18 -> 14 Soul, radius
  2.0 -> 2.5 bulk, wind-up 30+8 -> 22+6; Shield Wall 8 -> 11 Physical, radius
  2.2 -> 2.75 bulk, wind-up 18 -> 14; Vine Grasp 10 -> 13 Physical, length 4.5 ->
  5.6 bulk, wind-up 20+6 -> 15+4. Cadence 0.85/1.2 -> 0.95/1.3. Phase 1 teases
  Fist Slam + Plate Break. Ironhide plates and Shield Wall flank weakness kept.
- **Enderman — The Rift Seer** -> phase 2 **The Unblinking Eye** (65%, red, 7 s;
  rise "The Rift opens behind me, and nothing escapes my sight.").
  Staring Tether 10 -> 12 Soul, radius 3.0 -> 3.8, channel shortened, broken
  daze 18 -> 15; Blink Strike 11 -> 14 Physical, radius 2.2 -> 2.8, strips
  +25%; Pillar Take 10 -> 13 Physical, radius 1.9 -> 2.4; Rift Step 8 -> 11 Soul,
  radius 2.4 -> 3.0; Rift Bloom 9 -> 12 Soul, petal radius 1.6 -> 2.0. Phase 1
  teases Tether, Blink Strike, Pillar Take; Step/Bloom below half in phase 2.
- **Spider — The Silk Widow** -> phase 2 **The Soul-Weaver** (65%, purple, 7 s;
  rise "The Rift opens, and every soul in my web answers me."). Pounce replaced by
  **Silk Reel** (150° lash, radius 5.4, 16 Physical, blockable, pulls caught
  players; second 9 Physical lash below half). Web Bridges 15 -> 18 Physical,
  drop radius 4.5 -> 5.4, shorter climb/perch; Web Snare 6 -> 10 Soul, radius
  4.6 -> 5.8; Brood Sac radius 3.0 -> 3.8, sacs 2 -> 3; Web Burst 9 -> 13
  Physical, radius 7.5 -> 9.4. Phase 1 teases Web Bridges, Web Snare, Silk Reel;
  Brood Sac/Web Burst below half in phase 2.
- **Cave Spider — The Deep Stalker** -> phase 2 **The Brood-Mother Below** (65%,
  yellow, 7 s; rise "The Rift opens, and every egg in the shaft answers.").
  Venom Bite 11 -> 15 Physical, range 4.6 -> 5.75, arc 105 -> 120°; Venom Spray
  7 -> 10 Soul, range 8 -> 10, cone 48 -> 58°; Ceiling Drop 12 -> 16 Physical,
  radius 3.4 -> 4.25; Egg Sacs 5 -> 8 Soul, radius 3.0 -> 3.75; Toxic Veil 6 ->
  9 Soul, radius 4.2 -> 5.25; 4-charge Venom Brood burst 4 -> 9 Soul. Phase 1
  teases Bite, Spray, Ceiling Drop; Egg Sacs/Toxic Veil below half in phase 2.
- **Drowned — The Drowned Captain** -> phase 2 **Admiral of the Sunken Fleet**
  (65%, red, 7 s; rise "The Rift opens, and my whole sunken fleet answers.").
  Anchor Toss impact 6 -> 10 Physical, radius 2.4 -> 3.0; slam 11 -> 15 Physical,
  radius 2.8 -> 3.5; Undertow Pull 6 -> 10 Soul, reach 9 -> 11, cone 100 -> 115°;
  Trident Return 7/11 -> 11/15 Physical, lane width +25%; Bilge Burst 8 -> 12
  Soul, radius 4.5 -> 5.6; Barnacle Mines 9 -> 13 Soul, trigger 1.5 -> 1.9,
  blast 2.3 -> 2.9. Phase 1 teases Anchor Toss, Undertow Pull, Trident Return;
  Bilge Burst/Mines below half in phase 2.
- **Wolf — The Grey Alpha** -> phase 2 **The Unending Hunt** (65%, red, 7 s;
  rise "The Rift opens, and the pack pours through it."). Frenzy Run replaced by
  **Frenzy** (howl shockwave circle radius 8, 11 Physical + push, then Speed II +
  Strength I for 6 s on her and nearby wolves; buffs removed at clean-up). Pack
  Circle 9 -> 12 Physical, ring radius 5.2 -> 6.5, lane width 1.2 -> 1.5; Savage
  Bite 10 -> 14 Physical, arc 100 -> 115°, range 4.2 -> 5.25; Alpha Howl 8 -> 12
  Physical, radius 7 -> 8.8; Pounce flight 10 / landing 13 -> 12 / 16 Physical,
  landing radius 2.9 -> 3.6. Phase 1 teases Pack Circle, Savage Bite, Alpha Howl;
  Pounce above half in phase 2, Frenzy below half.

### Passive brain (`common::passive`)

All six converted to two phases with 35/65 shares, 7 s rift delay (Polar Bear
keeps 25/75 and its own prelude), non-empty `phase1_pool`, and `half_pool` kept
or widened; melee damage raised +2.5-4, armor/toughness +1-2, first cooldown
70/80 -> 50-55, lock/telegraph times tightened, recovery 1.5 -> ~1.2.

- **Piglin — The Hoardkeeper** -> phase 2 **The Gilded Sovereign** (65%, red,
  7 s). Pools: phase 1 [Coin Toll, Gilded Cage]; phase 2 above half + Golden
  Lanes; below half Debt Chain. Coin Toll 9 -> 13, radius 2.0 -> 2.6, coins 5 ->
  6; Golden Lanes 10 -> 14, half-width 0.45 -> 0.6, length 5 -> 6; Gilded Cage
  10 -> 13, radius 2.3 -> 2.9, band 0.55 -> 0.7, coins 3 -> 4; Debt Chain now
  Physical 13 (was stale 9/marked Soul), pull 1.8 -> 2.4, Slowness 4 s, wider and
  longer. The Toll: armor per coin 2 -> 2.5 (up to +15), faster coin drift,
  pickup radius 1.15 -> 1.25, player Speed 4 -> 5 s. Melee 7 -> 11; armor 1 -> 3,
  toughness 2 -> 3.
- **Zombified Piglin — The Wrathful Dead** -> phase 2 **The Unquenched Wrath**
  (65%, yellow, 7 s). Pools: phase 1 [Reaping Arc, Grave Miasma]; phase 2 above
  half + Butcher's Haunt; Wrath Unbound still forced by the meter. Frenzy Leap
  replaced by **Butcher's Haunt** (3/4 spectral swords orbit then dive in turn on
  tracked circles, 10.5 Physical, radius 1.5 bulk, blockable). Reaping Arc 12 ->
  15.5 Physical, radius 2.4 -> 2.9 bulk, cone 48 -> 58°, back-swing 35/50%;
  Grave Miasma 3 -> 9.5 Soul per pulse, radius 2.2 -> 2.8; Wrath Unbound 14 ->
  14.5 Soul, radius 2.6 -> 3.0 bulk, stronger push and buff. Melee 8 -> 11.5;
  armor 2 -> 3, toughness 2 -> 3. Undead sun immunity verified global.
- **Polar Bear — The Glacier Bear** (2 phases kept 25/75 with its own
  `RisingWinter` prelude). Snow Quake 10 -> 13.5 Physical, radius 7 -> 8.5;
  Ice Charge (the group's one body charge) 12/8 -> 16/11.5 Physical, half-width
  1.3 -> 1.7, crash radius 3.4 -> 4.2; Blizzard Aura 2.5 -> 7.5 Soul per pulse,
  radius 9 -> 11, cold 12 -> 15; Ice Armor +8/+4 -> +10/+5 (fire still melts it);
  Hibernate heal 1.5 -> 2.5/s, wake daze 1.5 -> 2.0 s; Cold aura 0.5 -> 0.65,
  freeze damage 1 -> 2/s. Melee 8 -> 11.5; armor 4 -> 5, toughness 3 -> 4.
  Fixed duplicated [blizzard_aura]/[ice_armor] config text.
- **Snow Golem — The Snow Guardian** -> phase 2 **The Ever-Winter Warden**
  (65%, blue, 7 s). Pools: phase 1 [Snowball Volley, Ice Lance]; phase 2 above
  half adds Whiteout + Avalanche; Snowbound Sentinels below half. Powder Roll
  replaced by **Avalanche** (ring band inner 2.8 / outer 7.8, 13 Physical + shove,
  heavy windup). Whiteout circles 5 -> 9.5 Physical, radius 2.2 -> 2.75, marks
  non-overlapping; Snowball Volley 4 -> 7.5 Physical, radius 1.8 -> 2.1,
  scattered non-overlapping; Ice Lance 8 -> 12.5 Physical, length 14 -> 15,
  width 1.6 -> 2.0; Sentinels 5 -> 9.5 Physical, radius 2.5 -> 3.1, ring 4.5 ->
  5.0. Melee 4 -> 8.5; armor 2 -> 3, toughness 0 -> 2; below-half armor bonus
  4/0 -> 5/2. Fire weakness kept.
- **Copper Golem — The Copper Timekeeper** -> phase 2 **The Final Hour** (65%,
  white, 7 s). Pools: phase 1 [Bell Toll, Rod Grid]; phase 2 above half adds Arc
  Discharge + Magnet Pull; Hour Hand below half. Clockwork Storm beat 2.0 ->
  1.75 s, radius 2.2 -> 2.75, damage 5 -> 8.5 Soul, rod radius 2.4 -> 2.95;
  Rod Grid spark 5 -> 8.5 Soul (draw radius unified with hit radius 2.0), wind-up
  20 -> 18; Bell Toll 8 -> 12.5 Physical, radius 6.5 -> 7.8; Arc Discharge 7 ->
  10.5 Soul, radius 5.2 -> 6.2; Magnet Pull radius 8 -> 9.5, pull 0.7 -> 0.85 s,
  strength 0.24 -> 0.32; Hour Hand 8 -> 12.5 Physical, radius 7 -> 8, width 0.7
  -> 0.9 (drawn = hit corridor union sweep), sweep 1.3 -> 1.15 s. Melee 6 -> 9.5;
  armor 6 -> 7, toughness 3 -> 4; below-half bonus 6/3 -> 7/4. No weathering.
- **Sniffer — The Rootkeeper** -> phase 2 **The First Root** (65%, yellow, 7 s).
  Pools: phase 1 [Root Eruption, Burrow Dig]; phase 2 above half + Ancient Stomp;
  Seed Pods + Primordial Wave below half. Burrow Dig reworked from lane plow to
  rooted tracked-circle eruption (13 Physical, 4.2 radius; 2 relics + 1 root pod
  9.5 Soul). Root Eruption 8 -> 12.5 Physical, radius 2.4 -> 3.0, spaced clear,
  staggered +7 ticks; Ancient Stomp 10 -> 13.5 Physical, radius 5.5 -> 6.8
  (+0.7 enraged), opening 8 -> 10 ticks; Seed Pods 6 -> 9.5 Soul, radius 2.6 ->
  3.25; Primordial Wave 6 -> 9.5 Soul, radius 8 -> 10, cover stop kept. Melee
  9 -> 12.5; armor 5 -> 6, toughness 3 -> 4; below-half armor 6 -> 7.

### Bespoke (`zombie`, `skeleton`)

Both state machines gained the full two-phase flow: `phase` field, saved-phase
load, `phases::guard` every living tick, `Rising` state with
`health::set_invulnerable`, `common::rise::play_rise` for `RISE_TICKS`, schedule
the next phase on the false death (`phases::take_died`, `take_fair` spent, `Rise`
with a `RiftRise` prelude, fresh gear on rise, no advancement), and the
advancement only on the last phase's fair death. Phase 1 runs a smaller moveset.

- **Zombie — The Hollow Lord** -> phase 2 **The Lord of Echoes** (65%, purple,
  7 s; rise "The Rift tears wider for its lord. Every voice he ever kept answers
  it now."). Phase 1: Hollow Cleave, Hollow Scepter, Audience; phase 2 adds Soul
  Pull and stronger Audience (3 courtiers / 4 mimics). Court Charge replaced by
  **Hollow Cleave** (150° arc, reach 2.6 bulk (~6 blocks), 17 Physical, blockable;
  below half second 170° / 14 Physical arc after a held beat). Court of Echoes
  now echoes Hollow Cleave (10.5 Physical, teal arc) and Scepter (8 -> 10.5,
  radius 2.0 -> 2.4). Hollow Scepter 15 -> 18 (second 12 -> 14), ring reach
  2.6 -> 3.25 bulk, wind-up 24 -> 19, settle 18 -> 13, hit band clamped exactly
  to the drawn annulus; Soul Pull burst 11 -> 14 Soul, pull radius 4.2 -> 5.25,
  burst radius 2.0 -> 2.5; Sovereign's Fall 20 -> 15 Soul centre, radius 7.4 ->
  9.2 blocks, faster rise/fall, re-arms at half of each phase; Audience channel
  46 -> 40, echo delay 12 -> 10. Shared LOCK 8 -> 7, recovery 1.4 -> 1.2 s; the
  stuck/out-of-reach dash trackers removed; attacks start within 8 blocks so
  vanilla AI closes the gap. Sun ward kept.
- **Skeleton — The Bonewright** -> phase 2 **The Bonewright Ascendant** (65%,
  yellow, 7 s; rise "The Rift splits wide, and every arrow of every watch it ever
  kept answers the call."). Phase 1: Stuck Arrow Volley, Bone Shot, Knockback
  Shot; phase 2 adds Wheel and the quiver Ascendant gimmick (wait x0.75, max
  stuck arrows 10 -> 14). Stuck Arrow Volley 7 -> 12 Physical, spread 1.6 -> 2.0,
  mark radius 0.8 -> 1.0; Bone Shot 14 -> 18 Physical, length 5 -> 6.25,
  half-width 0.32 -> 0.40; Knockback Shot 5 -> 10 Physical, push 2.6 -> 3.4,
  lift 0.5 -> 0.8, length 9 -> 11.25, half-width 0.55 -> 0.70; Wheel 9 -> 13
  (second 8 -> 11), radius 3.4 -> 4.25, half-width 0.34 -> 0.43; Endless Quiver
  refire 8 -> 12 Physical, wait 3.2 -> 2.8 s, wind 14 -> 12, range 8 -> 10.
  Shared LOCK 8 -> 7, recovery 1.6 -> 1.25 s. The skeleton now receives its
  configured 2.11x phase size (`apply_size`/`clear_size`) consistently with
  `play_rise` and the shared size table. Sun/fire ward kept.

## Verification

- `cargo check --lib --target wasm32-unknown-unknown`: clean, 0 errors / 0
  warnings.
- `cargo test --lib`: 76 passed, 1 failed. The only failure is the pre-existing
  shared test `bosses::neutrals::tests::every_boss_has_one_name_everywhere`
  (`src/bosses/neutrals.rs`), which asserts every phase of a neutral profile has
  the same name as `advancement.title`; it conflicts with the required unique
  phase-2 names (fails on enderman "The Unblinking Eye", and likewise Spider,
  Cave Spider, Drowned, Wolf). That file was out of scope and left untouched;
  the test needs relaxing to allow a later phase its own name. All passive tests,
  config-parse tests, shape/cue uniqueness and shield tests pass.
- `docs/BOSSES.md` was left untouched and is now stale for these 14 bosses
  (renamed/reworked abilities and retuned numbers); this file records the new
  kits. `Cargo.lock` restored; Warden and Wither untouched.
