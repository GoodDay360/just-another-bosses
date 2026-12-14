# Session C progress — mob bosses

Branch `session-c`, worktree `D:\Code\just-another-bosses-c`. Merged `main` (Session A,
`2bc8ea2`) into the branch after the six mobs; the registry, hooks, lore and docs keep both
sessions' work.
SDK pin unchanged: `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`.

## Status

| Mob | Tier | Status |
| --- | --- | --- |
| Iron Golem | mini-boss (2 phases) | done |
| Enderman | normal (1 phase) | done |
| Spider | normal (1 phase) | done |
| Cave Spider | normal (1 phase) | done |
| Drowned | normal (1 phase) | done |
| Wolf | normal (1 phase) | done |
| Bat (optional) | — | skipped, see below |
| Sulfur Cube (optional) | — | skipped, see below |

## Decisions

- **Enderman is a normal (1-phase) boss.** It already has a strong identity (teleport, stare,
  hard hits), and the session's mini-boss slot is the Iron Golem. Two-phase fights stay rare and
  special; the Enderman's "shard of the Rift in its eyes" idea carries a normal fight fine.
- **Bat skipped.** A swarm of bats has no readable single silhouette for ground telegraphs or a
  boss bar; the fight would be noise rather than a duel, and the optional brief allows skipping.
- **Sulfur Cube skipped.** It has no comparable visual identity in this mod's vanilla-only
  toolset without a custom model, and its volatile-blob idea overlaps the Creeper's (Session A).
- **Every Session C boss has a rite**, including the naturally spawning ones: normal mobs still
  spawn as usual, and only the summoned (marked) one is a boss. This makes every fight
  placeable, repeatable and avoids turning random village golems/wolves into bosses.
- **Adds are temporary** (10 s) and tagged as the mod's helpers, so a fight never leaves a
  pack behind.

## Stats (defaults; see each boss's config for the same numbers)

| Boss | Effective health | Armor / toughness | Size | Summon offering | Gear |
| --- | --- | --- | --- | --- | --- |
| Iron Oath (Iron Golem) | 8×100 = 800 (phase 1 200 / phase 2 600) | 14 / 8 (+12 / +6 below half) | 1.35× → 1.55× | 8 iron ingots | none |
| Long Look (Enderman) | 12×40 = 480 | 6 / 2 | 1.45× | 4 ender pearls | none |
| Widow (Spider) | 30×16 = 480 | 4 / 1 | 1.8× | 3 spider eyes | none |
| Deep Brood (Cave Spider) | 40×12 = 480 | 4 / 1 | 1.15× | 3 fermented spider eyes | none |
| Drowned Admiral (Drowned) | 24×20 = 480 | 8 / 3 | 1.55× | 4 prismarine shards | trident (Impaling III, Unbreaking II) |
| Grey Hunt (Wolf) | 60×8 = 480 | 2 / 0 | 1.45× | 6 bones | none |

The normal bosses' 480 effective health matches the Zombie-based baseline (the Hollow is
25×20 = 500). The mini-boss uses 800 rather than stacking a multiplier on the golem's 100 HP
without limit; the Wither's 900 is the reference, and the golem's base armor and knockback
resistance make up the rest.

Rites: each altar is a 3×3 flat grid, offering dropped in the middle.
- Iron Golem: two iron blocks + carved pumpkins, 8 iron ingots (26 ingots in all).
- Enderman: obsidian + crying obsidian (never end stone: the End is sealed behind this
  boss's own advancement), 4 ender pearls.
- Spider: cobweb (corners) + mossy cobblestone (sides), 3 spider eyes.
- Cave Spider: cobweb (corners) + deepslate tiles (sides), 3 fermented spider eyes.
- Drowned: prismarine bricks (corners) + dark prismarine (sides), 4 prismarine shards.
- Wolf: bone blocks (corners) + white wool (sides), 6 bones.

## Code layout

Everything Session C owns is under `src/bosses/session_c/`:
- `profile.rs` — one `Profile` static describes a boss (kind, marker, stats, phases, ability
  pool, rite, advancement, voice, death burst) and writes its whole default config.
- `boss.rs` — `MobBoss`, the shared brain for normal and mini bosses; `Transition`, the
  mini-boss phase-2 prelude.
- `attacks.rs` — one implementation per `Shape` (Cleave, Slam, Volley, Dash, Nova, Summon, Hex,
  Pull, Leap, Ambush, Howl).
- `rite.rs` — altar check, offering count, ritual animation and the marked summon.
- `death.rs` — the final death burst.
- `sustain.rs` — temporary adds with their own lifetime.
- `iron_golem.rs`, `enderman.rs`, `spider.rs`, `cave_spider.rs`, `drowned.rs`, `wolf.rs` — the
  profiles.

## Shared-file edits (kept minimal)

- `src/bosses/mod.rs`: `session_c` module + one early return in `create` and
  `advancement_for_kind`, six entries appended to `ADVANCEMENTS` before the planned dragon, and
  `configs.extend(session_c::configs())`.
- `src/lib.rs`: one line in `entity_join_level` (rite offerings), one `session_c::tick(host)`
  in `server_tick` (before the gate call), one `session_c::forget(host)` at server stop.
- `src/common/fx.rs`: appended particle keys (dust, witch, crit) and helpers `dust`,
  `dust_points`, `helper_mob`.
- `LORE.md` and `docs/BOSSES.md`: appended Session C lore and the spoiler section.

## Commits (in order)

- `a3015a3` the mob-boss framework and the Iron Oath (Iron Golem)
- `7f3b0db` the Long Look (Enderman)
- `5addbea` the Widow (Spider)
- `53b6381` the Deep Brood (Cave Spider)
- `1207f81` the Drowned Admiral (Drowned)
- `7727298` the Grey Hunt (Wolf)
- `25fc007` lore, spoiler docs and progress notes
- `956e308` Merge `main` (Session A) into `session-c`
- `41b564a` ability sigils, jittered wind-ups, held blows
- `3afe3a6` rites use only materials reachable before the End (integrator review)

## Verified

- `cargo test --lib`: 54 passed after the merge (includes
  `every_default_config_parses_cleanly` for the six new configs, Session A's config test and a
  Session C registry/rite test).
- `cargo horizon-mod build --wasm`: builds `just_another_bosses.hmod` with no warnings.

## Known limitations / follow-ups

- The ritual and every attack have not been play-tested in-game yet (compile + unit tests only).
  Worth checking first: rite alignment (`/boss` page vs altar), phase-2 rise timing, and the
  Cave Spider's ceiling drop in a low tunnel (it probes for a clear spot, but a 2-block tunnel
  makes it drop from just above).
- Each boss's config header repeats its stats and summon item, and `docs/BOSSES.md` has the
  shared table.
