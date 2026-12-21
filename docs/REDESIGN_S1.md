# S1 redesign notes — caster / spectral batch

Design notes for the Manager to merge into `docs/BOSSES.md` / `docs/REDESIGN.md`. One section per
boss: fantasy, fight identity, signature mechanic, attacks (kind, numbers, tell, counter), weakness
and preparation, assumptions, and what still needs in-game playtesting.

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
