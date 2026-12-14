# Session A — Hostile Mob Bosses: progress

Branch: `session-a`. Session B works in parallel; shared-file edits here are append-only and
listed at the bottom. This file is the running ledger: update it as each mob is committed.

## Inventory (start of Session A)

Existing bosses in the repo: Wither, Warden, the Hollow (zombie), the Bonewright (skeleton).
**None of the 16 Session A mobs has boss code.**

| Mob | State | Tier | In advancement tab | In `/boss` GUI |
| --- | --- | --- | --- | --- |
| Blaze | missing | normal | no | no |
| Bogged | missing | normal | no | no |
| Breeze | missing | normal | no | no |
| Creaking | missing | **mini-boss** | no | no |
| Creeper | missing | normal | no | no |
| Elder Guardian | **partial** (planned `ELDER_GUARDIAN` const only) | **mini-boss** | listed, unearnable | listed, `Lingering` |
| Endermite | missing | normal | no | no |
| Evoker | missing | **mini-boss** | no | no |
| Frostbite | blocked: no such entity in 26.3 | normal (planned) | no | no |
| Ghast | missing | normal | no | no |
| Guardian | missing | normal | no | no |
| Hoglin | missing | **normal** (decision) | no | no |
| Husk | missing | normal | no | no |
| Magma Cube | missing | normal | no | no |
| Parched | missing | normal | no | no |
| Phantom | missing | normal | no | no |

### Tier decisions
- **Elder Guardian, Evoker, Creaking: mini-boss** (2 phases, 25% / 75%, transition + dialog).
  - Creaking: unique, rare, lore-heavy; phase 1 is the heart-bound shell, phase 2 the heartless
    thing beneath.
- **Hoglin: normal (1 phase).** It is a common crimson-forest mob with 40 vanilla HP; making
  every natural spawn a long two-phase fight would flood the Nether. It gets the normal
  enrage-at-50% escalation instead, with its whole kit below half health.
- All other mobs: normal (1 phase).

## Shared design decisions

### Encounter: natural boss variants (no Session A rites)
All 16 mobs are naturally findable, so Session A uses **natural promotion**, not rites:
- The new `mob_spawned` hook tells us `kind`, `pos` and `natural` (world spawning; not spawner,
  summon, breed, raid or conversion).
- Each boss has its own configurable `spawn_chance` (0 disables it); on a successful roll the
  world-spawned mob is tagged as that boss and becomes the tracked boss on its next tick.
- Chunk loads never re-roll (`mob_spawned` is not called for them), so a promoted boss stays
  promoted and a normal mob stays normal.
- Creaking is re-summoned without a creaking-heart link at promotion (the vanilla Creaking is
  invulnerable while its heart protects it; a fresh one without `home_pos` is damageable).
- `Encounter::Lingering` lines tell players where each boss lingers, per the existing
  compendium pattern. No `Rite` pages for Session A.
- Endermite is only produced by throwing an ender pearl (`natural = false`); its boss uses
  `natural_only = false` so pearl-spawned endermites can roll it.
- If the user later wants a rite for a mob that is not findable, add it then.

### Normal boss shape (1 phase)
- Above 50%: a **subset** of abilities (2–3), slower cadence.
- Below 50%: the **full kit**, faster cadence, combos, brighter effects; a short enrage burst
  (roar/shockwave/particles, never invulnerable) marks the turn.
- The boss keeps a single `PhaseSpec` at 100% health.

### Mini-boss shape (2 phases)
- `[phase_1]` = 25% of the fight's health; few abilities and a lot of vanilla behaviour.
- `[phase_2]` = 75%; normal-boss shape (subset above its own 50%, full kit below).
- Phase 1's death is the existing false end; `phases::schedule` brings phase 2 after a
  configurable, jittered delay. A per-boss `phases::Prelude` plays the cinematic transition
  (stagger, model/aura change, burst, shockwave) and is cleaned up as the phase rises.
- Phase 2 opens with the phase's `rise_title`/`rise_subtitle` and `rise_line` (chat + title).

### Dialog
- Unique for every boss: fight start (chat), phase 2 start (mini-bosses; chat + centre text),
  final death (chat). Short, restrained, Elden Ring register; lore-following, never a moveset.

### Stats baseline
- Normal bosses: start from the Hollow's **~500 effective HP** (25× a 20 HP zombie) and
  **~10 base armor / 4 toughness** where the body supports it. Mobs with high vanilla HP use a
  lower `health_scale`; low-HP mobs a higher one. No max-health changes (the damage-divide
  system in `common::health`).
- Mini-bosses: start from the Wither's **~900 effective HP** and its 25/75 split. Elder
  Guardian (80 HP) uses a lower scale, Evoker (24 HP) a higher one.
- All numbers live in the boss's `config/just_another_bosses/<boss>.toml` default text and are
  read with code defaults (older files keep working).

### Size
- `size` is the phase's `minecraft:scale` multiplier (model **and** hitbox).
- Planned: normal 1.2–2.5; mini-boss 1.8–2.5. Small-identity mobs stay modest (Endermite 1.2,
  Phantom 1.4); already-large mobs get a modest bump (Ghast 1.4, Elder Guardian 2.4). Attack
  reaches, particle heights and display offsets are written against the scaled body.

### Gear (server-side only)
- **No custom textures, models, resource packs, or custom model data.** Vanilla items only,
  made unique with names, lore, vanilla trims, dyed leather, enchants and item components.
- Gear only where the vanilla model renders it (humanoids): Bogged, Parched, Husk, Evoker.
  Non-humanoids get none.
- Gear's armor is part of the documented armor stat, never added on top of it.
- Gear never drops: the existing `living_drops` cancellation for phases/helpers stays; boss
  gear is simply not in a drop table.
- A weapon is the source of the boss's attacks, with particles/sounds on wind-up and impact.

### Everything configurable
Every tuning number (`spawn_chance`, `health_scale`, size, cadence, armor, each ability's
timing/damage/radius, phase delay and jitter, speech colours) is a config key with a code
default. Particle counts/colours stay in code (look, not balance).

## Planned stats (defaults; final values set per boss)

| Boss | Vanilla HP | `health_scale` | Effective HP (1P) | Base armor / tough | Size | Gear | Abilities (4–6) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Blaze | 20 | 25 | 500 | 2 / 0 | 2.0 | none | Cinder Nova, Ember Volley, Flame Column, Inferno Spin, Cinder Step |
| Bogged | 16 | 30 | 480 | 4 / 2 + chain | 2.0 | Mirebound bow, chainmail | Mire Volley, Spore Bloom, Bog Grasp, Rot Fan, Fen Shroud |
| Breeze | 30 | 16 | 480 | 2 / 0 | 1.8 | none | Wind Burst, Gale Leap, Vortex, Cyclone Arcs, Tempest |
| Creaking | 1 | 900 | 900 (mini) | 6 / 3 | 2.4 | none | Root Snare, Pale Stare / Heartless Charge, Root Eruption, Pale Wail, Splinter Storm, Dread Grasp |
| Creeper | 20 | 25 | 500 | 0 / 0 | 2.0 | none | Blast Ring, Fuse Chase, Cluster Fuse, Shock Line, Charged Core |
| Elder Guardian | 80 | 12 | 960 (mini) | 10 / 4 | 2.4 | none | Tide Pull, Laser / Prismarine Lance, Whirlpool, Guardian Call, Laser Sweep, Abyssal Wave |
| Endermite | 8 | 60 | 480 | 2 / 0 | 1.2 | none | Burrow, Blink Bite, Chitin Rush, Brood, Molt |
| Evoker | 24 | 40 | 960 (mini) | 8 / 4 | 1.9 | runed totem (offhand) | Fang Line / Fang Cage, Vex Swarm, Rift Bolt, Wololo Pulse, Totem Ward |
| Frostbite | TBD | TBD | TBD | TBD | TBD | TBD | TBD (blocked) |
| Ghast | 10 | 50 | 500 | 0 / 0 | 1.4 | none | Fireball Barrage, Soul Scream, Tear Rain, Grasp, Nether Storm |
| Guardian | 30 | 16 | 480 | 4 / 2 | 1.8 | none | Beam Sweep, Spike Ring, Tide Pull, Prismarine Shot, Laser Lock |
| Hoglin | 40 | 12 | 480 | 8 / 4 | 2.2 | none | Tusk Charge, Stampede, Gore, Bellow, Frenzy, Earthshaker |
| Husk | 20 | 25 | 500 | 6 / 3 (incl. gear) | 2.0 | dyed leather, sun-bleached blade | Sandstorm, Burrow Strike, Dry Grasp, Relentless Advance, Desiccation |
| Magma Cube | 16 | 30 | 480 | 4 / 2 | 2.5 | none | Lava Leap, Split, Molten Wave, Eruption, Core Meltdown |
| Parched | 20 | 25 | 500 | 5 / 2 (incl. gear) | 2.0 | gilded helm, dry bow | Withering Volley, Sand Shroud, Bone Shards, Heat Haze, Dry Rain |
| Phantom | 20 | 25 | 500 | 2 / 0 | 1.4 | none | Swoop, Screech, Nightmare, Talon Storm, Fade |

## Advancements (unique text, one per boss)

| Key | Title | Description | Icon | Head | Tier | Encounter |
| --- | --- | --- | --- | --- | --- | --- |
| blaze | Heart of the Furnace | Quench the fire that never dies | blaze_rod | — | MobBoss | Lingering |
| bogged | The Drowned Wood | Lay the fen's archer to rest | brown_mushroom | — | MobBoss | Lingering |
| breeze | What the Wind Left | Scatter the gale that will not settle | wind_charge | — | MobBoss | Lingering |
| creaking | The Wood Remembers | Still the thing that will not sleep | creaking_heart | — | MiniBoss | Lingering |
| creeper | The Last Spark | Snuff the fuse before it ends you | gunpowder | — | MobBoss | Lingering |
| elder_guardian | Tyrant of the Deep | Break the ancient sentinel beneath the waves | heart_of_the_sea | — | MiniBoss | Lingering (existing) |
| endermite | The Unwelcome Guest | Crush what the pearl let through | ender_pearl | — | MobBoss | Lingering |
| evoker | The Rite Unspoken | Silence the voice that would not die | totem_of_undying | — | MiniBoss | Lingering |
| frostbite | The Killing Frost | Break the winter that never thawed | blue_ice | — | MobBoss | Lingering |
| ghast | The Weeping Sky | Bring down the grief that haunts the Nether | ghast_tear | — | MobBoss | Lingering |
| guardian | The Drowned Watch | Break the watch beneath the tide | prismarine_shard | — | MobBoss | Lingering |
| hoglin | The Blooded Herd | Break the beast that leads the herd | crimson_fungus | — | MobBoss | Lingering |
| husk | The Thirst That Remains | Lay the desert's debt to rest | dead_bush | — | MobBoss | Lingering |
| magma_cube | The Molten Heart | Cool the fire beneath the world | magma_cream | — | MobBoss | Lingering |
| parched | The Sun's Debt | Return what the sand refused | bone | — | MobBoss | Lingering |
| phantom | The Wings in the Dark | Ground the thing that hunts the sleepless | phantom_membrane | — | MobBoss | Lingering |

## Implementation order (one commit per mob)
1. Shared Session A scaffolding: `src/bosses/session_a/` (registry, promotion, common attack
   helpers), one-line hookups in `bosses/mod.rs`, `lib.rs`, `docs/BOSSES.md`, README table.
2. Blaze, Bogged, Breeze, Creaking, Creeper, Elder Guardian, Endermite, Evoker, Frostbite (when
   resolved), Ghast, Guardian, Hoglin, Husk, Magma Cube, Parched, Phantom.
3. After each: `cargo horizon-mod check` + `cargo test --lib`; update this file and
   `docs/BOSSES.md`; `graphify update .` at the end.

## Shared files I will touch (append-only, listed for Session B)
- `src/bosses/mod.rs`: `mod session_a;`, one dispatch line in `create`, delegate in
  `advancement_for_kind`, append 16 entries to `ADVANCEMENTS`, extend `configs()`.
- `src/lib.rs`: `mob_spawned` hook (Session A promotion) and one `session_a::tick_promotions`
  call in `server_tick`; possibly `entity_join_level` signature untouched.
- `docs/BOSSES.md`, `README.md`, `LORE.md`: one section/line per boss.

## Open blocker
- **Frostbite**: there is no `minecraft:frostbite` (or any frost-named hostile mob) in the
  pinned 26.3 game or the SDK. Need the user's call: treat it as the **Stray**
  (`minecraft:stray`) boss, skip it, or name a different mob.

## Completion — 2026-12-14

All 15 feasible Session A bosses are built, registered and committed (one commit per mob):
Blaze, Bogged, Breeze, Creaking (mini), Creeper, Elder Guardian (mini), Endermite, Evoker
(mini), Ghast, Guardian, Hoglin, Husk, Magma Cube, Parched, Phantom. Frostbite is skipped: the
pinned game 26.3 has no `minecraft:frostbite` or any frost-name hostile entity (verified against
the full EntityTypeIds list); Stray belongs to Session B.

- `cargo test --lib`: 49/49 pass.
- `cargo horizon-mod build --wasm`: exit 0 (all 15).
- `docs/BOSSES.md`, `README.md` and `LORE.md` updated with every boss, its kit, stats, unique
  advancement and lore.
- Every number is a per-boss TOML key with a code default; no custom textures, models, resource
  packs or custom model data.
- Shared-file insertions are at the TOP of `bosses/mod.rs` / `ADVANCEMENTS` / `configs`, and
  `lib.rs` owns `mob_spawned` + `session_a::tick`/`forget`.

## Follow-up: deterministic rites (integrator request)

Every Session A boss now has a rite as well as its natural chance, so the End seal is not gated
behind RNG. The shape is the same 3x3 for all: eight themed blocks around the center, with the
offering dropped in the middle. `/boss` draws the exact pattern and item. The rite consumes the
eight blocks and the offering, plays an 80-tick arrival of the boss's icon pieces, then summons
the boss with its marker. Natural promotion remains an extra path.

| Boss | Rite block (8) | Offering |
| --- | --- | --- |
| Blaze | magma block | 8 blaze powder |
| Bogged | moss block | 8 brown mushrooms |
| Breeze | tuff bricks | 4 wind charges |
| Creaking | pale oak log | 4 resin bricks |
| Creeper | mossy cobblestone | 4 gunpowder |
| Elder Guardian | prismarine bricks | 4 prismarine shards |
| Endermite | obsidian | 4 ender pearls |
| Evoker | dark oak log | 8 emeralds |
| Ghast | nether bricks | 4 ghast tears |
| Guardian | prismarine | 4 prismarine shards |
| Hoglin | crimson stem | 8 crimson fungi |
| Husk | cut sandstone | 8 sand |
| Magma Cube | blackstone | 4 magma cream |
| Parched | smooth sandstone | 4 bones |
| Phantom | cobbled deepslate | 4 phantom membranes |
