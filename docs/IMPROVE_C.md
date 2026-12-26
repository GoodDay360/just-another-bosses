# Improve pass C — variant mob bosses + Ender Dragon

Scope: `piglin_brute`, `pillager`, `ravager`, `silverfish`, `slime`, `stray`, `vex`,
`vindicator`, `witch`, `wither_skeleton`, `zoglin`, `zombie_villager`, `ender_dragon`.
Wither/Warden untouched. `docs/BOSSES.md` not edited (sync notes at the bottom).

## Shared rules verified

- **Undead sun immunity:** `common::undead::UNDEAD_KINDS` covers all undead bosses in this
  group — `stray`, `wither_skeleton`, `zoglin`, `zombie_villager` — so `src/lib.rs` extinguishes
  them every tick and cancels `on_fire` damage. Non-undead in this group (piglin_brute, pillager,
  ravager, silverfish, slime, vex, vindicator, witch, ender_dragon) are unaffected.
- **Rift transitions:** all converted bosses now have two `PhaseSpec`s; the `common::variant`
  brain plays `common::rise::RiftRise` automatically (no boss returns a custom prelude) and
  `play_rise` on arrival. Every converted phase 2 has `rise_title: "The Rift Opens"`,
  `rise_subtitle` = phase-2 name, and a flavour `rise_line` about the Rift opening (no mechanics).
- **Phase-2 opening kit:** each converted boss's `Brain::pick` uses a 3-move subset in phase 1
  and the full kit in phase 2; `Brain::rate` is `0.75` in phase 1 and the existing faster rhythm
  (plus the phase-2 half-health enrage where it existed) in phase 2. Half-health enrage/second
  wind triggers are gated to phase 2 (`phase > 0`).
- **Global tuning:** all non-Wither/Warden `Kind::hurt` damage still passes through
  `common::tuning::DAMAGE_SCALE` (×1.35); `common::cadence` ×1.2 is unchanged. The numbers below
  are the per-attack defaults (config text and code defaults updated together).

## Phase 2 conversions (1-phase → 2-phase)

Phase 1 = 35% of the fight, phase 2 = 65%, `delay_seconds` 7.0 s (jittered by the brain).
Phase 1 keeps the original name/greeting/bar colour/size.

| Boss | Phase 2 name | Bar (p1 → p2) | Phase 1 death line | Phase 2 rise line | Phase 2 death line |
| --- | --- | --- | --- | --- | --- |
| pillager | The Raid Unending | red → yellow | The captain falls, and the horn has not stopped. | The Rift answers the horn, and the raid does not end. | The raid is over, and the horn will call no one else. |
| silverfish | The Swarming Nest | white → red | The nest splits, and the stone begins to churn. | The Rift cracks the stone, and something answers from inside. | The nest is broken, and the stone is quiet again. |
| slime | The Bottomless Hunger | green → yellow | It splits apart, and the Rift pulls it back together. | The Rift spills open where it fell, and it eats what comes out. | What it swallowed is finally free. |
| stray | The Rimebound Sentinel | blue → white | The cold takes the archer, and still the bow is raised. | The Rift thaws the frost for a breath, and the watch will not end. | The watch is over, and the archer is finally free. |
| vex | The Grudge Unbound | white → yellow | The summons frays, and the vex slips out of reach. | The Rift answers the summons, and I am called back whole. | The summons is broken, and the vex is finally gone. |
| vindicator | The Final Verdict | red → yellow | The List is torn, but the order still stands. | The Rift writes my name back on the List. | The order is finished, and the last vindicator falls. |
| witch | The Unending Brew | purple → green | The cauldron tips, and the brew runs dry. | The Rift spills into the cauldron, and the brew starts over. | The cauldron is cold, and her brews are finally still. |
| wither_skeleton | The Oath Unbroken | white → red | The gate burns behind him, and the oath still holds. | The Rift feeds the flame, and the oath takes hold again. | The oath is kept, and the knight can finally rest. |
| zombie_villager | The Rot Unbound | green → red | The rot loosens its grip, and the stall goes quiet. | The Rift keeps the stall open, and the rot comes back to trade. | The rot is gone, and the villager finally rests. |

Phase-1 move subsets:

- pillager: Raider's Volley, Raider's Mark, The Horn (Barrage, Powder Keg and Smoke Step only in phase 2).
- silverfish: Stone Hide, Crumble, Gnaw (Skitter, Swarm only in phase 2).
- slime: Body Slam, Absorb Pull, Mire (Slime Wave, Split only in phase 2).
- stray: Frost Shot, Ice Bloom, Rime Field (Glacial Snap, Long Watch only in phase 2).
- vex: Phase Slash, Wail, Grudge Blades (Spectral Echoes, Latched Grudge only in phase 2).
- vindicator: Cleave, Named Mark, Axe Throw (Executioner's Stance only in phase 2).
- witch: The Brew, Bottle Toss, Vanish (Coven Circle only in phase 2).
- wither_skeleton: Oath Line, Cinder Wave, Gate Slam (Black Flame only in phase 2).
- zombie_villager: Emerald Toss, Rot Bargain, Plague Cloud (Rot Feast only in phase 2).

Already 2-phase, kept their phases: **piglin_brute** (25%/75%, delay 5→6 s, added
`rise_title`/`rise_subtitle`), **ravager** (25%/75%, delay 6 s, added title/subtitle),
**zoglin** (25%/75%, delay 2→5 s, added title/subtitle). **ender_dragon** keeps its 3 phases,
crystals, gate and finale logic untouched.

## Ability reworks (duplicate removal)

| Old ability | Boss | New ability | What changed mechanically |
| --- | --- | --- | --- |
| Golden Rush (lane charge + crash disc) | piglin_brute | **Golden Hook** (`hook.rs`) | No longer moves the boss. A chain lashes to the locked circle at the target and yanks everyone caught to the Warden (Physical, shield facing him blocks blow + pull). Sets up Axe Cyclone/Crown Guard. Second hook below half. |
| Mandible Dash (fast lane dash ×2) | silverfish | **Skitter** (`skitter.rs`) | Still a short lane rush, but **any hit during the wind-up breaks it and dazes the Nest ~30 ticks** (the opening). Second shorter skitter below half. |
| Cross Step (boss dashes each crossing arm) | vex | **Spectral Echoes** (`phantom.rs`) | The real Vex never moves: it hangs still and **solid** (swing window) while phantom copies sweep 2 (3 below half) lanes crossing at the target. **Hitting the Vex during the window shatters the copies** and no lane lands. |
| Leap (jump onto tracked circle + floor tile pit) | ravager | **Horn Sweep** (`sweep.rs`) | Wide 160° arc wedged in front of the ravager (tracks until locked), Physical 16 + shove, **shatters every floor tile inside the arc into Shatterfloor pits**. Stand behind it / out of the wedge. |
| Lurch (short dash lane + crash ring) | zombie_villager | **Rot Feast** (`drain.rs`) | A ring around the Villager; everyone inside takes Soul damage and **heals the Villager per victim caught** (capped). Step out of the ring. |
| Slime Wave (360° ring burst + shove) | slime | **Slime Wave** (reworked `slime_wave.rs`) | Now a **directional 150° arc wave** in front of the Slime (Physical + shove, grows with Devour); get behind it or out of the wedge — no longer shares the anti-hug ring shape with Stray's Glacial Snap. |
| Ice Lance (ground-following spike wave down a lane) | stray | **Ice Bloom** (`ice_lance.rs` rewritten) | A frozen bolt lands on a marked circle and bursts **ice spikes outward in a star of spokes** (4, 8 below half), each spoke stopped by walls; Physical + rime charge. Stand between the spokes. Removes Stray's second lane attack. |

Only **zoglin's Fearless Charge** remains a body lane-charge in this group (its Wall Runner
identity: runs the whole lane, only a wall stops it and dazes it 60 ticks; Wall Bounce is the
bent-path second wind). Other lane-shaped attacks are stationary/ranged (Cinder Wave, Frost
Shot, Barrage, Vindicator cuts) and have distinct counterplay.

## Difficulty tuning (all 13 bosses)

### `[boss]` / brain defaults (before → after)

| Boss | first_cooldown | recovery_s | armor | toughness | melee_damage | Phase rate (p1 / p2) |
| --- | --- | --- | --- | --- | --- | --- |
| piglin_brute | 50→40 | 1.8→1.25 | 16→17 | 4→5 | 16→18 | 0.6→0.75 / same 1.0–1.35 |
| pillager | 50→35 | 1.8→1.25 | 10→11 | 3→4 | 8→11 | 0.75 / 1.0, 1.35 low |
| ravager | 55→40 | 1.8→1.3 | 12→13 | 5→6 | 18→19 | 0.6 / 1.0, 1.3 low |
| silverfish | 40→32 | 1.2→1.0 | 4→6 | 2→3 | 10→13 | 0.75 / 1.0, 1.4 low |
| slime | 40→32 | 1.4→1.1 | 2→4 | 1→2 | 10→13 | 0.75 / 1.0, 1.5 low |
| stray | 40→35 | 1.4→1.1 | 8→9 | 2→3 | 8→11 | 0.75 / 1.0, 1.4 low |
| vex | 36→30 | 1.3→1.0 | 4→5 | 1→2 | 10→12 | 0.75 / 1.0, 1.45 low |
| vindicator | 40→32 | 1.6→1.15 | 15→16 | 4→5 | 14→16 | 0.75 / 1.0, 1.35 low |
| witch | 36→30 | 1.5→1.1 | 6→7 | 2→3 | 8→11 | 0.75 / 1.0, 1.45 low |
| wither_skeleton | 35→30 | 1.5→1.1 | 12→13 | 3→4 | 12→14 | 0.75 / 1.0, 1.35 low |
| zoglin | 30→28 | 1.4→1.1 | 10→11 | 4→5 | 12→14 | 0.75 / 1.05, 1.55 low |
| zombie_villager | 35→30 | 1.4→1.1 | 4→6 | 1→2 | 8→11 | 0.75 / 1.0, 1.4 low |
| ender_dragon | FIRST_COOLDOWN 180→140 | recovery 2.5→2.0 | — | — | — | phase_3_attack_rate 40→50% |

### Per-boss attack numbers (defaults, before → after)

**piglin_brute**
- LOCK 8→7.
- Axe Cyclone: damage 9→12, radius 2.2→2.8, first wind-up 12+4j→10+3j, gap 9→8, settle 14→11.
- Golden Hook (new): Physical 11, radius 2.6×bulk, wind-up 16+4j (35% hold), pull 1.3, second hook 45% below half.
- Crown Guard: damage 6→9, push 1.6→1.8, radius 1.9→2.3, band 0.5→0.65, wind-up 14→11, guard 36→30.

**pillager**
- Palette lock 9→7.
- Raider's Mark: damage 12→15, radius 2.6→3.2, wind-up 26+8j→22+6j, follow-up 12+5j→10+4j (hold 45% kept); blast visual 3.5→4.2.
- Raider Volley: damage 7→10, radius 2.0→2.5, marks 3/5→4/6, wind-up 20+6→17+5.
- Barrage: damage 5→8 (heavy ×1.5), width 0.9→1.2, interval 0.35→0.30 s, bolts 5/7→6/8, wind-ups 12+4→10+3 and 6+3→5+2.
- Powder Keg: Soul 6→9, radius 4.0→5.0, fuse 1.2→1.0 s, burn 2→3/pulse.
- Smoke Step delay 0.6→0.5 s. The Horn channel 3.0→2.6 s.

**ravager**
- LOCK 8→7.
- Rampage Stomp: damage 14→16, radius 1.6→1.9, tile 1.0→1.2, wind-up 26+6→22+5, settle 16→14.
- Gore: damage 14→16, half-width 0.85→1.1, wind-up 16+6→13+5, settle 12→10.
- Roar: damage 8→11, ring_end 4.2→5.0, band 0.5→0.65, wind-up 20+6→16+5.
- Horn Sweep (new): Physical 16, arc radius 2.8×bulk, half-angle 80°, wind-up 15+5, settle 14, tiles 1.0×bulk.

**silverfish**
- Palette lock 9→7.
- Skitter (new): Physical 11, length 7, width 1.3, wind-up 13+4, daze 30 ticks, second skitter 70% length below half.
- Crumble: damage 9→12, second 11→14, radius 3.2→4.0, wind-up 20+7→17+6.
- Gnaw: radius 3.4→4.2, damage 6→9, wind-up 8+4→7+3, follow-ups 6+3→5+2.
- Stone Hide: hides 5.0→4.5 s, stagger 2.5→2.8 s, wind-up 12+5→10+4.
- Swarm: wind-up 18+5→15+4.

**slime**
- Palette lock 9→7.
- Body Slam: damage 14→16, radius 4.4→5.4, wind-up 22+8→18+6, blast 4.0→4.8.
- Absorb Pull: radius 9→11, pull 0.7→0.8 s, wind-up 22+7→18+6, eat radius 1.8→2.0.
- Mire: Soul 5→8, radius 4.5→5.5, wind-up 24+8→20+6.
- Slime Wave: Physical 9→12, now a forward 150° arc of radius 5.5 (see reworks), wind-up 16+6.
- Split wind-up 14+5→12+4.

**stray**
- Palette lock 9→7.
- Frost Shot: damage 12→14, width 1.2→1.5, wind-up 22+8→18+6, follow-up 14+6→11+4.
- Ice Bloom (new): Physical 12, core radius 2.0, spoke length 7.5, spoke width 2.2, wind-up 20+6, 4 spokes (8 below half), walls stop spokes.
- Rime Field: Soul 7→9, radius 4.5→5.5, wind-up 26+8→22+6.
- Glacial Snap: radius 6.5→8.0, damage 7→10, wind-up 16+6→13+5.
- Long Watch wind-up 20+6→17+5.

**vex**
- LOCK 9→7.
- Phase Slash: radius 2.3→2.9, damage 9→12, prep 8→6, window 16→14.
- Spectral Echoes (new): Physical 10, arm 5.5, half-width 1.15, arms 2/3, prep 10, window 14.
- Latched Grudge: pulse radius 1.8→2.2, pulse damage 2.5→3.0, final radius 2.8→3.4, final damage 9→11, wrench every 26→22, first wrench 22→18.
- Wail: inner 2.4→2.2, spacing 2.4→2.6, band half 0.65→0.8, damage 7→9, wind-up 20→17.
- Grudge Blades: radius 2.0→2.5, damage 7→10, cast 12→10, gap 4→3, flight 14→12.

**vindicator**
- LOCK 8→7.
- Cleave: damage 12→14, overhead 14→15, verdict 17 (kept), arc radius 2.4→2.9×bulk, half-angle 1.05→1.15 rad; wind-ups 11+6→10+5, follow 9+4→8+3, overhead 15+6→13+5, execution 22+8→19+6.
- Named Mark wind-up 22+8→18+6.
- Axe Throw: damage 13→15, path half-width/radius 0.55→0.75×bulk, wind-up 14+6→12+5.
- Executioner's Stance: guard 44→40 ticks, counter 15→16, rebuke 13→15, counter radius 2.5→3.0×bulk, wind-up 11→9.

**witch**
- LOCK 9→7.
- Cauldron Hex: radius 4.2→5.2, Soul 9→11, channel 2.2→2.0 s, jitter 12→9.
- Bottle Toss: radius 2.2→2.8, Soul 5→8, pool radius 2.2→2.8, pool Soul 2.5→3.0, pulse 0.7→0.6 s, flight 0.8→0.7 s, jitter 7→5.
- Coven Circle: radius 4.6→5.6, charge 1.7→1.4 s, pulse 0.7→0.6 s, Soul 4→6, jitter 8→6.
- Vanish: smoke 0.5→0.45 s, flask radius 2.4→3.0, flask Soul 6→8, delay 1.2→1.0 s.

**wither_skeleton**
- LOCK 8→7.
- Oath Line: half-width 0.55→0.75, pulse Soul 4→5, plant wind-up 22+8→18+6.
- Cinder Wave: Soul 10→11, length 6→7, half-width 0.9→1.2, wind-up 22+8→18+6.
- Black Flame: Soul 9→11, radius 1.7→2.2, spread 2.0→2.4, wind-up 24+8→20+6.
- Gate Slam: damage 15→16, radius 2.5→3.1, wind-up 24+8→20+6.

**zoglin**
- LOCK 8→7.
- Fearless Charge: damage 13→15, wind-up 20+6→16+5, speed 1.5→1.6, half-width 1.1→1.4.
- Wall Bounce: damage 12→14, wind-up 22+6→18+5, speed 1.4→1.5, half-width 1.0→1.3.
- Tusks: damage 10→13, radius 1.6→2.0, wind-up 10+4→8+3.
- Trample: damage 10→13, radius 1.7→2.1, wind-up 14→12, gap 9→8.

**zombie_villager**
- LOCK 8→7.
- Emerald Toss: trade time 4.5→4.0 s, spread 1.6→2.0, pickup radius 1.15→1.35, wind-up 16+6→13+5.
- Rot Bargain: Soul 7→9, radius 2.0→2.6, wind-up 24+8→20+6.
- Rot Feast (new): Soul 9, radius 3.6×bulk (≈5.2 blocks), heal 3 HP per victim (cap 8), wind-up 16+5.
- Plague Cloud: Soul 4→6/pulse, radius 2.2→2.8, pulse every 15→12 ticks, wind-up 18+6→15+5.

**ender_dragon** (modest)
- Breath of the End: charge 1.6→1.4 s, range 22→26, half-angle 26°→32°, turn 32→40°/s, Soul 6→8/s.
- Skyfall: charge 3.5→3.0 s, safe_radius 13→11.5, damage 14→15.
- Turning Eye: half-width 1.5→1.9, charge 2.0→1.7 s, sweep 3.0→2.7 s, damage 12→13.
- Downwash: charge 1.4→1.2 s, ring band inner 4 / outer 12, damage 12→14.
- Crystal Guard: charge 1.8→1.5 s, radius 4.5→5.2, damage 10→11, edge 5→6.

## Uniqueness table (every ability in this group)

| Boss | Ability | Shape / mechanic | Counterplay |
| --- | --- | --- | --- |
| piglin_brute | **Gilded Crown** (gimmick) | 5 orbiting gold blocks soak 50% of hits and knock one off per hit; last block → 40-tick stagger; Reforge rebuilds after. | Burst the crown, punish the stagger, interrupt nothing about Reforge (accept the 40 ticks). |
| piglin_brute | Axe Cyclone | Sequential full-circle discs around itself (3 turns, Physical). | Step outside each disc between spins; shield. |
| piglin_brute | Golden Hook | Tracked circle at target + chain line; yanks victims to the boss (Physical, pull). | Step off the circle or shield facing the Warden (turns blow + pull). |
| piglin_brute | Crown Guard | Ring-band burst + 30-tick soak shell breaking no crown blocks. | Wait the shell out; shield the burst. |
| piglin_brute | Reforge | Kneels 40 ticks to restore the crown; hits do not stop it. | Free damage window. |
| pillager | **The Horn** (gimmick) | 2.6 s channel; horn bearers appear (1/2); kill all to break; survivors summon raiders. | Kill bearers before the ring closes. |
| pillager | Raider's Mark | Single tracked reticle, stops/held, then javelin from above (Physical, overhead shield). | Leave the reticle; shield overhead; don't dodge early (hold). |
| pillager | Raider Volley | 4/6 marks around the target, arrows fall in turn (Physical, overhead shield). | Keep moving; overhead shield. |
| pillager | Barrage | 6/8 single bolts down locking lanes, last one heavy (Physical, cover stops). | Step out of lanes; shield facing the Captain; use cover. |
| pillager | Powder Keg | Keg arcs to mark, 1 s fuse, Soul burst + burning ground (phase 2, low). | Leave the mark and the burn. |
| pillager | Smoke Step | Teleports behind the target in smoke (phase 2); decoy below half. | Turn/chase; it deals no damage itself. |
| ravager | **Shatterfloor** (gimmick) | Stomps/sweeps turn floor tiles into 10 s Soul hazard pits. | Fight on intact floor; don't re-step on cracked tiles. |
| ravager | Rampage Stomp | Disc + cross of tiles (9 tiles low), Physical, 14-tick kneel. | Leave disc/tiles; punish the kneel. |
| ravager | Gore | Short tusk lane (Physical, shield blocks). | Side-step; shield. |
| ravager | Roar | Expanding ring band, only the moving band hurts (Physical, shield blocks). | Hug the Ravager or outrun the rim. |
| ravager | Horn Sweep | Wide 160° arc in front that shatters every tile inside into pits (Physical, shield blocks). | Get behind it or out of the wedge. |
| silverfish | **Stone Hide** (gimmick) | Merges into a local stone cube (invisible/rooted, 3 strikes or any damage flushes); 2.8 s stagger. | Find the block, break/blast it, punish. |
| silverfish | Crumble | Marked circle bursts, then a smaller inner ring collapses (Physical). | Move out, then don't step back in. |
| silverfish | Gnaw | Three quick melee ring bites (Physical). | Don't hug it. |
| silverfish | Skitter | Short cover-limited lane rush; any hit during wind-up breaks it and dazes 30 ticks. | Hit it in the wind-up (daze) or leave the lane/shield. |
| silverfish | Swarm | Calls 5 silverfish helpers (phase 2, low). | Clear adds; AoE. |
| slime | **Devour** (gimmick) | Attacks pop morsels; Slime eats them to grow stronger/wider (max 5). | Grab morsels first. |
| slime | Body Slam | Leap onto tracked circle (Physical), pops morsels. | Leave the circle; shield; grab morsels. |
| slime | Absorb Pull | Marked ring drags players and morsels to its mouth (no damage). | Leave the ring or hug cover. |
| slime | Mire | Burst (Soul) + lingering slow patch hiding a morsel. | Leave the patch; grab the morsel later. |
| slime | Slime Wave | Forward 150° arc wave in front (Physical, shove). | Get behind it or out of the wedge. |
| slime | Split | Calls 3 small slimes (phase 2, low). | Clear adds before next split. |
| stray | **Rime & Freeze** (gimmick) | Frost hits add rime charges; 4 charges = 1.4 s freeze. | Keep moving, stay near fire, milk. |
| stray | Frost Shot | Tracked/locked lane arrow, cover stops (Physical, shield blocks). | Break line of sight/cover; shield; strafe at lock. |
| stray | Ice Bloom | Marked circle then spikes burst along a star of 4/8 spokes, walls stop (Physical + rime). | Stand between spokes or outside; use cover. |
| stray | Rime Field | Burst (Soul, falloff) + lingering ground feeding rime. | Leave it; don't stand in it. |
| stray | Glacial Snap | Anti-hug ring around itself + strong shove (Physical, phase 2 low). | Stay at range. |
| stray | Long Watch | Calls 2 strays (phase 2). | Clear adds; it is rare. |
| vex | **Untouchable** (gimmick) | Ghost between moves (invulnerable); solid only in golden-glint swing windows. | Strike only during glint windows. |
| vex | Phase Slash | Phases beside prey, solid 14 ticks, circle cuts (Physical). | Step out of circle; shield; strike in window. |
| vex | Spectral Echoes | Real Vex stands solid while phantom copies sweep 2/3 crossing lanes; hit during window shatters them (Physical). | Hit the Vex in the window to cancel, or leave the lanes. |
| vex | Latched Grudge | Latching pulse ring (Soul + slow) ending in a collection burst; wrench windows. | Hit the Vex during a wrench to shatter it; step out at the end. |
| vex | Wail | Solid wind-up, then 3/4 widening ring bands (Soul). | Hit it in the wind-up to break the scream; stand in gaps/outside. |
| vex | Grudge Blades | 3/4 spectral swords on tracking marks, each cast a solid window (Physical). | Strike in windows; leave marks; shield. |
| vindicator | **The List** (gimmick) | Brands a player; next Verdict becomes a 3-cut execution. | Read crimson/gold; block the Verdict for the biggest stagger. |
| vindicator | Cleave | Two 132° arcs + occasional overhead lane (Physical). | Step behind/out; shield; punish the stumble after a dodged/blocked Verdict. |
| vindicator | Named Mark | Brands a player with a name-tag/ring. | Spread out; it is no damage itself. |
| vindicator | Axe Throw | Ricochets off walls along a traced path (Physical, shield blocks). | Fight in the open; step out of the path. |
| vindicator | Executioner's Stance | Guard; hitting him triggers counter disc; leaving him triggers held lane cut (Physical). | Don't hit the guard; read the held cut. |
| witch | **The Brew** (gimmick) | 2.0 s channel; any damage spoils it and dizzies her; completion = Soul ring + hexes. | Interrupt with any hit. |
| witch | Bottle Toss | 3/4 flasks on tracked marks + lingering slowing pools (Soul); overhead cover shatters arcs. | Fight under cover; leave marks/pools; milk. |
| witch | Coven Circle | Triangle of stands pulses Soul (3/4 pulses). | Leave the triangle. |
| witch | Vanish | Blinks to a flank, leaves a delayed Soul flask on your old spot. | Keep moving; leave the mark. |
| wither_skeleton | **Gate Oath** (gimmick) | Planted blight line (Soul pulses to players; burns the Knight if he crosses it, collapsing it and reeling him 2 s). | Don't stand on the line; lure/knock him over it. |
| wither_skeleton | Cinder Wave | Rolling frontline down a lane (Soul, hits once). | Step out of the lane. |
| wither_skeleton | Black Flame | 3/4 staggered circles around the target (Soul, phase 2). | Leave the cluster. |
| wither_skeleton | Gate Slam | Disc around itself (Physical, falloff) + knockback. | Step out; shield. |
| zoglin | **Wall Runner** (gimmick) | Fearless Charge runs the whole lane; only a wall stops it and dazes 60 ticks. | Bait into a wall, sidestep at the last moment. |
| zoglin | Wall Bounce | Bent path off a wall drawn first, runs both legs (Physical, phase 2 second wind). | Step off both legs; shield. |
| zoglin | Tusks | Fast 114° gore arc, 30% quick second swipe (Physical). | Stay behind/side; shield. |
| zoglin | Trample | 3 (+1 enraged) locked discs stepping toward target (Physical). | Keep moving off the next disc. |
| zombie_villager | **The Bad Trade** (gimmick) | Good emeralds heal/cure; bad ones hex and heal him; read colours. | Take good trades, refuse bad ones; milk. |
| zombie_villager | Emerald Toss | Tosses 3/4 trades onto marked spots. | Read colours before stepping on. |
| zombie_villager | Rot Bargain | Tracked disc (Soul) + Poison/Slowness hex. | Leave the disc; milk. |
| zombie_villager | Rot Feast | Ring around itself; Soul damage and heals him per victim caught (capped). | Step out of the ring before it locks. |
| zombie_villager | Plague Cloud | Locked disc blooming into a lingering Soul pulse cloud. | Leave the cloud. |
| ender_dragon | Breath of the End | Sweeping Soul cone from the dragon. | Get out of the cone / behind the head; pillars. |
| ender_dragon | Skyfall | Safe-ring island nova, Soul + knockback (once). | Get inside the safe radius (fountain). |
| ender_dragon | Turning Eye | Full-circle Soul beam sweeping from the fountain. | Step over the sweeping line. |
| ender_dragon | Downwash | Ring band (inner 4, outer 12) around the dragon, Physical + push; centre is safe. | Stand under it or get outside the band. |
| ender_dragon | Crystal Guard | Crystal-light discs fall on marked fighters (Soul, falloff). | Leave the discs; break crystals. |
| ender_dragon | Yield | Phase 3 once: stops, takes double damage (vanilla behaviour). | Burst it. |

## Sync notes for `docs/BOSSES.md` (not edited in this pass)

- Update "Mob bosses"/"Mini-bosses" intro: all listed mob bosses are now two-phase
  (35%/65%, 7 s rift rise); piglin_brute/ravager/zoglin title lines added.
- `piglin_brute`: Golden Rush → **Golden Hook** (damage/radius/pull numbers above); Axe Cyclone
  now 12 / 2.8 radius; Crown Guard 9 / 2.3 radius / 30-tick guard.
- `pillager`: two phases "The Raid Unending"; phase 1 uses volley/mark/horn; numbers above;
  phase-2 name + rise line.
- `ravager`: Leap → **Horn Sweep** (160° arc, 16 Physical, shatters tiles); two-phase title; numbers.
- `silverfish`: Mandible Dash → **Skitter** (interruptible wind-up, 30-tick daze); two phases
  "The Swarming Nest"; numbers above.
- `slime`: Slime Wave now a forward 150° arc; Body Slam 16 / radius 5.4; Mire 8 Soul / 5.5;
  Absorb Pull radius 11; two phases "The Bottomless Hunger".
- `stray`: Ice Lance → **Ice Bloom** (star of 4/8 spokes); two phases "The Rimebound Sentinel";
  Frost Shot 14 / 1.5 width; Rime Field 9 / 5.5; Glacial Snap 10 / 8.0.
- `vex`: Cross Step → **Spectral Echoes** (solid real Vex + phantom lanes, hit to shatter);
  two phases "The Grudge Unbound"; slash/grudge/wail/blades numbers above.
- `vindicator`: two phases "The Final Verdict"; phase-1 subset cleave/mark/axe; numbers above
  (arc 2.9×bulk 132°, axe 15, stance counter 16, rebuke 15, guard 40).
- `witch`: two phases "The Unending Brew"; phase-1 subset brew/toss/vanish; numbers above.
- `wither_skeleton`: two phases "The Oath Unbroken"; phase-1 subset oath/wave/slam; numbers above.
- `zoglin`: two-phase title; Fearless Charge 15, Wall Bounce 14, Tusks 13/2.0, Trample 13/2.1.
- `zombie_villager`: Lurch → **Rot Feast** (drain ring, heals per victim); two phases
  "The Rot Unbound"; numbers above.
- `ender_dragon`: numbers above (Breath 8/s, 26 range, 32°; Skyfall safe radius 11.5, 15;
  Turning Eye 1.9 half-width, 13; Wing Gale 12/14; Crystal Guard 5.2/11/6; recovery 2.0;
  phase 3 rate 50%).
