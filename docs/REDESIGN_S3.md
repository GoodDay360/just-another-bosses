# S3 redesign notes — first tranche (stray, spider, pillager)

## Resume state (final — S3 work complete)
- **Done and committed on `redesign/s3`** (merged main through `7d97906`, includes shared neutral/passive kit hook `0fc0697` and passive enrage fix `ec901dd`; graphify refreshed in `0c97de1`):
  - Tranche 1: stray `3bf93bf`, pillager `535b32b`, spider partial `8b9bebd`, docs `c6c2325`.
  - Tranche 2: spider full kit `becbf3c`, cave_spider `ce88f30`, wolf `0d5ab09`, silverfish `c8581ef`, docs `c0e4cfa`.
  - Tranche 3: slime `9e692d5`, magma_cube `f8fdbf1`, creeper `0b3f1c3`, snow_golem `2015bea`, docs `482dd44`.
  - Final tranche: copper_golem `b6726dd`, sniffer `29472c2`, ender_dragon `e2f0083`, docs/graph (this commit).
  - polar_bear was built and committed briefly (`1110a03`, preserved on local branch `backup/s3-polar-bear`) then removed from `redesign/s3` when the Manager reassigned it to S1; its files are back to the pre-redesign state on this branch. Do not merge `1110a03` unless asked.
- Nothing is in progress; no blockers; nothing pushed.


Branch `redesign/s3` (worktree `D:\Code\jab-s3`), one commit per boss. Only
`src/bosses/stray/**`, `src/bosses/spider/**`, `src/bosses/pillager/**` and this file were
touched. No shared file, `sizes.rs`/`sizes.toml`, Wither or Warden code was modified.

## Stray — The Rimebound Archer (`bosses/stray/`, commit `3bf93bf`)

**Fantasy.** An archer still holding a post nobody remembers giving it; the cold that keeps
it standing now comes from the Rift. **Fight identity.** Cold attrition at range. One phase
(kept), five abilities (kept: four attacks + Long Watch, the old guard call). Size from the
shared table (`stray` 3.0 blocks / 1.51x; the phase fallback is set to 1.51).

**Signature mechanic — Rime & Freeze** (`cold.rs`). Every frost attack lays rime charges
(max 4) on whoever it lands on. The charges are shown as a snowflake halo orbiting the
player and as a vanilla Slowness effect in the HUD (Slowness I–III by charge), so the meter
is readable without custom UI. At full rime the target freezes solid for 1.4 s: Slowness
VII (rooted) inside a cage of six blue-ice shard displays. Freeze deals no damage.
- Counter / prep: **milk** clears the charge (detected as the Slowness icon vanishing; it
  also frees a frozen player at once), **moving** decays a charge about 2.4x faster than
  standing still, **heat** (fire, campfires, torches, lava, furnaces, lanterns, magma
  within 2 blocks) melts it fastest, and **cover** denies the two lane attacks.
- All cold state, cages, props and effects live in the archer's brain and are removed in
  `clean_up` (cages and Slowness are stripped from every tracked player on death/unload).

**Attacks (`kind`, tell, punish).**
- **Frost Shot** (`[glacial_shot]`, Physical, blockable facing the archer) — a marked lane
  that follows the target (cold blue), locks for the last 9 ticks (frost white), then a
  giant arrow flies it. `lane_cover` traces solid cover: the lane, telegraph and hit all stop
  at the first block in the way. Windup jittered, 25% held 10–20 ticks. Below half health,
  `follow_chance` (0.55) strings a second aimed shot after the first (re-aimed at the new
  position, shorter windup). +1 rime.
- **Ice Lance** (`[icicle_fall]`, Physical, blockable) — a wave of packed-ice spikes (stage
  `Spikes`) tears along the ground from the archer through the mark, following terrain
  (`trace`): a rise of more than 1.5 blocks (wall, barricade, cliff) stops it, and the
  telegraph draws exactly the traced path. Speed 1.3 b/t, exact moving hit segment, each
  player hit once. Below half health three fanned lances (−0.36, 0, +0.36 rad) erupt 5 ticks
  apart. +1 rime.
- **Rime Field** (`[rime]`, Soul, unblockable) — a marked circle on the target bursts for
  7 (fading to half at the rim) and leaves frozen ground for 4.5 s. The lingering field does
  **no damage**: it feeds rime (+1 per 0.9 s inside). Below half health two fields (second on
  another fighter or offset). +1 rime on the burst.
- **Glacial Snap** (`[snap]`, Physical, blockable from the archer, below half health only) —
  if the player is within ~7.5 blocks, rings a ring of ice spikes out around the archer with
  a strong outward shove (push 1.6, lift 0.55). Short windup (16–22 + lock), chance held.
  +1 rime.
- **Long Watch** (`[guard]`, summon, kept) — the horn calls `guard.count` (2) strays out of
  the snow in a ring, frost-horn cue, vortex/shockwave/column show. Won't be picked again
  until every called stray is dead and `guard.cooldown_seconds` (15 s) has passed.

**Presentation.**
- Palette: cold blue `0x7FC8F8` while aiming, frost white `0xEAF8FF` when locked; snowflake
  and rime-dust particles; every shape drawn from its real hitbox (strip / traced lane /
  ring / reticle).
- Own audio score per move (`sound::Score` via `tell::Voices`), horn + glass + snow layers.
- Presence: three orbiting packed-ice shards, drifting snow and rime dust; they flare and
  spin faster below half health. Intro (`Brain::enter`) plays a horn/snow score with
  shockwave, column, snow rain and a harmless blast. Crossing 50 % queues a one-shot
  **SecondWind** attack (Vortex, closing rime ring, ice spikes ring, shockwave; ~46 ticks,
  no damage) before the faster rhythm (`rate` 1.4). Death shatters the shards as falling
  debris with a death score, shockwave, column and snow rain.

**Assumptions.** Cover is any block with a collision box inside the lane height
(`has_collisions`); low slabs and stairs also stop Frost Shot/Ice Lance lanes. Rime Field is
the fallback when the chosen lane has no line of sight, so a player behind cover still has a
tell to read. `glacial_shot`/`icicle_fall`/`rime`/`snap`/`guard` section names and keys are
kept for older config files; new `[chill]` keys hold the freeze tuning.

## Pillager — The Raid Captain (`bosses/pillager/`, commit `535b32b`)

**Fantasy.** The pillager that led a raid into the snow and lost every raider in it; the
horn at its belt now calls raiders to a raid that never ended. **Fight identity.** Wave
escalation and horn focus. One phase (kept), six abilities (kept: volley, mark, barrage,
firebomb, smoke step, horn call). Size from the shared table (`pillager` 3.2 blocks /
1.64x; phase fallback set to 1.64).

**Signature mechanic — The Horn** (`horn.rs`, section `[horn_call]`). The captain raises a
great glowing horn beside its head (22-tick blow with rising gold rings and a brass score)
and calls **horn bearers**: 1 above half health, 2 below half. Bearers are glowing, named
("Horn Bearer") vanilla pillagers with a raid horn in hand, rooted in place while a gold
ring at their feet counts down a jittered channel (3.0 s ±15 %).
- **Break the call:** kill every bearer before its ring closes → the call cuts off with a
  sour horn/break score, nothing else comes, and the captain is left in its recovery.
- **Or the raid answers:** at the end of the channel each surviving bearer pulls
  `reinforcements.count` (2) raiders out of the smoke, up to `horn_call.max_adds` (4) living
  adds total. Bearers are unpaused and join as raiders too.
- Clean-up: all bearers/raiders are pushed into the brain's shared add list (discarded on
  boss death/unload/stop); paused bearer AI is restored in the attack's `clean_up` and at the
  end of the channel.
- The horn has its own cooldown (`horn_call.cooldown_seconds`, default 16 s) and is not
  picked while the add cap is full.

**Attacks.**
- **Raider's Mark** (`[raiders_mark]`, Physical, blockable overhead) — a reticle tracks the
  target, stops (a "clack" tells the lock), and may hold 10–18 extra ticks (`hold_chance`
  0.45) before turning gold in its last 9 ticks; then a giant javelin display falls from
  16 blocks into the ring. Below half health a second reticle chases the target for a beat
  and stabs the same spot again. 12 damage, push 0.7/0.3.
- **Raider Volley** (`[volley]`, Physical, blockable overhead) — 3 marks (5 below half) bloom
  in a cascade around the target, each takes an arrow out of the sky (arrow props fall the
  last 4 ticks); below half health a second wave of marks falls on the target's new spot.
  7 damage each, radius 2.0.
- **Barrage** (`[barrage]`, Physical, blockable facing the captain) — 5 single bolts (7
  below half) at 0.35 s spacing, each down its own lane that follows the target for a beat,
  locks for 5 ticks and fires an arrow display. Cover shortens the lane. The last bolt
  (last two below half) is a heavy slug: 1.9x lane width, 1.5x damage (7.5), stronger knock.
- **Powder Keg** (`[firebomb]`, Soul, below half health) — a TNT display arcs onto a marked
  circle over 0.6 s, lands, hisses through a 1.2 s fuse (`block.tnt.primed` every 12 ticks),
  then bursts for 6 (edge 3.3) and leaves a burning ring for 3.5 s pulsing 2 Soul every
  0.7 s to whoever stands in it (ring shrinks as it dies). Below half health a second keg is
  hurled at another fighter 10 ticks later.
- **Smoke Step** (`[smoke_step]`, utility, no damage) — a 0.6 s powder-charge wind-up (grey
  smoke ring at its feet), then it vanishes in smoke and teleports behind the target (tries
  behind, ±0.9 rad, ±2.2 rad for open ground). Below half health a glowing crossbow decoy
  hangs in the old smoke, takes aim and "fires" a feint score before vanishing — a dodge
  bait.
- Dedicated `aim.rs`: raid red `0xC23B3B` aiming, gold `0xFFD26A` locked; strip lanes,
  reticle rings, cover-shortened lanes.

**Presentation.** Three orbiting arrow-shard props, red dust at the feet and smoke at the
shoulders, gold flecks below half health; intro score (raid horn, mace smash) with
shockwave, column, smoke rain and blast; one-shot SecondWind at 50 % (vortex, shrinking gold
ring, mace smash, six red signal-arrow beams; no damage) before the faster rhythm (`rate`
1.35); death score with debris from the arrow shards, column, smoke rain and blast.

**Assumptions.** Bearers are ordinary helper pillagers (24 HP, so a couple of hits); they
are rooted so the ring is a clear target and the race to kill them is fair solo or in a
group. `horn_call` replaces the old `[reinforcements]` usage (old key `reinforcements.count`
kept and re-used as raiders per surviving bearer). `firebomb` section name kept for the
Powder Keg; `smoke_step.distance`/`seconds` keys kept.

## Spider — The Silk Widow (`bosses/spider/`, commit `8b9bebd`)

**Blocked from a full kit redesign by the shared brain.** The spider is registered by
`src/bosses/neutrals.rs` as a `common::neutral::profile::Profile` and run by
`common::neutral::boss::MobBoss`. Both files are shared/off-limits, and the neutral brain
has no per-boss kit hook: a boss folder can only supply `Profile` data (`Ability` entries
with a fixed `Shape` enum, cue, item, colour, damage, kind, radius, count, windup, weight,
effect) plus stats. As a result the doc's planned signature (**Web Bridges: strands connect
anchors; cut them to drop her**) and the kit-style animations/displays/rites cannot be built
inside `src/bosses/spider/` without editing shared files. **Request to Manager:** move the
spider to the kit-capable brain (a `common::mob::Profile` + `Kit` in `src/bosses/spider/`,
like `blaze`/`bogged`), or add a `kit`-style hook to the neutral brain — then the web-bridge
mechanic and a bespoke intro/transition/death can be implemented the same way as stray and
pillager.

**What was done within the neutral Profile (all in `src/bosses/spider/mod.rs`).**
- Size fallback set to the shared table value (3.1 blocks / 3.44x); radii, damage and pools
  scaled up for the new large, wide body.
- Removed the shared melee **Cleave** (duplicated wolf/iron_golem) and replaced it with
  **Silk Drop** (`Shape::Drop`): she webs the air above and bundles of silk fall onto 4
  marked spots in turn (Physical 10, radius 3.2, 24-tick windup, jittered drop order) — an
  arena-height attack; keep moving after the first mark.
- **Web Lattice** (`Spokes`, below half only): 7 silk strands radiate 9 blocks out; the
  wedges between them are safe ground. Physical 10, 26-tick windup.
- **Web Snare** (`Patch`): 2 cobweb patches burst for 5 Soul (unblockable) and linger
  slowing anyone inside. 4.5-block radius.
- **Pounce** (`Leap`): 14 Physical onto a 5-block marked circle, 26-tick windup.
- **Brood Sac** (`Swarm`, below half only): 4 glowing brood-sac displays (`fermented_spider_eye`)
  scurry at the fighters and burst for 8 Soul with poison. 3-block radius.
- Pools: above half = Pounce, Web Snare, Silk Drop; below half adds Web Lattice and Brood
  Sac; cadence 0.9x above / 1.3x below. Armor 4, toughness 1, knockback 0.2, health 30x.
- New per-ability sound cues built from spider/silk/tripwire layers (distinct per move) and
  a silk-white / venom-green / soul-teal palette per ability. Rite, marker, advancement,
  altar and phase count unchanged.

**Weakness / prep within the neutral brain.** Sword, fire, mobility: read the spoke wedges,
step out of patches and off pounce/drop marks, and kill or outrun the sacs. The
"cut the web to drop her" counter is not implementable until the shared-change request
above is done.

## Verification done / still needed

- `cargo horizon-mod check` clean for the three folders (zero warnings from them). The build
  now reports dead-code warnings in `src/common/summoned/moves.rs` (`Rain`, `RainDefaults`,
  `rain_config`, `RainSettings`, `Shot` etc.) because stray and pillager no longer use the
  shared summoned `Line/Steps/Zone/Burst/Rain` moves; left untouched (shared file).
- `cargo test --lib`: 78 passed, including `every_default_config_parses_cleanly` (the new
  `[chill]`, `[glacial_shot]`, `[icicle_fall]`, `[rime]`, `[snap]`, `[guard]`, `[volley]`,
  `[raiders_mark]`, `[barrage]`, `[firebomb]`, `[smoke_step]`, `[horn_call]`,
  `[reinforcements]` sections and spider's profile parse without warnings).
- **Needs in-game playtesting (not run here):** freeze timing and Slowness amplifier feel
  (1.4 s at level 4 charge) and whether milk detection is reliable in real play; heat scan
  radius (2 blocks, 27 samples every 16 ticks) cost and feel; cover length/threshold for
  Frost Shot vs Ice Lance (1.5-block rise) on real terrain; stray second-wind cadence;
  horn-bearer HP/kill-race feel solo and with 2+ players; add cap 4 with horn at 16 s;
  powder-keg fire pulse damage in practice; javelin hold timing (10–18 ticks) readability;
  smoke-step destinations inside builds; spider drop/patch/spoke radius against the 3.44x
  hitbox; spawn space for the largest sizes and whether big bosses get stuck on geometry.

---

# S3 tranche 2 (after main 0fc0697: neutral kit hook merged)

All four were rebuilt as full kit fights in their own folders. Neutral-brain bosses
(`spider`, `cave_spider`, `wolf`) use `common::neutral::Profile` with `kit: Some(&KIT)`;
their `abilities` entries stay as picker metadata (weight, `early` pool gate, and the
neutral tests' shape/cue checks) while every move is in the folder's kit. `silverfish`
stays on `common::variant` with its own `Brain`.

## Spider — The Silk Widow (superseded, commit `becbf3c`)

**Web Bridges** (`web.rs`): three cobweb anchor pillars stand around her spawn in a triangle
(straightened onto ground, 7.5 blocks out); strands of silk run between their tops. Each
anchor carries a `minecraft:interaction` hitbox (`1.9 x 2.6`) watched by `common::strikes`;
a cut anchor snaps, and re-spins 5.5 s later. The per-fight web state is keyed by the
boss's entity id and taken out of its lock around every host call.

- **Web Line** (signature, `[web_line]`): she shoots silk to the two standing anchors whose
  bridge is nearest her mark and climbs onto it (telegraphed climb, then she sits at the
  strand midpoint 4.6+ blocks up). While perched, both supporting anchors glow green and
  ringed; **cut either support and she falls to the ground and is stunned for 3 s** (the
  punish window). If the bridge holds, a circle tracks the mark, locks, and she drops from
  the bridge onto it (Physical 15). Only started with 2+ standing anchors.
- **Web Snare** (`[web_snare]`): a patch bursts (Soul 6), then the web tightens over ~0.9 s
  (ring shrinks, locks green); anyone still inside is rooted (Slowness VI ~1.3 s, no
  damage). Two patches below half health.
- **Pounce** (`[pounce]`): leap onto a locked circle (Physical 14), second shorter hop
  below half health.
- **Brood Sac** (`[brood_sac]`, below half): 2 spider-eye sacs arc onto marks, pulse, then
  hatch: 8-round-tick? — 8 ticks' burst and 2 cave-spiderling helpers each (shared
  `sustain` adds, capped at 6 total, 15 s), while the sac's drop circle can be left.
- **Web Burst** (`[web_burst]`, below half): close ring (7.5) of silk lashing out
  (Physical 9, strong shove).
- Presence: three orbiting fermented-spider-eye brood-lights, silk drift, intro show
  (shockwave/column/rain/blast), one-shot 50 % web flash (no damage), death burst with
  cobweb debris. Every anchor prop, hitbox, strike watcher, sac prop, strike watcher and
  add is cleaned on attack end, death, unload and stop.

Assumptions: a cut support during the climb immediately drops her when she reaches the
perch; anchors placed on the surface directly below if the spot is open air (ground
searched 4 blocks up / 9 down around the spawn height); a `minecraft:interaction` hitbox is
struck by melee inside its box (same pattern as the Wither's rift anchors).

## Cave Spider — The Deep Stalker (`bosses/cave_spider/`, commit `ce88f30`)

**Venom Brood** (`venom.rs`): Venom Bite, Venom Spray, Ceiling Drop, Egg Sac hatches and the
Toxic Veil all add venom charges (max 4) to players. The meter is a green dust halo plus a
**Weakness** icon in the HUD (amp I–III by charge), which makes it readable and lets
**milk** cleanse it: the meter notices the Weakness icon gone before it would expire and
clears the charges (also removes the effect). Charges fade one per 4.5 s. At 3 charges a
green ring tightens around the player with a hiss (warning); at 4 the venom bursts: a
small Soul hit (4) and the meter is spent. No damage over time.

- **Venom Bite** (`[venom_bite]`, Physical, blockable facing her): quick fang arc
  (radius 4.6, 105°), bites venom on a landed hit; two bites (three below half) as 3-tick
  `stage::Slash` sweeps.
- **Venom Spray** (`[venom_spray]`, Soul): aimed cone (8 blocks, 48°), bites venom; a
  second quicker spray below half.
- **Ceiling Drop** (`[ceiling_drop]`, Physical, overhead shield blocks): silk thread,
  hangs 7 blocks up (or under a low ceiling) for the last 9 ticks and drops onto the
  locked circle, bites venom; a second drop below half.
- **Egg Sacs** (`[egg_sacs]`, below half): 3 glowing `spider_eye` sacs hang overhead
  (`sac_spot`: under a low roof within 5 blocks else 3 blocks up on a thread), each with a
  `1.4` interaction hitbox watched by `strikes`. Break a sac to pop it harmlessly; let it
  hatch and venom falls on its circle (Soul 5 + venom bite) and 2 cave-spiderling helpers
  (`sustain`, 12 s). Sacs are staggered 8 ticks apart.
- **Toxic Veil** (`[toxic_veil]`, below half, Soul): marked circle bursts 6 + venom bite,
  then a spore mist lingers 3.2 s, biting venom (no damage) into anyone inside every 1.1 s.
- Presence: two orbiting spider-eye lights, venom spore drift, intro, one-shot 50 % venom
  flash, death show; cleans the meters, Weakness effects and props on leave.

Assumptions: Weakness was chosen as the venom HUD tell (no DoT, cleanseable); the venom
burst is fixed 4 Soul; broodlings are neutral-brain `sustain` adds (12 s expiry) rather than
kept in a per-fight list (they are helpers tagged `FX_TAG`, discarded on expiry/stop).

## Wolf — The Grey Alpha (`bosses/wolf/`, commit `0d5ab09`)

**Pack Circle** (`[pack_circle]`, signature): three wolf-shadows ride a rotating ring
(radius 5.2) around the mark for ~2.2 s, the ring and each shadow drawn on the ground.
When the ring breaks, each shadow is tested: if a solid block lies between it and the prey
(`path_clear`) it is **walled off**; if the prey's view vector points toward it
(`watching`, dot > 0.25) it is **watched**; either way it fades with a whine. Every other
shadow **lunges**: a locked 1.2-half lane to the prey for 10 ticks, then Physical 9
(blockable facing the shadow's start). Keep the shadows in front of you or your back to a
wall. Below half health the ring re-forms and lunges a second time.

- **Savage Bite** (`[savage_bite]`, Physical, blockable facing her): quick 4.2-block fang
  arc swept as `stage::Slash`, two bites (three below half), 100°.
- **Alpha Howl** (`[alpha_howl]`, Physical, blockable facing her): wind-up with the outer
  7-block ring marked, then a shockwave ring rolls out over 16 ticks (`ease_out`, band 1
  block: run out past the marked ring or block facing her); calls 2 `minecraft:wolf` pack
  helpers (`sustain`, 13 s; 3 below half) and gives her Speed II for 6 s (removed on
  clean-up). Confirmed/tested: only metadata shape `Cleave` is marked blockable in the
  profile, kit enforces its own shields.
- **Pounce** (`[pounce]`, Physical, blockable facing her / the landing): a leap on an arc
  OVER the mark onto a landing circle `over` (5.0) blocks past it; the danger is the lane
  she leaps across (10) plus the landing circle (13, radius 2.9). Both telegraphed and
  drawn locked through the 10-tick flight.
- **Frenzy Run** (`[frenzy]`, below half, Physical, blockable facing her start): a
  cover-limited lane up to 18 blocks, locked, then she runs it at 1.7 blocks/tick hitting
  each player on the lane once (11) and skidding to a stop.
- Presence: three orbiting bone props, moonlight-to-ember palette, intro, one-shot 50 %
  turn, death debri/column/rain/show.

Assumptions: "camera" checks use `EntityRef::view_vector` and `position` (flat dot), wall
checks use `level.has_collisions` along the line; helper wolves from the howl are vanilla
`minecraft:wolf` helpers (they do not reliably attack players, so the howl's bite is the
ring, not the wolves).

## Silverfish — The Infested Nest (`bosses/silverfish/`, commit `c8581ef`)

**Stone Hide** (`stone_hide.rs`, signature): a 12-tick shiver ring, then the Nest merges:
it becomes invisible (ambient Invisibility, `show_icon` off) and a `block_display` cube
(1.8 x 1.7 x 1.8) of the **commonest local stone** (scanned from 13 stone-like blocks
around it; plain stone fallback) appears at its spot, with a `1.9 x 1.7` interaction
hitbox watched by `strikes`. While hidden it is rooted, gives itself away with crumbling
block particles, periodic silverfish chitter and a 14-tick tremor, and can be flushed two
ways: **break the block** (3 strikes on the hitbox, configurable `hits`) or **any damage**
taken while hidden (area damage, or a swing that lands on its invisible body — health is
compared tick over tick). Flushed → the block bursts into `Debris`, the cube is removed,
Invisibility is lifted, and the Nest is staggered (`stagger_seconds` 2.5 s) — the punish
window. If `hide_seconds` (5 s) runs out untouched it slips out on its own with only an
8-tick recovery. Block id, prop, hitbox, strike watcher and Invisibility all clean up on
flush and in `clean_up` (death, unload, stop).

- **Mandible Dash** (`[mandible_dash]`, Physical, blockable facing its start): cover-
  limited lane (9 blocks, half 0.5), locked, then a 2.4 b/t rush hitting each player on it
  once (10); a second shorter dash below half health.
- **Crumble** (`[crumble]`, Physical): marked circle (3.2) bursts for 9 with stone spikes
  and debris, then a 0.72-radius ring tightens over 18 ticks and collapses for 11; a second
  spot below half health.
- **Gnaw** (`[gnaw]`, Physical, blockable facing her): three quick ring bites around her
  (radius 3.4, 6 each, 4-tick fast lock); the answer to hugging her, only picked when the
  target is within reach.
- **Swarm** (`[swarm]`, below half, summon kept): calls 5 silverfish (`summon_adds`) with
  its own cue, shockwave/column show and 15 s cooldown; kept until dead or fight end.
- Presence: three orbiting cobblestone shards, stone grit and smoke, intro, one-shot 50 %
  crack-up `SecondWind` (vortex/closing ring/spikes/debris, no damage), death burst.

Assumptions: "merges into blocks" is a stone cube disguise at the Nest's own position (the
boss entity cannot sit inside a solid block without suffocating/push-out), and "break the
block" is the interaction hitbox's strike counter plus the damage-instantly-flushes path;
old `[burrow]`/`[crawl]`/`[stonefall]` config sections are replaced by `[stone_hide]`/
`[mandible_dash]`/`[crumble]` (old files keep working on defaults).

## Verification (tranche 2)

- `cargo horizon-mod check`: clean for all four folders (no warnings from them). Remaining
  build warnings are shared dead code (`common/neutral/profile.rs` `Shape::Collapse`,
  `common/summoned/moves.rs` `Rain*`) now that fewer bosses use the shared shapes/moves.
- `cargo test --lib`: 78 passed, including neutral profile tests (unique shapes/cues, name
  consistency, blockable metadata rules) and config-parse tests for all new sections.
- **Needs in-game playtesting:** spider anchor height/reach and whether interaction hitboxes
  are easy to hit (and that the pillar blends with real terrain); bridge cut during the
  climb; perched visibility and drop timing; `sustain` adds vs boss death cleanup; cave
  spider Venom Weakness icon/amplifier readability and milk cleanup timing at 1-4 charges;
  egg sac hitboxes reachable on flat ground (3 blocks up) and in low roofs; wolf `watching`
  cone sensitivity (0.25 dot) against real mouse look and whether "back to a wall" works
  with thin/short walls; shockwave ring damage timing; silverfish disguise block choice
  (e.g. infested blocks, deepslate), cube hiding the 5x silverfish, hit counts, stagger
  length, and that players can actually strike the invisible body when swinging at the
  block; all sizes in shared `sizes.toml` (spider 3.44, cave_spider 4.5, wolf 3.06,
  silverfish 5.0) against hitboxes and reach.

---

# S3 tranche 3

## Slime — The Devouring Slime (variant brain, commit `9e692d5`)

**Devour** (`devour.rs`): its attacks pop slime-ball **morsels** (real helper `item` entities,
`PickupDelay 0`, tracked with a spoil timer). A player who walks over one picks it up — denied.
Any morsel the Slime comes within `devour.eat_radius` (1.8) of is eaten: +1 stack (max 5),
with a gulp effect. Each stack adds a temporary `minecraft:scale` modifier
(`just_another_bosses:slime_growth`, +7 % a stack, additive with the phase size, removed in
`clean`) and `devour.damage_per_stack` (+6 %) to its blows; `widen()` adds 0.3 blocks of
radius a stack.
- **Body Slam** (`[body_slam]`, Physical, blockable): locked-circle leap and slam (14); pops
  morsels around the crater (1, +1 below half, +1 at 3+ stacks).
- **Absorb Pull** (`[absorb_pull]`, no damage): a marked ring; for 0.7 s pulls players and
  morsels in it toward the Slime (those eaten feed Devour).
- **Mire** (`[mire]`, Soul burst 5): lingering 5 s slow field (Slowness II, no damage) with a
  morsel hidden in it; two patches below half.
- **Slime Wave** (`[slime_wave]`, Physical, blockable): ring burst around the Slime.
- **Split** (below half, `[split]`): calls 3 size-1 helper slimes into a shared add list
  (15 s cooldown, only when none alive).
Presence: slime drips, growth ring, intro, one-shot 50 % second wind, death; cleans adds,
morsels, growth modifier and resets max health.

## Magma Cube — The Molten Cube (mob brain, commit `f8fdbf1`)

**Crust & Core** (`state.rs` + `presence.rs`): while **hot**, Resistance V (amp 4, 100 %
reduction) is kept on it; hits do nothing. A **Bounce** landing or standing in water (water
bucket quench, steam puff) calls `cool`: the shell is **crusted** for `crust.crust_seconds`
(2.8 s), its Resistance removed (fully vulnerable), shown grey with basalt/ash crumbs and a
closing ring; when the ring closes it re-heats with a flare and Resistance returns.
- **Bounce** (`[bounce]`, Physical, blockable): locked-circle jump and slam (12); landing is
  what cools the shell.
- **Molten Core** (`[molten_core]`, Soul): annulus around its body (inner 2.3, outer 6.5)
  bursts; inside the inner ring and outside the outer ring are safe.
- **Eruption** (`[eruption]`, Soul): 4 staggered geysers in a line from the Cube toward the
  mark (5 below half), each with spikes and a flame column.
- **Lava Pool** (`[lava_pool]`, Soul): burst 5, then 4.5 s molten pool pulsing 3 Soul every
  0.8 s to those inside.
- **Split** (`[split]`, below half): small magma cubes (Size 1 helpers via the state list,
  12 s lifetime, 15 s cooldown).
Profile: kit Some(&KIT), `abilities: &[]`, `half_pool: &[0, 1, 2, 3]` (Split only below half),
size fallback 3.0.

## Creeper — The Fuse Creeper (mob brain, commit `0b3f1c3`)

**The Fuse** (`fuse.rs` + `kit.rs`): a fuse runs all fight; drawn as a closing ring and a
creeper hiss that speeds and rises as it burns down. **Knockback resets it**: horizontal
velocity above `fuse.knockback_speed` (0.32) snaps it back to full with a puff and quench
sound. **Blasts charge it**: its own explosions take `fuse.charge_seconds` (1.5 s) off the
countdown (with a 0.5 s floor so the last moment still shows). When it runs out it detonates
once: Physical 12 in radius 8, blockable facing the Creeper, with full blast show, then
re-lights. Per-owner state removed in clean-up.
- **Fuse** (index 0, `[fuse]`, replaces Minefield): quick self-detonation around its body
  (ring 6.0, Physical 13), its blast also charges the fuse.
- **Chain Blast** (index 1, `[chain_blast]`, was Fuse Line / `[fuse_line]`): spark down a
  zigzag of powder, stretches exploding in turn; each charges the fuse.
- **Shrapnel Bloom** (index 2, kept): wedge blasts; charges the fuse.
- **The Last Fuse** (index 3, kept, second wind only): lightning rings + crater drop; charges
  the fuse.
Profile `defuse: true` kept (vanilla fuse never lights); size fallback 3.0.

## Snow Golem — The Snow Guardian (passive brain, commit `2015bea`)

**Whiteout** (`whiteout.rs`): windup ring; then a blizzard for 6 s: Blindness applied and
refreshed to everyone within `blind_radius` (20), snow drifting over the arena, the Guardian
teleports to a new open spot in the white and leaves two snowman decoys (snow block + carved
pumpkin props) throwing phantom snowballs (decoy sounds from random decoy spots); its own
volleys (2, 3 below half) are announced by its throw cue from its real position and drop
snowballs on 3 marks around the target (Physical 5, overhead shield blocks). At the end the
decoys crumble.
- **Snowball Volley** (index 1, `[snowball_volley]`, Physical 4): 6 (9 below half) marks
  scattered around the target, snowballs from above.
- **Ice Lance** (index 2, `[ice_lance]`, Physical 8): cover-limited lane of ice spikes; two
  parallel lanes below half health.
- **Powder Roll** (index 3, `[powder_roll]`, Physical 8 + crash 8): cover-limited lane it
  rolls down, then a burst at the far end.
- **Snowbound Sentinels** (index 4, `[snowbound_sentinels]`, Physical 5): 3 (4 below half)
  snow-and-pumpkin sentinel props swell on marked circles around the target and burst.
Profile: kit Some(&KIT), `abilities` metadata kept (5 entries, pool `half_pool: &[0,1,2]`),
size fallback 1.58, `effects: &[]` (no fire resistance — fire is the weakness), `aura: None`.

## Tranche 3 assumptions / notes / playtesting

- Slime morsels are vanilla dropped `minecraft:item` entities (slime balls), so players pick
  them up with normal item pickup; helper items are tagged `FX_TAG` and swept/cleaned with the
  fight. Devour max stacks / growth / damage / radius are all in `[devour]`.
- Magma cube immunity relies on vanilla Resistance V (amp 4) = 100 % reduction; confirm on
  the pinned game build that amp 4 nulls player hits (tests can't run the game). Crust time is
  short (2.8 s) and only its own slams/water open it; watch whether Bounce cadence gives
  enough windows in the enraged phase.
- Creeper knockback reset uses horizontal `EntityRef::velocity` > 0.32; check against sword
  hits, arrows (Punch), shield knockback and that walking/idle hops don't falsely reset it.
  Fuse detonation radius 8/12 damage may need tuning against the 7 s timer; own blasts can
  chain-trigger detonation quickly — intended, watch the floor grace.
- Snow golem: Blindness is strong vision denial (not Darkness) — verify readability of marks
  and the decoy/real cues with Blindness active; the `effects: &[]` change makes fire aspect
  and fire/lava hurt it (vanilla melting in hot biomes/rain still applies); confirm this
  matches the intended weakness and does not kill it passively in rain too fast.
- Shared dead-code warnings remain in `common/summoned/moves.rs` (Rain*) and
  `common/neutral/profile.rs` (`Shape::Collapse`) from the neutral/first-tranche redesigns.


---

# S3 final tranche

## Copper Golem — The Copper Timekeeper (passive kit, commit `b6726dd`)

**Clockwork Storm** (`storm.rs` + `presence.rs`): the fight runs on a bell's beat (`[storm]`
`beat_seconds` 2.0). Every beat the bell tolls and lightning strikes marks placed half a beat
ahead: one closing circle on each fighter's ground and one on every standing rod (Soul 5,
radius 2.2, plus a harmless lightning flash). The bell's `hasten` (Bell Toll, 3 beats; 50 %
turn, 2 beats) halves the next beats' interval.
- **Bell Toll** (`[bell_toll]`, Physical, blockable facing it): three rings roll out from the
  body one after another (radius 6.5, 8 damage), and hasten the storm by three beats.
- **Rod Grid** (`[rod_grid]`, Physical spark 5 on each): plants four copper rods (block
  display + `1.1 x 1.9` interaction hitbox watched by `strikes`) in a ring around the mark;
  each standing rod conducts its own storm mark every beat and lasts `rod_seconds` (10 s) or
  until a player breaks it (shatter FX + sound).
- **Arc Discharge** (`[arc_discharge]`, Soul): a ring around its body (radius 5.0, 7 damage)
  that discharges twice, a beat apart; each pulse has its own closing ring.
- **Magnet Pull** (`[magnet_pull]`, no damage): a marked ring (8.0) drags everything inside
  toward its body for 0.7 s, setting up the close rings.
- **Hour Hand** (`[hour_hand]`, Physical, blockable facing it; below half health): a half-disc
  clock face (radius 7.0) facing the mark; the hand sweeps across over 1.3 s cutting what it
  passes (8 damage, once each).
Presence: orbiting copper-bulb props, electric spark drift, intro show, 50 % storm surge
turn (hastens 2 beats, strikes lightning), death with copper debris; cleans props, rods,
hitboxes and strike watchers. `no_weathering: true`, 1 phase, altar/advancement/name kept;
size fallback 2.6; aura off.

## Sniffer — The Rootkeeper (passive kit, commit `29472c2`)

**Buried Things** (`burrow_dig.rs`): Burrow Dig plows a cover-limited lane (11 blocks, half-
width 1.6, Physical 7, blockable facing it) across the mark; along it two **relics** pop
free as helper `minecraft:item` torchflower seeds with a pop velocity (picked up by walking
over them: the nearest player gets Absorption II 10 s and Speed 4 s, with a chime/XP
pickup), and one **root pod** surfaces (a randomized dig spot) with its own closing ring
(1.3 s) that bursts for Soul 7 in radius 2.6 with root spikes. Pods and relics are cleaned on
burst/expiry/pick-up and in `clean_up`.
- **Root Eruption** (`[root_eruption]`, Physical, blockable facing it): 3 (4 below half)
  staggered root bursts around the mark (radius 2.4, 8 damage) with root spikes and debris.
- **Ancient Stomp** (`[ancient_stomp]`, Physical, blockable facing it): ring around its body
  (radius 5.5, +0.7 below half, 10 damage, hard shove) and an 8-tick slow turn.
- **Seed Pods** (`[seed_pods]`, Soul): 4 (6 below half) lobbed pods burst on marks around the
  mark (radius 2.6, 6 damage) with spores.
- **Primordial Wave** (`[primordial_wave]`, below half, Soul): a ring of old magic rolls from
  its feet to radius 8 over ~15 ticks (6 damage once per player); solid cover between the
  wave and a player stops it.
Presence: orbiting pitcher-pod relics, spore/mycelium drift, intro, 50 % root turn, death
burst. 1 phase, rite/advancement/name kept; size fallback 6.5; aura off.

## Ender Dragon — The Vigil (custom brain, commit `e2f0083`)

**The Vigil**: the rekindled crystals (phases 2 and 3, counts kept in `[boss]`) now guard the
dragon as well as heal it — each standing crystal applies 20 % damage resistance (Resistance
I–IV, up to 80 % for four). Break them to wound it; the guard lifts with the last crystal,
at a phase transition and in clean-up.
- **Crystal Guard** (`[crystal_guard]`, new; Soul, unblockable): offered only while at least
  one rekindled crystal stands. An end-crystal shard display hangs over each fighter's mark
  (a lone player gets a second ring beside the first), then falls as a Soul disc (radius 4.5,
  10 centre to 5 edge, push) with a light beam, lightning flash and impact FX.
- Core pool in every phase: **Wing Gale**, **Breath**, **Turning Eye** (unchanged files);
  **Skyfall** once below half in the last phase (unchanged); **The Yielding** once below half
  in the last phase (unchanged, including its damage multiplier and speech).
- Removed the five extra moves that diluted the identity (Void Cascade, Ender Storm,
  Skyhammer, Crystal Lance, Starless Barrage) and their modules, cues and config sections
  (old config files fall back to defaults; sections no longer written).
- Kept unchanged: 3 phases and their PhaseSpecs/speech, transitions, finale, vanilla
  crystals, guard hooks (`adjust_damage`/`note_damage`/`holds_death`), advancement, config
  name, boss bar logic, registration and shared hook usage.

## Final tranche assumptions / playtesting
- Copper golem: storm marks at half beat (20 ticks) and radius 2.2; check the beat rhythm is
  fair with movement, rod break hitbox reach (1.1 x 1.9 at ground), Rod Grid cap (8 rods), and
  that the 50 % surge haste doesn't stack into a wall; Hour Hand's swept-angle hit test uses
  per-tick angle slices with a small overlap.
- Sniffer: relic pickup detection (nearest player within 4 blocks when the item entity
  vanishes) and helper-item NBT (`Item:{id,count}`, `PickupDelay 0`); pod randomization; check
  root pod radius and wave cover raycast don't feel unfair; Burrow Dig lane length 11 at the
  3.71x body.
- Ender dragon: Resistance amp caps at IV (80 % with 4 crystals) — confirm on the pinned
  build and that it stacks correctly with the health scaling floor (KEEP_ALIVE) without
  blocking the phase-end guard; Crystal Guard shard display height 13, mark radius 4.5, and
  that the pool without Void Cascade/Ender Storm still gives phase 1 enough pressure
  (Wing Gale / Breath / Turning Eye) and phase 2/3 more via crystals.
- polar_bear: reassigned to S1; S3's brief version (commit `1110a03` on local branch
  `backup/s3-polar-bear`) is not part of this branch.
