# S2 boss redesign — resume state

> **Resume state (updated 2026-12-21): ALL S2 WORK COMPLETE (nothing pending).** Branch
> `redesign/s2` in `D:\Code\jab-s2` (merged main @ `ec901dd`, merge `7909d3a`).
> **Done + committed:**
> - Tranche 1: vindicator `5a19628`, husk `5af30a0`, zombie `03ebe9f`
> - Tranche 2: zombie_villager `2b6d0d4`, skeleton `6fe58e6`, wither_skeleton `39a98db`, hoglin `dece47c`
> - Tranche 3: piglin `b8c3ed8`, piglin_brute `1575ef9`, zombified_piglin `b97f293`, zoglin `0fcde0b`
> - Final tranche: ravager `bb6e650`, iron_golem `476b9fd` (+ docs `b4c79bb`), creaking `8c82aa9`
>   (+ graph `265609f`, `25103a0`)
> - Tranche 5 assist (S1's caster/ranged bosses): blaze Cinder Lattice destructible rods
>   `7d4d320`; bogged Rootsnare stand-still coils + breeze Wind Currents launch/landing marks
>   `093a710`. **Parched NOT touched** (S1's own redesign is committed; uncommitted S2 files
>   discarded per Manager).
> - This docs + graphify refresh commit.
> Nothing left to build on S2's side; see the per-boss sections below for attacks, assumptions
> and playtest notes. Not pushed.

# Boss redesign — S2 (melee / brute / undead)

Owner: S2 · worktree `D:\Code\jab-s2`, branch `redesign/s2`.
Only `src/bosses/<boss>/` and this file are edited here. Shared files (`src/common/**`, registries,
`docs/BOSSES.md`, `README.md`) are for the Manager to merge.

## Master plan (first tranche: Vindicator, Husk, Zombie)

| Boss | Fantasy | Fight identity | Tier (height, scale) | Signature mechanic (unique) | Attacks | Weakness | Prep |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Vindicator — The Last Vindicator | Last servant of a fallen house | Pure melee read-and-punish duel | Humanoid duelist (3.5, 1.79) | **The List**: brands one player; the next Verdict Cleave is a 3-cut execution on that player, ending in a held lane cut | Verdict Cleave (2-cut combo with quick/held second and optional overhead branch; 3-cut execution with the held Verdict), Named Mark, Axe Throw (wall ricochet), Executioner's Stance (second wind) | Bait the held cut; shield the Verdict (longest stagger); stay out of walls for Axe Throw | Shield, blocks, open ground |
| Husk — Dune Husk | Desert debt-collector | Attrition under a thirst clock | Humanoid duelist (3.1, 1.59) | **Drought**: a per-player moisture meter; hits and the open sky drain it, at zero you slow; water and shade refill it | Dry Cleave, Withering Grip (drags into a follow-up cleave), Dune Walk (rides an erupting sand wave along a lane), Sand Tomb (second wind, quicksand pits) | Hydrate in water or shade (the action bar shows moisture); don't trade; milk clears the slow of zero | Water bucket, milk, shade/water |
| Zombie — The Hollow Lord | First lord who stole from the Rift | Court duel with mirror copies | Large knight (4.5, 2.31) | **Court of Echoes**: calls spectral courtiers that mimic his next blows a beat later (crimson = the Lord's true tell, pale teal = echoes); strike him while he calls them to shatter the court | Court Charge (lane charge + crash), Hollow Scepter (double ring slam), Soul Pull (cover breaks the pull, then burst), Audience (court call), Sovereign's Fall (half-health transition) | Interrupt the Audience; read the crimson tell, not the teal echoes; break line of sight for Soul Pull | AoE, shield, cover |

Duplicate check against `docs/REDESIGN.md`: no boss in this tranche shares a signature with another (List vs.
Drought vs. Court of Echoes), and none reuses the removed templates (no orbit band, no closing cage, no
generic adds). Attack shapes differ: Vindicator = arcs/lanes + wall-ricochet, Husk = moisture clock + lane
wave + pit zones, Zombie = mirrored-damage echoes + pull/burst + rings.

---

## Vindicator — The Last Vindicator (pilot, done)

**Identity.** A duelist in household iron, 3.5 blocks tall, still working through a dead house's list of
names. No adds, no projectile barrage: every hit is his axe, read and answered. His palette is dried blood
crimson (`#8E1B1B`) while a danger can still follow, pale gold (`#FFE7C2`) once it locks, and a glowing
crimson phantom axe (`#B01818`) for the held cuts. His audio signature is the house bell and iron: the
booking bell (`block.bell.resonate`), steel (`item.armor.equip_iron`, `entity.vindicator.*`), anvil weight
(`block.anvil.*`, `item.mace.smash_ground_heavy`) and the low horn (`item.goat_horn.sound.0`) for the turn.

**The List (signature).** `Named Mark` (22–30 ticks wind-up) brands one player: a glowing name-tag hangs
over their head, a crimson ring follows their feet, the named player gets an action bar line, and a
`tellraw` line. The next `Verdict Cleave` becomes the **execution** on that player:
1. tracking arc (crimson → pale gold, 8-tick lock),
2. second arc, quick or held (varied timing),
3. **the Verdict**: a 9-block lane (3.5× bulk) wound up 22–30 ticks (35% held 10–20 ticks longer), the
   phantom axe overhead growing at lock. It hits once, physical 17, blockable.
- **Hit**: the name is crossed off and he recovers normally (~1.6 s opening).
- **Dodged**: the axe plants in the ground — 52 ticks (2.6 s) extra stumble, plus the opening.
- **Blocked (facing shield)**: the axe rebounds — 70 ticks (3.5 s) stagger, plus the opening.
- In multiplayer only the named player is hunted by the sequence; everyone else is safe unless standing in
  the drawn zone (the zone drawn is exactly the zone that hurts). A name lapses after 14 s.

**Attacks and config sections** (`config/just_another_bosses/vindicator.toml`):
- `[cleave]` `damage = 12`, `overhead_damage = 14`, `verdict_damage = 17`. Regular combo: arc (4.3-block
  reach, 120°), second arc quick (8–12) or held (16–22) 30% of the time, optional overhead branch (30%) on
  a 5.4-block lane. All physical, blockable.
- `[named_mark]` `list_seconds = 14`.
- `[axe_throw]` `damage = 13`, `bounces = 2`. The whole ricochet path off solid walls is traced and drawn
  before the throw, then the axe flies exactly along it (9 blocks × bulk max leg, 0.9 blocks/tick),
  hitting anyone in its 0.55×bulk half-width as it passes, then returns to his hand. Walls and corners are
  the arena piece.
- `[stance]` `guard_ticks = 44`, `counter_damage = 15`, `rebuke_damage = 13` (second wind only, below 50%).
  Guard ring at his feet. Hitting him during the guard triggers a 10-tick full-turn disc cut (radius
  4.5 blocks). Not hitting him lets the guard run out into a held 12-tick lane cut and a 38-tick stumble.
- Second wind (≤50% health): stance unlocks, cadence speeds up (1.35×), the crimson turn swell plays.

**Weakness / counterplay.** Read the tint and the bell: crimson is still tracking, pale gold cannot move.
Roll or sidestep the Verdict; if you have a shield, block it facing the boss for the longest stagger.
Fight in the open for Axe Throw — corners and walls bounce the axe back across you. Don't swing into
Executioner's Stance; step back and punish the rebuke's stumble.

**Preparation.** Shield (turns the Verdict and axes; best punish window), blocks/cover to break line of
sight on Axe Throw, open ground away from corners.

**Clean-up.** Every prop (phantom axe, name-tag brand) is spawned through `Prop::spawn` (tracked helper)
and removed on attack end/`clean_up` and `Brain::clean`; the List state is in-memory on the brain.

**Assumptions.** Ability count is 4 (the table's working set); the old guard summons, falling axes and
quake were folded into the combo, the execution and the stance to remove generic adds and duplicate shapes
(per the duplicate audit). Walk/knockback of the boss itself stays vanilla-paused during attacks (shared
`Variant` brain).

**Needs in-game playtesting.** Reach numbers at scale 1.79 (arc 4.3, lane 9.0, stance disc 4.5) vs. player
reach; stagger lengths (52 / 70 / 38 ticks) vs. DPS; `AxeThrow` bounce readability in low ceilings and
corners; whether the mark → execution gap (1.6 s recovery) feels fair; audio mix of bell vs. ambient.

---

## Husk — Dune Husk (done)

**Identity.** A sand-worn soldier in sun-bleached leather, 3.1 blocks tall, carrying a sword he
never dropped. Attrition under a thirst clock: every hit he lands dries you out, and the open
sky does the rest; you cannot trade blows forever — you have to break off into water or shade,
which costs tempo and gives him the arena. His palette is sun-baked ochre (`#C98A2B`) while a
danger follows, bleached white-sand (`#FFF3C4`) once locked, and sand particles for everything
he throws. His audio signature is dry and dusty: `entity.husk.*` pitched low, sand breaking
(`block.sand.break`), the breeze's inhale (a hand of dry air), and the low earthy
`item.goat_horn.sound.3/4/5/6` for arrivals and turns.

**Drought (signature).** Implemented in `husk/thirst.rs` (static map keyed by boss entity, in
memory only).
- Every player in the fight (`drought.reach`, default 30) has a moisture clock, `max = 100`.
- Open air under open sky evaporates `1.6`/s; each hit drains a configured amount (Dry Cleave
  22, overhead 16, Withering Grip 30, follow-up 22, Dune Walk 18, Sand Tomb 15 on eruption +
  10/s in quicksand).
- At zero: **parched** — Slowness II (`zero_slowness_amplifier = 1`) refreshed every 10 ticks;
  the action bar shows `Parched [----------]`; sand dust constantly wicks off the player.
- **Water or shade** (standing in water, or the sky cannot see the head — roof, cave, canopy)
  refills at `12`/s. That is the discoverable counter and the arena piece.
- Every player in the fight sees a live action bar meter (`Moisture [#######---]`, gold → yellow
  → red → parched). Milk clears the slow (not the clock): prep.

**Attacks and config** (`config/just_another_bosses/husk.toml`, kit sections plus `[drought]`):
- `[dry_cleave]` `damage = 10`, `overhead_damage = 12`, `drain = 22`, `overhead_drain = 16`
  (index 0, all fight). Tracking arc (120°, reach 2.4×bulk ≈ 3.8 blocks); second arc quick or
  held (30%); optional overhead lane (28%, 40% in second wind). Physical, blockable.
- `[withering_grip]` `damage = 8`, `drain = 30`, `follow_damage = 11`, `follow_drain = 22`,
  `drag = 1.2` (index 1, all fight). A lane hand (3.8×bulk long) that drains and drags whoever it
  catches toward him; **if it catches anyone** he follows at once with a quick arc on the grabbed
  victim. Miss the grip and the attack simply ends. Three sand-block "fingers" reach along the
  lane as the visual tell.
- `[dune_walk]` `damage = 10`, `drain = 18`, `tiles = 6`, `spread_ticks = 3`, `length = 4.6`,
  `tile_radius = 1.15` (index 2, all fight; +1 tile in second wind). Lays 6 tile circles along
  the ground from him past the target (following terrain height via `ground_below`), then rides
  the crest along them (teleporting tile to tile) while each tile erupts in turn: disc cut,
  sand spikes, column. Physical, blockable. Uses terrain/height.
- `[sand_tomb]` `damage = 9`, `erupt_drain = 15`, `drain_per_second = 10`, `pits = 3`,
  `radius = 1.35`, `quicksand_ticks = 50` (index 3, **second wind only**, below 50%). Three pit
  circles fanned around the target; they erupt staggered by 4 ticks (physical disc + sand spikes),
  then stay as quicksand for 2.5 s: no damage, but Slowness II and moisture drain while standing
  in a pit. Physical on eruption.
- Second wind (≤50%): Presence screams and bursts inward sand (60 ticks), the sandstone shards
  turn red sandstone, Sand Tomb unlocks, cadence ×1.25.

**Weakness / counterplay.** Don't trade: every trade costs moisture, and zero moisture is
Slowness II right when you need to dodge. Hydrate in water or shade; pre-place water with a
bucket. Stay off the Dune Walk lane tiles; dodge the Grip's lane (if it lands, shield the
follow-up cleave). In Sand Tomb, step out of the pits before they erupt and stay out while they
swirl.

**Preparation.** Water bucket (makes your own shade/water anywhere), milk (clears the zero-slow
so you can reach water), a shield (blocks all three physical hits), shade/roofs in the arena.

**Clean-up.** Sand-block props (`WitheringGrip` fingers, `Shroud` sandstone shards) are
`Prop`s through `fx::summon_helper`, removed on attack end / `clean_up` / `Presence::clean_up`.
The Drought map is in-memory only; `Presence::clean_up` drops the boss's entry and removes the
Slowness it applied from every player that still carries its exact amplifier. Stage effects
(spikes, columns, debris) are the shared capped stage; they clean themselves.

**Assumptions.** Kept the 4 table attacks (old shared patterns — dash line, cage, pool, pillars,
orbit — replaced); the second wind unlocks Sand Tomb (like Blaze's Sunfall) and the Presence
turn cinematic. "Shade" = `level.can_see_sky` false at head height, so caves and the Nether
refill moisture and an open-sky arena is the hardest version of the fight. Moisture values in
config; action bar text is ASCII only for a vanilla client font.

**Needs in-game playtesting.** Evaporation (`1.6`/s → ~62 s in full sun), recover (`12`/s) and
drain numbers as a whole vs. common armor and party size; whether the parched slow (II) is too
harsh/sticky; `is_in_water` vs. standing on a shoreline; Dune Walk teleport smoothness & tile
reach at scale 1.59; whether the Grip's drag feels fair (push strength 1.2 + lift 0.22); stage
particle budget with Sand Tomb + Dune Walk at once.

---

## Zoglin — The Fearless Zoglin (done) — tranche 3

**Identity.** The thing that never stops: mini-boss with both phases kept (25% / 75%, 2 s
silence, generic Variant `Prelude` transition), 4.5 blocks tall (shared scale 3.21), fire
resistant. A bait-into-walls fight: its charges do not stop for people, only walls stop them and
a wall stops it dazed. Palette: burnt orange (`#C2410C`) aiming, pale ember (`#FFE2C4`) locked;
smoke, crits, small flames. Audio: `entity.zoglin.ambient/angry/hurt/attack/step/death`,
`entity.hoglin.*`, `item.goat_horn.sound.6`, `item.mace.smash_ground*`,
`block.netherrack.break`, `block.stone.break`, `item.trident.riptide_3`.

**Signature — Wall Runner** (`charge.rs`, `bounce.rs`, `brain.rs`):
- **Fearless Charge**: the lane is drawn from it toward the target and **ends at the first solid
  wall** (`hit::trace_len` with its body half-width 1.1×bulk and full body height), tracking
  until locked. It then runs the **whole** lane, speeding up slightly, **does not stop for
  players in it** (each is run down once: 13 physical, push 1.2, lift 0.4, blockable) and keeps
  going. If the lane ended at a wall the impact stops it and it is **dazed** for `daze_ticks =
  60` (smoke/stars, fully open — the weakness); a lane that reaches its full `length` with no
  wall just skids 12 ticks.
- **Wall Bounce** (second wind only): the bent path is traced up front — leg 1 from it toward
  the target ending at the first solid wall, the wall face detected per axis, the direction
  reflected, leg 2 traced out from the bounce point. The whole path (both lanes + the carom
  ring) is drawn before it moves; it runs both legs (12 physical, push 1.0, once per victim),
  caroms with an impact burst, and ends stumbling for `stumble_ticks = 26` (the opening).
- In phase 1 it is still the beast (55% vanilla teeth, otherwise Fearless Charge).

**Moves / config** (`config/just_another_bosses/zoglin.toml`, Variant brain, 4 moves; old
charge/leap/stampede/frenzy/bellow shared patterns removed):
- `[fearless_charge]` `damage = 13`, `push = 1.2`, `lift = 0.4`, `wind_up_ticks = 20` (+ jitter 6,
  20% hold), `speed = 1.5`×bulk (12% faster enraged), `length = 7.0`×bulk, `half_width = 1.1`×bulk,
  `daze_ticks = 60` (index 0).
- `[wall_bounce]` `damage = 12`, `push = 1.0`, `lift = 0.35`, `wind_up_ticks = 22` (+ jitter 6,
  20% hold), `speed = 1.4`×bulk, `length = 6.0`×bulk (per leg), `half_width = 1.0`×bulk,
  `stumble_ticks = 26` (index 1, phase 2 second wind only).
- `[tusks]` `damage = 10`, `push = 0.8`, `lift = 0.3`, `radius = 1.6`×bulk, `wind_up_ticks = 10`
  (+ jitter 4, 20% hold) (index 2): fast close gore arc (114°), 30% (45% enraged) second swipe,
  6-tick leave. Physical, blockable.
- `[trample]` `damage = 10`, `edge_share = 0.5`, `push = 0.8`, `lift = 0.3`, `radius = 1.7`×bulk,
  `pulses = 3` (+1 enraged), `wind_up_ticks = 14` (+ jitter 4, 20% hold), `gap_ticks = 9` (+0–2),
  `step = 1.2`×bulk (index 3): each slam its own locked disc (physical, full centre → edge share
  at rim); between slams it steps toward the target (terrain-height aware). 12-tick settle.
- Second wind (≤50% in phase 2): cadence ×1.6 (rate 1.1 → 1.6 at half health), Wall Bounce
  unlocks, Trample +1 pulse, Fearless Charge 12% faster, with the brain's own ember swell at
  the threshold.

**Weakness / counterplay.** Bait the charge into a wall (stand with a wall behind you, sidestep
at the last moment): the wall dazes it for 3 s plus the 1.4 s recovery — the opening. Wall
Bounce shows the whole bent path before it runs: step off both legs. Tusks and Trample are
physical: shields hold them; roll out of Trample's discs or circle between slams so it cannot
walk you down in a straight line.

**Preparation.** Blocks/walls (bait the daze), shields (block every move), mobility to sidestep
at the last moment.

**Assumptions.** Kept the Variant mini-boss brain, two phases, rite/advancement and the generic
`Prelude` (sizes 3.21 both via the shared size fallback). Fearless Charge does not break blocks
(the wall is its counter; `hit::trace_len` treats any collision box as a wall). Phase 1 pacing
kept similar to the old zoglin (mostly vanilla teeth, one charge); phase 2 rate curve kept from
the old `Frenzied` (1.1 above half, 1.6 below).

**Needs in-game playtesting.** Charge speed 1.5×3.21 ≈ 4.8 blocks/tick — is that too fast to
sidestep at 20–26 tick wind-up (consider lowering `speed`); wall daze 60 ticks + recovery; lane
trace with half-width 3.5 blocks in cluttered terrain; Wall Bounce reflection detection at
corners/partial walls and its 26-tick stumble; Trample stepping 1.2×3.21 ≈ 3.9 blocks per pulse
and 3 (+1) discs; Tusks radius 5.1 blocks; phase 1 pacing.

---

## Zombified Piglin — The Wrathful Dead (done) — tranche 3

**Identity.** Rage that stayed after the man: killed here long ago, kept walking by the Rift,
4.0 blocks tall (shared scale 2.05). A don't-spam burst test: every blow a player lands feeds
its anger until it erupts. Palette: wrath red (`#B71C1C`) aiming, pale wrath-white (`#FFD6C9`)
locked; small flames, crit sparks, soul smoke. Audio: `entity.zombified_piglin.*`,
`entity.zombie.*`, `entity.warden.heartbeat/roar`, `item.goat_horn.sound.2/0`,
`block.bell.resonate`, `block.soul_sand.*`, `entity.generic.explode`,
`item.mace.smash_ground*`, `entity.ravager.*`.

**Signature — Wrath Meter** (`wrath.rs`, `kit.rs`; passive brain + `kit: Some(&KIT)`):
- Every hit a player lands (health drop noticed in the presence tick) adds `rage_per_hit = 1`
  to the meter, capped at `max_rage = 10`. Shown as a **ring of 12 ember segments around him**
  (lit = rage; pale when full) and as an action bar meter for every player in reach:
  `Wrath [####------]` (gold → red → dark red at full, every 10 ticks).
- When the meter is full (or ≥ 75% in his second wind / enraged), his **next move is forced to
  Wrath Unbound** (`Kit::start` checks before the chosen index, resets the meter to zero, and
  starts the eruption). Between 50–99% he glows with extra embers: the tell to stop hitting.
- Burst windows: the meter only resets on eruption — keep hitting through it and he erupts
  sooner; let it sit a few hits short and punish after the eruption's recovery instead.

**Moves / config** (`config/just_another_bosses/zombified_piglin.toml`, passive `MobBoss`,
kit count 4, `half_pool = [0,1,2]`; old shared cone/leap/debuff/blades/pull patterns removed):
- `[reaping_arc]` index 0: `damage = 12` (physical, blockable), `push = 0.6`, `lift = 0.25`,
  `radius = 2.4`×bulk, `wind_up_ticks = 18` (+ jitter 6, 25% hold), 30% (45% enraged) quick
  back-swing, 8-tick leave.
- `[frenzy_leap]` index 1: `damage = 12` (physical, blockable), `push = 0.8`, `lift = 0.3`,
  `radius = 1.6`×bulk, `wind_up_ticks = 16` (+ jitter 6, 25% hold), `jump_ticks = 10` (20%
  faster enraged), `height = 3.0`×bulk: tracked→locked landing circle, parabolic leap, landing
  disc + shockwave + debris, 12-tick settle.
- `[grave_miasma]` index 2: `damage = 3` (**soul**), `radius = 2.2`×bulk, `cloud_seconds = 2.4`,
  `pulse_ticks = 12`, `wither_ticks = 40`, `wind_up_ticks = 22` (+ jitter 6, 20% hold): tracked
  disc blooms into a lingering miasma cloud (drawn throughout), pulsing soul damage + Wither to
  whoever stands in it.
- `[wrath_unbound]` index 3 (meter-only): `damage = 14` (**soul**, unblockable),
  `push = 1.5`, `lift = 0.5`, `radius = 2.6`×bulk, `wind_up_ticks = 18` (+ jitter 4, 15% hold),
  `fervor_seconds = 6` (+2 s enraged): swell wind-up with embers and a wide locked disc, then
  the eruption (blast, shockwave, column, soul burst) and **Speed + Strength** on himself for
  the fervor time; 12-tick leave (then the normal recovery).
- Second wind (≤50%): passive `MobBoss` enrage turn (52-tick presence swell: ember vortex,
  blast, shockwave) + faster cadence; meter threshold 75%; faster leap, longer fervor.

**Weakness / counterplay.** Stop hitting before the meter fills (watch the ring/action bar):
if it is full, step out of the Wrath Unbound disc before it settles — the eruption is soul
(no shield/armor help). Burst him in the opening after the eruption (fervor is on him, not
shielded) or between attacks. Reaping Arc and Frenzy Leap are physical: shield or roll out.
Leave the Grave Miasma cloud (soul + Wither).

**Preparation.** Shield (Reaping Arc, Frenzy Leap), patience (the don't-spam discipline),
mobility for the leap and eruption discs.

**Assumptions / shared note.** Same passive-profile constraint as the Piglin: 5 inert legacy
`abilities` entries stay in the profile for the shared tests and the passive brain's
`half_pool.len() < profile.abilities.len()` enrage check (kit count is 4). Meter state is
in-memory keyed by entity id, cleared in `clean_up`; one hit = +1 regardless of damage dealt.

**Needs in-game playtesting.** Rage per hit 1, max 10 and the 75% enraged threshold; whether the
12-segment ring + action bar read clearly enough mid-fight; Wrath Unbound wind 18 ticks and
soul 14 at radius 2.6×2.05 ≈ 5.3 blocks; fervor 6 s Speed I/Strength I; Miasma pulse 3 soul
every 12 ticks with Wither; Leap 3-block arc and landing disc; Reaping Arc radius 4.9 blocks.

---

## Piglin Brute — The Gilded Warden (done) — tranche 3

**Identity.** The crowned warden of an empty golden hall, mini-boss with its two phases kept
(25% / 75%, 5 s silence, generic Variant `Prelude` transition and icon burst), 4.5 blocks tall
(shared scale 2.31). An armor-break boss: a crown of gold blocks soaks his wounds until broken
off one by one, then he reels and is open. Palette: bronze-gold (`#D9831C`) aiming, pale
gold-white (`#FFF0C8`) locked; `Pt::Glow` / `Pt::EnchantedHit`. Audio: `entity.piglin_brute.*`,
`entity.piglin.*`, `item.armor.equip_gold`, `item.shield.block`, `block.anvil.*`,
`block.amethyst_block.chime`, `block.bell.resonate`, `item.goat_horn.sound.1/7`,
`entity.hoglin.angry`, `item.trident.riptide_*`.

**Signature — Gilded Crown** (`brain.rs`, config `[gilded_crown]`):
- `crown_blocks = 5` gold-block props orbit his head at 2.35×bulk (glowing, spinning).
- Each hit he takes while the crown is whole: the hit is **soaked** (`soak_share = 0.5` of its
  damage healed straight back in the brain's tick) and **one block is knocked off** (flies as
  `Debris`, clang, gold sparks). Hits during **Crown Guard** are soaked whole (100%, no block
  lost) — clang only.
- When the last block falls: the crown is broken, he reels for `stagger_ticks = 40` (the brain's
  next pick is the `Reel` move: stood still, AI paused, open), and crown blocks no longer soak.
  Broken state only ends when `Reforge` completes (`forged` flag → full crown respawns).
- `Reforge` is only chosen while broken (weight 2.8 vs ~1.0 for the others), and Crown Guard is
  only chosen while the crown is whole. All crown props are `Prop`s removed in `Brain::clean`.

**Moves / config** (`config/just_another_bosses/piglin_brute.toml`, Variant brain, 4 moves; old
charge/goldtooth/war-cry/tribute/reinforcements shared patterns removed):
- `[axe_cyclone]` index 0: `damage = 9` (physical, blockable), `turns = 3` (+1 in the second
  wind), `radius = 2.2`×bulk, `first_windup_ticks = 12` (+ jitter 4, 20% hold), `gap_ticks = 9`
  (30% held +8–14), `settle_ticks = 14`: each turn its own telegraphed full-circle disc with a
  gold `Slash` trail.
- `[golden_rush]` index 1: `damage = 12`, `crash_damage = 12`, `crash_edge_share = 0.5`,
  `wind_up_ticks = 20` (+ jitter 6, 20% hold), `lunge_speed = 1.4`×bulk (12% faster enraged),
  `path_half_width = 1.0`×bulk, `crash_radius = 1.5`×bulk, `overshoot = 1.2`×bulk: a lane
  charge through breakable blocks (`break_path`, stopped by unbreakable ones), lane hit once +
  crash disc, 14-tick settle. Physical, blockable.
- `[crown_guard]` index 2 (only while the crown is whole): `damage = 6`, `push = 1.6`,
  `lift = 0.3`, `radius = 1.9`×bulk, `band = 0.5`×bulk, `wind_up_ticks = 14` (+ jitter 4, 20%
  hold), `guard_ticks = 36` (25% shorter in the second wind): the ring **bursts** (band hit
  shoves melee away), then the golden shell holds for `guard_ticks` (hits refunded whole; the
  shell rings are drawn throughout). After the guard drops he is open.
- `[reforge]` index 3 (only while broken): `channel_ticks = 40`: kneeling forge circle, gold
  block growing over his head, anvil/hammer beats; **striking him does not interrupt it** — it
  is the opening to punish him; on completion the crown is whole again.
- Phase 1 (first 25%): still mostly vanilla brute (`Brain::rate` 0.6, 45% no signature move),
  otherwise Golden Rush / Axe Cyclone. Phase 2: full kit, second wind (≤50%) faster cadence,
  +1 Cyclone turn, faster Rush, shorter Guard, with the brain's own gold swell at the threshold.

**Weakness / counterplay.** Break the crown: each hit knocks a block off and the last one drops
him into a 40-tick reel — burst then (and hit him during Reforge, which does not stop for
hits). Do not hit into Crown Guard (all soaked, no blocks broken); step out of its burst band
and wait. Flank during Axe Cyclone or step off Golden Rush's lane and crash ring.

**Preparation.** Shield (turns Axe Cyclone, Golden Rush and the Guard's burst band), heavy
hits/fast weapons to strip the crown quickly, mobility to flank.

**Assumptions.** Kept the Variant mini-boss brain, both phases (sizes 2.31 both via the shared
size table fallback updated in `PhaseSpec`), rite/advancement and the generic phase `Prelude`
(not overridden). "Soak" is implemented in the brain by healing back the damage (the heal runs
through the normal `living_heal` hook); Crown Guard the same at 100%. Reforging is the only way
to restore a broken crown; a phase transition (false end) summons a fresh entity with a fresh
crown (full blocks again in phase 2).

**Needs in-game playtesting.** Soak 0.5 × 5 blocks = the crown soaks ~2.5 hits before breaking
(plus healed damage) — is that the right armor-break pacing at ×16 scale; whether the
heal-back is visible enough (sound/sparks) and doesn't fight the health bar; Guard 36 ticks
with full immunity feel; Reforge 40 ticks being uninterruptible; Cyclone full-circle disc at
2.2×2.31 ≈ 5.1 blocks radius; Rush speed 3.2 blocks/tick and crash radius; phase 1 pacing
(0.6 rate, 45% vanilla).

---

## Piglin — The Hoardkeeper (done) — tranche 3

**Identity.** The vault warden of a fallen bastion who no longer remembers who owed the gold
(3.2 blocks, shared scale 1.64, golden armor and axe). An economy pickup fight: every toll he
throws drops gold on the floor and both sides race for it — grab it to deny him, or watch him
reabsorb it into golden armor. Palette: rich gold (`#E0A92A`) aiming, pale gold-white
(`#FFF4C2`) locked, `Pt::Glow` / `Pt::EnchantedHit` glints and `Pt::Enchanted` sparks. Audio:
`entity.piglin.*`, `entity.piglin_brute.angry`, `item.armor.equip_gold`,
`block.amethyst_block.chime`, `entity.experience_orb.pickup`, `block.bell.resonate/use`,
`block.anvil.*`, `block.chain.place/break`, `entity.generic.explode`, `item.goat_horn.sound.7`.

**Signature — The Toll** (`toll.rs`, `kit.rs`; passive brain + `kit: Some(&KIT)`):
- Moves drop coins through a static queue keyed by the boss id (`toll::drop_coins`). The
  presence (`Hoard`) lays each out as a glowing gold-ingot display; a coin lies
  `coin_seconds = 6`, then (after `magnet_delay_ticks = 30`, 1.5 s) drifts to the Hoardkeeper at
  `magnet_speed = 0.14` blocks/tick.
- **He reabsorbs** a coin when it reaches `absorb_radius = 1.6` flat or its time runs out:
  +1 **stack of golden armor** (`armor_per_coin = 2.0` armor, transient `minecraft:armor`
  modifier; `max_stacks = 6`; each stack lasts `armor_seconds = 10`, refreshed when at cap),
  shown as gold ingots orbiting over his head and a golden ring at his feet while armored.
- **A player steps on it first** (`pickup_radius = 1.15`): the coin is gone (denied), and the
  player gets **Speed** for `player_speed_seconds = 4` + a golden pickup sparkle/sound.
- The modifier is removed in `Presence::clean_up` and on death; the coin queue is cleared there
  too. All coins/stacks/orbit props are `Prop`s through the tracked-helper path.

**Attacks / config** (`config/just_another_bosses/piglin.toml`, passive `MobBoss`, kit count 4,
`half_pool = [0,1,2]`):
- `[coin_toll]` index 0: `damage = 9` (physical, blockable), `radius = 2.0`×bulk, `coins = 5`,
  `spread = 2.2`×bulk, `wind_up_ticks = 22` (+ jitter 6, 20% hold): tracked disc at the target;
  a gold burst and a ring of coins around the spot.
- `[golden_lanes]` index 1: `damage = 10` (physical, blockable), `lanes = 3`, `spacing = 1.4`×bulk,
  `length = 5.0`×bulk, `half_width = 0.45`×bulk, `wind_up_ticks = 24` (+ jitter 6, 20% hold):
  three parallel tracking lanes toward the target; all flood with gold at once.
- `[gilded_cage]` index 2: `damage = 10` (physical, blockable), `radius = 2.3`×bulk,
  `band = 0.55`×bulk, `push = 1.4`, `lift = 0.4`, `coins = 3`, `wind_up_ticks = 26` (+ jitter 6,
  20% hold), `hold_ticks = 20`: a ring band around **himself** (anti-melee); at lock 10 gold
  block bars erupt around him (held 20 ticks) shoving anyone in the band outward and shaking 3
  coins out of the floor just outside the bars.
- `[debt_chain]` index 3 (**second wind only**): `damage = 9` (physical, blockable), `pull = 1.8`,
  `lift = 0.2`, `slowness_seconds = 3`, `wind_up_ticks = 18` (+ jitter 6, 20% hold),
  `length = 5.0`×bulk, `half_width = 0.65`×bulk: a chain prop flies down the lane; on hit,
  Slowness and a strong pull toward him (debtors brought to the till).
- Second wind (≤50%): passive `MobBoss` enrage turn (52-tick presence swell: gold vortex, chime
  storm, burst) + faster cadence; Debt Chain joins the pool.

**Weakness / counterplay.** Deny coins by stepping on them (you also get Speed for the fight);
burst only when the coin field is clear (if he is armored, strip the stacks by outlasting 10 s
of armor or baiting his coins away). Everything he throws is physical: a shield turns Coin
Toll, Golden Lanes, Gilded Cage's band and Debt Chain. Do not stand in the Gilded Cage ring
band while winding in melee — back off and the cage only buys him a moment.

**Preparation.** Speed (grab coins first), shield (blocks every attack).

**Assumptions / shared note.** Passive profile tests require `abilities.len() ∈ 4..=6` and
pools within it even when a `kit` is set; passive `config_text` returns after `kit.config()`
so the profile's `abilities` array is inert at runtime but still needed for the tests. Also the
passive brain's below-half enrage condition compares `half_pool.len() < profile.abilities.len()`
(not `ability_count()`), so keeping the 5-entry legacy `ABILITIES` list keeps the enrage turn
working with `half_pool = [0,1,2]`. Please switch that line to `self.ability_count()` on your
next shared pass; the kit count is 4. Old shared patterns (spokes/mark/tether/line/cage) are no
longer configured; the old ability config sections are simply absent from the default file.

**Needs in-game playtesting.** Coin lifetime 6 s + magnet delay 1.5 s + drift 0.14; pickup
radius 1.15 vs player walking over it; armor +2/stack × up to 6 (= +12 armor, 10 s) vs
protect/armor damage math; whether players read the ingot ring stacks; Coin Toll ring radius
(2.2×1.64 ≈ 3.6 blocks) in a vault; Golden Lanes spacing vs. player width; Gilded Cage ring
radius/band and 10 bars' visual size at 1.64 scale; Debt Chain pull 1.8 + Slowness.

---

## Hoglin — The Crimson Hoglin (done) — tranche 2

**Identity.** The herd leader that led its herd through a crack in the Rift and came back still
leading, 4.2 blocks tall (shared scale 3.0), a four-ton body of momentum and shove. A
shove-and-momentum brute: it knocks you around, turns poorly, and punishes walls with its own
skull. Palette: blood rose (`#A61E4D`) aiming, pale rose-white (`#FFE0E8`) locked, burning
orange (`#FF5A00`) in the second wind; smoke and dust. Audio: `entity.hoglin.*`,
`entity.ravager.attack/roar/death`, `item.goat_horn.sound.5`, `entity.player.attack.sweep/knockback`,
`block.crimson_stem.break`.

**Signature — Herd Momentum** (`stampede.rs`; literal in the loop):
- Stampede Run wind-up (26–34 ticks): each tick the lane's direction turns toward the target
  by at most `turn_degrees_per_tick = 3.5°` — it **cannot turn tightly**; keep circling and the
  lane lags behind you, stop and it centres. The lane stops at the first solid block in its
  path (`hit::trace_len`), and all of it is drawn (blood rose → pale rose-white, plus chevron
  marks) before the run.
- The run covers the whole lane from where it stood, **building speed** (`speed_start = 0.55`
  to `speed_end = 1.15` ×bulk blocks/tick; note the boss is paused during the attack and
  teleports along the lane, `break_path` is NOT used — walls are not broken). Incremental hits
  along the travelled part (physical 12, push 1.2, lift 0.4, blockable, once per victim).
- **Wall daze**: if the lane was cut short by a wall, reaching its end throws the Hoglin into a
  wall impact and `daze_ticks = 55` of reeling (plus the MobBoss recovery): the opening.
  A run that reaches its free far end skids for only 10 ticks. Bait the slow turn into walls,
  pillars and trees.
- Second wind (≤50%): the run is 12% faster (plus faster cadence).

**Attacks / config** (`config/just_another_bosses/hoglin.toml`, `MobBoss` + `kit: Some(&KIT)`,
`half_pool = [0, 1, 2]`, 4 abilities; the old shared line/orbit/cage/wall/summon patterns
removed):
- `[tusks_shove]` `damage = 6`, `push = 2.2`, `lift = 0.4`, `radius = 1.9`×bulk, `wind_up_ticks = 12`
  (+ jitter 6, 20% hold) (index 0): wide tusk arc (114°); shoves far for little damage; 30%
  (40% enraged) quick back-swing. Physical, blockable.
- `[stampede_run]` above, `damage = 12`, `push = 1.2`, `lift = 0.4`, `length = 7.0`×bulk
  (≈15 blocks), `half_width = 1.1`×bulk (≈2.4 blocks) (index 1).
- `[gore]` `damage = 14`, `push = 1.0`, `lift = 0.35`, `wind_up_ticks = 16` (+ jitter 6, 25%
  hold), `length = 2.4`×bulk (≈5.2), `half_width = 0.85`×bulk, stops at cover (index 2): it
  steps into the lane and drives its tusks down it; 12-tick settle. Physical, blockable.
- `[toss]` `damage = 8`, `push = 0.8`, `lift = 1.05`, `wind_up_ticks = 22` (+ jitter 6, 25%
  hold), `length = 2.0`×bulk, `half_width = 0.9`×bulk (index 3, **second wind only**): a tusk
  hook that flings victims high into the air (setup for Gore/Stampede). Physical, blockable.
- Presence (`Herd`): four orbiting crimson fungi (shroomlights and hot glow in the second wind),
  arrival, second-wind swell (56 ticks) and death cinematics; fire resistance kept from
  `PROFILE.effects`.

**Weakness / counterplay.** Circle during the Stampede wind-up to make it miss, then stand
near a wall so the run ends against it (dazed, fully open for ~2.75 s + recovery). Shove/knock
it with a shield? (shields block the blows and cut the shove). Everything it does is physical:
shields turn Tusks Shove, Gore, Toss and the Stampede; armor helps.
In the second wind, Toss lifts you — don't stand in its lane when you can't dodge the follow-up.

**Preparation.** Shield (blocks everything it does), walls/trees and pillars to bait the daze,
knockback to reposition it, blocks to break line of sight? (no — it's melee only).

**Clean-up.** Only Presence props (`Herd`), removed on death and `Presence::clean_up`; all
moves are particle/teleport only (no helpers). Fire resistance and attribute mods are handled by
`MobBoss::clean_up`.

**Assumptions.** 4 abilities (the old shared patterns removed; old `half_pool` [0,3] replaced by
[0,1,2] so Toss is the second-wind unlock). Stampede Run opens the run without breaking blocks
(the wall is the counter, so `break_path` would defeat it); the boss is paused (MobBoss) during
the run and teleported along the lane. Turn rate is per tick against the aim position's
direction. Toss's "launch" uses `Blow.lift = 1.05` via `EntityRef::push`.

**Needs in-game playtesting.** Stampede turn rate (3.5°/tick) vs. strafing players; run speed
ramp and hit coverage at ~4.2-block body; wall-daze 55 ticks + 1.5 s recovery; `trace_len` with
half 2.4 blocks in cluttered crimson forests (does it stop too early?); Tusks push 2.2 on
players in armor; Toss lift 1.05 (fall damage? — vanilla fall damage is not fun if unavoidable;
check whether the launch causes lethal fall damage and consider a fall reset if so); Presence
piece size vs. the 3× scale body.

---

## Wither Skeleton — The Cinder Knight (done) — tranche 2

**Identity.** The knight that swore to hold a fortress gate long after the fire took it, 4.2
blocks tall (shared scale 1.75), in blighted chainmail with a stone sword. A zone-denial
swordsman: he plants a line of blight across the ground in front of him and fights from behind
it; players burn if they cross, but so does he if he steps over his own oath. Palette: blight
green (`#8FBF4A`) aiming, pale blight-white (`#F4FFD9`) locked, older dark blight (`#6FAE3F`) for
the standing line, with blue soul flame (`soul_fire_flame`) and black smoke. Audio:
`entity.wither_skeleton.ambient/hurt/death/attack/step`, `block.soul_sand.break/place`,
`block.fire.ambient/extinguish`, `block.bell.resonate`, `item.goat_horn.sound.1/7`,
`item.mace.smash_ground*`, `entity.wither.shoot`, `entity.blaze.shoot`.

**Signature — Gate Oath** (`oath.rs`, brain-owned, ticked every tick):
- `Oath Line` (index 0, only when no line stands): 22–30 tick wind-up (20% held) draws the line
  it is about to plant — a `length = 7.0`×bulk (≈12 blocks) segment perpendicular to the target
  direction, `distance = 1.4`×bulk (≈2.5 blocks) in front of the Knight, `half_width = 0.55`×bulk
  — sliding with the target until locked. On the slam it hands the line to the brain; a
  phantom stone blade prop marks the spot.
- The line stands `seconds = 12`, drawn in dark blight with soul flames licking along it. Every
  `pulse_ticks = 12` it deals `pulse_damage = 4` **soul** damage (unblockable) to anyone standing
  on it (`hit::lane_hit`).
- **Stepping over his own oath burns him**: if the Knight's feet are on the line at a pulse
  (lured across it, or knocked over it), he takes `self_burn_damage = 150` raw soul damage (÷25
  scale = 6 effective HP), the line collapses with a soul-flame burst and a bell toll, and he is
  left reeling for `stagger_ticks = 40` — the brain turns that into a `Stagger` move (he stands
  still, AI paused, fully open for 2 s plus the normal 1.5 s recovery).
- The line gutters out at its end with a last puff; it vanishes on death and in `clean`.
- (No props live on the line itself; only `OathLine`'s blade prop and the brain's particles.)

**Attacks / config** (`config/just_another_bosses/wither_skeleton.toml`, Variant brain, 4 moves
+ the line; old sweep/line/ring/burst/guard patterns removed):
- `[cinder_wave]` `damage = 10` (soul), `wind_up_ticks = 22` (+ jitter 8, 25% hold),
  `length = 6.0`×bulk, `half_width = 0.9`×bulk, `travel_ticks = 16` (20% faster in second wind):
  the lane is drawn, then a front of soul fire rolls its full length; whoever the front passes
  inside the lane takes the blow once. Step off the lane.
- `[black_flame]` `damage = 9` (soul), `marks = 3` (4 in second wind), `radius = 1.7`×bulk,
  `spread = 2.0`×bulk, `wind_up_ticks = 24` (+ jitter 8, 20% hold), `stagger_ticks = 6`: a cluster
  of marked circles around the target tracks until locked and erupts one after another (dark
  blast, soul-flame column).
- `[gate_slam]` `damage = 15` (physical, blockable), `edge_share = 0.5`, `radius = 2.5`×bulk
  (≈4.4 blocks), `wind_up_ticks = 24` (+ jitter 8, 20% hold): a slam on the disc around him,
  full at the centre, throwing victims back (push 1.2, lift 0.5) — across a blight line if you
  let it — then 16 ticks leaning on the planted blade.
- Second wind (≤50%): cadence ×1.35, a soul-flame swell, Cinder Wave faster, Black Flame one
  more mark, a weight nudge toward Black Flame.
- Variant recovery 1.5 s after each move on top of move-specific settles (16-tick Gate Slam
  settle, 12-tick stagger, etc.).

**Weakness / counterplay.** Stand beyond the line: the Knight's vanilla chase walks him across
his own oath — the next pulse burns him, breaks the line and leaves him staggered and open.
Knockback shoves work too. While the line stands, do not stand on the blight (soul pulses);
soul moves (Cinder Wave, Black Flame) ignore armor and shields — dodge by leaving the drawn
lanes and circles. Gate Slam is physical: shield or roll out of the disc.

**Preparation.** Fire resistance (soul/flame damage), shield (Gate Slam), knockback weapon or
lure tactics to push him over the line, range (the old weakness: fight him across the line).

**Clean-up.** All props are `Prop`s removed in `clean_up`; the line is in-memory on the brain
and cleared in `Brain::clean` and on death.

**Assumptions.** 4 abilities kept (old sweep/burst/ring are folded into Gate Slam, Black Flame
and Cinder Wave; the old guard adds removed per duplicate audit). The line is planted
perpendicular in front of him (a "gate"), not along the aim line; the brain ends any standing
line on death. Self-burn damage is a raw number scaled by `health_scale` (documented in config).

**Needs in-game playtesting.** Line length/width/distance at scale 1.75 and whether the AI
predictably crosses it when baited; self-burn 150 raw (6 eff HP) + 40-tick stagger; pulse 4 soul
every 12 ticks vs armor-less players; Cinder Wave speed/front band; Black Flame stagger read;
Gate Slam radius/push; whether the line + slam combo is readable in melee.

---

## Skeleton — The Bonewright (done) — tranche 2

**Identity.** The hunter who never put the bow down, 4.2 blocks tall (shared scale 2.11), in old
diamond armor with its enchanted bow. A persistent-field arrow duel: misses do not vanish, they
stick and fire again; cover stops his shots; the fight is about closing in, breaking his stuck
arrows, and surviving the wheel. Palette: cold steel-grey (`#9FB4C7`) aiming, moonlit
bone-white (`#F2F7FF`) locked; stuck arrows glow a deeper blue (`#8FB2D9`). Audio:
`entity.skeleton.ambient/shoot/hurt`, `entity.arrow.shoot/hit`, `item.crossbow.loading_*`,
`block.bone_block.break`, `item.goat_horn.sound.6` for the wheel, `item.trident.throw` for the
knocker.

**Signature — Endless Quiver** (`quiver.rs`, owned by the `Skeleton` brain, ticked every tick):
- Every arrow that misses (`Stuck Arrow Volley`, `Bone Shot`, `Knockback Shot`) sticks where it
  lands: an arrow display leaning in the ground + an invisible `interaction` hitbox (tracked
  helper, `common::strikes::watch`). A shrinking ring at its base counts down `refire_seconds`.
- A player can **break a stuck arrow** by striking it (the `attack_entity` hook cancels the
  blow, the arrow puffs and is gone; a `strikes::forget` + helper discard).
- Unbroken, after its countdown it lifts, draws a lane (`refire_wind_ticks`, half-width 0.45×bulk,
  **stopped by solid cover** via `hit::trace_len`) toward the nearest player and fires itself
  for `refire_damage = 8` physical (blockable). If cover is right in front or nobody is around,
  it simply lies down again (is discarded). Up to `max_arrows = 10` lie at once.
- All helpers removed in `Quiver::clean_up` (called from `Skeleton::die` and `clean_up`).

**Attacks / config** (`config/just_another_bosses/skeleton.toml`, custom brain, 4 moved + the
quiver signature; old single `arrow_rain` removed):
- `[stuck_volley]` `damage = 7`, `marks = 5`, `spread = 1.6`, `mark_radius = 0.8`,
  `wind_up_ticks = 22` (+ jitter 8, 20% hold), `fall_height = 14`, `fall_ticks = 10` (index 0).
  Fan of 5 circles around the target tracking until lock; arrows fall from the sky; every
  circle that hit nobody sticks.
- `[bone_shot]` `damage = 14`, `wind_up_ticks = 22` (+ jitter 8, 25% hold), `length = 5.0`,
  `half_width = 0.32`, `flight_ticks = 4` (index 1). Long narrow lane from bow to target,
  stopped by cover; fast arrow; a miss sticks at the lane end. Physical, blockable.
- `[knockback_shot]` `damage = 5`, `push = 2.6`, `lift = 0.5`, `wind_up_ticks = 16` (+ jitter 6,
  25% hold), `length = 9.0`, `half_width = 0.55`, `flight_ticks = 3` (index 2). Heavy wide arrow;
  shoves whoever it catches hard (a shield turns it and cuts the shove to 35%); a miss sticks.
- `[wheel]` `damage = 9`, `second_damage = 8`, `spokes = 8` (10 in second wind),
  `radius = 3.4`, `half_width = 0.34`, `wind_up_ticks = 28` (+ jitter 8), `spin_degrees_per_tick = 2`,
  `second_beat_ticks = 14` (index 3). Spokes of lanes radiate from him and slowly spin, each cut
  short by cover; lock freezes; all loose at once (stand in the gaps). Second wind only: after
  14 ticks the wheel turns again rotated half a gap. Physical, blockable.
- Unified opening: `Recovering` for `boss.recovery_seconds = 1.6` after every move (AI paused),
  then cadence (×1.3 below half health). Vanilla bow AI stays active between moves (the
  vanilla Power V / Punch II / Flame / Infinity bow), armor wear (5–15% durability, Protection V
  / Unbreaking I), fire resistance and the old armor break lines kept. `PHASES.size` 2.11.

**Weakness / counterplay.** Close the distance and punish during recoveries; break stuck arrows
before they refire (a hit each); use cover (pillars/walls stop Bone Shot, Knockback Shot, Wheel
spokes and refiring arrows, and a shield blocks all of his shots); sidestep into the gaps of the
Wheel (remember the second turn below half). Avoid the Knockback Shot's line so you aren't thrown
into a stuck arrow's wake.

**Preparation.** Shield (turns arrows), cover (blocks lanes and stops refire), speed to close in.

**Clean-up.** Arrow/stuck props + interaction hitboxes are tracked helpers, all removed and
forgotten from `strikes` when broken, fired, or on `die`/`clean_up`; the flight/aim props are
`Prop`s removed on `clean_up`.

**Assumptions.** Kept the custom Bonewright brain (armor wear, bow, one phase, rite, advancement,
config name). The 2 unit tests that lived in the removed `arrow_rain.rs` are gone (test count
78 → 76). Refiring arrows only target the nearest player (`cx.aim_at(None, REACH)`). Wheel's
spokes ignore players standing on top of the boss (they start at his feet). Cover tracing uses
`level.has_collisions` (any collision box, including leaves/glass).

**Needs in-game playtesting.** Stuck-arrow refire timing (3.2 s) and break hitbox size
(interaction 0.6×1.2 × bulk, response 1) — is breaking easy to find/read? Arrow volley marks
(0.8×bulk ≈ 1.7 blocks radius) and spread (1.6×bulk ≈ 3.4 blocks); Bone Shot thickness at range;
Knockback Shot push 2.6; Wheel spin speed / gap width (8 spokes at 3.4×bulk ≈ 7.3 block radius)
and the second-beat timing; refire lanes vs cover in tight rooms; particle load of volley +
quiver at once.

---

## Zombie Villager — The Rotting Villager (done) — tranche 2

**Identity.** The merchant who never closed his stall, 2.8 blocks tall (shared scale 1.44),
emerald talisman still in his offhand. A risk–reward pickup fight: his emeralds lie open on the
ground for a few seconds and you have to decide — fast — which ones to step on. Palette: rot
green (`#4E9A3D`) aiming, pale sick-white (`#E6FFD0`) locked; a good trade glows living green
(`#35E06A`) with totem sparks, a bad one rotting moss-green (`#3A5F1F`) with witch smoke. Audio:
`entity.zombie_villager.*`, `entity.zombie.*`, `block.gravel.break`, `block.dirt.break`,
`entity.witch.throw`, `block.brewing_stand.brew`, the trade sounds `entity.villager.trade` /
`entity.villager.celebrate` and `block.amethyst_block.chime`.

**Signature — The Bad Trade** (`trade.rs`, `brain.rs`, `toss.rs`; board is in-memory on the
brain, props via `Prop::spawn` removed on buy/expire/`clean_up`):
- `Emerald Toss` throws `emeralds` (3; 4 in the second wind) at marked spots around the target;
  the landing spots are ringed before they land in the emerald's own colour (good share 0.5,
  0.35 in the second wind, at least one of each when there are two or more). Each trade lies
  open `trade_seconds = 4.5`, its ring shrinking as its time runs out.
- Step onto one (flat 1.15 blocks): **good** → instant health + Regeneration
  (`good_regen_seconds = 3`) and cures Poison, Wither, Slowness and Hunger, chime + cheer;
  **bad** → Poison + Slowness (`bad_hex_seconds = 5`), the rot feeds him (`bad_heal = 0.5`
  vanilla HP), low villager grunt. Stepping onto neither lets it puff out.
- Read the colour and the smoke (and the sound when it lands); refuse the bad ones.

**Attacks / config** (`config/just_another_bosses/zombie_villager.toml`, Variant brain, 4
abilities, replaced the old zone/ring/charge/steps/adds patterns):
- `[emerald_toss]` `emeralds = 3`, `emeralds_enraged = 4`, `good_share = 0.5`,
  `good_share_enraged = 0.35`, `trade_seconds = 4.5`, `spread = 1.6` (×bulk).
- `[rot_bargain]` `damage = 7` (soul, unblockable), `radius = 2.0` (×bulk ≈ 2.9 blocks),
  `hex_seconds = 4`: a tracked-then-locked disc at the target with a rotten emerald hovering
  over it; those inside at close take soul damage and Poison + Slowness. Dodge out.
- `[lurch]` `damage = 10`, `crash_damage = 9`, `crash_edge_share = 0.5`,
  `wind_up_ticks = 14` (+ jitter 8, 25% hold), `lunge_speed = 1.6` (×bulk), `path_half_width = 0.6`,
  `crash_radius = 1.3`, `overshoot = 1.0`: a short staggered dash down a lane with a crash ring,
  then a 10-tick sway settle. Physical, blockable.
- `[plague_cloud]` `damage = 4` (soul), `radius = 2.2` (×bulk), `cloud_seconds = 2.6`,
  `pulse_ticks = 15`: a locked disc that blooms into a lingering cloud, pulsing soul damage to
  whoever stands inside; it is drawn the whole time (leave it).
- Second wind (≤50%): cadence ×1.4, a turn swell with witch smoke and a villager grunt, Toss
  throws one more emerald with fewer good ones.

**Weakness / counterplay.** Take good emeralds (heal + cure his hexes) the moment they land,
never step on the dull moss-green ones (the "refuse bad trades" read); keep distance so his
Bargain disc and Lurch lane miss you; leave the plague cloud. A good emerald is a cure for the
Bargain's hex and the bad-trade hex.

**Preparation.** Milk (clears the hexes without gambling), distance/range, a shield for Lurch
(soul moves ignore it).

**Assumptions.** Trades are display emeralds picked up by proximity (no real item entities; no
leftover saved items, full cleanup). Emerald Toss has no damage of its own. The old guard adds
and grave-dirt steps were removed (duplicate audit: no generic adds). Kept Variant brain and its
rite/altar/advancement/config name; 4 abilities (the table's set).

**Needs in-game playtesting.** Good/bad share and trade lifetime feel; bad-trade heal 0.5 HP
(vs 22× scale); whether emerald colours read at night/in the Nether; Bargain damage/hex
duration; Lurch speed at 1.44 scale; cloud pulse cadence.

---

## Zombie — The Hollow Lord (done)

**Identity.** The first lord who took from the Rift: 4.5 blocks tall (shared size scale 2.31) in
old, nearly-broken diamond armor (Protection V, Unbreaking I, 5–15% durability per piece), a
diamond sword at 20%, and a full court that still answers him. A large-knight duel of courtly
echoes: every blow you read is also read by his spectral courtiers a beat later, and the fight
starts with him calling them. Palette: grave violet (`#6E3FB5`) while a danger follows, pale
soul-white (`#D8F6FF`) locked; the court's echoes are pale teal (`#3FD6C8` → `#C8FFF6`).
Audio: `entity.zombie.*` pitched low, `item.goat_horn.sound.0/1/2/7`, `block.anvil.*`,
`block.bell.resonate`, `item.trident.riptide_*`, `entity.vex.*` and `block.amethyst_block.chime`
for the court's teal echoes, `item.mace.smash_ground*` for the scepter and the Fall.

**Court of Echoes (signature).** Implemented in `zombie/court.rs` (static map keyed by the
lord's entity id, always taken out of the lock around host calls).
- `Audience` (index 3) channels 46 (+0–8) ticks: two pale-teal marks open at his flanks while a
  soul ring turns around him. **If he takes damage during the channel the audience shatters**
  (`taken_hit` flag set by the Zombie tick on any health drop; the attack aborts, no courtiers,
  a shattered-chime cue and teal burst). If it completes, `court::call` raises 2 spectral
  courtiers (3 display props each: diamond helmet, chestplate and sword in glowing teal) at his
  flanks and grants 3 mimics.
- For the next 3 of his **Court Charge** and **Hollow Scepter** blows, `court::mimic` queues one
  echo per courtier 12 ticks later: each echo draws its own pale-teal danger (its own wind-up,
  14 ticks, locking for the last 8), then lands for `echo_charge_damage` / `echo_scepter_damage`
  (8 each, physical, blockable) on its own real hitbox. The Lord's tell is violet/soul-white;
  the echoes' are teal — read which is his and which is the mimic's. When mimics run out and the
  last echo lands, the courtiers bow out (teal poof + chime).
- Weakness/prep: strike him while he calls them (interrupt Audience; it costs him the ability
  and the court), and punish after the mimics commit — the echoes happen after his blow, so
  holding your dodge through the teal beat is the skill. In multiplayer someone else is free to
  hit him during the echo wind-up.

**Attacks and config** (`config/just_another_bosses/zombie.toml`):
- `[court_charge]` `damage = 17`, `crash_damage = 15`, `crash_edge_share = 0.5`,
  `wind_up_ticks = 24` (+ jitter 10, 25% held), `lunge_speed = 1.3` (×bulk ≈ 3 blocks/tick),
  `path_half_width = 1.0`, `crash_radius = 1.6`, `overshoot = 1.5` (index 0, all fight). Rears
  back and up while the lane and far-end crash ring are drawn; tears along breaking breakable
  blocks (`break_path`), cutting everyone on the lane once (physical, blockable), then a disc
  crash with centre falloff; 14-tick dust settle. Uses terrain (breaks through walls).
- `[hollow_scepter]` `damage = 15`, `second_damage = 12`, `ring_start = 0.5`,
  `ring_end = 2.6`, `ring_band = 0.4`, `ring_ticks = 18`, `second_start = 1.3`,
  `second_end = 3.1` (index 1, all fight; all ×bulk). Phantom mace raised overhead; the slam
  rolls an expanding ring band (only the moving band hurts: hug him inside the inner edge or
  stand past the outer edge). Second wind adds a held 12-tick beat and a wider second ring.
  18-tick settle with the mace planted. Physical, blockable. Echoed by the court.
- `[soul_pull]` `burst_damage = 11`, `pull_radius = 4.2`, `burst_radius = 2.0`, `yank = 1.6`,
  `burst_wind_ticks = 12` (index 2, all fight). Wide disc locks (violet → soul-white); everyone
  inside **with line of sight** to him is yanked toward him (`push`); **cover blocks the pull**
  (`level.line_of_sight`; arena piece). 12 ticks later a smaller disc at his feet locks and
  bursts for **soul** damage (armor/shield don't help): run clear after the yank, or stand behind
  cover / outside range.
- `[audience]` `channel_ticks = 46`, `courtiers = 2`, `mimics = 3`, `echo_delay_ticks = 12`,
  `echo_wind_ticks = 14`, `echo_charge_damage = 8`, `echo_scepter_damage = 8`,
  `echo_charge_length = 3.2`, `echo_scepter_radius = 2.0` (index 3, only when no court is up).
  No damage.
- `[sovereign_fall]` `damage = 20`, `edge_share = 0.4`, `radius = 3.2`, `rise_ticks = 26`,
  `fall_ticks = 46` — the one-time half-health transition (replaces the old meteor): a dark sun
  of crying obsidian gathers over a marked ring and falls; **soul** damage, full at centre,
  `edge_share` at rim; 22-tick settle. His armor hides +12 armor/+6 toughness at ≤50% (`armor`
  module) and arrows/throwables are turned aside (existing `arrow_immune`, unchanged).
- Unified opening: after any move he enters `Recovering` for `boss.recovery_seconds` (1.4 s)
  with AI paused, then Idle for the cadence gap (faster ×1.25 below half health). Stuck/chase
  detection forces a Court Charge as before.
- Rite kept as-is (soul sand + gold 3×3 altar, 64 rotten flesh, flesh-reconstruction arrival,
  flesh-burst death); its `BODY` reconstruction points, death burst radii and sun shield were
  rescaled to the new 4.5-block body (shared sizes table scale 2.31, from 6.0).

**Weakness / counterplay.** Strike him during Audience to shatter it. Read violet (his) vs teal
(echoes); dodge the Lord's blow, then be ready for the teal echo a beat later, and punish after
the mimics commit. Break line of sight for Soul Pull (pillars/walls; the burst is soul — no
shield help). For Hollow Scepter, hug the Lord or step beyond the ring's outer edge — never
stand mid-distance. For Court Charge, step off the drawn lane and away from the crash ring.
The sword and armor also wear down as the fight goes on (existing mechanic): the longer you
drag the fight the softer his gear gets, but the harder his cadence.

**Preparation.** AoE (punishes clumped echoes / the court), shield (blocks Court Charge,
Hollow Scepter and the teal echoes; useless against Soul Pull's burst), cover (Soul Pull),
mobility (rings and lanes).

**Clean-up.** Courtier props and their statics are removed in `court::clear` called from
`Zombie::die` and `Zombie::clean_up`; attack props (phantom mace, crying-obsidian sun) are `Prop`s
removed in each attack's `clean_up`. The rite's helpers are unchanged (`forget_rites`).

**Assumptions.** Ability count: 5 (Court Charge, Hollow Scepter, Soul Pull, Audience, plus the
half-health Sovereign's Fall that replaces the old meteor transition). Removed the old generic
dash/sword-throw/stomp/meteor shapes. `taken_hit` is the Zombie tick's health-drop flag; the
Field is not persisted across a reload (so a reload after the Fall could replay it, as the old
meteor could). Echoes only mimic Charge and Scepter (his "blows"); Soul Pull and Fall are not
echoed.

**Needs in-game playtesting.** Echo readability at the new 4.5-block size and whether 2
courtiers × 3 mimics × 8 damage is the right pressure in multiplayer; Audience channel 46+8
ticks vs. player interrupt; Hollow Scepter ring speed/band (18 ticks, 0.4×bulk half-band) and
whether the "hug or stand far" read works; Soul Pull yank strength and line-of-sight edge cases
(transparent blocks, half-blocks); Court Charge lunge at 3 blocks/tick and crash radius;
Sovereign's Fall radius (7.4 blocks) and soul damage 20; the new 4.5-block body in the 3×3
altar (spawn space, suffocation); audio layering between the Lord's and the echoes' cues.

---

## Ravager — The Unyoked Ravager (done) — final tranche

**Identity.** The beast that tore its own reins and kept the raid: mini-boss, two phases kept
(25% / 75%, 6 s silence, generic Variant `Prelude`), 4.8 blocks tall (shared scale 2.18). A
terrain-destruction fight: its stomps crack the arena floor into hazard pits, so the safe floor
shrinks as the fight goes on. Palette: road dust (`#B07A3C`) aiming, pale road-bone (`#F2E3C8`)
locked; dark `blackstone` pit tiles; stone debris and smoke. Audio: `entity.ravager.*`,
`item.goat_horn.sound.1`, `block.stone.break`, `block.gravel.break`, `block.anvil.*`,
`item.mace.smash_ground*`, `entity.generic.explode`, `entity.iron_golem.step`.

**Signature — Shatterfloor** (`brain.rs`, `stomp.rs`, `leap.rs`; `[shatterfloor]`):
- Stomp/leap attacks hand `PitRequest { at, half }` to the brain, which lays each out as a flat
  dark `blackstone` block-display tile at ground level (glowing brown outline) with rubble
  burst and sound. A tile is a hazard pit for `pit_seconds = 10`; **every `pulse_ticks = 10` it
  deals `pulse_damage = 3` soul damage** (armor and shields don't help) to anyone standing on
  its square (|dx|,|dz| ≤ half). Re-stomping the same tile refreshes it instead of stacking.
  Hazard tiles are outlined in pale road tones every other tick. They crumble with a puff.
- **Rampage Stomp** (`[rampage_stomp]` damage 14 physical edge 0.5, radius 1.6×bulk, tile_half
  1.0×bulk, 26-tick wind (+ jitter 6, 20% hold), 16-tick kneel settle): marks the impact disc
  **and a cross of 5 tiles** (9 in the second wind: cross + 4 corners) around it; on the slam
  the disc hits (physical, blockable, pushed) and every marked tile shatters into a pit.
- **Leap** (`[leap]` damage 14 physical, radius 1.6×bulk, 16-tick wind (+ jitter 6, 25% hold),
  10-tick arc (20% faster enraged), height 3.5×bulk, tile_half 1.2×bulk): tracked→locked
  landing circle; on landing the disc hits and its single landing tile shatters into a pit.

**Moves / config** (`config/just_another_bosses/ravager.toml`, Variant brain, 4 moves; old
charge/earthbreak/bellow/frenzy/escort-adds patterns removed):
- `[gore]` damage 14 physical, push 1.0, lift 0.35, 16-tick wind (+ jitter 6, 25% hold),
  length 2.4×bulk, half_width 0.85×bulk, stops at cover; steps in; 12-tick settle, blockable.
- `[roar]` damage 8 physical, push 1.6, lift 0.3, ring_start 0.5 → ring_end 4.2×bulk (10% wider
  enraged), band 0.5×bulk, 16-tick roll (20-tick wind + jitter 6), blockable: expanding ring —
  hug it or stand past the rim; 10-tick leave.
- Phase 0 (first 25%): mostly vanilla beast (45% none, else Gore or Stomp). Phase 2: all four,
  avoid-repeat weights; second wind (≤50%) rate 1.3, stomp 9 tiles, roar wider, leap faster.
- Arrival, second-wind swell, death in the brain; no helpers besides the hazard-tile props
  (all removed on expiry/death/`clean`).

**Weakness / counterplay.** Keep to intact tiles: pits pulse soul damage and last 10 s, so
fights get squeezed as the floor breaks. After a Stomp it kneels for 16 ticks (+ 1.8 s
recovery): the opening — circle round behind or off the tiles and punish. Gore/Stomp/Roar are
physical: shields hold; Leap lands on its mark: step out of the circle (and off the tile it
will crack).

**Preparation.** Mobility (step off marks and tiles), shield (blocks physical blows),
strong hits for the kneel window.

**Assumptions.** Kept the Variant mini-boss brain, two phases (sizes 2.18 both), rite,
advancement, generic `Prelude`; old pillager escort adds and bellow/earthbreak/frenzy removed
(no generic adds per duplicate audit). Tiles are axis-aligned world squares (not rotated);
their hazard is soul-type and pulses from age `pulse_ticks` (not on the creation tick).

**Needs in-game playtesting.** Tile size 1.0×2.18 ≈ 2.2 half (4.4-block squares) and cross
spacing 4.4 (do tiles look like a broken floor?); pit lifetime 10 s and 3 soul/10 ticks; stomp
kneel 16 + 1.8 s; leap height 3.5×2.18 ≈ 7.6 blocks; Roar's ring timing; phase 1 pacing; the
Pit cap under long fights (pits auto-expire).

---

## Iron Golem — The Iron Warden (done) — final tranche

**Identity.** The village guardian that took Rift power without knowing what it was: mini-boss,
two phases kept (25% / 75%, 4 s silence, neutral brain's phase transition + default prelude
kept), 7.5 blocks tall (shared scale 2.78). An armor-stage tank with a flank weakness: iron
plates ride on its body and fall off at health gates, and its Shield Wall swallows frontal hits
until you get behind it. Palette: cold iron grey (`#8E99A6`) aiming, pale steel (`#EEF2F7`)
locked, iron-block plates (`#BFD0E0`). Audio: `entity.iron_golem.attack/step/damage/death`,
`block.anvil.*`, `block.metal.place`, `block.iron_trapdoor.close`, `block.chain.place`,
`block.beacon.*`, `item.shield.block`, `block.roots.*`, `block.moss.place`, `block.bell.resonate`,
`item.goat_horn.sound.1`.

**Signature — Ironhide** (`ironhide.rs`, `kit.rs` `Warden` presence):
- `plates = 4` iron-block props on its front, back and both shoulders (followed each 2 ticks,
  re-posed when it turns), each worth `armor_per_plate = 3.0` as a transient `minecraft:armor`
  modifier (+12 at full over the profile's 14 base).
- At **75%, 50%, 25%** of the current phase's health one plate flies off (debris, crits, smoke,
  anvil/metal clangs) and the modifier drops. A fresh phase entity brings a fresh set of plates.
  At the last plate: a bell toll and smoke burst — **exposed**.
- **Exposed** (`ironhide::exposed`, read by `Kit::start`): Plate Break and Fist Slam wind up 25%
  faster, Fist Slam always doubles, Shield Wall holds 20% shorter.
- **Shield Wall flank weakness** (`shield_wall.rs` + presence): while the wall holds (the
  neutral brain pauses the golem during attacks so it cannot turn), the presence reads its
  facing yaw and, on any health drop, examines players within 4×bulk: if at least one is in
  front and **none is behind**, the hit is refunded whole (shield clang + sparks); if any player
  stands behind it the hit stands. Solo: circle behind; co-op: one holds the front, one flanks.
- Modifier, statics and plate props removed in `clean_up`/death.

**Moves / config** (`config/just_another_bosses/iron_golem.toml`, neutral brain + `kit`; legacy
`ABILITIES` metadata kept (now 4: fist_slam/sweep, plate_break/verdict, shield_wall/cage,
vine_grasp/charge; `magnetic_nova` removed) for the neutral pool `tease`/`early` flags and the
neutrals.rs shape/cue tests):
- `[fist_slam]` index 0 (`Cleave`, tease+early): `damage = 13` physical blockable, `push = 0.8`,
  `lift = 0.3`, `length = 2.0`×bulk, `half_width = 1.1`×bulk, `wind_up_ticks = 14` (+ jitter 4,
  20% hold): front slam; 60% second slam (100%/faster exposed); 8-tick leave.
- `[plate_break]` index 1 (`Verdict`, Soul, tease+early): `damage = 18` **soul** unblockable,
  `push = 1.0`, `lift = 0.5`, `radius = 2.0`×bulk, `wind_up_ticks = 30` (+ jitter 8, 20% hold;
  25% faster exposed), `settle_ticks = 16`: an iron-block slab hangs over a tracked→locked
  circle at the target and crashes down.
- `[shield_wall]` index 2 (`Cage`, early): ring band burst `damage = 8` physical blockable,
  `push = 1.6`, `lift = 0.3`, `radius = 2.2`×bulk, `band = 0.6`×bulk, `wind_up_ticks = 18`
  (+ jitter 4, 20% hold), `guard_ticks = 50` (20% shorter exposed): the arms slam a ring band
  out, then the wall holds with the front arc drawn; flank rule above; 10-tick leave.
- `[vine_grasp]` index 3 (`Dash`, **below half only**): `damage = 10` physical blockable,
  `pull = 1.2`, `slowness_seconds = 3`, `length = 4.5`×bulk, `half_width = 0.6`×bulk,
  `wind_up_ticks = 20` (+ jitter 6, 20% hold): a vine lane that catches, yanks toward him and
  slows (spores, roots/moss).
- Pools: phase 0 → Fist Slam + Plate Break; phase 2 above half → + Shield Wall; below half →
  all four. Neutral cadence unchanged (0.85 / 1.2); presence plays a below-half swell (neutral
  brain doesn't call `Presence::enrage`; it is a no-op, the swell runs in `tick`).

**Weakness / counterplay.** Strip the plates (gates cut +3 armor each; all gone → exposed and
his moves speed up) or burst the gates. **Flank Shield Wall** — stand behind it, or one in
front and one behind in co-op. Plate Break is soul (leave the circle); Fist Slam, Shield Wall's
burst and Vine Grasp are physical and blockable; Vine Grasp roots you for his fists.

**Preparation.** Mobility (flank, leave Plate Break's circle, dodge Vine Grasp's lane),
poison/strong hits or a heavy weapon to strip the plates, shield for the physical moves.

**Assumptions.** Kept neutral brain, both phases (names = title "The Iron Warden"), rite
(`Trigger::Keystone(carved_pumpkin)`), advancement, `worn_below_half` armor, default phase
prelude. Legacy `ABILITIES` trimmed 5 → 4 and relabelled; neutral `config_text` writes
`kit.config()` only. Shield-front test is a position test over nearby players, not a hit
direction: with a flanker present any hit counts as flanked (intended for co-op).

**Needs in-game playtesting.** Plate +3 armor each (+12 at full, ×8 scale); gate pacing at
75/50/25% per phase; flank half-plane test reach 4×bulk ≈ 11 blocks solo vs co-op; Shield Wall
50 ticks; Plate Break 18 soul / 30-tick wind; Fist Slam shove; Vine Grasp pull/slow; plate prop
alignment on the 2.78× body; `apply_looks` every second keeps base armor while modifier holds.

---

## Creaking — Pale Creaking (done) — final tranche

**Identity.** The guardian of the pale garden whose heart the Rift cut out and replaced: mini-boss,
two phases kept (25% / 75%, 6 s silence, heart-binding display / `Knot` prelude). **The Watcher**:
it only moves when it is not looked at. Palette: bark-pale (`#D9D4CC`) aiming, heart orange
(`#FF8A2A`) locked, pale-oak props, pale leaves/ash. Audio: `entity.creaking.*`,
`block.creaking_heart.*`, `block.roots.*`, `block.wood.*`, `block.rooted_dirt.*`,
`block.cherry_wood.place`, `entity.generic.explode`, `block.anvil.place`-family.

**Signature — The Watcher** (`watcher.rs`, `kit.rs` presence, `[watcher]` config):
- `stared(cx)`: any player in the fight within `glare_cone_degrees = 50` of their look direction,
  `glare_range = 24` blocks, with clear `line_of_sight` to the boss's eyes, freezes the fight.
- **Phase 1 (heart phase):** while stared at, `Kit::start` returns `None` (it never begins a
  move) and any move already running **holds still** (`stalled`); the heart prop opens
  (scales up, heart-orange dust, `watching` flag) and hits land in full. While **unobserved**
  its bark hides the heart and it **soaks `unobserved_soak = 0.5`** of every hit (presence heals
  half the drop back in the same tick). So: hold your gaze on it to freeze and open the heart,
  then strike; look away and it moves and its hide returns.
- **Phase 2 (heartless):** after the heart shatters it can no longer be frozen: under a stare
  its moves still advance, only at **half speed** (global frame gate, every other tick), and
  the soak is gone. It is faster and carries the full kit (Trunk Slam unlocked).
- Kept: `Heartwood` presence (heart display in phase 1, pale hanging moss in phase 2, arrival,
  second-wind swell with three rings of roots, heart-break and last-death shows), `Knot`
  prelude (roots knot together before phase 2 rises), `EyesInThePale` rite, `Eyes` stage effect,
  advancement (`BossAdvancement` "Pale Creaking"), phases' names/lines, `PROFILE` (mob brain via
  `bosses/mobs.rs`, `kit: Some(&KIT)`, `half_pool [0,1,2]`, `phase1_pool [0,1]`, kit count 4).

**Moves / config** (`config/just_another_bosses/creaking.toml`, mob brain + `kit`; 4 moves):
- **Stillness Advance** (index 0, `[stillness_advance]` range 18, damage 11): goes rigid and
  twitching, draws a lane (10 blocks long, 1.3 half), then is suddenly at the far end, leaving
  pale-oak silhouettes; physical lane hit (blockable). Twice in the second wind. Holds under a
  stare (`stalled`).
- **Root Snare** (index 1, `[root_snare]` range 28, damage 7, squares 3 / 5 enraged,
  snare_seconds 1.6): squares of ground around the target/fighters (rooted-dirt colour), roots
  burst from each (physical, small lift) and **snare** those caught with Slowness III for 1.6 s.
  Countdowns pause while froze-stared.
- **Trunk Slam** (index 2, `[trunk_slam]` damage 14, push 0.9, lift 0.4, length 3.0×bulk,
  half_width 1.2×bulk): a bough comes down along a lane in front of it (tracked→locked, 24-tick
  wind + jitter 6, 25% held) — physical, blockable; roots erupt along the lane; 12-tick settle.
- **Pale Grove** (index 3, second wind only, `[pale_grove]` damage 9, trunks 10): trunks tear
  up out of marked squares around the fight (square marks, pale-oak spikes, splinter blasts).
  Holds under a stare like the rest.
- Phase pools (metadata in `PROFILE`): phase 1 → Stillness Advance + Root Snare; phase 2 above
  half → + Trunk Slam; below half → all four (Pale Grove joins).

**Weakness / counterplay.** **Look at it**: in its heart phase a sustained stare freezes it and
opens its heart to full damage; in the heartless phase a stare only halves its speed. Strike the
heart while it is frozen, then keep your crosshair on it when you can — but you must look away
to dodge, and the moment you do it advances. Its lane (Stillness Advance, Trunk Slam) and Root
Snare squares are readable; a shield turns Stillness Advance and Trunk Slam; step off Root Snare
squares or accept the snare (Slowness III).

**Preparation.** Shield (blocks the physical moves), positioning (stare from safety, line of
sight to keep it frozen; cover blocks the stare), mobility to leave Root Snare and lane marks.

**Assumptions.** Kept mob-brain registration, phases, `Knot` prelude and `EyesInThePale` rite;
renamed the old Stillbreak/Rootsquares/Heartbeat to Stillness Advance/Root Snare/Trunk Slam
(Heartbeat's ring pulse replaced by Trunk Slam's lane) and kept Pale Grove; config sections
renamed accordingly (`stillness_advance`, `root_snare`, `trunk_slam`, `pale_grove`, `watcher`).
`stalled` uses a process-wide frame counter for the phase-2 half-speed gate; phase read via
`phases::saved_phase`. Watcher checks `fighter_entities` (survival/adventure alive players).

**Needs in-game playtesting.** Stare cone 50° / range 24 / line of sight feel (is vanilla
Creaking's own look-freeze also active and stacking?); phase-1 soak 0.5 vs. burst windows;
phase-2 half-speed stall; Stillness Advance 10-block lunge and 2 lunges in enraged; Root Snare
Slowness III 1.6 s and squares 3/5; Trunk Slam reach 3.0×2.59 ≈ 7.8 blocks, 14 physical;
Pale Grove quantity/size; heart prop scale changes on watch.


---

# S2 assist batch (tranche 5) — S1's caster/ranged bosses, taken over while S1 finishes

## Blaze — Cinder Blaze (assist, done)

Existing kit kept (rods, lattice, flare step, sunfall, rite, advancement, single phase,
`half_pool [0,1,2]`, kit count 4, `PHASES.size` 2.0 → shared table 1.67). **Cinder Lattice**
upgraded to the table's destructible lattice: every lane of both lane sets is anchored by a
planted rod (`minecraft:blaze_rod` item display, glow ember, at mid-lane) with a tracked
`interaction` hitbox (`strikes::watch`). Strike a rod before its set locks and it shatters
(crit/metal burst, flash, `entity.blaze.hurt` + `block.glass.break`): that lane is **snuffed** —
not drawn, never erupts, leaving one more gap in the grid. Rods are removed (and `strikes::
forget` + helper discard) when broken, when their set erupts, and in `clean_up`. `[ember_lattice]`
config comment updated; no key changes.
Needs playtesting: rod hitbox 1.1×1.9 at 1.67 scale, rod position mid-lane (reachable without
crossing the lane before lock?), whether smashing rods trivialises the lattice, rod visibility
against flames.


## Bogged — Bogged Archer (assist, done)

Existing kit kept (Fen Rain, Rootsnare, Spore Bloom, Drowning Shot, rite, advancement, one phase,
kit count 4, `half_pool [0,1,2]`, shared size 1.51). **Rootsnare** upgraded to the table's
signature — *roots coil only while you stand still*: every tick of the move tracks each fighter's
position; standing still (< 0.035 blocks/tick) grows a visible ring of spore/root coils at their
feet (filling over `coil_ticks = 18`), moving resets it with a root-snap puff; at full coil the
roots **seize**: `snare_damage = 6` physical + Slowness III for `snare_seconds = 2.0`, with
mangrove-root spikes and a crack sound. Existing lane wave (fanned lanes, 3 enraged) and the
rest of the kit unchanged; new `[rootsnare]` keys `coil_ticks`, `snare_damage`, `snare_seconds`.
Needs playtesting: stand-still threshold 0.035/tick vs sneaking, coil 18 ticks, Slowness III 2 s,
coil ring clarity, and coil + lane wave together.

## Breeze — Gale Breeze (assist, done)

Existing kit kept (Cyclone Lanes, Downburst, Gale Crescents, Eye of the Storm, gyroscope
presence, rite, advancement, phase, kit count 4). **Cyclone Lanes** upgraded to the table's
signature — **Wind Currents**: a tornado's hit now **launches** the victim upward (`updraft =
1.3`) and **marks where they will land**: a ring appears at their ground position for
`land_wait_ticks = 20` (pale sky/storm palette, inner swirl) and then bursts for `land_damage = 7`
physical inside `land_radius = 1.8` (blockable, half at the rim), with wind blast and a gust
sound — steer off the mark in the air or shield the burst. Landing marks are cleared with the
move; attack ends only when cyclones and marks are done. New `[cyclone_lanes]` keys `updraft`,
`land_radius`, `land_damage`, `land_wait_ticks`.
Needs playtesting: lift 1.3 air-time vs mark wait 20 ticks (does it land on the mark?), land
radius/damage, blockable rim, steering in air; overlap with 2–3 tornadoes.

