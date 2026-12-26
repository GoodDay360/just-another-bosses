# Group A boss improvement pass

Scope: the 15 bosses on the `common::mob` brain —
blaze, bogged, breeze, creaking, creeper, elder_guardian, endermite, evoker, ghast, guardian,
hoglin, husk, magma_cube, parched, phantom.

Nothing outside these 15 boss folders is changed (Wither/Warden, `src/common/**`, `src/lib.rs`,
registries and `docs/BOSSES.md` are untouched). `docs/BOSSES.md` still names the replaced
abilities until its owner updates it.

## 1. Undead bosses and sunlight

`common::undead` + `src/lib.rs` already extinguish undead bosses every tick and cancel
`on_fire` damage. The undead bosses in this group are `bogged`, `husk` and `phantom`; all three
are in `common::undead::UNDEAD_KINDS`, so sunrise can no longer finish them.
(`parched` also carries `fire_resistance` in its profile.)

## 2. Two phases for every boss

All 12 one-phase bosses now use `const PHASES: [PhaseSpec; 2]` with phase 1 at 35% and phase 2
at 65% of the fight's health (scaled health shares). Phase 1 fights with a smaller
`phase1_pool`; at its death the false end runs, the shared `RiftRise` prelude opens the rift, and
the shared rise brings the phase-2 entity back at full vanilla health. `creaking`,
`elder_guardian` and `evoker` already had two phases (25% / 75%; kept, tuned below).

Phase 1 keeps each boss's original name, bar colour, size, text colour and greeting
(`rise_line`) and gets a short false-end `death_line`. Phase 2 gets a new title and a different
valid boss-bar colour (the shared colour table accepts pink/blue/red/green/yellow/purple/white;
`evoker` phase 1's invalid `gray` was fixed to `white`, `guardian` phase 1's invalid `aqua` to
`blue`), `rise_title: "The Rift Opens"`, a short subtitle, a rift-opening `rise_line` and its final
`death_line`.

| Boss | Phase 2 name | Bar | Delay | Phase 1 false-end line | Phase 2 final line | Phase 1 pool / half pool |
| --- | --- | --- | --- | --- | --- | --- |
| Blaze | Cinder Blaze: The Unquenched | red | 7.0 s | The fire gutters\|The Rift will not let its stolen flame go out. | The stolen fire is out, and the Rift's heat leaves me at last. | [0,1] / [0,1,2] |
| Bogged | Bogged Archer: The Sunken Oath | purple | 7.0 s | The fen gives me back\|The quiver is not empty yet. | The fen is quiet, and the roots let me go. | [0,1] / [0,1,2] |
| Breeze | Gale Breeze: The Endless Gale | purple | 6.5 s | The air falls still\|The Rift still holds the shape I left. | The wind stops, and the air is only air again. | [0,1] / [0,1,2] |
| Creeper | Fuse Creeper: Fuse Unbound | red | 7.0 s | Not yet\|The fuse is not done with me. | I chose when it ended, and I chose right. | [0,1] / [0,1,2] |
| Endermite | Pearl Endermite: The Opened Door | red | 6.0 s | Not yet\|I am not done coming through. | The pearl is dark, and the door is shut. | [0,1] / [0,1,3] |
| Ghast | Wailing Ghast: The Endless Cry | purple | 7.0 s | The grief quiets\|The Rift keeps the loudest part of it. | The crying stops, and at last the loss can rest. | [0,1] / [0,1,4] |
| Guardian | Tide Guardian: The Unblinking Eye | red | 6.5 s | The shell is broken\|The watch does not end with the shell. | My watch is over; the tide can keep it. | [0,1] / [0,1,3] |
| Hoglin | Crimson Hoglin: The Blooded Herd | purple | 7.0 s | The herd runs on\|It does not need me to lead it. | The herd is free of me, and the road is its own. | [0,1] / [0,1,2] |
| Husk | Dune Husk: The Thirst | red | 7.0 s | Not yet\|The sand has not finished taking its due. | The debt is paid, and the desert can have what is left. | [0,1] / [0,1,2] |
| Magma Cube | Molten Cube: The Kept Soul | yellow | 7.0 s | The shell cools\|The soul in the fire is not done burning. | The fire is out, and the soul I kept is free to go. | [0,1] / [0,1,2,3] |
| Parched | Desert Parched: The Dry Answer | red | 7.0 s | Not yet\|The debt is not settled. | The debt is paid in full, and the sand keeps me. | [0,2] / [0,2,4] |
| Phantom | Night Phantom: The Sleepless Sky | purple | 6.5 s | The sky is light again\|I cannot rest while the Rift holds my sky. | The night ends, and I can finally close my eyes. | [0,3] / [0,1,3] |

Phase 2 rise lines:

- Blaze: "The hole the Rift left in me is open, and the fire comes through." (subtitle: The unquenched fire rises)
- Bogged: "The water never took me, and the Rift will not let me go under." (subtitle: The sunken oath rises)
- Breeze: "The Rift took my place, and now it wears my wind." (subtitle: The endless gale returns)
- Creeper: "I held it in all this time, and the Rift has lit the fuse." (subtitle: The fuse lights at last)
- Endermite: "Every pearl carries the door, and the Rift opens them all." (subtitle: The door opens again)
- Ghast: "The Rift heard my grief and opened; now it will not close again." (subtitle: The endless cry returns)
- Guardian: "I watched this hall until the Rift watched back, and it does not blink." (subtitle: The eye opens again)
- Hoglin: "I led them through the Rift, and now they follow what came back with me." (subtitle: The blooded herd answers)
- Husk: "The desert took my name, but the Rift remembers what I am owed." (subtitle: The thirst returns)
- Magma Cube: "The soul I kept came through the Rift, and it wants the fire back." (subtitle: The kept soul wakes)
- Parched: "The desert took my life, and the Rift gave me back the will to collect." (subtitle: The debt comes due)
- Phantom: "The Rift gave me a sky with no dawn, and it is opening wider." (subtitle: The sleepless sky returns)

## 3. Difficulty and pacing tuning

All default numbers were raised in BOTH the `CONFIG` text and the code defaults (verified to
match; `every_config_parses_and_reads_back_its_ability_sections` passes). The shared
`common::tuning` still adds its +35% damage and 1.2× cadence on top of these raw values.
Every kit's lock colour now lasts `LOCK = 8` ticks (was 9). Wind-ups/settles are ~10–20%
shorter while keeping a readable locked window; channels and signature windows keep their
readable length.

Per-boss profile changes (`first_cooldown` / `melee_damage` / `base_armor` / `base_toughness`):

| Boss | first_cd | melee | armor | toughness |
| --- | --- | --- | --- | --- |
| Blaze | 60 → 40 | 6 → 9 | 2 → 3 | 0 → 1 |
| Bogged | 70 → 45 | 4 → 7 | 1 → 2 | 1 → 2 |
| Breeze | 55 → 40 | 3 → 6 | 2 → 3 | 0 → 1 |
| Creaking | 60 → 45 | 6 → 9 | 6 → 7 | 3 → 4 |
| Creeper | 70 → 45 | 4 → 7 | 0 → 2 | 0 → 1 |
| Elder Guardian | 65 → 45 | 8 → 11 | 10 → 11 | 4 → 5 |
| Endermite | 45 → 40 | 4 → 7 | 2 → 4 | 0 → 1 |
| Evoker | 55 → 40 | 4 → 7 | 8 → 9 | 4 → 5 |
| Ghast | 65 → 45 | 0 (no melee) | 0 → 2 | 0 → 1 |
| Guardian | 55 → 40 | 6 → 9 | 4 → 5 | 2 → 3 |
| Hoglin | 60 → 42 | 8 → 11 | 8 → 9 | 4 → 5 |
| Husk | 55 → 40 | 7 → 10 | 2 → 4 | 1 → 2 |
| Magma Cube | 55 → 40 | 6 → 9 | 4 → 5 | 2 → 3 |
| Parched | 60 → 40 | 4 → 7 | 2 → 4 | 1 → 2 |
| Phantom | 50 → 40 | 5 → 8 | 2 → 4 | 0 → 1 |

`health_scale`, `spawn.chance`, altars, advancements, gear and sizes are unchanged.

### Per-boss attack changes (raw defaults; CONFIG text matches code)

- **Blaze**
  - Cinder Rods: damage 10 → 14, cross 6 → 9; impact radius 1.6 → 2.1, cross arms 4.5 → 5.5
    long, half-width 0.7 → 0.9; flight 6 → 5, smoulder 18 → 15, wind-ups shorter.
  - Ember Lattice: damage 8 → 10.5; lanes 20 → 22 long, half-width 0.9 → 1.15; spacing 4.2 → 3.6
    (enraged 3.7 → 3.1), second set 22 → 17 ticks later, lock wall 10 → 8.
  - Flare Step: damage 8 → 11; ring radius 3.5 → 4.4; appears 2.5 → 3.0 behind; wind-ups 18 → 15
    / 12 → 10; settle 8 → 6.
  - Sunfall: damage 11 → 12 (soul cap); radius 9.0 → 11.5; climb 18 → 14, gather 46 → 38,
    spent 22 → 16.
  - Abilities: Cinder Rods, Ember Lattice (signature), Flare Step, Sunfall (phase 2 / below 50%).

- **Bogged**
  - Fen Rain: damage 7 → 11; mark radius 1.8 → 2.25, tighter spiral (2.2 + 0.5i), spacing 5 → 4,
    stagger 10 → 8; wind-up 22 → 18.
  - Rootsnare: damage 9 → 12, snare 6 → 9; coil 18 → 16 ticks still; lane 16 → 18 long,
    half-width 1.0 → 1.3, speed 1.6 → 1.9; enraged fan ±0.45 → ±0.55 rad; wind-up 22 → 18.
  - Spore Bloom: damage 7 → 10.5; radius 4.0 → 5.0; wind-up 30 → 25, second bloom stagger 12 → 10.
  - Drowning Shot: damage 13 → 16; lane 26 → 28 long, half-width 1.3 → 1.65; wind-up 30 → 25.
  - Abilities: Fen Rain, Rootsnare (signature), Spore Bloom, Drowning Shot (phase 2 only).

- **Breeze**
  - Cyclone Lanes: damage 6 → 9, landing burst 7 → 10; lanes 16 → 19, tornado radius 1.6 → 2.05,
    speed 0.45 → 0.55, landing radius 1.8 → 2.3; wind-up 22 → 18, stagger 14 → 12.
  - Downburst: damage 8 → 11.5; radius 2.6 → 3.3; wind-up 24 → 20, after 6 → 4.
  - Gale Crescents: damage 7 → 10.5; wedge width 1.2 → 1.5 rad, sweep 8 → 6 ticks; wind-up
    20 → 17; enraged fans at ±1.65 rad (keeps a real 0.15 rad gap).
  - Eye of the Storm: damage 12 → 15; ring 6.0 → 7.5; rise 14 → 11, storm 56 → 46.
  - Abilities: Cyclone Lanes, Downburst, Gale Crescents, Eye of the Storm (phase 2 / below 50%).

- **Creaking** (two phases kept; root-knot prelude unchanged)
  - Stillness Advance: damage 11 → 14; lane 10 → 12.5 long, half-width 1.3 → 1.65; wind-up
    18 → 15 (re-lunge 10 → 9), settle 12 → 9.
  - Root Snare: damage 7 → 10; square half-size 1.6 → 2.0; snare 1.6 → 2.0 s; wind-up 24 → 20;
    spot spacing widened (5.0 min, random radius 5..8) so larger squares do not double-hit.
  - Trunk Slam: damage 14 → 16; lane 3.0 → 3.5 long × 1.2 → 1.5 wide; wind-up 24 → 20, settle
    12 → 9.
  - Pale Grove: damage 9 → 12; trunk half 1.2 → 1.5; 10 → 12 trunks over 70 → 58 ticks;
    wind-up 20 → 17.
  - Abilities: Stillness Advance, Root Snare, Trunk Slam, Pale Grove (below 50%); passive The
    Watcher.

- **Creeper**
  - The Fuse (passive): countdown 7.0 → 6.0 s; detonation damage 12 → 15, radius 8.0 → 9.5.
    Split its config onto `fuse.detonate_damage` / `fuse.detonate_radius`, and fixed the drawn
    closing ring in the kit to use the real blast radius instead of a fixed 2.2 blocks.
  - Fuse: damage 13 → 16; radius 6.0 → 7.5; wind-up 18 → 15, tail 6 → 4.
  - Chain Blast: damage 8 → 11; stretch half-width 1.0 → 1.3, spark speed 0.9 → 1.05, stretch
    fuse 7 → 5; wind-up 22 → 18.
  - Shrapnel Bloom: damage 10 → 13; reach 11 → 13.5, wedge half 0.7 → 0.85 rad; wind-up
    22 → 18, after 10 → 7.
  - The Last Fuse: lightning 7 → 10, crater 13 → 16; lightning rings 2.2 → 2.7, crater radius
    7.0 → 8.5; climb 16 → 12, high 7 → 6, post-fall settle 30 → 22.
  - Abilities: Fuse, Chain Blast, Shrapnel Bloom, The Last Fuse (phase 2 below 50%); passive
    The Fuse.

- **Elder Guardian** (two phases and Rising Tide prelude kept; Phantom Charge replaced — see §4)
  - Hall Curse: pylon ring 6.5 → 7.5; plant 22 → 18 ticks, channel 8.0 → 6.5 s, daze 2.4 → 2.0 s.
  - Beam Cross: damage 10 → 12; beams 15 → 17 long, half-width 1.1 → 1.4; charge 1.3 → 1.1 s.
  - Tide Push: damage 7 → 11; radius 9 → 11; wind-up 1.2 → 1.0 s.
  - Deep Pressure: new (see §4): radius 11.5, safe pocket 3.0 at 5.5, 12 soul, 1.3 s.
  - Whirlpool: radius 4.5 → 5.7; pulse 2.5 → 3.5; duration 3.2 → 3.0 s; fuse 1.0 → 0.8 s.
  - Sweeping Beam: damage 8 → 11; length 15 → 17, width 1.1 → 1.4, arc 150° → 165°; charge
    0.6 → 0.5 s, sweep 1.1 → 1.0 s; wind-up floor LOCK+4.
  - Abilities: Hall Curse, Beam Cross, Tide Push, Deep Pressure, Whirlpool, Sweeping Beam;
    phase 1 [0,1], phase 2 above half [0,1,2], below half all six.

- **Endermite**
  - Gate Rush: damage 8 → 11; pearl burst radius 2.2 → 2.8; fuse 1.2 → 1.0 s.
  - Blink Bite: lane 9 → 12, bite 11 → 14; lane half-width 0.8 → 1.05, extra length 1.6 → 2.0,
    bite radius 2.0 → 2.6; fuse 1.0 → 0.85 s.
  - Debt Mark: radius 2.8 → 3.5; damage 8 → 10; fuse 1.4 → 1.15 s; slow 3.0 → 3.5 s.
  - Orbit Spin: orbit radius 3.4 → 4.2, hit radius 1.8 → 2.3; damage 8 → 11; wind-up 0.8 →
    0.65 s, spin 26 → 24 ticks.
  - Burrow Bite: radius 2.4 → 3.0; damage 10 → 13; fuse 1.3 → 1.05 s.
  - Abilities: Gate Rush (signature Pearl Gates), Blink Bite, Debt Mark, Orbit Spin, Burrow
    Bite; phase 1 [0,1], phase 2 above half [0,1,3], below half all five.

- **Evoker** (two phases and Second Word prelude kept; Totem Leap replaced — see §4)
  - Spoken Runes: radius 1.7 → 2.1; damage 9 → 11; fuse 2.1 → 1.9 s (hold 0.5 s kept).
  - Fang Chase: damage 8 → 11; fang radius 1.7 → 2.1; step 1.9 → 1.7, turn 0.34 → 0.40 rad,
    fuse 14 → 12 ticks, opening wind-up 14 → 12.
  - Fang Jaws: new (see §4): corridor 12 × 5.5 half, wall half 1.05, 13 physical, wind-up
    1.15 s, close 1.25 s.
  - Wololo: range 11 → 12.5, half-angle 48° → 56°; damage 8 → 10.5; wind-up 1.4 → 1.2 s, roll
    0.45 → 0.4 s.
  - Fang Ring: ring radius 2.9 → 3.5, fang radius 1.25 → 1.55; damage 9 → 12; wind-up
    1.6 → 1.35 s.
  - Rite Unbound: reach 9 → 10.5, fang radius 1.35 → 1.65; damage 8 → 11; fuse 15 → 12 ticks.
  - Abilities: Spoken Runes, Fang Chase, Fang Jaws, Wololo, Fang Ring, Rite Unbound; phase 1
    [0], phase 2 above half [0,1,2,3,4], below half all six.

- **Ghast**
  - Wail Echo: radius 3.2 → 4.0, damage 8 → 10.5; echo radius 2.5 → 3.1, echo damage 6 → 8;
    flight 0.8 → 0.65 s; aim wind-up 13 → 11.
  - Sorrow Rain: radius 2.6 → 3.3; damage 7 → 10; fall 1.3 → 1.1 s, interval 0.5 → 0.4 s.
  - Mourning Pull: burst radius 5.5 → 6.8; damage 10 → 12; pull radius 14 → 15, pull time
    1.5 → 1.25 s, strength 0.11 → 0.14.
  - Grounded Wail: radius 10 → 12; damage 12 stays; channel 2.5 → 2.1 s; interrupt share
    0.08 → 0.07.
  - Sorrow Bloom: drop radius 1.8 → 2.2, damage 6 → 8.5; petal ring 3.4 → 4.0, petal radius
    1.05 → 1.35, petal damage 6 → 8; beat 0.5 → 0.4 s, petal fuse 0.7 → 0.6 s, fall 0.9 → 0.75 s,
    interval 0.45 → 0.38 s, petal fuse floor LOCK+4.
  - Abilities: Wail Echo, Sorrow Rain, Mourning Pull, Grounded Wail, Sorrow Bloom; phase 1
    [0,1], phase 2 above half [0,1,4], below half all five.

- **Guardian**
  - The Watchful Eye: fixed `gate.rs` health-scale refresh to read the saved phase tag and its
    health share (previously it reset each phase to 100% of the fight HP).
  - Watchful Beam: damage 10 → 12; wedge 14 → 16.5 long, half-angle 55° → 64°; charge window
    1.4 → 1.2 s, recoil 1.4 → 1.1 s.
  - Blinding Flash: damage 6 → 9; cone 8 → 9.5 long, half-angle 40° → 48°; window 0.8 → 0.65 s,
    after 0.5 → 0.4 s.
  - Tail Sweep: damage 9 → 12; band 2.6–4.8 → 3.0–5.8, arc 200° → 220°; wind-up 1.1 → 0.95 s,
    open 0.8 → 0.7 s.
  - Spike Ring: damage 8 → 11.5; band 2.6–4.2 → 3.0–5.2; wind-up 1.2 → 1.0 s, open 0.8 → 0.7 s.
  - Retreat: glide 0.8 → 0.65 s.
  - Abilities: Watchful Beam, Blinding Flash, Spike Ring, Tail Sweep, Retreat; phase 1 [0,1],
    phase 2 above half [0,1,3], below half all five; passive The Watchful Eye.

- **Hoglin**
  - Tusks Shove: damage 6 → 10; radius 1.9 → 2.4, arc half-angle 1.0 → 1.2 rad; wind-up 12 → 10.
  - Stampede Run: damage 12 → 15; lane 7.0 → 8.5 long, half-width 1.1 → 1.4; wind-up 26 → 21,
    turn 3.5 → 4.5°/tick; daze 55 kept; skid 10 → 7.
  - Gore: damage 14 → 16; lane 2.4 → 3.0 long, half-width 0.85 → 1.1; wind-up 16 → 13, settle
    12 → 9.
  - Toss: damage 8 → 12; lane 2.0 → 2.5 long, half-width 0.9 → 1.15; wind-up 22 → 17, settle
    12 → 9.
  - Abilities: Tusks Shove, Stampede Run (Herd Momentum signature), Gore, Toss (phase 2 below
    50%); phase 1 [0,1], phase 2 above half [0,1,2], below half all four.

- **Husk**
  - Drought: evaporation 1.6 → 2.2/s (water/shade recovery 12/s, max 100, reach 30 kept).
  - Dry Cleave: damage 10 → 13, overhead 12 → 16; drain 22 → 26, overhead drain 16 → 20; arc
    radius 2.4 → 2.8, half-angle 1.15 → 1.4 rad; overhead lane 3.0 × 0.6 → 3.5 × 0.75; wind-ups
    shortened.
  - Withering Grip: damage 8 → 12, follow-up 11 → 14; drain 30 → 34, follow drain 22 → 26; lane
    3.8 × 0.55 → 4.8 × 0.7; follow arc 2.3 → 2.8, half-angle 1.1 → 1.4; wind-ups shortened.
  - Sand Shroud: new (see §4): moving vortex radius 1.7 × bulk, speed 0.125 × bulk, 3.2 s,
    13 physical + drain 20.
  - Sand Tomb: damage 9 → 12; radius 1.35 → 1.75; stagger 4 → 3 ticks; drain 15 → 18, quicksand
    drain/s 10 → 12, quicksand 50 → 44 ticks; pit offset 2.0 → 2.4.
  - Abilities: Dry Cleave, Withering Grip, Sand Shroud, Sand Tomb (phase 2 below 50%); passive
    Drought; phase 1 [0,1], phase 2 above half [0,1,2], below half all four.

- **Magma Cube**
  - Crust & Core: crust window 2.8 → 2.4 s.
  - Bounce: damage 12 → 15; radius 4.6 → 5.8 (enraged +0.4 kept); leap 12 → 10 ticks; wind-up
    shortened.
  - Molten Core: inner 2.3 → 2.7, outer 6.5 → 8.2 (enraged +0.6 kept); damage 12 stays (soul);
    wind-up 26 → 22.
  - Eruption: damage 9 → 11; radius 2.4 → 3.0, spacing 2.6 → 3.0; wind-up 18 → 15, mark stagger
    7 → 6.
  - Lava Pool: burst 5 → 7.5, pulse 3 → 4.2; radius 4.5 → 5.7 (enraged +0.5), duration
    4.5 → 4.2 s, pulse interval 0.8 → 0.7 s; wind-up 24 → 20.
  - Cinder Buds: cooldown 15 → 12 s, fuse 3 s, burst 9 Soul in 3.2 blocks, count 2 kept; wind-up 14 → 12.
  - Abilities: Bounce (signature Crust & Core), Molten Core, Eruption, Lava Pool, Split (phase 2
    below 50%); phase 1 [0,1], phase 2 above half [0,1,2,3], below half all five.

- **Parched**
  - The Debt: sigil radius 2.4 → 3.0; sigil 0.9 → 0.8 s, debt 4.0 → 3.6 s; arrow damage 3 → 4,
    reflect 3 → 4; arrow speed 0.35 → 0.42 (max 6/8 arrows, cost 0.25 kept).
  - Sun Sweep: arc radius 8.5 → 10.0, arc 110° → 125°; mark radius 2.2 → 2.8; damage 6 → 9;
    wind-up 0.8 → 0.7 s, stagger 6 → 5.
  - Bone Shards: lane 14 → 17 long, half-width 0.7 → 0.95, spread 14° → 17°; damage 8 → 12;
    wind-up 1.1 → 0.95 s.
  - Mirage: radius 3.5 → 4.4; damage 5 → 9; fuse 1.0 → 0.85 s; re-appears 7 → 8 blocks aside.
  - Withering Volley: radius 2.2 → 2.8; damage 6 → 10; flight 14 → 11 ticks, interval 4 → 3;
    Wither 3.0 → 3.5 s; wind-ups shortened.
  - Arrow Hail: scatter 5.5 → 6.5, spacing 1.9 → 1.7, radius 1.7 → 2.15; damage 6 → 10; wind-up
    1.4 → 1.15 s.
  - Abilities: Debt Mark (The Debt signature), Bone Shards, Withering Volley, Sun Sweep, Mirage,
    Arrow Hail; phase 1 [0,2], phase 2 above half [0,2,4], below half all six.

- **Phantom**
  - Shadow Dive: damage 12 → 15; radius 3.0 → 3.8; shadow speed 5.5 → 6.2 b/s, fuse 1.6 → 1.35 s,
    hover 0.8 → 0.75 s; second dive wind-up 28 → 24; knock-down 44 kept.
  - Sleepless Stare: new (see §4): reach ring 14, gaze cone 55°, 11 soul + Blindness 4 s,
    wind-up 1.35 s, hover 0.9 s, twice when enraged.
  - Night Echo: damage 8 → 11.5; radius 2.4 → 3.0; wind-up 1.5 → 1.25 s, hover 0.7 → 0.6 s,
    offset 3.4 → 4.0; knock-down 42 kept.
  - Perch: damage 7 → 10, dive 10 → 13; radius 3.2 → 3.8, dive radius 2.8 → 3.4; perch
    2.6 → 2.3 s, dive fuse 1.3 → 1.05 s; shriek lead 18 → 15.
  - Wing Gale: damage 9 → 12; band 2.2–6.0 → 2.6–7.2, with a 90° safe gap; wind-up 1.5 → 1.25 s
    (gap mechanic in §4).
  - Abilities: Shadow Dive (Sky Ambush signature), Sleepless Stare, Night Echo, Perch, Wing Gale;
    phase 1 [0,3], phase 2 above half [0,1,3], below half all five.

## 4. Unique-ability reworks (and what was removed)

Lane-charge/dash and leap duplicates were reworked; the only lane charge left in the group is
Hoglin's turning Stampede Run (its signature, and a different counterplay: circle it or bait it
into a wall). The removed config sections (`[phantom_charge]`, `[totem_leap]`, `[dune_walk]`,
`[swoop_pass]`) fall back to the new defaults in an old config file (the config loader logs the
missing keys); the new sections are `[deep_pressure]`, `[fang_jaws]`, `[sand_shroud]`,
`[sleepless_stare]`, and `[wing_gale]` gains `gap_degrees`.

1. **Elder Guardian — Phantom Charge → Deep Pressure (`elder_guardian/pressure.rs`)**
   - A huge sea-pressure circle (radius 11.5) charges around the Elder, with one small pocket of
     air (safe ring radius 3.0, 5.5 from the centre) glowing mint. When the lock closes, everyone
     inside the big circle takes 12 soul damage except whoever is in the pocket (a crushing
     soul burst, unblockable).
   - Counterplay: run out of the big circle, or stand in the mint safe pocket. Enraged gathers
     16% faster. New sound layering (`elder_guardian.ambient_land` + whirlpool + goat horn 4;
     burst `elder_guardian.hurt` + splash + conduit deactivate + sweep).
2. **Evoker — Totem Leap → Fang Jaws (`evoker/jaws.rs`)**
   - The Evoker marks a corridor across the prey's ground (12 long, walls start 5.5 either side
     of the centre line, each 1.05 half-wide). Once locked, two parallel fang walls grind inward
     over 1.25 s and meet in the middle; each target the walls pass over is struck once for 13
     physical (shield facing the Evoker blocks) and thrown aside.
   - Counterplay: run out of the ends of the corridor (or already stand outside it). Enraged is
     faster on both wind-up and close. New sound layering (prepare_summon + ambient + bone
     block place; close prepare_wololo + fangs + bone break + anvil).
3. **Husk — Dune Walk → Sand Shroud (`husk/shroud.rs`)**
   - The Husk winds up as a marked sand ring at its feet, then becomes a moving sand vortex
     (radius 1.7 × bulk) that hunts its prey across the ground for 3.2 s at 0.125 × bulk blocks
     per tick, turning toward them every tick. Anyone the vortex touches once takes 13 physical
     (shield facing it blocks) and loses 20 moisture to the Drought; it passes on through them.
   - Counterplay: outrun/keep moving away from the marked moving ring, or block the touch;
     moisture still drains on the hit. Enraged lasts 0.8 s longer and winds up faster. New sound
     layering (husk ambient + breeze charge + goat horn 2; run breeze wind burst + husk step +
     sand; catch sand break + husk attack + wind burst).
4. **Phantom — Swoop Pass → Sleepless Stare (`phantom/stare.rs`)**
   - The Phantom drops low and stares; the drawn ring (radius 14, follows its low hover spot)
     is its gaze reach. When the lock ends, anyone inside the ring who is **looking at the
     Phantom** (55° view cone, clear line of sight) takes 11 soul damage and Blindness 4 s.
     Below half health it stares twice.
   - Counterplay: **look away**, leave the ring, or strike it while it hovers low — a hit knocks
     it out of the air and cancels the stare (the Phantom's usual knock-down). The hover after
     the pulse is also open to a knock. New sound layering (`entity.enderman.stare` + phantom
     ambient/flap; pulse enderman stare + swoop + goat horn 1).
5. **Phantom — Wing Gale (`phantom/gale.rs`) added safe gap**
   - The ring band now has one 90° safe gap cut out of its drawn arcs (a soft moon mote marks
     it); the centre under the Phantom and outside the outer ring remain safe. Hitting the
     Phantom while it gathers still knocks it down and cancels the gust. Band widened to
     2.6–7.2 and damage 9 → 12 so the extra opening does not make it trivial.

Other overlap checks and how they stay distinct:
- Mark volleys: Bogged Fen Rain (staggered marks around prey, overhead shield), Ghast Sorrow
  Rain (overhead cover deletes marks), Ghast Wail Echo (ghost echoes where you stood 1 s ago),
  Parched Withering Volley (tracked marks with Wither), Parched Arrow Hail (simultaneous
  cluster, shield overhead), Breeze Downburst (marks under fighters, shield overhead), Phantom
  Night Echo (flanking circles dived all at once, knock-down hover).
- Leap/dive/blink: Magma Bounce (landing cools its shell — Crust & Core), Phantom Shadow Dive
  (sliding shadow + low-hover knock-down), Parched Mirage (self-flash + Blindness + side
  teleport), Blaze Flare Step (vanish and burst behind the target), Guardian Retreat (seal and
  glide, no damage), Creeper The Last Fuse (lightning volleys then crater), Phantom Night Echo
  (multi-circle dive). Evoker Totem Leap was the duplicate removed.
- Lane-shaped projectiles/hazards are no longer boss charges: Blaze Ember Lattice (grid of
  burning lanes with strikeable rods), Creeper Chain Blast (zigzag powder spark), Bogged
  Drowning Shot (giant arrow), Parched Bone Shards (fan of thin lanes), Husk Withering Grip
  (lane hand that drags into a follow cut), Hoglin Gore (short tusk thrust), Breeze Cyclone
  Lanes (moving tornadoes with launch + landing marks), Creaking Stillness Advance (freeze and
  pale-silhouette teleport across a lane, not a run). Only Hoglin Stampede Run is a lane charge.
- Ring/band AoEs: Creeper Fuse (whole circle around it + shield + knockback resets fuse),
  Elder Tide Push (circle, only outside safe + shove), Magma Molten Core (soul annulus),
  Guardian Spike Ring (band + launch, eye opens after), Guardian Tail Sweep (220° arc band),
  Phantom Wing Gale (band with a safe gap, hit-to-cancel), Phantom Perch (shriek then dive),
  Endermite Orbit Spin (moving blade on a ring), Evoker Fang Ring (ring of fang circles, centre
  safe).
- Gaze mechanics: Creaking The Watcher (hold your stare to freeze it / open its heart) vs
  Phantom Sleepless Stare (avert your gaze or leave the ring) — opposite actions and different
  purposes.

## 5. AI and pressure

- All 15 `first_cooldown` values lowered to 40–45 ticks (table in §3); the mob brain unpauses
  vanilla AI during idle/recovery and already re-targets a lost player every second.
- `melee_damage` raised +2–4 (Ghast stays 0: no melee), `base_armor`/`base_toughness` raised
  1–2 where squishy.
- Every attack's wind-ups, staggers and post-attack settles were tightened ~10–30%; lock
  colours shortened 9 → 8 ticks; telegraphs, locked windows and real openings are kept.
- `boss.recovery_seconds` (default 1.5 s) lives in the shared registries (`src/bosses/mobs.rs`)
  and was not changed; cadence already runs at 1.2× through `common::tuning`. Faster starts
  and tighter attack internals provide the added pressure inside the allowed folders.
- Clean-up: all new/reworked attacks use only the shared stage/budget/prop helpers and
  `strike`/`ctx` hits; no direct `summon`; all helpers are removed in `clean_up`/death paths.
  Deep Pressure and Sand Shroud spawn no persistent helpers; Fang Jaws and Sleepless Stare
  only use stage effects already owned by the stage cap.

## 6. Uniqueness table — every ability

| Boss | Ability | Shape / mechanic | Counterplay |
| --- | --- | --- | --- |
| Blaze | Cinder Rods | 3 (4 enraged) physical rods r 2.1 on marks; each sticks and bursts a soul cross ±5.5 × 0.9 | Shield impact; leave ring and cross arms |
| Blaze | Ember Lattice (sig.) | Two sets of 3/4 soul lanes 22 × 2.3, spaced 3.6, second set 17 ticks later rotated 90°/135°; strikeable rod per lane | Stand in gaps; smash a lane's rod before it locks |
| Blaze | Flare Step | Vanishes, bursts soul r 4.4 behind target; 2 steps below half | Leave the marked ring |
| Blaze | Sunfall | Climbs, gathers 38 ticks, drops soul 12 centre→edge in r 11.5; spent 16 | Leave the ring; punish the spent opening |
| Bogged | Fen Rain | 5/7 physical 11 marks r 2.25 staggered around prey, arrows fall from above | Keep moving; overhead shield |
| Bogged | Rootsnare (sig.) | Stand still 16 ticks → physical 9 + Slowness IV 2 s; root wave lane 18 × 2.6, 3 fanned below half | Move to snap coils; sidestep lane; shield wave |
| Bogged | Spore Bloom | Soul 10.5 ring r 5.0, second bloom below half | Leave the ring |
| Bogged | Drowning Shot | Physical 16 lane 28 × 3.3 from archer | Step off lane; shield facing archer |
| Breeze | Cyclone Lanes | 2/3 tornadoes r 2.05 on lanes 19 long, 9 physical + launch; landing burst 10 r 2.3 | Step off lanes; steer off landing ring in air |
| Breeze | Downburst | Physical 11.5 marks r 3.3 under target + fighters (+2 random enraged) | Leave the ring; shield overhead |
| Breeze | Gale Crescents | Physical 10.5 wedge 18 long, 1.5 rad wide; 3 wedges with gaps below half | Step out or into gap; shield |
| Breeze | Eye of the Storm | Storm 46 ticks drags within 20 blocks to centre, then physical 15→7.5 in r 7.5 | Walk out against the drag |
| Creaking | The Watcher (passive) | Freezes / heart opens while looked at; unobserved soaks 50% in phase 1; phase 2 only half speed under stare | Hold your gaze in phase 1; cover breaks it |
| Creaking | Stillness Advance | Freeze + pale silhouettes, suddenly at far end of physical 14 lane 12.5 × 3.3; twice below half | Stare in phase 1; sidestep lane; shield |
| Creaking | Root Snare | 3/5 rotated squares 4×4, physical 10 + Slowness IV 2 s, staggered countdowns | Step out of squares; stare pauses countdowns |
| Creaking | Trunk Slam | Physical 16 bough lane 3.5 × 1.5 × size in front; settle 9 | Back off/sidestep; shield; punish settle |
| Creaking | Pale Grove | 12 trunks over 58 ticks on rotated squares 3×3, physical 12, half on fighters | Leave marked squares; stare slows it |
| Creeper | The Fuse (passive) | Ring r 9.5 closes over 6 s, physical 15 centre→edge; knockback resets; own blasts cut 1.5 s | Leave the ring or shield; knock it back to reset |
| Creeper | Fuse | Physical 16 centre→edge in r 7.5 around itself | Run out or shield; keep distance |
| Creeper | Chain Blast | Zigzag 4/6 stretches, spark 1.05/tick, physical 11 per stretch; feeds the fuse | Stay off powder trail; shield |
| Creeper | Shrapnel Bloom | 3/5 wedges 0.85 rad × 13.5, physical 13, gaps between | Stand in a gap; shield |
| Creeper | The Last Fuse | Climbs, 3 volleys of soul 10 lightning rings r 2.7, then physical 16→7.2 crater r 8.5 | Leave lightning rings; clear crater before drop |
| Elder Guardian | Hall Curse (sig.) | 3 strikeable pylons in 7.5 ring channel 6.5 s; Darkness + Mining Fatigue within 34 blocks while any stands | Break all pylons; daze opens it |
| Elder Guardian | Beam Cross | Soul 12 crossing strips 17 long × 1.4 half each side; 1.1 s charge | Stand in a corner between arms |
| Elder Guardian | Tide Push | Physical 11 r 11 circle + strong shove, 1.0 s | Leave the circle; shield facing it |
| Elder Guardian | Deep Pressure | Soul 12 r 11.5 crushing circle with one mint safe air pocket r 3.0; 1.3 s | Run out of circle or stand in pocket |
| Elder Guardian | Whirlpool | Placed r 5.7 pull circle, pulse soul 3.5 every 0.8 s for 3.0 s | Sprint out of the ring |
| Elder Guardian | Sweeping Beam | 165° sector r 17, 1.4-wide ray sweeps over 1.0 s, soul 11 per sweep | Slip behind the moving ray / leave sector |
| Endermite | Gate Rush (sig.) | Pearls top up to 3, burst circles r 2.8, fuse 1.0 s; rush gift physical 11 per pearl | Break every pearl during fuse (fizzles + daze) |
| Endermite | Blink Bite | Lane from nearest pearl × 1.05 + bite circle r 2.6, physical 12/14 | Leave lane/circle or break anchor pearl |
| Endermite | Debt Mark | Soul 10 circle r 3.5 tracks then locks, Slowness 3.5 s; a pearl inside shatters and pays it | Leave circle or leave a pearl as payment |
| Endermite | Orbit Spin | Blinks to r 4.2 ring and orbits 24 ticks with r 2.3 blade, physical 11 once | Step out or into the passed track; shield |
| Endermite | Burrow Bite | Tunnels; r 3.0 circle tracks then bursts physical 13 + launch | Keep moving until lock, then leave circle |
| Evoker | Spoken Runes (sig.) | 4/5 soul 11 runes r 2.1, fuse 1.9 s; extra delayed pair below half | Stand in a rune 0.5 s to silence it |
| Evoker | Fang Chase | Curving trail of 7/10 fangs r 2.1, turns 0.40 rad/step, physical 11 | Strafe so it curls past; shield facing Evoker |
| Evoker | Fang Jaws | Two fang walls 5.5 either side of marked corridor 12 long; close inward 1.25 s; physical 13 once | Run out the corridor ends or stay outside |
| Evoker | Wololo | Cover-clipped wedge r 12.5, 56° half-angle, soul 10.5 + Nausea 4 s | Hide behind cover or leave the angle |
| Evoker | Fang Ring | 8 fangs r 1.55 on r 3.5 ring around prey, physical 12; second ring below half | Stand in centre or beyond ring; shield |
| Evoker | Rite Unbound | Double spiral of 14 fang pairs to r 10.5, each r 1.65, physical 11 | Run between arms or outside; shield |
| Ghast | Wail Echo (sig.) | 3/4 soul 10.5 tears r 4.0; each seeds a ghost mark r 3.1 (soul 8) where you stood 1 s earlier | Keep moving to leave both behind |
| Ghast | Sorrow Rain | 5/6 soul 10 tears r 3.3 in sequence; overhead cover catches them | Fight under cover or move off rings |
| Ghast | Mourning Pull | 1.25 s inhale drags within 15 blocks with clear line, then soul 12 r 6.8 | Break line of sight with cover or sprint out |
| Ghast | Grounded Wail | 2.1 s channel over r 12, soul 12; deal 7% health during channel to ground it 2.5 s | Wound it during channel or leave the circle |
| Ghast | Sorrow Bloom | 3/4 drop circles r 2.2 (soul 8.5), each blooms 8 petals r 1.35 on r 4.0 ring (soul 8) | Leave drop; stand in bloom centre/outside ring |
| Guardian | The Watchful Eye (passive) | Shell invulnerable between moves; every attack parts it (eye glints) for its window | Strike only while the eye is open |
| Guardian | Watchful Beam (sig.) | Soul 12 wedge r 16.5, 64° half-angle, 1.2 s charge + 1.1 s recoil | Sidestep wedge; punish the open eye |
| Guardian | Blinding Flash | Soul 9 cone r 9.5, 48° half-angle + Blindness 3 s; 0.65 s | Step out; punish after window; milk blindness |
| Guardian | Tail Sweep | Physical 12 + shove, 220° arc band 3.0–5.8, 0.95 s; eye opens after | Inside inner or outside outer edge; shield |
| Guardian | Spike Ring | Physical 11.5 + launch, ring band 3.0–5.2, 1.0 s; eye opens after | Safe centre or beyond outer; punish peek |
| Guardian | Retreat | Seals shell, glides 8 blocks away over 0.65 s | Close the gap — cannot hurt it while sealed |
| Hoglin | Tusks Shove | 137° physical 10 cone r 2.4 + shove, 30/40% second swing | Step behind/out; face with shield |
| Hoglin | Stampede Run (sig.) | Lane 8.5 × 1.4 turns only 4.5°/tick, physical 15; wall ends in 55-tick daze | Circle to make it lag; bait lane into wall |
| Hoglin | Herd Gore | Cover-limited physical 16 lane 3.0 × 1.1, settle after | Step off or behind cover; shield |
| Hoglin | Toss | Physical 12 lane 2.5 × 1.15 + strong lift | Leave lane; shield |
| Husk | Drought (passive) | Moisture 100; open air −2.2/s, water/shade +12/s; zero = Slowness II + Parched | Fight in shade/water; don't trade dry |
| Husk | Dry Cleave | Physical 13 arc r 2.8 (~160°), overhead lane physical 16; drains 26/20 moisture | Sidestep arcs; shield; hydrate |
| Husk | Withering Grip | Physical 12 lane 4.8 × 0.7 + drag + drain 34; follow arc physical 14 if caught | Step out of lane (no follow-up); shield follow |
| Husk | Sand Shroud | Moving sand vortex r 1.7 × bulk for 3.2 s at 0.125 × bulk/tick, physical 13 once + drain 20 | Outrun/step out of the moving ring; shield |
| Husk | Sand Tomb | 3 pits r 1.75 physical 12 + quicksand (Slowness II, drain 12/s, 44 ticks) | Leave pit/off quicksand |
| Magma Cube | Crust & Core (passive) | Hot shell = Resistance V; Bounce landing or water cools it 2.4 s | Punish the crusted window or quench with water |
| Magma Cube | Bounce | Leap 10 ticks onto circle r 5.8, physical 15; landing cools shell | Leave circle/shield; punish crusted |
| Magma Cube | Molten Core | Soul 12 annulus 2.7–8.2 (8.8 enraged) | Hug inside inner or outside outer |
| Magma Cube | Eruption | 4/5 staggered geysers r 3.0, spacing 3.0, soul 11 | Sidestep off the line |
| Magma Cube | Lava Pool | Soul 7.5 burst r 5.7, then soul 4.2 pulses every 0.7 s for 4.2 s | Leave the pool |
| Magma Cube | Cinder Buds | 2 size-1 magma cube helpers, 10 s life, 12 s cooldown | Kill or outlast the adds |
| Parched | Debt Mark (sig.) | Sigil r 3.0; marks 3.6 s; damage dealt becomes homing physical 4 arrows (1 per 0.25 HP) | Deal no damage during Debt, or shield-reflect arrows |
| Parched | Sun Sweep | 5/6 soul 9 circles r 2.8 on r 10 arc 125°, staggered | Leave the arc/stand behind |
| Parched | Bone Shards | 3 physical 12 lanes 17 × 0.95 fanned ±17° | Step off strips; shield facing Parched |
| Parched | Mirage | Soul 9 + Blindness 2.5 s circle r 4.4 on old spot; teleports 8 aside | Leave the circle |
| Parched | Withering Volley | 3/4 tracked physical 10 circles r 2.8 + Wither 3.5 s | Keep moving; shield; milk Wither |
| Parched | Arrow Hail | 6/8 simultaneous physical 10 circles r 2.15 in a scatter 6.5 cluster | Leave cluster; shield overhead |
| Phantom | Airborne (passive) | Untouchable in the sky; low only to act; a hit while low knocks it down | Strike while it hovers low/perches |
| Phantom | Shadow Dive (sig.) | Shadow slides 6.2 b/s to circle r 3.8, physical 15, double dive enraged; hovers low after | Outrun shadow, shield, or knock it down in hover |
| Phantom | Sleepless Stare | Drops low, ring r 14; at lock, anyone inside looking at it (55° cone) takes soul 11 + Blindness 4 s; twice enraged | Look away, leave ring, or knock it down while low |
| Phantom | Night Echo | 3/4 circles r 3.0 around prey, all dived together physical 11.5; hovers low after | Move off tracked mark; shield; knock down |
| Phantom | Perch | Low hover 2.3 s; hit knocks it down; ignored → shriek r 3.8 physical 10, then dive r 3.4 physical 13 | Hit it during perch or dodge shriek then dive |
| Phantom | Wing Gale | Band 2.6–7.2 with 90° safe gap, physical 12 + shove; gather cancelled by a hit | Stand in gap/centre/outside; hit it while gathering |

## 7. Verification

- `cargo check --lib --target wasm32-unknown-unknown`: passes, no warnings.
- `cargo test --lib`: 77 passed, 0 failed (including
  `every_config_parses_and_reads_back_its_ability_sections` and
  `every_profile_is_unique_and_has_four_to_six_abilities`).
- A heuristic audit confirmed every numeric CONFIG default matches its code default.
- Cargo.lock was restored before commit.
