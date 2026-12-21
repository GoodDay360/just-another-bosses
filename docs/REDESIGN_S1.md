# S1 redesign notes — caster / spectral batch

Design notes for the Manager to merge into `docs/BOSSES.md` / `docs/REDESIGN.md`. One section per
boss: fantasy, fight identity, signature mechanic, attacks (kind, numbers, tell, counter), weakness
and preparation, assumptions, and what still needs in-game playtesting.

## Resume state (S1)

Branch `redesign/s1` in `D:\Code\jab-s1`, merged with main @0fc0697 (neutral/passive `kit` hooks).
**All S1 work is finished and committed. Final deliverable below.**

Done, one commit each (each `cargo horizon-mod check` clean + `cargo test --lib` 78 passing):
- Witch — 3d21abf · Evoker — 845fbbe · Ghast — 1d20652 · Enderman — 6f26fa0 · Phantom — 1c9750e
- Endermite — 3e4e723 · Vex — 4fa83d0 · Guardian — 85bd8d7 · Elder Guardian — d76ce6f
- Drowned — c390975
- Blaze — 087c689 · Bogged — 2dba58b · Parched — e673fbc (also redesigned on this branch;
  S2 was independently assigned blaze/bogged/breeze/parched as an assist — **duplicate work to
  resolve at merge**. Breeze's redesign was left uncommitted/unfinished and its folder reverted to
  main; S2 owns it.)
- Polar Bear — final assist commit (this note's commit; passive brain `kit: Some(&KIT)`, The Long
  Winter).

Shared-code notes for the Manager: (a) neutral `Profile.abilities` metadata kept on Enderman and
Drowned because `src/bosses/neutrals.rs` tests read it, and on Polar Bear because
`src/bosses/passives.rs` tests require 4..=6 `abilities` entries; (b) shared
`common::neutral::profile::Shape::{Wave,Geysers,Whirlpool}` emit one dead-code warning after the
Drowned redesign (shared code untouched); (c) `graphify-out/` refreshed by `graphify update .`.

No pending work on this branch unless the Manager asks for fixes after merge.

## Witch — The Coven Matriarch (1 phase, size 1.54 → 3.0 blocks)

- **Fantasy:** a Rift brewer bound to her cauldron and to the coven that still answers her call;
  her potions no longer fade.
- **Fight identity:** risk/interruption puzzle in a radius. Her big move is a channelled brew.
- **Signature — The Brew (Cauldron Hex):** she plants a cauldron at her feet and channels for
  ~2.2 s (up to +20 ticks held to catch early interrupts; ~1.7 s below half health). A violet ring
  tracks her prey's ground the whole channel and turns acid green 9 ticks before impact.
  - **Interrupt:** ANY damage to her during the channel spoils the brew — the cauldron bursts into
    steam, no curse lands, and she reels dizzy for ~1.3 s before the normal 1.5 s recovery (the
    punish window).
  - **Uninterrupted:** a flask arcs out (0.6 s) and bursts in a 4.2-block ring: 9 soul at centre
    down to 40% at the rim, plus poison II, slowness I and weakness I for 6 s. **Milk** lifts it.
- **Bottle Toss:** 3 flasks (4 below half health) lobbed in high arcs at tracked marks; each lands
  in a 2.2-block ring for 5 soul + slowness, then leaves a 2.2-block pool for 2.4 s pulsing every
  0.7 s for 2.5 soul + slowness. **Arena:** the flask is a physical arc — a roof, ceiling or
  overhang in its path shatters it up there (the pool sits on the roof and the marked ground
  below is never struck). Fighting her under cover blanks the move.
- **Coven Circle:** three spectral brewing stands rise in a triangle (circumradius 4.6) drawn
  around the marked ground, snapping to the floor under each corner. After a ~1.7 s charge (the
  edges turn acid green on the last 9 ticks) the stands answer one by one: 3 pulses (4 below
  half health), 0.7 s apart. Each pulse hits everyone inside the triangle (the edges are the exact
  boundary) for 4 soul + slowness + poison. The stands sink after the last pulse. This is the
  arena-shape move: leave the triangle.
- **Vanish:** she vanishes in smoke for 0.5 s and steps out ~8 blocks away on a flank around her
  prey. The spot where her prey stood at the vanish is marked at once; ~1.2 s after the vanish a
  flask arcs in from her new hand and bursts there for 6 soul in 2.4 blocks + slowness. A combo
  that resets range and punishes standing still.
- **Tells / palette:** violet dust while aiming, acid-green dust once locked (last 9 ticks); brew
  particles are `minecraft:witch` splashes, violet `effect` motes, smoke and splash; each move has
  its own layered score (brewing-stand rolls, witch voice, potion throw/break, extinguish hiss).
  Intro: brew fumes column + violet shockwave + smoke/splash burst; defeat: cauldron spills
  (brewing roll, four breaking flasks, extinguish hiss, smoke column).
- **Weakness / prep:** hit her mid-channel to spoil the Brew; **milk** clears all hexes; fight under
  cover to defeat Bottle Toss; leave the Coven triangle; keep moving against Vanish. Bring a
  ranged weapon for interrupt windows, milk buckets, and a shield does not stop her hexes (all of
  her damage is soul) — armour matters less than positioning and milk.
- **Config:** `[cauldron_hex]`, `[bottle_toss]`, `[coven_circle]`, `[vanish]` in `witch.toml`.
  Values scale from her shared size row (`sizes.toml` → `witch`).
- **Assumptions:** interrupt threshold is "any damage" (health drops at all during the channel);
  the Coven triangle is a flat 2D boundary within a generous height band (slopes up to ~3 blocks
  are covered); Bottle Toss cover detection tests the arc's centre against block collisions;
  the Vanish destination is snapped to ground within 10 blocks below the flank point.
- **Needs playtesting:** interrupt window feel (is 2.2 s too long/short; is the +10-20 tick hold
  fair), Coven telegraph clarity at the triangle corners, whether Bottle Toss's roof interception
  is readable in natural terrain, Vanish destination landing (cliffs/water), damage numbers vs.
  the Wither baseline, and that no pool/stand/display survives a quit mid-attack.

## Evoker — Rift Evoker (2 phases, size 1.74 → 3.4 blocks)

- **Fantasy:** an illager who spoke a word the Rift answered; the word outlived the speaker and
  the totem in its hand holds what is left. It still finishes the rite to a congregation that is
  no longer there.
- **Fight identity:** rune dance — deny the spell by standing in it. Phase 1 (25%) is a taste of the
  signature (only Spoken Runes, slower cadence); at 25% the first body falls for real, the totem
  gathers during the silence, and the full kit rises.
- **Signature — Rune Denial (Spoken Runes):** it speaks 4 runes (5 below half health) onto the
  ground: one under its prey at cast time, the rest ringed around the prey and around the Evoker.
  Each rune is a 1.7-block circle (exact hitbox), jade while live, bone-white for the last 9
  ticks, with its own staggered fuse (~2.1 s + up to ~0.3 s each). At zero it erupts: 9 soul at
  the centre down to 50% at the rim.
  - **Denial:** stand inside a live rune continuously for 0.5 s (a bright ring collapses inward
    as the hold builds) and it is **silenced**: it fizzles into grey smoke and never erupts.
    Leaving resets the hold.
  - Below half health it speaks a **second delayed pair** once the first set has resolved: one
    under its prey and one under itself (10 ticks after the first set clears).
- **Fang Chase (Physical, shield blocks facing the Evoker):** a line of 7 fangs (10 below half
  health, quicker steps) erupts out of the floor from the Evoker toward its prey; the path turns
  toward the prey by at most ~19° per fang, so strafing sideways makes it trail behind. Each fang
  is a 1.7-block circle marked ~0.7 s ahead, 8 physical. Bone spikes (`bone_block`) erupt with it.
- **Totem Leap (Physical, shield blocks facing the landing ring):** the totem arcs to a marked
  3.4-block ring that tracks its prey then locks 9 ticks before impact; the Evoker blinks to the
  mark and slams for 13 physical (45% at the rim) with a crown of 8 bone spikes. It lands in your
  face, so the recovery after is the opening. Below half health it leaps **twice** (second leap
  quicker, after a 10-tick beat).
- **Wololo (Soul, cover counters it):** raises its totem and speaks the word in a 96° wedge 11
  blocks long. The wedge outline (two edges, three arcs) tracks the prey then locks; **the drawn
  wedge is clipped to line of sight from the Evoker's mouth**, so walls and pillars cut holes in
  it, and anyone behind cover is never struck. On release the word rolls out across the wedge:
  8 soul (60% at the far arc) and nausea for 4 s (milk lifts it).
- **Fang Ring (Physical, shield blocks facing the Evoker):** the vanilla fang circle grown up: 8
  fang circles (1.25-block radius) on a 2.9-block ring around its prey (the centre is safe, the
  gaps between fangs are narrow). It tracks then locks 9 ticks out; all 8 erupt for 9 physical.
  Below half health the ring answers a **second time** 12 ticks later (fixed where it formed).
- **Rite Unbound (Physical, shield blocks facing the Evoker; below half health only):** the
  finisher. Two arms of fangs unwind from the Evoker's feet out to 9 blocks, turning 24° per pair
  (14 pairs, 3 ticks apart, 15-tick fuse): a spinning double spiral of 1.35-block fang circles,
  8 physical each. The arms are close near the Evoker and spread apart outward — run between them
  or stand outside.
- **Tells / palette:** jade dust while aiming, bone-white once locked (last 9 ticks); `enchant`
  motes, soul fire, bone sparks. Audio: each spell has its own layered score (evoker
  prepare/cast/wololo voice, illusioner cast, fang attacks, bone blocks, mace slam, conduit).
  Intro: totem arrives in a jade shockwave and enchant column. Below-half turn: a 54-tick
  transformation — the totem flies wide in an inward vortex and splits into three circling echoes
  (orange glow) as a shockwave, flash and bone blow outward. Phase 1 death: totem shatters
  upward; phase 2 rise: prelude `SecondWord` (a totem descends from the sky onto rune rings over
  80 ticks during the silence). Defeat: totem and echoes scatter as bone debris. Rite show: the
  Unspoken Rite (110 ticks) — the totem rises from the altar with bone echoes spiralling in, a
  vortex gathers the word, then a burst.
- **Weakness / prep:** **stand in runes** to silence them (pace yourself: your Speed helps you
  cross between them); **a shield** facing the Evoker stops fang chases, totem slams, fang rings
  and the spiral; **cover** blanks Wololo; milk cures nausea. Its physical spells reward armor
  and a shield; its runes (soul) ignore armor but can be denied.
- **Config:** `[spoken_runes]`, `[fang_chase]`, `[totem_leap]`, `[wololo]`, `[fang_ring]`,
  `[rite_unbound]` appended to `evoker.toml`; numbers scale from the shared size row (`evoker`).
- **Assumptions:** phase 1 uses only the signature (phase1_pool = [0]); the below-50% turn is the
  existing MobBoss enrage and unlocks Rite Unbound (half_pool keeps 5 of 6 abilities above half);
  the Rune second wave is gated by `enraged` (no phase parameter reaches the kit); Wololo's
  line-of-sight test is a sampled AABB ray (`has_collisions`) and the roll-out is visual — the hit
  resolves at the release tick from the fully drawn wedge; Totem Leap lands the Evoker at the
  mark's ground point.
- **Needs playtesting:** Rune Denial feel (hold 0.5 s, 1.7-block circle, staggered fuses — too
  many/too few runes, second wave fairness), whether the held-hold ring is readable mid-fight,
  Fang Chase turn rate (strafe-friendly?), Totem Leap distance/teleport landing on slopes,
  Wololo wedge clipping readability and whether the 1.0-block sampled ray matches block faces at
  grazing angles, shield-facing checks for fangs from `cx.position()`, the spiral's density and
  frame cost, and that no totem/rune prop or prelude/rite helper survives an interrupted fight.

## Ghast — Wailing Ghast (1 phase, size 1.75 → 7.0 blocks)

- **Fantasy:** grief that never ended — it lost something before the Rift was sealed and the Rift
  gave its mourning a place to live. The fire it throws is that grief finding somewhere to go.
- **Fight identity:** moving target in a vertical arena. It hangs high and wide (7 blocks across),
  rains tears, drags you upward into its reach — and can be **grounded** if you hurt it while it
  wails.
- **Signature — Grief Echo (Wail Echo):** it wails and spits 3 tears (4 below half health) one
  after another. Each tear's mark (3.2-block circle) tracks its prey while tear-blue and locks
  white 9 ticks before impact; it lands for 8 soul (50% at the rim). **The moment each tear is
  loosed, a ghost mark blooms where the prey stood 1 s earlier** (a dimmer blue ring with a cross
  inside, white when locked, 2.5-block circle): a beat after the tear lands (0.5 s), the echo
  bursts there for 6 soul. Stand still and both find you; keep moving and both fall behind.
- **Sorrow Rain (Soul; cover blanks it):** tears fall from 24 blocks up onto marked 2.6-block
  circles around its prey — 5 tears (6 below half health), one every 0.5 s, each landing after
  ~1.3 s for 7 soul. **Overhead cover catches them:** if there is solid cover above the mark
  (checked up to 24 blocks), no ground ring is drawn, nothing is struck there, and the tear merely
  splashes on the roof above.
- **Mourning Pull (Soul; cover and sprinting counter it):** the Ghast inhales for ~1.5 s: a
  vortex draws in, the reach (14 blocks) is drawn as a soft ghost ring, and the circle under the
  Ghast (5.5 blocks, marked and locking white) is the burst. Everyone inside the reach with a
  **clear line** to it is dragged toward it and lifted slightly each pulse (cover blocks the pull
  entirely). When the inhale ends the circle bursts: 10 soul at the centre down to 40% at the rim
  (caught height 9 blocks above the ground, so the lifted are hit too). Sprint out of the circle
  or break line of sight.
- **Grounded Wail (Soul; the weakness — interrupt it):** the Ghast stops and wails for ~2.5 s
  (~2.0 s below half health), marking a huge 10-block circle under it; when the wail ends the
  circle bursts for 12 soul at the centre (40% at the rim) with a pillar and ring shockwave.
  **Interrupt:** deal 8% of its health while it wails and the wail breaks — no blast at all, and
  the Ghast crashes to the ground (on the nearest clear 7-block-wide spot) and lies dazed for
  2.5 s (plus the normal 1.5 s recovery): the fight's longest opening. A small harmless dust
  shockwave and a few crying-obsidian shards mark the crash; circling motes mark the daze.
- **Sorrow Bloom (Soul):** tears drop in sequence around its prey (3; 4 below half health, the
  later ones scattered 2.4-4.2 blocks around it). Each lands in a 1.8-block marked circle for 6
  soul, then a ghost "bud" ring appears and half a second later **eight petal circles** (radius
  1.05, on a ring of 3.4 blocks around the landing spot) appear for 0.7 s and all erupt at once
  for 6 soul each. The centre of the bloom and the ground outside the ring are safe; the gaps
  between petals are narrow.
- **Tells / palette:** tear-blue dust while aiming (`0x9AD8FF`), stark white once locked
  (`0xFFFFFF`), dim ghost blue (`0x5C8FB8`) for the echo marks and pull reach; palettes use
  `soul`, `soul_fire_flame`, `cloud`, `large_smoke`, `white_ash`-free cold tones. Audio: each move
  has its own score (ghast scream/warn/ambient/shoot, glass breaks, mace smash, thunder, horns,
  respawn-anchor charge, crying-obsidian/glass shards). Intro: ghast call + anchor charge roll +
  goat horn with a tear-blue shockwave, soul column and cloud burst. Below half (the turn, 60
  ticks): scream, charge roll, inward vortex; its three orbiting tears fly wide and three violet
  echoes join them, then a white flash, emitter blast, large shockwave and soul column. Defeat:
  ghast death + glass break + sink of tears, a 90-tick rain of soul motes, column, shockwave,
  emitter blast and crying-obsidian debris. Rite show: the Well of Tears (120 ticks) — a tear
  rises from the altar with six crying-obsidian shards spiralling in, an inward vortex and soul
  rain, then a burst.
- **Weakness / prep:** **keep moving** (Wail Echo leaves ghosts one second behind; the rain and
  bloom cover where you stand); **shoot it while it wails** to ground it (bow or ranged, the
  intended counter); **fight under cover or behind a wall** to blank Sorrow Rain and block
  Mourning Pull; sprint out of the marked circles for Grounded Wail and Mourning Pull. Bring a
  bow, blocks or an overhang, and remember its own fire is fire-resistant.
- **Config:** `[wail_echo]`, `[sorrow_rain]`, `[mourning_pull]`, `[grounded_wail]`,
  `[sorrow_bloom]` appended to `ghast.toml`; numbers scale from the shared size row (`ghast`;
  sizes in this folder's constants are multiplied by the table scale relative to 1.75).
- **Assumptions:** the Ghast keeps vanilla hovering (MobBoss pauses its AI during attacks;
  Grounded Wail teleports it to a clear ground spot and holds it there for the daze); "grounded"
  is implemented as the crash + dazed window + cancelled blast (no extra mob effect); echo marks
  use the focus target's recorded positions for the last 1 s (prefilled with the cast spot so the
  first echo is "where you stood at cast"); cover/LOS tests are sampled AABB ray checks
  (`has_collisions`, 1.0-block steps); Grounded Wail's interrupt threshold is 8% of its phase
  health; half_pool keeps Wail Echo, Sorrow Rain and Sorrow Bloom above half, with Mourning Pull
  and Grounded Wail joining below half; the vanilla Ghast's own fireball AI is unchanged between
  attacks.
- **Needs playtesting:** Echo readability (dim blue ghost ring with cross vs. live marks; is the
  1 s lag + 0.5 s echo delay fair), Sorrow Rain cover detection in natural Nether terrain (a low
  ceiling counts as cover), Mourning Pull strength/lift and whether the 5.5-block burst is
  escapable from the map edge/ceiling, Grounded Wail interrupt threshold (8% — one power bow
  shot vs. a few seconds of melee), whether the 7-block-wide crash landing finds a clear spot in
  cramped Nether rooms, Sorrow Bloom petal-gap geometry, frame cost of prop-heavy attacks, and
  clean-up of every prop (tears, echoes, prelude/rite props) when the fight is interrupted.

## Enderman — The Rift Seer (1 phase, size 1.21 → 3.5 blocks; neutral brain with `kit: Some(&KIT)`)

- **Fantasy:** an enderman that slipped through a gap in the Dragon's seal and saw what is held
  back there; part of that sight stuck in its eyes, and it cannot look away.
- **Fight identity:** gaze duel with teleports and terrain theft. It plays the neutral brain
  (`common::neutral::boss::MobBoss`) with bespoke moves, presence and helpers in its folder.
  Above half health (not enraged) it uses Staring Tether, Blink Strike and Pillar Take; below
  half, Rift Step and Rift Bloom join in and every move turns up. The neutral `Profile` keeps five
  `Ability` entries as metadata for the brain's pool/weights (`early` marks the above-half set)
  and for the shared registry tests; the moves themselves are the kit's, with their own sound
  scores (the `Ability.cue`s are metadata only, distinct from every other neutral boss's).
- **Signature — The Gaze (Staring Tether):** the Seer locks a tether of rift light from its eyes
  to its prey (drawn every tick as a fading violet-to-pink line) and marks the ground under them
  (3.0-block circle, violet → pale flare-pink for the last 9 ticks; it follows the prey, so you
  cannot simply outrun it). If it holds to the end (~2.4 s, ~1.9 s below half, jittered and
  sometimes held): 10 soul at the centre down to 40% at the rim in the circle, plus **Blindness**
  for 5 s (milk lifts). **Break the stare** by breaking line of sight (a wall, a corner, **or a
  standing Pillar Take pillar**) or by standing in **water** (block state at feet/body/head
  contains `water`): the tether snaps, the mark vanishes, and the Seer reels dazed for 18 ticks —
  the opening.
- **Blink Strike (Physical, shield blocks facing the landing circle):** marks a 2.2-block circle
  2.2 blocks beyond the prey as seen from the Seer, following them until it locks; two crossing
  strips (arms 4.6 blocks each side from the landing point, half-width 0.9, at ±45° through it)
  are the exact hitbox. At the end the Seer blinks to the circle and cuts the cross: 11 physical
  (60% falloff in the circle, edge value on the strips). 16-tick settle after. Below half it
  strikes twice (the second after a 10-tick beat).
- **Pillar Take (Physical, shield blocks facing a footprint; the arena move):** marks 3 footprints
  (4 below half; quicker fuse below half): one under the prey that follows them until locked, plus
  two flanking at 3.6 blocks (the fourth 3.6 blocks behind them). Each 1.9-block footprint is the
  hitbox; when the fuse ends the pillars erupt together: 10 physical (70% at the rim), a 0.55
  launch, obsidian spikes (`stage::Spikes` + a small dust ring), and a tall **obsidian column**
  (`block_display`, 1.5 wide × 4.5 tall, violet glow) left standing for 4 s, then it sinks. The
  columns are **terrain for The Gaze**: `gaze_clear` tests the gaze line against every standing
  column, so hiding behind one breaks Staring Tether. Pillars are owned by the Presence's
  registry (`pillars.rs`) and expire, sink, or are removed at once when the Seer dies, leaves or
  the server stops.
- **Rift Step (Soul):** marks a 2.4-block rift circle where the prey stands (fixed; violet →
  pale, jittered 1.3 s fuse). Halfway through the fuse the Seer steps through and teleports onto
  the marked spot; when the fuse ends the rift bursts for 8 soul (50% at the rim). Step off the
  mark. Below half it opens a second rift at the prey's spot a 10-tick beat later (20-tick fuse).
- **Rift Bloom (Soul):** petals open on a ring of 4.2 blocks around the Seer (6 petals; 8 below
  half, which closes the gaps). Each petal is a 1.6-block circle (exact hitbox) marked for ~1.6 s
  (jittered; ~1.3 s below half); the centre (the Seer) and outside the ring are safe. All petals
  burst together for 9 soul (60% at the rim), then a 14-tick settle.
- **Tells / palette:** violet dust (`0x9D4DFF`) while aiming, pale flare-pink (`0xFFE6FF`) once
  locked (last 9 ticks); `reverse_portal`, `portal`, `large_smoke`, `soul`, crit sparks for cuts.
  Defense of each move: a settle/break/stagger tail holds the Seer still before the cadence gap.
  Presence: two floating `ender_eye` props ring its head (violet glow, turning hot pink and
  faster below half), violet dust + portal motes; arrival: scream/teleport score, violet
  shockwave + reverse-portal column + smoke; defeat: death score, reverse-portal column, violet
  shockwave, emitter-style portal blast, obsidian debris (its pillars fall with it). All props
  removed in `clean_up`; pillars also cleared there and in `death`.
- **Weakness / prep:** **break the stare** with cover, a Pillar Take pillar, or water (bucket);
  use **a shield** facing the landing spot to stop Blink Strikes and facing a footprint to stop
  a pillar's hit; step out of marked circles (Blink, Rift Step, Pillar footprints); stand close to
  the Seer or far outside the petals for Rift Bloom; **milk** clears blindness. Armor helps with
  the physical teleports and pillars; cover is the real defense.
- **Config:** `[staring_tether]`, `[blink_strike]`, `[pillar_take]`, `[rift_step]`, `[rift_bloom]`
  appended to `enderman.toml` via the kit; values scale from the shared size row (`enderman`).
- **Assumptions:** water = any block at feet/body/head whose block-state name contains `water`;
  the gaze's torso is 1.6 blocks above the prey's ground; the gaze's line test is a sampled AABB
  ray (0.6-block steps) plus a segment/cylinder test against standing pillars; pillars are visual
  displays (no world edits) that block only the gaze's line of sight (not movement) — hiding
  behind one works against the gaze, the Seer does not path around it; neutral brain has no
  `presence.enrage` call, so the below-half look change is driven from `Mood.enraged` in
  `tick`; neutral has no `kit.rite` hook yet, so the arrival cinematic is `Presence::arrive`
  (the altar rite itself is unchanged); pools: above half the first three abilities, below half
  all five; each attack carries its own settle/stagger tail because the neutral brain has no
  recovery state.
- **Needs playtesting:** Gaze break feel (LOS sampling vs. real cover corners, pillar cover
  radius 1.2 vs. visual 1.5/2, water check), whether the tether's 2.4 s/chase is fair and the
  18-tick daze reward is enough; Blink Strike cross readability and landing behind ledges;
  Pillar Take footprints on slopes/roofs and whether 4.5-block pillars look right at the shared
  size; Rift Step teleport landing on the prey's spot (collision with the player); Rift Bloom
  safe gaps at 6 vs. 8 petals; pillar persistence/cleanup (quit mid-pillar, `/kill @e[tag=just_another_bosses.fx]`),
  and whether the neutral brain's test that reads `profile.abilities` should be updated by the
  Manager to skip kit profiles.

## Phantom — Night Phantom (1 phase, size 5.0 bulk → 2.5 blocks tall, ~4.5 wide; mob brain with `kit`)

- **Fantasy:** it hunted the sleepless until it forgot what sleep was; the Rift gave it a sky with
  no dawn and it has circled it ever since.
- **Fight identity:** look-up duel from the dark sky. It stays high and untouchable between moves
  and only comes low to the ground while a move runs — **low is where it can be hit and knocked
  out of the air**, so every move is a risk for it. Five abilities (kept count); above half health
  it uses Shadow Dive, Swoop Pass and Perch (`half_pool` [0,1,3]); below half Night Echo and Wing
  Gale join in and every move turns up through the `enraged` flag.
- **Signature — Sky Ambush (Shadow Dive, Physical, shield blocks):** it vanishes into the dark
  sky; a **shadow** (a dark dust pool ring on the ground, radial 3.0-block danger circle) slides
  after its prey at 5.5 blocks/s (walk away from it), then locks moon-white for the last 9 ticks.
  At lock end it dives straight down onto the circle: 12 physical (40% at the rim), a vertical
  moon-dust streak, flash, blast and ash shockwave. It then hovers **low** (2.4 blocks up) for
  0.8 s. **Knockdown:** any damage while low knocks it to the ground: it crashes (mace gust,
  dust, black wool debris), lies dazed 44 ticks (dizzy motes), then clambers back into the air —
  this is the opening. Below half health it dives twice (the second shadow slides anew, quicker,
  after the low hover; 28-tick fuse).
- **Swoop Pass (Physical, shield facing the lane's start blocks it):** draws a lane from where it
  hangs toward its prey (a 2.2-block-wide strip, tracked until locked, with a chevron at the far
  end) and sweeps down it at low height: 10 physical to everyone on the strip. The strip is the
  exact hitbox (`common::strike::lane`). Below half health it wheels at the far end and sweeps
  back a second time.
- **Night Echo (Physical, shield facing up blocks a dive):** three marked 2.4-block circles open
  around the prey — the middle one under the real Phantom follows them, two flanking circles at
  3.4 blocks sit under hovering membrane props (a fourth behind the prey below half health). All
  lock together, then the Phantom and its echoes dive onto all of them at once: 8 physical each
  (50% falloff). The Phantom then hovers low (0.7 s, knockdown applies) and the echo props burst
  to ash.
- **Perch (the bait; no damage itself unless ignored):** it comes down to a low hover right over
  its prey and rests for ~2.6 s (~2.1 s below half; jittered, sometimes held). **Hit it while it
  is low** and it is knocked down (44-tick daze, everything after cancelled). Leave it alone and
  the last 18 ticks draw a growing 3.2-block ring under it that locks white and goes off as a
  wing-shriek: 7 physical (from above, shield blocks) and knockback, followed immediately by a
  quick Shadow Dive (2.8-block circle, slides at 6 blocks/s, 10 physical, then a low hover with
  knockdown, settle, fly up).
- **Wing Gale (Physical, shield facing the Phantom blocks it):** it drops to a low hover over its
  prey and gathers for ~1.5 s (~1.2 s below half) — a dark vortex streams inward, an outer ring
  (6.0 blocks) and an inner ring (2.2 blocks) are drawn, violet then moon-white. The band between
  them is struck: 9 physical and flung outward; the centre under it and the ground outside the
  outer ring are safe. Hitting it while it gathers knocks it down and cancels the gust. After the
  gust it settles 14 ticks then climbs.
- **Tells / palette:** dusk blue-violet dust (`0x6C63FF`) while aiming, pale moon-white
  (`0xEDEFFF`) once locked; a dark shade dust (`0x2A2140`) for shadows and low-hover rings; ash,
  large smoke and crit sparks; membranes for echoes. Each move has its own layered score (phantom
  swoop/flap/bite/ambient/hurt/death, sweep, mace, explosion, horn for the gust). Presence
  (`Wings`): three glowing `phantom_membrane` props wheel around it (violet glow; below half its
  enrage turn fires a 50-tick vortex and adds three crimson-glow echoes, then flash + emitter
  blast + shockwave + smoke column); arrival: phantom whistle/flap score + violet shockwave +
  ash column; defeat: death score, 80-tick ash rain, smoke column, shockwave, emitter blast and
  black wool debris. Rite show `Moonless` (110 ticks): black wool shards spiral around a rising
  membrane in a violet vortex and ash rain, then a burst. All props removed in `clean_up`; all
  blindness/visibility restored in every attack's `clean_up`.
- **Weakness / prep:** **knock it from the air** — strike it during Perch, the low hover after a
  dive, or the Wing Gale gather (sword reach reaches a 2.4-block hover; a bow works too);
  **shields** stop Shadow Dive, Swoop Pass, Night Echo dives, the shriek and Wing Gale (all
  physical); watch the **shadow** and keep walking away from it; stand close (inside 2.2) or far
  (outside 6.0) for Wing Gale; **overhead cover** limits its vertical room (its climb-out is
  clearance-checked so it never stuffs itself into a ceiling; a low roof also keeps it near
  reach). Milk clears nothing here — its damage is all physical.
- **Config:** `[shadow_dive]`, `[swoop_pass]`, `[night_echo]`, `[perch]`, `[wing_gale]` appended to
  `phantom.toml`; numbers scale from the shared size row (`phantom`, bulk 5.0).
- **Assumptions:** the Phantom is moved by teleporting the entity (MobBoss pauses its AI during
  attacks): it is hidden with `set_invisible` while in the sky, brought to 2.4 blocks above the
  ground for low phases and restored visible in every transition and in `clean_up`; the
  knocked-down state (down 42-44 ticks, then it climbs back) is the opening since the mob brain
  also adds `recovery_seconds` 1.5 after the move; dive hits arrive from 10 blocks above the mark
  (so any blocking shield blocks them, as vanilla blocks a blow from above); `soar` picks the
  highest clear spot among +12/+9/+6/+3 blocks so low ceilings do not suffocate it; the below-half
  turn is the mob brain's existing enrage (half_pool 3 of 5); the signature's second dive uses a
  28-tick shadow slide from the first landing spot.
- **Needs playtesting:** whether a 2.4-block hover is reliably reachable by melee against a
  4.5-wide phantom hitbox and whether the 16-tick hover window is too short (it then becomes a
  bow-only knockdown); Shadow Dive slide speed vs. walking/sprinting; Swoop Pass lane length and
  the pass dash height clipping terrain; Perch hover timing/telegraph; Wing Gale band geometry
  and push strength; Night Echo flanking circle placement near walls; Phantom teleports into
  low ceilings / water; clean-up of the membranes, rite props and invisibility after quit/death.

## Endermite — Pearl Endermite (1 phase, size 4.5 → 1.35 blocks; mob brain with `kit`)

- **Fantasy:** a pearl debt collector — it came through an ender pearl when it was thrown, and
  each time it returns it is more certain the debt belongs to whoever threw it.
- **Fight identity:** close-quarters portal chase built on **pearls**: it leaves glowing ender
  pearls standing in the arena (item-display pearls with strikeable `interaction` hitboxes, via
  `common::strikes`, tracked in a folder-local `pearls` registry like the Wither's anchors) and
  blinks, bites, rushes and discharges through them. Five abilities (kept count); above half
  health Gate Rush, Blink Bite and Orbit Spin (`half_pool` [0,1,3]); below half Debt Mark and
  Burrow Bite join in and every move turns up through `enraged`.
- **Signature — Pearl Gates (Gate Rush, Physical, shield facing a pearl blocks its burst):** it
  tops its standing pearls up to three (new ones planted around its prey: on them and to either
  side), dissolves into smoke, and a 2.2-block burst circle opens on every pearl it holds (violet
  → mint for the last 9 ticks). At the fuse it rushes through the pearls one after another, six
  ticks apart, teleporting to each: 8 physical in its circle (60% at the rim), a portal column and
  shockwave, and **the pearl is spent**. If every pearl is smashed before the fuse ends the
  rush collapses immediately: it stumbles out where it hid, dazed 40 ticks (the opening). During
  the fuse, breaking one pearl fizzles its circle; the rush skips it.
- **Blink Bite (Physical, shield facing the pearl blocks it):** picks the **nearest standing
  pearl to its prey**, marks a bite lane from that pearl through its prey (a 1.6-block-wide strip,
  traced until locked; bite circle 2.0 blocks at the prey, traced until locked) and at the lock
  blinks to the pearl and snaps down the lane: 9 physical on the lane, 11 in the bite circle
  (each target once). If the chosen pearl is smashed mid-fuse it picks another; if **no pearl
  stands**, the blink fails: it twitches in place, dazed 34 ticks (opening). 14-tick settle after.
- **Debt Mark (Soul; milk lifts the slowness):** marks a 2.8-block debt circle under its prey
  that follows them until it locks mint-white, then snaps: 8 soul (40% at the rim) + Slowness
  for 3 s. **A pearl inside the circle pays the debt instead**: the pearl shatters (portal
  discharge, no damage and no slowness). If no pearl is inside, dodge the locked ring.
- **Orbit Spin (Physical, shield facing the Endermite blocks it):** it marks a dim orbit track
  at 3.4 blocks around its prey and a burst circle at one point on the ring, then blinks onto the
  ring and spins around its prey like a saw blade for 26 ticks (0.42 rad/tick, about 1.7 turns).
  The 1.8-block circle it carries (drawn locked mint) is the hitbox: 8 physical (70% at the rim),
  each target struck at most once per spin. Step out of the ring, step through where the blade
  has already passed, or stay in the centre; 10-tick settle after.
- **Burrow Bite (Physical, shield facing the burst blocks it):** dives into the floor (dust and
  portal puff), tunnels under the ground toward its prey — a trail of stone bits and portal light
  marches from where it burrowed toward a 2.4-block circle that follows the prey and locks — then
  bursts straight up through it: 10 physical (50% at the rim), launch, stone/ash column; 12-tick
  settle while it sits in the open.
- **Tells / palette:** pearl teal dust (`0x2FE0B8`) while aiming, pale mint (`0xEAFFF8`) once
  locked; deep teal (`0x1E6F60`) for the orbit track; portal/reverse-portal particles, stone
  bits, sweeps and crit sparks. Each move has its own layered score (endermite
  ambient/hurt/death, enderman teleport, portal ambient, chorus flower grow, mace smash, glass,
  beacon deactivate). Presence (`Loom`): two pearl orbs wheel around it (teal glow, turning hot
  pink below half), arrival: score + teal shockwave + reverse-portal column + smoke, then it
  **plants three pearls** around itself for the fight's first anchors. Below-half turn (44 ticks):
  vortex, orbs fly wide, two hot echo orbs join, flash + emitter blast + shockwave + column.
  Defeat: death score, column, shockwave, blast, obsidian debris, and **every pearl shatters**
  (`pearls::clear_boss`). Rite show `PearlDoor` (100 ticks): four pearls spiral into a rising
  core in the altar, portal rain, vortex, finale burst. All display props removed in `clean_up`;
  pearls removed (display + hitbox + `strikes::forget`) in `death` and `clean_up`.
- **Weakness / prep:** **destroy the pearls** — each hit on a pearl's hitbox shatters it and
  closes an exit: Gate Rush fizzles when none remain, Blink Bite fails without one, Debt Mark can
  be paid by a pearl inside it; **a shield** blocks Gate Rush bursts, Blink Bite (face the pearl),
  Orbit Spin (face the Endermite) and Burrow Bite; step out of marked rings; for Orbit Spin leave
  its 3.4-block ring or dodge the saw. Bring a fast weapon or a bow (pearls have 0.95-block
  hitboxes; ranged breaks them from safety), milk for Debt Mark's slowness.
- **Config:** `[gate_rush]`, `[blink_bite]`, `[debt_mark]`, `[orbit_spin]`, `[burrow_bite]`
  appended to `endermite.toml`; numbers scale from the shared size row (`endermite`, 4.5).
- **Assumptions:** pearls are helper entities (`FX_TAG`); their display is an `item_display` and
  their strike box an `interaction` of width/height 0.95 (same pattern as the Wither's anchors)
  watched by `strikes::watch`, ticked from the presence every server tick; pearls are planted by
  the arrival (three around the boss) and by Gate Rush (topping the count up to three around the
  prey — so the first Gate Rush of a fresh reload uses existing ones), and are spent by a Gate
  Rush burst; a save/reload loses pearls as uncarried helpers (the boss still works: Gate Rush
  plants, Blink Bite fizzles); Gate Rush's start hides the boss with `set_invisible` and its
  `clean_up` restores visibility (same for Burrow Bite); the below-half turn is the mob brain's
  existing enrage; Debt Mark's pearl discharge fires if any pearl lies within the burst radius
  regardless of height.
- **Needs playtesting:** pearl hitbox size/readability with a sword (0.95 box, floats at 0.85) and
  whether breaking three during a 1.2 s Gate Rush fuse is feasible/fun; first-fight Gate Rush
  using the arrival pearls vs. later ones planted around the prey; Blink Bite lane length/width
  and 1.0 s fuse; Orbit Spin speed vs. walking pace and whether a 1.8-block moving blade reads
  clearly; Debt Mark tracking-to-lock timing and pearl discharge; Burrow Bite trail readability
  over grass/slabs; pearl cleanup on death, quit and server stop (`/kill @e[tag=just_another_bosses.fx]`
  and no dangling `strikes` watch entries); invisibility restored if the fight is interrupted
  mid-Gate Rush/Burrow.

## Vex — The Unbidden Vex (1 phase, size 3.0 → 2.4 blocks; variant brain)

- **Fantasy:** an evoker summoned it and died before dismissing it; the Rift's power held it in the
  world. It does not intend to be sent back.
- **Fight identity:** a rhythm puzzle around the signature **Untouchable**. Between its moves the
  Vex is a ghost (spectral wisps trail off it) and takes no damage — its brain sets
  `common::health::set_invulnerable` every tick it is not solid. Each move opens short **swing
  windows** where it turns **solid** (a golden ring glints at its feet — `solid()` particles every
  tick): only then does it have its real health scale back (`refresh_scale`, same formula as
  `health::Scaling`) and can be hurt. Five attacks (kept count); below half health every move
  turns up (`Brain::rate` 1.45).
- **Phase Slash (Physical, shield facing the Vex blocks):** a ghost ring marks a spot 1.5 blocks
  beside its prey; it phases there and turns **solid for a 16-tick swing window** while a 2.3-block
  circle under it shrinks, locks amber for the last 9 ticks and cuts: 9 physical (70% at the rim).
  2 cuts (3 below half), each from a new angle. The solid window is exactly the circle's countdown.
- **Cross Step (Physical, shield facing an arm's start blocks):** two (3 below half; third is
  diagonal) broad lanes cross at the prey's spot at cast (5 blocks each side, 0.9 half-width),
  drawn as strips. For each arm it blinks to the arm's start, turns **solid for 14 ticks** while
  the strip locks amber, then dashes down the arm: 8 physical on the strip (exact hitbox,
  `strike::lane`), then blinks to the next arm.
- **Latched Grudge (Soul):** blinks down beside its prey (2.4 blocks away, low enough to hit) and
  a grudge clings: a 1.8-block pulse ring follows the prey, locking each 0.8 s and pulsing 2.5
  soul (80% rim) + 2 s slowness, with a 2.8-block final-collection ring outlined around it. It
  cannot be outrun; **break it by hitting the Vex**: twice (3 below half) it stops and wrenches
  the grudge, turning **solid for 14 ticks** (`window_every_ticks` 26 apart, first after 22). Any
  hit during a wrench shatters the grudge (puff, shockwave, no further pulses, no collection);
  otherwise at the end it collects 9 soul (40% rim) in 2.8 blocks. Contact wraith: pulses are
  centred on the latched prey, so bystanders inside 1.8 are hit too.
- **Wail (Soul; the wind-up is the window):** winds up ~1 s completely **solid** (golden glint);
  **a hit during the wind-up breaks the scream** (staggers, no rings). Left alone it wails:
  3 concentric ring bands around it (centres 2.4/4.8/7.2, half-width 0.65; safe centre <1.75,
  1.1-wide gaps between bands, outside >7.85) burst from the inside out 8 ticks apart, 7 soul
  each; each band's boundary rings turn amber 9 ticks before their own burst. 4 bands below half.
- **Grudge Blades (Physical, shield facing the Vex blocks):** throws 3 (4 below half) spectral
  iron-sword displays in arcs at marked 2.0-block circles; each throw winds up with the Vex
  **solid for ~12 ticks**, the mark tracks the prey while blue and locks amber 9 ticks before the
  blade lands for 7 physical (60% rim). The next throw starts a 4-tick gap after the last launch;
  blades in flight and casts overlap.
- **Tells / palette:** spectral blue (`0x8FB4FF`) while aiming, sold amber (`0xFFE27A`) once locked
  (last 9 ticks), ghost blue (`0x4C6BAA`) for phase-in rings, and the golden solid glint
  (`0xFFD75A` ring + `enchanted_hit` sparks) for every swing window. Each move has its own layered
  score (vex ambient/charge/attack/death/hurt, teleport, sweep, trident throw/hit, soul sand
  break, glass). Intro: arrival score + blue shockwave + enchanted-hit column + smoke; defeat:
  death score, smoke column, blue shockwave, enchanted sparks. Gear: **The Grudge** (iron sword).
  No adds; `clean_up` on every attack and the brain clears the tangible flag.
- **Weakness / prep:** **learn the glint** — only attack inside swing windows (Phase Slash and
  Cross Step when it phases in beside you, Latched Grudge's wrenches, Wail's wind-up, Grudge
  Blade casts); hit the Wail wind-up or the Grudge wrench to cancel those moves outright; **a
  shield** facing the Vex blocks Phase Slash, Cross Step lanes and Grudge Blades; leave the
  marked circles and cross lanes; for Wail stand in a gap between bands or outside the last ring;
  **milk** clears the grudge's slowness. A fast weapon with reach helps reach the windows.
- **Config:** `[phase_slash]`, `[cross_step]`, `[latched_grudge]`, `[wail]`, `[grudge_blades]` +
  `[rite] offerings = 1` in `vex.toml`; numbers scale from the shared size row (`vex`, 3.0).
- **Assumptions:** tangibility is implemented with `common::health::set_invulnerable` /
  `health::update` from the Vex brain (the Variant brain has no shield field of its own; its
  `Scaling` tick runs before `Brain::tick`, so the brain re-applies the right state every tick),
  shared with attacks through an `Arc<AtomicBool>`; the revived scale replays the config formula
  `scale_for(health_scale, extra_player_health_scale, players in reach, max_scaled_players)`
  with the single phase's share = 1.0; hits are detected for cancel/break effects by the Vex's
  health dropping since the window opened (`struck`); `entity.vex.hurt` is used in cues.
- **Needs playtesting:** the core feel of Untouchable — are 14-16 tick swing windows readable
  and reachable with a sword at the shared 2.4-block size? Is the golden glint obvious enough?
  Is the Vex ever accidentally hittable between windows (check health bar flinch/damage when
  intangible)? Phase Slash cut cadence; Cross Step arm lengths and dash speed; Latched Grudge
  pulse/final numbers and whether the Vex lands in melee reach beside the prey; Wail band gap
  widths (1.1 blocks) at small size; Grudge Blades tracking-to-lock timing and overlapping casts;
  config saves missing new keys; clean-up of sword props on quit mid-flight.

## Guardian — Tide Guardian (1 phase, size 3.6 → 3.1 blocks; mob brain with `kit`)

- **Fantasy:** it watched a drowned hall until the hall forgot it was watched; the Rift offered it
  something older than duty and it accepted.
- **Fight identity:** eye-contact beam duel around the signature **The Watchful Eye**: while the
  shell is sealed between moves the Guardian takes no damage; every attack parts its shell for a
  window (a bright `ender_eye` glints at its face and a mint ring pulses around it — `glint()`),
  and only then does it have its real health scale and can be hurt. Five attacks (kept count);
  above half Watchful Beam, Blinding Flash and Spike Ring (`half_pool` [0,1,3]); below half Tail
  Sweep and Retreat join in (`enraged` speeds up charges/fuses).
- **Watchful Beam (signature attack; Soul; the eye stays open from charge through recoil):** eye
  opens, it charges ~1.4 s (faster below half) while a 14-block, 110° wedge follows its prey
  (sea-cyan, locking coral for the last 9 ticks; edges, three arcs and a filling arc are drawn).
  Fire: 10 soul in the wedge, full near the eye to 60% at the far arc (armour does not help;
  sidestep the wedge). Then **recoil 1.4 s with the eye still open** — the big punish window.
- **Blinding Flash (Soul; eye open through charge and 0.5 s after):** ~0.8 s charge of an 8-block,
  80° cone (same tracking/lock); 6 soul (70% at the far arc) and **Blindness 3 s** (milk lifts).
- **Spike Ring (Physical; shell sealed during the charge; eye opens 0.8 s after):** a ring band
  around the Guardian (2.6–4.2 blocks; its own centre and ground beyond 4.2 are safe) is drawn as
  two boundary rings plus a filling ring, locks coral, then 12 prismarine-brick spikes erupt
  (`stage::Spikes`) with `strike::band`: 8 physical + launch (shield facing the Guardian blocks).
  Then it peeks out (eye open window).
- **Tail Sweep (Physical; shell sealed during wind-up/lash; eye opens 0.8 s after):** an arc band
  2.6–4.8 blocks out, 200° wide, tracks its prey's bearing then locks coral; the armoured tail
  lashes across it (`stage::Slash` arc): 9 physical + strong outward shove (shield facing the
  Guardian blocks). Inside 2.6 or outside 4.8 (or behind the arc) is safe. Then the shell cracks
  open (eye open window).
- **Retreat (sealed — immune, no window):** seals the shell (`set_eye(false)`), puffs water, and
  at mid-move teleports 8 blocks straight back from its prey (ground-snapped) with a bubble wake
  and small shockwave. A range/rhythm reset; below half health only.
- **Tells / palette:** sea-cyan dust (`0x18C8E8`) while aiming, warm coral (`0xFF8A5C`) once
  locked (last 9 ticks), mint (`0x8FFFF0`) eye glints and beam/flash lines; bubbles, splash,
  `glow`, prismarine crystals. Each move has its own layered score (guardian ambient/attack/hurt,
  conduit activate/attack/deactivate, bubble column, mace smash, stone, sweep, glass). Presence:
  three orbiting `prismarine_crystals` (coral when enraged) plus the floating `ender_eye` that
  appears whenever the eye flag is open; arrival: guardian call + conduit activation + bubble
  column + shockwave; below-half turn (50 ticks): bubble vortex, crystals fly wide, three coral
  echoes join, flash + emitter blast + shockwave + bubble column. Defeat: death score, bubble
  column, shockwave, splash blast, prismarine-brick debris. Rite show `TideWard` (110 ticks): a
  `heart_of_the_sea` rises inside four circling prismarine crystals with a bubble vortex and a
  burst. All props removed in `clean_up`; the eye gate is sealed there and on death.
- **How the shell works (`gate.rs`):** per-fight eye flag (`Arc<AtomicBool>` keyed by boss id) +
  a stage effect `ShellGate` renewed every 5 ticks by the Presence; the effect runs after the
  mob brain's own `Scaling` tick and either calls `health::set_invulnerable(id)` (shell sealed)
  or writes the real scale (`health::scale_for` with the config formula and players in reach) —
  so the shell never flickers open on a scaling recount. Every attack sets the flag for its eye
  windows and clears it in `clean_up`.
- **Weakness / prep:** only strike in the open-eye windows (watch for the floating eye and the
  mint glint; the best is Watchful Beam's charge + recoil, and the cracks after Tail Sweep/Spike
  Ring); **sidestep the drawn wedge/cone** (soul, a shield won't help); **raise a shield facing
  the Guardian** to stop Spike Ring and Tail Sweep; stand inside 2.6 or beyond 4.8 for Tail
  Sweep and inside 2.6 or beyond 4.2 for Spike Ring; **milk** lifts Blindness. Bring a shield and
  mobility; it is fireproof of nothing special, water-breathing itself.
- **Config:** `[watchful_beam]`, `[blinding_flash]`, `[tail_sweep]`, `[spike_ring]`, `[retreat]`
  appended to `guardian.toml`; numbers scale from the shared size row (`guardian`, 3.6).
- **Assumptions:** invulnerability gating via the stage effect (mob brain has no brain-tick hook
  to re-apply after its scaling); the effect stops by itself if the boss leaves or the flag is
  sealed; a stage eviction under heavy load could drop one tick of gating until the next 5-tick
  renewal; beam/cone/wedge hits are flat distance + bearing angles with a ±2.5/4-block vertical
  band; Spike Ring/Tail Sweep use `strike::band`/`within` around the Guardian's ground point at
  cast (it stays still while paused); Retreat's destination is snapped to ground within 10
  blocks below or keeps its height over open water.
- **Needs playtesting:** readability of the open-eye window (floating eye prop + glint ring) and
  whether it is clear the shell shrugs hits off outside it; wedge/cone tracking speed and lock;
  whether the 14-block wedge is too wide/long in monument rooms; Tail Sweep arc tracking and shove;
  Spike Ring band around the shared 3.1-block size; Retreat landing in water/monument corridors;
  stage-budget behaviour with several bosses (ShellGate renewals); eye prop cleanup on quit/death
  and `set_invulnerable` never leaking after `clean_up` (check health resumes normal damage).

## Elder Guardian — Ancient Guardian (mini-boss, 2 phases 25/75 kept, size 5.6 → 4.8 blocks; mob brain with `kit` + Prelude)

- **Fantasy:** the oldest sentinel of the drowned halls; it drew power from the Rift to keep its
  watch and never gave that power back. Never found outside its hall (no rite; `Encounter::Lingering`
  kept).
- **Fight identity:** curse-and-pylon arena control around the signature **Curse Pylons** (Hall
  Curse): it plants strikeable prismarine pylons in a ring around itself and channels the curse —
  while any pylon stands, players in the hall are refreshed every second with **Darkness** (3.5 s)
  and **Mining Fatigue** (2.5 s); curse-light threads run from each pylon to the Elder and purple
  light clings to its shell. **The curse lifts only when all the pylons are broken**: shatter the
  last one during the channel and the curse ends on the spot, the Elder reels dazed for 2.4 s (the
  opening) and the move ends with no further effect. If the 8 s channel runs out with a pylon
  still standing, the remaining pylons shatter as the curse burns out. Pylons are prismarine-brick
  block-display columns (1.1 × 3.0) with `interaction` hitboxes (1.3 × 2.2, `FX_TAG`,
  `strikes::watch`); one blow shatters one. Folder-local `pylons` registry ticked by the Presence;
  cleared on shatter, boss death, leave, stop and attack `clean_up`.
- **Six abilities (kept count); phase 1 (25%) teases Hall Curse and Beam Cross (`phase1_pool`
  [0,1], `phase1_rate` 0.75); phase 2 above half uses Hall Curse, Beam Cross and Tide Push
  (`half_pool` [0,1,2]); below half all six:**
- **Hall Curse** (Soul-free control; no direct damage; see above).
- **Beam Cross (Soul, unblockable):** charges ~1.3 s (faster below half) while a plus-shaped pair
  of beams is drawn through the Elder — one arm along the bearing to its prey (tracks until the
  last 9 ticks), one perpendicular — each arm 15 blocks long, 2.2 wide; the two crossing strips
  are the exact hitbox. Fire: 10 soul on either strip, full at the crossing to 60% at the arm ends.
  Stand in a corner between the arms.
- **Tide Push (Physical, shield facing the Elder blocks):** a 9-block circle around the Elder
  fills and locks; it bursts outward: 7 physical (50% at the rim) and a strong shove (1.5) + lift
  (0.45) away from it. No safe centre — be beyond the circle.
- **Phantom Charge (Physical, shield facing the charge's start blocks):** a 14-block-long,
  2.4-wide lane from the Elder toward its prey (bearing tracks until locked); at the lock it
  rockets down the lane in a ghost-trailed rush over 8 ticks: 12 physical on the strip, then a
  14-tick settle at the far end (opening). Step off the lane.
- **Whirlpool (Soul):** marks a 4.5-block circle at its prey (tracks until locked), then tears
  open a vortex for 3.2 s: players inside are pulled toward the centre every tick (0.16/tick ≈
  3.2 b/s; walking out works, sprinting easily) and it pulses 2.5 soul (80% at the rim) every
  0.8 s; the locked ring is the boundary.
- **Sweeping Beam (Soul):** charges 0.6 s with a 15-block, 150° sector scored on the floor (base
  bearing tracks its prey until the lock); then the beam fires and sweeps across the whole sector
  edge to edge over ~1.1 s (faster below half). The moving ray (1.1 blocks each side) is the
  hitbox: 8 soul with falloff to 60% at the far end, each target struck once per sweep. Read the
  sweep direction and slip out of its arc or behind the ray.
- **Phase transition:** the compact Prelude `RisingTide` (80 ticks) plays in the silence where the
  first body fell: a `heart_of_the_sea` rises inside five prismarine-crystal shards spiralling in
  through an inward vortex with bubble columns and blue/curse rings, flashing as the Elder rises.
  (MobBoss `kit.prelude()` replaced the generic mini-rise.)
- **Tells / palette:** deep sea-blue dust (`0x2E9BFF`) while aiming, curse violet (`0xC36BFF`)
  once locked (last 9 ticks), mint glint (`0x9FE8FF`) for beams/eyes; bubbles, splash, reverse
  portal. Each move has its own layered score (elder guardian ambient/ambient_land/curse/hurt/
  death, guardian ambient/attack, conduit activate/attack target/ambient/deactivate, bubble
  columns, splash, beacon, mace, glass). Presence (`Deep`): `heart_of_the_sea` + two
  prismarine crystals orbit it (violet when enraged), curse-light when pylons stand; arrival:
  elder call + conduit activation + bubble shockwave/column; below-half turn (52 ticks): curse
  vortex, orbit flies wide, three violet crystals join, flash + emitter blast + shockwave +
  bubble column; defeat: death score, bubble column, shockwave, splash blast, prismarine-brick
  debris, and all pylons cleared. Props removed in `clean_up`.
- **Weakness / prep:** **break every pylon** during Hall Curse to lift the curse and stagger the
  Elder; **milk** clears Darkness/Mining Fatigue; **night vision** helps see in the dark hall;
  sidestep Beam Cross's arms and Sweeping Beam's arc; get outside Tide Push's 9-block circle;
  step off Phantom Charge's lane; leave Whirlpool's ring (or outrun the pull). A shield stops
  Tide Push and Phantom Charge; beams and the curse are soul/unblockable. Bring mobility, milk,
  a fast weapon for pylons (or a bow), and a shield.
- **Config:** `[hall_curse]`, `[beam_cross]`, `[tide_push]`, `[phantom_charge]`, `[whirlpool]`,
  `[sweeping_beam]` appended to `elder_guardian.toml`; numbers scale from the shared size row
  (`elder_guardian`, 5.6).
- **Assumptions:** hall radius for the curse is 34 blocks from the Elder; Hall Curse's cursed
  window is its own channel (when it finishes, remaining pylons shatter and the curse ends); the
  curse applies only the two vanilla debuffs (no damage) refreshed every second; pylons are
  helper entities (`FX_TAG`) and the Presence clears any left behind; `phase1_pool` keeps the
  first phase to two teased moves as before; the Prelude replaces the generic mini-rise and is
  cleaned up when the phase rises; no kit.rite (Elder has no altar).
- **Needs playtesting:** Hall Curse race balance (3 pylons' hitboxes ~1.3×2.2, 8 s channel,
  2.4 s daze reward) and whether the curse thread/curse-light feedback is obvious; Cleaning up
  pylons on quit mid-curse (`/kill @e[tag=just_another_bosses.fx]`) and no lingering `strikes`
  entries; Beam Cross arm length/width vs. monument rooms; Tide Push radius and shove strength;
  Phantom Charge lane length/dash through water; Whirlpool pull vs. swim speed; Sweeping Beam
  sweep speed and once-per-sweep hit tracking; RisingTide prelude look and cleanup; pylon props
  and the heart/crystal Presence at the shared 4.8-block size.

## Drowned — The Drowned Captain (1 phase, size 1.54 → 3.0 blocks; neutral brain with `kit: Some(&KIT)`)

- **Fantasy:** a captain who went down with his ship after the Rift was sealed; the sea would not
  drown him and he could not leave the wreck, so he still keeps his post and gives orders to
  anyone who comes near.
- **Fight identity:** grapple and return-shot duel around the signature **Anchor Chain**. Neutral
  brain (`common::neutral::boss::MobBoss`) with bespoke moves and presence in its folder. The
  neutral `Profile` keeps five `Ability` entries as metadata for the brain's pool/weights (`early`
  marks the above-half set: Anchor Toss, Undertow Pull, Trident Return; Bilge Burst and Barnacle
  Mines join below half) and for the registry tests; cues there are metadata only, the moves carry
  their own cine scores. Blockable metadata only on the two direct throws (Anchor Toss, Trident
  Return — both Physical); Undertow Pull, Bilge Burst and Barnacle Mines are Soul.
- **Signature — Anchor Chain (Anchor Toss, Physical, shield facing the Captain blocks impact and
  slam):** he hurls a lodestone anchor in an arc onto a 2.4-block circle where his prey stands
  (tracked until it locks brass, 10-tick flight). Impact: 6 physical; if the prey (or anyone) was
  in the circle the anchor **bites**: it stays on the ground with a strikeable `interaction`
  hitbox (1.1×1.1, `FX_TAG`, `strikes::watch`) and a brass chain line joins it to the Captain.
  **Haul** (3.2 s, faster/harder below half): every tick the hooked player is pushed toward the
  Captain (0.26/tick; stops inside 1.9 blocks), the chain drawn taut, the hooked player marked by
  bubbles; the last 18 ticks draw a 2.8-block slam circle round the Captain (locking the last 9):
  on the reel-in the circle slams for 11 physical (50% rim) + shove, clearing the chain. **Sever
  the chain**: strike the anchor's hitbox any time during the haul — the chain snaps (puff, brass
  dust, chain-break/glass sound), the haul and slam end at once and the **Captain stumbles dazed
  for 1.6 s** (the opening). If the anchor misses its circle there is no chain (8-tick settle).
  Hooked player dying/leaving drops the chain; hitbox removed in `clean_up`.
- **Undertow Pull (Soul, unblockable):** drives his trident in and a wide undercurrent cone
  (9 blocks, 100°, bearing tracking the prey until locked) surges back toward him: 6 soul (70% at
  the far arc) and a strong drag toward the Captain (1.1 + lift 0.25) — sets up his anchor and
  trident. Step out of the cone's angle.
- **Trident Return (Physical; shield facing the Captain blocks the outbound throw, shield facing
  the far end blocks the return):** throws a glowing trident down a 16-block, 1.3-wide lane
  (tracked until locked, 8-tick flight out): 7 physical on the strip (exact `strike::lane`). The
  trident hovers at the far end while the return lane back along the strip is drawn and locked
  (0.8 s): 11 physical on the strip (from the far end) and the trident flies home. Below half
  health he throws twice (second throw after the trident returns, shorter wind-up).
- **Bilge Burst (Soul, unblockable):** a 4.5-block circle around the Captain fills (sea-blue →
  brass, ~1 s, faster below half) and bursts in brine: 8 soul (50% at the rim) + outward shove
  (0.8) and lift (0.3). No safe centre — step out of the circle.
- **Barnacle Mines (Soul, unblockable):** scatters 3 (4 below half) spiked sea mines (glowing
  sea-lantern block displays) one every 0.3 s around the prey: each arms over 1.0 s (inner ring
  fills and locks brass, outer dim ring shows the blast reach), then sits **armed** for 4 s (brass
  blast-radius ring locked + brass trigger ring). A player stepping inside the 1.5-block trigger
  ring detonates it: 9 soul (50% rim) + shove (0.6) and lift (0.4) inside the 2.3-block blast
  circle; if never tripped it fizzles harmlessly. The drawn blast circle is exactly what hurts.
- **Tells / palette:** brine green (`0x4FC27A`) while aiming, brass gold (`0xFFC24A`) once locked
  (last 9 ticks), depth teal (`0x2A6E64`) for quiet hints; splash, bubble, reverse portal, smoke.
  Each move has its own layered score (drowned ambient/ambient_water/shoot/hurt/death, trident
  throw/riptide/hit_ground, chain break/place, splash, bubble column, glass, explosion). Presence
  (`Wake`): two orbiting `nautilus_shell` props (brass when enraged), bubble/dust motes; arrival:
  drowned call + trident shot + bubble rise + riptide, splash shockwave and bubble column; below
  half turn (44 ticks): brine vortex, shells fly wide, two brass echoes join, flash + emitter
  blast + shockwave + bubble column; defeat: death score, bubble column, splash shockwave, blast,
  prismarine-brick debris. The trident weapon (kept) renders in its hand. All props (anchor,
  chain hitbox, trident, mines) removed in `clean_up`.
- **Weakness / prep:** **sever the anchor chain** (strike its hitbox) to end the haul and stumble
  the Captain; **shield the return** — a shield facing the Captain blocks Anchor Toss and the
  outbound trident, a shield facing the far end blocks the returning trident; step out of the
  Undertow cone, Bilge circle, trident lanes and mine blast rings; never step inside a mine's
  brass trigger ring (shoot/fight around them, or bait someone else's...). Soul moves (Undertow,
  Bilge, mines) ignore armor and shields — dodge them. Mobility and a shield are the prep.
- **Config:** `[anchor_toss]`, `[undertow_pull]`, `[trident_return]`, `[bilge_burst]`,
  `[barnacle_mines]` appended to `drowned.toml` via the kit; numbers scale from the shared size
  row (`drowned`, 1.54). Neutral `Profile` metadata updated to the same five (shapes Anchor, Pull,
  Volley, Nova, Hex).
- **Assumptions:** the anchor's strikeable hitbox is an `interaction` (width/height 1.1 at 0.55
  above the anchor spot) created in the attack and watched by `strikes::watch`; `strikes::take`
  and `strikes::forget` + `fx::discard_helper` in the haul/`clean_up` (no global registry needed —
  only one chain lives at a time inside Anchor Toss); the anchor's impact/slam use `from = Captain
  position / Captain ground` so a shield facing the Captain blocks; Trident Return hits are applied
  at the start of each flight (the drawn strip is the hitbox; flight is the visual); mines live
  inside the attack (armed 4 s) so the attack holds the Captain for ~6.5 s — tune `armed_seconds`
  if that feels long; neutral brain has no `kit.rite`, arrival show is `Presence::arrive` (the
  altar rite is unchanged). Note: the neutral `Shape` variants `Wave`, `Geysers` and `Whirlpool`
  are no longer referenced by any profile (old Drowned was their last user), so the shared
  `src/common/neutral/profile.rs` emits a dead-code warning; I left shared code alone — trim or
  `#[allow(dead_code)]` it if you want a zero-warning build.
- **Needs playtesting:** Anchor Toss hook/sever feel (hitbox size/height, haul pull 0.26/tick vs.
  sprinting, 3.2 s haul, 1.6 s stumble reward, hook only on the marked 2.4 circle); Undertow cone
  angle/pull strength; Trident Return lane geometry, both wind-ups and the two shield-facing
  checks; Bilge Burst radius/timing; Barnacle Mines placement, 1.5 trigger vs 2.3 blast rings,
  arm time and the long held attack (~6.5 s) on neutral cadence; chain/trident/mine prop cleanup
  on death, quit and server stop (no dangling `strikes` watches); neutral registry test passing
  with the new metadata.

## Parched — Desert Parched (1 phase, size 1.51 → 3.0 blocks; mob brain with `kit`)

- **Fantasy:** left in the dunes until the sun took everything except the debt it was owed; it draws
  a bow of dry bone and collects.
- **Fight identity:** punishes greedy damage around the signature **The Debt**. Old generic six
  patterns replaced with six bespoke attacks + Presence + RiteShow; kept ALTAR, ADVANCEMENT, config
  name, gear (Crown of Dust, The Dry Answer), vanilla armor 2. Above half: Debt Mark, Bone Shards,
  Withering Volley (`half_pool` [0,2,4]); below half Sun Sweep, Mirage and Arrow Hail join in and
  every move turns up.
- **Signature — Debt Mark (Physical arrows, shield reflects):** looses a sigil onto a tracked
  2.4-block circle (~0.9 s, locks crimson); whoever is inside it when it lands is **in debt** for
  4 s — a 1.8-block gold ring circles them and an inner crimson ring grows as the debt piles up.
  Every bit of damage the Parched takes during the Debt is tallied (health lost); when the debt
  falls due the tally is **repaid**: one homing arrow per 0.25 of its health lost, capped at 6
  (8 below half), each arcing after the debtor for 3 physical. A raised shield facing the Parched
  **reflects** an arrow back into it for 3 damage (shield block + spark); otherwise it lands.
  Arrows expire after 55 ticks. Deal no damage during the Debt and nothing is owed (a puff, no
  arrows). If the debtor dies/leaves the debt lapses.
- **Bone Shards (Physical, shield facing the Parched blocks):** three 0.7-half-width lanes fanned
  14° apart from the Parched toward its prey (bearing tracks until locked, 14 long); loosed at
  once: 8 physical to anyone on a lane (each target once, exact `strike::lane` strips drawn).
- **Withering Volley (Physical, shield facing the Parched blocks):** 3 arrows (4 below half) in a
  quick string, each arcing to a 2.2-block mark that tracks the prey until locked: 6 physical
  (50% rim) and **Wither 3 s** (milk lifts it). Marks overlap flights.
- **Sun Sweep (Soul, unblockable):** a curved row of 5 (6 below half) 2.2-block solar bursts
  laid on a 110° arc 8.5 blocks out in front of the Parched; they light one after another 6 ticks
  apart (each gold → crimson): 6 soul (70% rim) per burst. Read the arc, step behind it.
- **Mirage (Soul, unblockable):** vanishes in heat-haze leaving a 3.5-block sun-flash where it
  stood (~1 s, gold → crimson): 5 soul (50% rim) + **Blindness 2.5 s** (milk lifts it), while the
  real Parched reappears 7 blocks to one side as the flash goes off. Step out of the circle.
- **Arrow Hail (Physical; a blocking shield held up turns a falling arrow):** 6 (8 below half)
  small 1.7-block circles clustered within 5.5 blocks of its prey (one under the prey, the rest
  scattered ≥1.9 apart), all locking together (~1.4 s) and bursting in the same breath: arrows
  fall from the sky into each: 6 physical (60% rim).
- **Tells / palette:** sun-gold dust (`0xFFCC33`) while aiming, burnt crimson (`0xE0452B`) once
  locked (last 9 ticks), pale due-gold (`0xFFE27A`) for the Debt light; flame, smoke, white ash,
  sand block bits, crit sparks, arrow displays. Each move has its own layered score (parched
  ambient/hurt/death, skeleton shoot/death, arrow shoot/hit_player, blaze shoot, sand/fire break,
  glass, explosion). Presence (`Glare`): three orbiting `bone` props (orange when enraged),
  gold dust/smoke; arrival: parched call + skeleton shot + sand roll + dust shockwave/column;
  48-tick enrage turn with smoke vortex, bones flying wide, three orange echoes, flash + emitter
  blast + shockwave + ash column; defeat: death score, ash column, shockwave, flame blast,
  smooth-sandstone debris. Rite show `SunsDue` (110 ticks): a bone rises among four circling gold
  nuggets in a gold vortex over a sand column, then bursts. All props removed in `clean_up`;
  Mirage restores invisibility in `clean_up`.
- **Weakness / prep:** **stop hitting during The Debt** (no damage = no arrows) or **shield the
  return** (a raised shield facing the Parched reflects each homing arrow back into it); a shield
  also stops Bone Shards and Withering Volley (face the Parched) and turns falling Arrow Hail
  arrows; sidestep the drawn lanes, arcs, flashes and clusters; **milk** lifts Wither and
  Blindness. Prep: shield, milk, mobility, burst windows.
- **Config:** `[debt_mark]`, `[bone_shards]`, `[withering_volley]`, `[sun_sweep]`, `[mirage]`,
  `[arrow_hail]` appended to `parched.toml`; numbers scale from the shared size row (`parched`).
- **Assumptions:** health lost during the Debt is raw boss health (`cx.living.health` deltas =
  scaled damage / health_scale), so `arrow_cost` 0.25 raw means roughly one arrow per 6-7 effective
  damage; reflected arrows deal `reflect_damage` 3 as a physical hit on the boss (scaled like any
  hit) credited to itself; homing arrows chase the marked entity they were loosed at (fixed in
  `Phase::Collect`), checking `guarding_against(..., origin = Parched position)` on contact;
  Withering Volley arrow marks use the same track-until-lock rule; Mirage's hidden spot is a
  ground-snapped flank 7 blocks away and the boss is invisible until the flash fires (clean_up
  restores it); Arrow Hail's hit uses `from` 10 blocks above each mark so any blocking shield
  turns it.
- **Needs playtesting:** The Debt feel (4 s window, debt-to-arrow rate, cap 6/8, arrow speed 0.35
  and 3 damage, reflection policy — holding a shield facing the Parched returns every arrow);
  whether the growing inner ring reads as "you are feeding the debt"; Bone Shards fan overlap near
  the boss; Withering Volley track/lock and Wither value; Sun Sweep arc readability; Mirage
  invisibility/hit interactions and its reveal; Arrow Hail clustering near walls/corners and the
  "blocking turns a falling arrow" rule; cleanup of arrow props on quit mid-Collect; invisibility
  restored if interrupted mid-Mirage.

## Blaze — Cinder Blaze (1 phase, size 1.67 → 3.0 blocks; mob brain, already on a bespoke `kit`)

- **Fantasy:** the first blaze to keep the Rift's fire; it made the others follow it and keeps a
  ring of embers that never cools around the spark it refuses to give back.
- **Fight identity:** lattice puzzle under fire around the signature **Cinder Lattice** (Rod
  Lattice). The Blaze was already the reference kit (bespoke Presence `Crown`, `WellOfCinders`
  rite, `Cinder Rods`, `Ember Lattice`, `Flare Step`, `Sunfall`, 4 abilities, all read from
  config). The redesign kept Cinder Rods, Flare Step and Sunfall and **rewrote the lattice** so it
  matches the Cinder Lattice row: plantable rods that can be smashed for a gap.
- **Rod Lattice (signature; Soul — armour and shields do not help):** drives a row of smoking
  `blaze_rod` stakes into the ground across its prey (3 rods, 4 below half; spacing 4.2, 3.5
  below half; the row is laid perpendicular to a random axis and snapping to the floor under each
  stake). Each planted stake sustains a **fire lane** along the shared axis (22 blocks long, 0.9
  each side, one lane running through the prey). Every lane is drawn as an ember strip while it
  charges (~1.3 s + jitter) and turns white-hot for the last 9 ticks with a shrinking core line.
  **Smash a rod** (each rod has a 1.0×1.1 `interaction` hitbox, `FX_TAG`, `strikes::watch`; one
  blow breaks it with a glass/fire-hiss puff) and its lane is snuffed at once — never lights.
  At the lock the standing lanes erupt as walls of fire: 8 soul on each lane. A second wall
  charges over the rods **still standing** a beat later (16 ticks, lanes white-hot again): 8 soul.
  Then the remaining stakes burn down. Breaking every rod before the first wall ends the move
  cleanly; breaking the last ones between walls leaves the second wall nothing to burn. Rods,
  their hitboxes and props are removed on break, on the final burn-down and in `clean_up` (no
  registry needed; the strike is polled from the attack's own tick).
- **Kept unchanged:** Cinder Rods (thrown rods that stick and burst in crosses: physical impact,
  soul cross), Flare Step (vanish + mark + nova, twice below half), Sunfall (second wind only);
  Presence, enrage turn, death, `WellOfCinders` rite; `half_pool` [0,1,2] (Sunfall joins below
  half); config name, ALTAR (magma-block ring, 4 fire charges), ADVANCEMENT, marker. Phase
  fallback `size` updated 2.0 → 1.67 to match the shared size row (the shared table already
  applied 1.67).
- **Tells / palette:** existing ember orange → white-hot; rod hitbox floats at 0.75; a blaze-rod
  display sits in each stake.
- **Weakness / prep:** **break the rods** — smash a rod to open its lane (stand on the dark lane);
  the other moves keep their weaknesses (shield the rod impact, step off the drawn rings/strips,
  fire resistance for the soul fire). Bring a fast weapon (rods break in one hit) and fire
  resistance.
- **Config:** `[ember_lattice]` rewritten (`rods`, `rods_enraged`, `spacing`, `spacing_enraged`,
  `lane_length`, `lane_half`, `damage`, `fuse_seconds`, `second_after`, `range`); `[cinder_rods]`,
  `[flare_step]`, `[sunfall]` unchanged.
- **Assumptions:** lanes are parallel strips through each rod along one shared axis (random per
  cast), not the old two perpendicular grids; the second wall only lights lanes whose rod still
  stands at its lock; the strikeable `interaction` is per-cast inside the attack (no Presence
  registry); `kit::danger` takes the locked bool directly.
- **Needs playtesting:** rod hitbox reach/visibility at the shared 1.67 scale (rod display at
  0.6, hitbox 0.75..1.85, width 1.0) and whether smashing a rod mid-fuse feels responsive;
  lane length 22 through the row's centre vs. arena size; two-wall timing (16 ticks) and damage
  (8 soul twice); spacing narrow enough to leave a safe square after breaking a neighbour; prop
  and `strikes` cleanup on quit/death between walls.

## Bogged — Bogged Archer (1 phase, size 1.51 → 3.0 blocks; mob brain, already on a bespoke `kit`)

- **Fantasy:** a fen archer who sank with bow in hand; the Rift would not let it drown or rise, held
  by the roots and the cold water; its quiver is full of spores.
- **Fight identity:** keep-moving control fight around the signature **Rootsnare**. The boss was
  already a bespoke kit (Presence `Shroud`, `FenGivesBack` rite, moves Fen Rain, Rootsnare, Spore
  Bloom, Drowning Shot; 4 abilities). The redesign kept Fen Rain (arrows from the sky onto marks
  around the prey, shield held up blocks), Spore Bloom (a giant mushroom bursts on the target,
  soul) and Drowning Shot (second wind lane torrent, physical) and **rewrote Rootsnare** to match
  the Rootsnare row.
- **Rootsnare — the signature (Physical bind + Slowness III; roots coil only while you stand
  still):** looses root arrows into 3 marked patches (4 below half) clustered around its prey — one
  under the prey, the rest in a ring 3.8 blocks around it; the centre patch follows the prey until
  it locks (bile-yellow, last 9 ticks of a ~1 s fuse). When the fuse ends roots sprout across each
  2.5-block patch; the patches stay **active for 4 s** (their ring boundary drawn locked).
  - **Coil:** every tick, each fighter standing inside an active patch is checked for movement
    (more than ~0.9 blocks/s between ticks counts as moving). Standing still builds a coil
    counter; a mint ring closes visibly around their feet as it fills. **Moving resets the coil**
    (with a small snap of roots at the feet if they were already caught), so a moving or strafing
    player is never bound — keep moving.
  - **Bind:** at 0.9 s of stillness (0.7 s below half) the roots bind: 8 physical, mangrove-root
    spikes erupt under them, and **Slowness III for 1.8 s**. Bound players stay bound while they
    stay inside; stepping out clears the coil and the bind.
  - The patches wither when their 4 s run out (the boss is held while they last, then cadence
    resumes); nothing persists after the attack.
- **Kept unchanged:** Fen Rain, Spore Bloom, Drowning Shot, Presence, 48-tick enrage turn, death,
  rite show, `half_pool` [0,1,2] (Drowning Shot joins below half), ALTAR, ADVANCEMENT, config
  name, marker, gear (chainmail set, The Fen's Answer). Phase fallback `size` updated 2.0 → 1.51
  to match the shared size row (the table already applied 1.51).
- **Tells / palette:** existing moss green → bile yellow; patches use the preserved `Mark` ring
  style; active patches use the locked colour; mud/spore particles and root-spike props.
- **Weakness / prep:** **keep moving** — movement resets the coil, and strafing inside a patch
  works as well as leaving it; a bound player can be hit hard, so don't stop to shoot inside a
  patch. Shield up against Fen Rain/Drowning Shot; ranged helps break the archer between roots.
- **Config:** `[rootsnare]` rewritten (`range`, `patches`, `patches_enraged`, `radius`, `damage`,
  `coil_seconds`, `coil_seconds_enraged`, `snare_seconds`, `slow_seconds`, `fuse_seconds`);
  `[fen_rain]`, `[spore_bloom]`, `[drowning_shot]` unchanged.
- **Assumptions:** "standing still" is measured by per-tick horizontal displacement (≤0.045
  blocks/tick ≈ 0.9 blocks/s; walking, sneaking and knockback all count as moving); the first
  patch tracks the prey until locked while the others are fixed at cast; coil state lives in the
  attack and resets when a fighter leaves all patches; the bind uses the shared `Kind::Physical`
  hit (armor applies) and vanilla Slowness III; the 4 s hold is the attack running (the boss stays
  paused during it, then cadence resumes).
- **Needs playtesting:** stillness threshold (sneaking 1.3 b/s counts as moving — is that the
  right feel or should sneak count as still?); coil 0.9 s / bind 1.8 s Slowness III; patch layout
  around the prey and 2.5 radius; whether 4 s of active patches feels long on the cadence; root
  spike/ring visuals clarity; marks in cramped terrain (2.5-block patches snapping to ground).

## Polar Bear — The Glacier Bear (mini-boss, 2 phases 25/75 kept, assist; passive brain with `kit: Some(&KIT)`)

- **Assist note:** requested late as a one-off assist for S2's roster (not on S1's original list);
  committed separately at the end of `redesign/s1`. Same rules: only `src/bosses/polar_bear/` +
  this doc.
- **Fantasy:** a polar bear that wintered in a pass the Corrupted emptied; Rift-power leaked into
  the ice and the winter never left. Brought down, the cold gathers over it and raises it larger
  than before — the winter does not end with the bear.
- **Fight identity:** freeze-clock ramp fight around the signature **The Long Winter**. Passive
  brain (`common::passive::boss::MobBoss`) with bespoke moves, presence and Prelude in its folder;
  kept ALTAR (packed-ice/snow-block star, 8 salmon offering), ADVANCEMENT, PHASES (25% / 75%,
  phase 2 delay 9 s, rise title/line), marker, `RiteDef`, `health_scale` 30, base armor 4 /
  toughness 3, melee 8, knockback 0.7, `armor_below` 0.5 +8/+4 (passive brain keeps applying it),
  and 5 metadata `Ability` entries (required by `passives.rs` tests) with pools `phase1_pool`
  [0,1], `half_pool` [0,1,2] (below half all five and the passive brain's enrage turn runs).
  Phase fallback `size` fields updated 1.8/2.1 → 3.21 to match the shared size row (the table
  already applied 3.21).
- **Signature — The Long Winter (`cold.rs`):** a folder-local Cold meter (0–100) per player,
  ticked from the Presence every tick. Near the bear (8-block aura, ×1.25 in phase 2, ×1.15
  while Ice Armor is up) or inside a blizzard field (×3), Cold builds at 0.5/tick (×1.5 in phase
  2, ×1.5 with Ice Armor); away it fades at 0.25/tick. **Milk clears it**: Cold is shown as
  vanilla Slowness (I at 15, II at 40, III at 65, IV at 90) refreshed each tick; drinking milk
  strips that Slowness and the meter notices and resets to zero. **Fire warms**: a burning player
  gains no Cold and loses it 4× faster. At 100 Cold the player is **frozen**: Slowness IV plus 1
  point of vanilla freeze damage every second. Frost rings creep around chilled players (bigger
  with Cold) with snowflake motes. The table is cleared on fight end/death (Slowness removed from
  tracked players); it is never saved.
- **Snow Quake (Physical, shield facing the bear blocks):** rears and slams: a 7-block circle
  around the bear fills (pale → deep blue, ~1.2 s, faster below half): 10 physical (40% rim), a
  0.7 launch, and **Cold +25** to everyone inside.
- **Ice Charge (Physical, shield facing the lane's start blocks):** marks a lane from the bear
  through its prey (15 long, 2.6 wide; bearing tracks until locked, ~1.2 s), charges down it in a
  snow-plough rush (~0.5 s): 12 physical + 0.9 shove + **Cold +25** on the strip; at the far end
  it slews to a halt with a 3.4-block crash burst: 8 physical (40% rim) + **Cold +15**.
- **Blizzard Aura (Soul, unblockable):** winds up a 9-block blizzard field around the bear (ring
  drawn, locking deep blue, ~1 s); the locked ring stands ~6 s: inside it Cold builds 3× faster
  and it pulses every second: 2.5 soul (80% rim) + **Cold +12**. Leave the ring.
- **Ice Armor (self-buff + aura tightening):** coats itself in blue ice (~0.5 s, faster below
  half): for ~6 s gains **+8 armor and +4 toughness** via Transient vanilla attribute modifiers
  (`just_another_bosses:ice_armor`, `...:ice_armor_toughness`, AddValue), frost-blue shell plates
  appear around it (Presence), Cold builds ×1.5 and the aura widens ×1.15. **Fire melts it**:
  while the bear is burning its timer runs down twice as fast with steam puffs. Modifiers are
  removed at the end and in `clean_up`.
- **Hibernate (the opening):** curls up and sleeps for ~4.5 s (a little shorter below half),
  healing 1.5 of its health per second (in 10-tick steps, raw health via `living.heal`). **Any
  damage interrupts it at once**: healing stops and it wakes dazed 1.5 s (snow motes circling).
  Left uninterrupted it wakes settled after a short settle. A huge punish window when interrupted.
- **Tells / palette:** pale frost dust (`0xBFE8FF`) while aiming, deep freeze blue (`0x4D9BFF`)
  once locked (last 9 ticks), ice-white glint (`0xEAF6FF`); snowflakes, white ash, cloud, snow
  block bits, powder-snow and glass sounds. Presence (`Winter`): three orbiting `packed_ice`
  shards (brighter below half) plus three `blue_ice` shell plates while Ice Armor is up;
  arrival: polar bear warning + powder snow + snow column + burst; 50-tick enrage turn (below half
  of phase 2): warning/growl roll + snow vortex, shards fly wide, three blue-ice echoes join,
  flash + emitter blast + frost shockwave + ash column; defeat: polar bear death + glass break +
  snow roll, snow column, shockwave, burst, packed-ice debris; `cold::forget` clears every
  player's Slowness. Phase transition Prelude `RisingWinter` (80 ticks during the 9 s silence): a
  packed-ice core rises inside five blue-ice shards spiralling through an inward frost vortex
  over contracting frost rings, flashing as the bear rises larger; props removed on rise.
- **Weakness / prep:** **interrupt Hibernate** (any hit stops the heal and leaves it dazed), keep
  moving in and out of the cold aura so Cold never reaches freezing, leave Blizzard Aura's ring,
  step off Snow Quake's circle and Ice Charge's lane (shields face the bear), **milk** clears Cold
  instantly, **fire** (fire aspect/flame bows, lava) keeps the bear burning to melt Ice Armor and
  stop Cold building, and **wool/leather** is no mechanic here — the sheet says wool as cold
  prep; our Cold is the Slowness meter, so warm gear is flavour only.
- **Config:** `[cold]`, `[snow_quake]`, `[ice_charge]`, `[blizzard_aura]`, `[ice_armor]`,
  `[hibernate]` appended via the kit; numbers tuned to the shared size row (`polar_bear`, 3.21).
- **Assumptions:** Cold lives in a folder-local table (not saved with the world) and is shown via
  Slowness; milk detection = our Slowness effect missing while tracked; fire = `fire_ticks > 0`;
  freezing = `entity.hurt(..., "minecraft:freeze", ...)`; Ice Armor uses Transient attribute
  modifiers on `minecraft:armor`/`armor_toughness` (the passive brain's attribute refresh every
  20 ticks sets base values and leaves modifiers intact, so the bonus holds); Hibernate heals raw
  health through `living.heal` and is interrupted by any health drop; the five `Ability` metadata
  entries keep their old shared-pattern shapes because `passives.rs` only needs the count/pools
  and the kit ignores them; kit `prelude()` replaces the passive brain's default phase rise.
- **Needs playtesting:** Cold build/decay speeds (0.5/tick aura, ×1.5 phase 2, ×1.5 armor, ×3
  field) and tier thresholds (15/40/65/90) — does freezing happen in a normal fight or never?;
  milk/effect detection reliability (Slowness hidden? potion icon clipping), fire warming check;
  whether `minecraft:freeze` damage applies as expected to players; Ice Armor modifiers appearing
  and being removed cleanly (including on death/quit mid-armor, and not clashing with the passive
  brain's `armor_below`); Hibernate heal amount and interruption detection (healing must not
  count as damage); Snow Quake/Ice Charge/Blizzard numbers; RisingWinter prelude look and prop
  cleanup; `cold::forget` removing Slowness from all tracked players on death/stop.
