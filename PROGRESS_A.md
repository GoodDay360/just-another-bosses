# Session A — Hostile Mob Bosses: progress

> **Status: complete.** Session A is finished and merged into `main`; the integrator included it
> in the draft 0.2.0 release (not published yet). All 15 possible bosses are built, registered,
> documented and integrated. **Frostbite is skipped** because game 26.3 has no such entity. The
> tables below are the finished state; the inventory note records where the work started.

## Inventory and final state

The table began as the inventory before the work started; its **State** column has been updated
to the final result. Existing bosses in the repo at the start: Wither, Warden, the Hollow
(zombie), the Bonewright (skeleton).

| Mob | Final state | Tier | In advancement tab | In `/boss` GUI |
| --- | --- | --- | --- | --- |
| Blaze | **built** | normal | yes | yes |
| Bogged | **built** | normal | yes | yes |
| Breeze | **built** | normal | yes | yes |
| Creaking | **built** | **mini-boss** | yes | yes |
| Creeper | **built** | normal | yes | yes |
| Elder Guardian | **built** (was a planned entry) | **mini-boss** | yes | yes |
| Endermite | **built** | normal | yes | yes |
| Evoker | **built** | **mini-boss** | yes | yes |
| Frostbite | **skipped** — no such entity in 26.3 | — | — | — |
| Ghast | **built** | normal | yes | yes |
| Guardian | **built** | normal | yes | yes |
| Hoglin | **built** | **normal** (decision) | yes | yes |
| Husk | **built** | normal | yes | yes |
| Magma Cube | **built** | normal | yes | yes |
| Parched | **built** | normal | yes | yes |
| Phantom | **built** | normal | yes | yes |

### Tier decisions
- **Elder Guardian, Evoker, Creaking: mini-boss** (2 phases, 25% / 75%, transition + dialog).
  - Creaking: unique, rare, lore-heavy; phase 1 is the heart-bound shell, phase 2 the heartless
    thing beneath.
- **Hoglin: normal (1 phase).** It is a common crimson-forest mob with 40 vanilla HP; making
  every natural spawn a long two-phase fight would flood the Nether. It gets the normal
  enrage-at-50% escalation instead, with its whole kit below half health.
- All other mobs: normal (1 phase).

## Shared design decisions

### Encounter: natural promotion plus a deterministic rite
All 15 built mobs are naturally findable, and every one also has a rite, so a fight can be
called on purpose (the End seal must not depend on RNG).
- **Natural promotion:** the `mob_spawned` hook tells us `kind`, `pos` and `natural` (world
  spawning; not spawner, summon, breed, raid or conversion). Each boss has a configurable
  `spawn_chance`; a successful roll tags the mob as that boss and it becomes tracked on its next
  tick. Chunk loads never re-roll (`mob_spawned` is not called for them), so a promoted boss stays
  promoted and a normal mob stays normal.
- **Rites:** every profile has an `Encounter::Rite` and a `RiteDef`: the same 3x3 shape, eight
  themed blocks around the center, and a themed offering dropped in the middle. The rite
  consumes the altar and offering, plays an 80-tick arrival, then summons the boss. The block
  and offering are in the table below; `/boss` draws them.
- Creaking is re-summoned without a creaking-heart link (the vanilla Creaking is invulnerable
  while its heart protects it; a fresh one without `home_pos` is damageable).
- Endermite is also produced by throwing an ender pearl (`natural = false`); its profile uses
  `natural_only = false` so pearl-spawned endermites can roll it. The same applies to the other
  mobs whose real entry path is a spawner, raid, insomnia or monument.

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
- Final sizes: normal 1.2–2.5; mini-boss 1.9–2.4 (per boss in the stats table). Small-identity
  mobs stay modest (Endermite 1.2, Phantom 1.4); already-large mobs get a modest bump (Ghast 1.4,
  Elder Guardian 2.4). Attack reaches, particle heights and display offsets are written against
  the scaled body.

### Gear (server-side only)
- **No custom textures, models, resource packs, or custom model data.** Vanilla items only,
  made unique with names, lore, vanilla trims, dyed leather, enchants and item components.
- Gear only where the vanilla model renders it (humanoids): Bogged, Parched, Husk, Evoker.
  Non-humanoids get none.
- Gear's armor is part of the documented armor stat, never added on top of it.
- Gear never drops: the boss's armor and hand drop chances are held at zero on load, and phase
  deaths cancel loot outright (`living_drops`).
- A weapon is the source of the boss's attacks, with particles/sounds on wind-up and impact.

### Everything configurable
Every tuning number (`spawn_chance`, `health_scale`, size, cadence, armor, each ability's
timing/damage/radius, phase delay and jitter, speech colours) is a config key with a code
default. Particle counts/colours stay in code (look, not balance).

## Final stats (defaults; tune per boss in its TOML)

| Boss | Vanilla HP | `health_scale` | Effective HP (1P) | Base armor / tough | Size | Gear | Abilities (4–6) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Blaze | 20 | 25 | 500 | 2 / 0 | 2.0 | none | Cinder Orbit, Flame Cage, Ember Volley, Fire Pillars, Cinder Step |
| Bogged | 16 | 30 | 480 | 1 + chain (6) / 1 | 2.0 | chainmail, Mirebound bow | Mire Volley, Mire Chain, Spore Bloom, Bog Wall, Fungal Pillars |
| Breeze | 30 | 16 | 480 | 2 / 0 | 1.8 | none | Cyclone Arcs, Gale Wall, Tempest Orbit, Vacuum Cage, Wind Shear |
| Creaking | 1 | 900 | 900 (mini) | 6 / 3 | 2.2 / 2.4 | none | Root Cage, Pale Stare, Heartless Charge, Root Pillars, Pale Orbit |
| Creeper | 20 | 25 | 500 | 0 / 0 | 2.0 | none | Fuse Charge, Chain Detonation, TNT Orbit, Blast Wall, Blast Field |
| Elder Guardian | 80 | 12 | 960 (mini) | 10 / 4 | 2.2 / 2.4 | none | Prismarine Sweep, Tide Cage, Abyssal Pillars, Guardian Call, Rift Orbit, Tidal Wall |
| Endermite | 8 | 60 | 480 | 2 / 0 | 1.2 | none | Blink Bite, Burrow Chain, Pearl Orbit, Void Cage, Brood |
| Evoker | 24 | 40 | 960 (mini) | 8 / 4 | 1.9 / 2.0 | staff + totem (offhand) | Fang Cascade, Fang Pillars, Totem Orbit, Vex Swarm, Rift Bolt, Wololo Sweep |
| Ghast | 10 | 50 | 500 | 0 / 0 | 1.4 | none | Tear Orbit, Tear Rain, Soul Cage, Soul Wall, Fireball Barrage |
| Guardian | 30 | 16 | 480 | 4 / 2 | 1.8 | none | Beam Sweep, Prismarine Pillars, Spike Orbit, Bubble Cage, Tidal Wall |
| Hoglin | 40 | 12 | 480 | 8 / 4 | 2.2 | none | Tusk Charge, Gore Orbit, Quake Cage, Stampede Front, Stampede |
| Husk | 20 | 25 | 500 | 2 + leather (9) / 1 | 2.0 | dyed leather, The Last Drought | Relentless Advance, Sand Tomb, Quicksand, Dune Pillars, Dry Orbit |
| Magma Cube | 16 | 30 | 480 | 4 / 2 | 2.5 | none | Lava Pool, Eruption Pillars, Molten Orbit, Split, Lava Wall |
| Parched | 20 | 25 | 500 | 2 + golden helm (4) / 1 | 2.0 | Crown of Dust, The Dry Answer | Withering Volley, Dune Chain, Bone Shards, Sun Sweep, Sandstone Pillars, Mirage Cage |
| Phantom | 20 | 25 | 500 | 2 / 0 | 1.4 | none | Swoop, Talon Orbit, Night Cage, Dive Chain, Nightmare |

Frostbite has no row because game 26.3 has no `minecraft:frostbite` or any frost-name hostile
entity; Stray belongs to Session B.

## Advancements (unique text, one per boss)

| Key | Title | Description | Icon | Head | Tier | Encounter |
| --- | --- | --- | --- | --- | --- | --- |
| blaze | Heart of the Furnace | Quench the fire that never dies | blaze_rod | — | MobBoss | Rite |
| bogged | The Drowned Wood | Lay the fen's archer to rest | brown_mushroom | — | MobBoss | Rite |
| breeze | What the Wind Left | Scatter the gale that will not settle | wind_charge | — | MobBoss | Rite |
| creaking | The Wood Remembers | Still the thing that will not sleep | resin_brick | — | MiniBoss | Rite |
| creeper | The Last Spark | Snuff the fuse before it ends you | gunpowder | — | MobBoss | Rite |
| elder_guardian | Tyrant of the Deep | Break the ancient sentinel beneath the waves | heart_of_the_sea | — | MiniBoss | Rite |
| endermite | The Unwelcome Guest | Crush what the pearl let through | ender_pearl | — | MobBoss | Rite |
| evoker | The Rite Unspoken | Silence the voice that would not die | totem_of_undying | — | MiniBoss | Rite |
| ghast | The Weeping Sky | Bring down the grief that haunts the Nether | ghast_tear | — | MobBoss | Rite |
| guardian | The Drowned Watch | Break the watch beneath the tide | prismarine_shard | — | MobBoss | Rite |
| hoglin | The Blooded Herd | Break the beast that leads the herd | crimson_fungus | — | MobBoss | Rite |
| husk | The Thirst That Remains | Lay the desert's debt to rest | dead_bush | — | MobBoss | Rite |
| magma_cube | The Molten Heart | Cool the fire beneath the world | magma_cream | — | MobBoss | Rite |
| parched | The Sun's Debt | Return what the sand refused | bone | — | MobBoss | Rite |
| phantom | The Wings in the Dark | Ground the thing that hunts the sleepless | phantom_membrane | — | MobBoss | Rite |

Each entry is in `bosses::ADVANCEMENTS` and in the `/boss` compendium; each has its own rite (see
below). Frostbite has no entry (no entity in 26.3).

## Implementation order (done, one commit per mob)
1. Shared Session A scaffolding: `src/bosses/session_a/` (registry, promotion, rites, common
   attack helpers), one-line hookups in `bosses/mod.rs`, `lib.rs`, `docs/BOSSES.md`, README.
2. Blaze, Bogged, Breeze, Creaking, Creeper, Elder Guardian, Endermite, Evoker, Ghast, Guardian,
   Hoglin, Husk, Magma Cube, Parched, Phantom. Frostbite was skipped (no entity).
3. After each: `cargo test --lib`; then `docs/BOSSES.md`, `README.md`, `LORE.md` and this file.

## Shared files touched (final)
- `src/bosses/mod.rs`: `mod session_a;`, one dispatch line in `create`, a delegate in
  `advancement_for_kind`, 15 entries at the top of `ADVANCEMENTS`, and `configs()` starts with
  `session_a::configs()`.
- `src/lib.rs`: the `mob_spawned` hook (natural promotion), `session_a::on_item` beside the
  zombie's item watcher (rites), `session_a::tick` between `gate` and `phases::tick_pending`,
  and `session_a::forget` in `server_stopping`.
- `docs/BOSSES.md`, `README.md`, `LORE.md`: one section/line per boss.
- `src/common/compendium.rs`: list pagination (28 per page), so every boss is visible.

## Frostbite: not included
- There is no `minecraft:frostbite` (or any frost-named hostile mob) in the pinned 26.3 game or
  the SDK. The only frost-themed hostile mob is the Stray, which belongs to Session B. Frostbite
  is therefore **skipped**, not pending; if a future game adds the entity, it can be copied from
  a Session A profile.

## Completion — 2026-12-14

All 15 feasible Session A bosses are built, registered and committed (one commit per mob):
Blaze, Bogged, Breeze, Creaking (mini), Creeper, Elder Guardian (mini), Endermite, Evoker
(mini), Ghast, Guardian, Hoglin, Husk, Magma Cube, Parched, Phantom. Frostbite is skipped: the
pinned game 26.3 has no `minecraft:frostbite` or any frost-name hostile entity (verified against
the full EntityTypeIds list); Stray belongs to Session B.

- `cargo test --lib`: 53/53 pass on the final Session A branch (the integrated 0.2.0 suite passes
  57/57).
- `cargo horizon-mod build --wasm`: exit 0 (all 15).
- `docs/BOSSES.md`, `README.md` and `LORE.md` updated with every boss, its kit, stats, unique
  advancement and lore.
- Every number is a per-boss TOML key with a code default; no custom textures, models, resource
  packs or custom model data.
- Shared-file insertions are at the TOP of `bosses/mod.rs` / `ADVANCEMENTS` / `configs`, and
  `lib.rs` owns `mob_spawned`, `session_a::on_item`, `session_a::tick` and `session_a::forget`.
- Merged into `main`; the integrator included it in the draft 0.2.0 release.

## Rites (final)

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

## Moveset rework for 0.2.2 (unique identities, no same-y kits)

Every Session A boss now has an orbiting display-entity **showpiece** (spawned through
`fx::summon_helper`, ticked every 2 ticks, discarded on death/clean_up; it spins faster and
switches glow colour below half health) and a kit built from distinct mechanics rather than
reskinned rings. New shapes in `src/bosses/session_a/specials.rs`:

- **Orbit** — props circle the boss (blue, then orange for the lock), then spin; only the band
  they sweep hurts, once a second. Stay inside or outside the band.
- **Cage** — a ring of display pillars closes from an outer radius to an inner one; the moving
  ring hurts once per victim. Run to the center or stay outside.
- **Pillar** — marked ground spots raise display pillars over a wind-up, then erupt in a
  cylinder (distinct from falling marks).
- **Sweep** — a rotating ray sweeps a telegraphed sector drawn with both boundary rays and the
  far arc.
- **Wall** — a front of display columns marches along a marked lane, hitting once as it passes.
- **Pool** — a lingering ground pool pulses damage (and an optional vanilla effect) on an
  interval while you stand in it.
- **Chain** — ground bursts detonate in sequence, each ring turning orange just before its turn
  and a particle link drawing between links.

Per-boss identity (showpiece -> kit):

| Boss | Showpiece | Kit |
| --- | --- | --- |
| Blaze | 3 blaze rods | Cinder Orbit, Flame Cage, Ember Volley, Fire Pillars, Cinder Step |
| Bogged | 3 brown mushrooms | Mire Volley, Rot Fan, Spore Bloom (poison pool), Bog Wall, Fungal Pillars |
| Breeze | 3 wind charges | Cyclone Arcs, Gale Wall, Tempest Orbit, Vacuum Cage, Wind Shear |
| Creaking | 3 resin bricks | Root Cage, Pale Stare, Heartless Charge, Root Pillars, Pale Orbit |
| Creeper | 3 gunpowder | Fuse Charge, Chain Detonation, TNT Orbit, Blast Wall, Blast Field |
| Elder Guardian | heart of the sea | Prismarine Sweep, Tide Cage, Abyssal Pillars, Guardian Call, Rift Orbit, Tidal Wall |
| Endermite | 2 ender eyes | Blink Bite, Burrow Chain, Pearl Orbit, Void Cage, Brood |
| Evoker | 1 totem of undying | Fang Cascade, Fang Pillars, Totem Orbit, Vex Swarm, Rift Bolt, Wololo Sweep |
| Ghast | 3 ghast tears | Tear Orbit, Tear Rain, Soul Cage, Soul Wall, Fireball Barrage |
| Guardian | 3 prismarine crystals | Beam Sweep, Prismarine Pillars, Spike Orbit, Bubble Cage, Tidal Wall |
| Hoglin | 2 crimson fungi | Tusk Charge, Gore Orbit, Quake Cage, Stampede Front, Stampede |
| Husk | 3 dead bushes | Relentless Advance, Sand Tomb, Quicksand (slowness pool), Dune Pillars, Dry Orbit |
| Magma Cube | 2 magma blocks | Lava Pool, Eruption Pillars, Molten Orbit, Split, Lava Wall |
| Parched | 3 bones | Withering Volley, Dune Chain, Bone Shards, Sun Sweep, Sandstone Pillars, Mirage Cage |
| Phantom | 3 phantom membranes | Swoop, Talon Orbit, Night Cage, Dive Chain, Nightmare |

Kept unchanged: health scaling, cadence/recovery defaults, phase shares/transitions, boss
roster, rite grids/offerings, advancement keys/titles/icons, the seal, gear/drop rules, and the
shield-blockable subset (Bogged Mire Volley, Breeze Cyclone Arcs, Creaking Heartless
Charge, Creeper Fuse Charge, Endermite Blink Bite, Hoglin Tusk Charge, Husk Relentless Advance,
Parched Withering Volley/Bone Shards, Phantom Swoop). Damage stays in the old band;
soul hits stay below physical ones. Every ability has its own layered cue (78 distinct cue
arrays, no duplicates); all new attacks project their danger to the ground for flying bosses,
batch particles, cap displays/rings, and clean up via `fx::discard_helper` in `clean_up`.
