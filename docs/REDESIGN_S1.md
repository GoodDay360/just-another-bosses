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
