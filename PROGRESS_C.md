# Session C progress — mob bosses

**Final state: complete and merged.** Session C is part of release **0.2.0** on `main`
(integration commit `78da9ab`; Session C merge `581e06f`). The integrated tree's tests pass
**57/57** and the draft `v0.2.0` `.hmod` is built (not published). Nothing in this file is
pending work; the only open item is in-game play-testing, noted at the bottom.

Session C was developed on branch `session-c` (worktree `D:\Code\just-another-bosses-c`),
based on `main` `02bb974`, and merged `main` (`2bc8ea2`, Session A) before integration. The
registry, hooks, lore and docs keep every session's work.
SDK pin unchanged: `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`.

## Status

All six are committed, merged into `main` for 0.2.0, registered in the advancement tab and
`/boss`, documented and listed in `README.md`.

| Mob | Tier | Final state |
| --- | --- | --- |
| Iron Golem | mini-boss (2 phases) | complete, merged in 0.2.0 |
| Enderman | normal (1 phase) | complete, merged in 0.2.0 |
| Spider | normal (1 phase) | complete, merged in 0.2.0 |
| Cave Spider | normal (1 phase) | complete, merged in 0.2.0 |
| Drowned | normal (1 phase) | complete, merged in 0.2.0 |
| Wolf | normal (1 phase) | complete, merged in 0.2.0 |
| Bat (optional) | — | deliberately skipped, see below |
| Sulfur Cube (optional) | — | deliberately skipped, see below |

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
| The Iron Warden (Iron Golem) | 8×100 = 800 (phase 1 200 / phase 2 600) | 14 / 8 (+12 / +6 below half) | 1.35× → 1.55× | 8 iron ingots | none |
| The Rift Seer (Enderman) | 12×40 = 480 | 6 / 2 | 1.45× | 4 ender pearls | none |
| The Silk Widow (Spider) | 30×16 = 480 | 4 / 1 | 1.8× | 3 spider eyes | none |
| The Deep Stalker (Cave Spider) | 40×12 = 480 | 4 / 1 | 1.15× | 3 fermented spider eyes | none |
| The Drowned Captain (Drowned) | 24×20 = 480 | 8 / 3 | 1.55× | 4 prismarine shards | trident (Impaling III, Unbreaking II) |
| The Grey Alpha (Wolf) | 60×8 = 480 | 2 / 0 | 1.45× | 6 bones | none |

The normal bosses' 480 effective health matches the Zombie-based baseline (the Hollow is
25×20 = 500). The mini-boss uses 800 rather than stacking a multiplier on the golem's 100 HP
without limit; the Wither's 900 is the reference, and the golem's base armor and knockback
resistance make up the rest.

Rites: each altar is a 3×3 flat grid, offering dropped in the middle. Every material is
reachable before the End (a registry test enforces it), and every offering is findable in
normal survival play.

| Boss | Altar (3×3, flat) | Offering | Pre-End? |
| --- | --- | --- | --- |
| The Iron Warden | 2 iron blocks + 6 carved pumpkins | 8 iron ingots (26 ingots in all) | yes |
| The Rift Seer | 4 obsidian (corners) + 4 crying obsidian (sides) | 4 ender pearls | yes |
| The Silk Widow | 4 cobweb (corners) + 4 mossy cobblestone (sides) | 3 spider eyes | yes |
| The Deep Stalker | 4 cobweb (corners) + 4 deepslate tiles (sides) | 3 fermented spider eyes | yes |
| The Drowned Captain | 4 prismarine bricks (corners) + 4 dark prismarine (sides) | 4 prismarine shards | yes |
| The Grey Alpha | 4 bone blocks (corners) + 4 white wool (sides) | 6 bones | yes |

The Rift Seer's altar deliberately uses obsidian and crying obsidian, never end stone: the End
is sealed behind this boss's own advancement, so an End-only rite could never be built.

## Code layout

Everything Session C owns is under `src/bosses/session_c/`:
- `profile.rs` — one `Profile` static describes a boss (kind, marker, stats, phases, ability
  pool, rite, advancement, voice, death burst) and writes its whole default config.
- `boss.rs` — `MobBoss`, the shared brain for normal and mini bosses; `Transition`, the
  mini-boss phase-2 prelude.
- `attacks.rs` — the shared shapes (Cleave, Volley, Dash, Pull, Leap, Hex, Nova, Howl, Ambush)
  and their helpers.
- `shows.rs` — the boss-specific showpieces (one per `Shape`: Verdict, Cage, Cross, Blink,
  Gaze, Bloom, Patch, Swarm, Spokes, Cone, Collapse, Drop, Anchor, Wave, Geysers, Whirlpool,
  Pursuit).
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

## Integration (release 0.2.0)

- Merged into `main` with Sessions A, B, D and E: integration commit `78da9ab`; the Session C
  merge is `581e06f`. The dragon entry stays last in the advancement tab; Session C's six are
  before it.
- Each boss's `BossAdvancement` uses `Encounter::Rite`, so the six join the Ender Dragon's
  seal (intended: they are earnable).
- The integrator added the six bosses to `README.md` (lore lines taken from their `LORE.md`
  entries) so every boss in the mod is listed.
- Rites were reviewed by the integrator against the "medium, survival-obtainable" rule and
  passed (including the pre-End fix for The Rift Seer).
- Integrated tests: **57/57**. Draft release **v0.2.0** built by the workflow, not published.
- This progress file was updated on 2026-12-15 and pushed to `main` at the integrator's
  request; no version bump and no new build were made for it.

## Commits (historical; all merged into 0.2.0)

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

- `cargo test --lib` on the branch before integration: 54 passed (including
  `every_default_config_parses_cleanly` for the six new configs, Session A's config test, the
  Session C registry/rite test and `no_rite_needs_the_end_it_helps_seal`).
- `cargo horizon-mod build --wasm` on the branch: builds `just_another_bosses.hmod` with no
  warnings.
- Integrated 0.2.0 tree: **57/57 tests**; the workflow built the draft `.hmod`.

## Moveset rework (0.2.2, branch `session-c-movesets`)

Player feedback on 0.2.0/0.2.1: the mob bosses' abilities felt same-y (the same sweep,
slam, lane dash, volley and ring with different numbers). Every boss now has its own
mechanical identity, every ability in a kit has a different shape and its own layered cue,
and no two abilities share a cue (registry tests lock both).

| Boss | Identity | Kit |
| --- | --- | --- |
| The Iron Warden | iron constructs and gravity | Sweep (Cleave), Seismic Slam (Verdict: a construct hovers and crashes), Iron Cage (Cage: annulus, safe centre), Iron Charge (Dash), Magnetic Nova (Pull, orbiting lodestones) |
| The Rift Seer | the stare and the rift | Void Cleave (Cross: twin crossing slashes), Rift Step (Blink), The Long Look (Gaze: giant eye tether), Gravity Well (Pull, portal vortex), Void Bloom (Bloom: 5 eye-petals with safe gaps) |
| The Silk Widow | the web | Venom Fang (Cleave), Pounce (Leap), Web Weave (Patch: lingering slow web, no damage over time), Brood Swarm (Swarm: chasing display spiderlings), Web Lattice (Spokes: radial strands, safe wedges) |
| The Deep Stalker | venom, ceiling, the dark | Venom Spray (Cone), Ceiling Drop (Ambush), Toxic Veil (Hex: spore eruptions), Tunnel Collapse (Collapse: annulus then core), Stalactites (Drop) |
| The Drowned Captain | the tide | Trident Volley (Volley, arcing tridents), Anchor Chain (Anchor: circle then dragged back down a lane), Tide Wave (Wave: rolling wall), Brine Geysers (Geysers: line of eruptions), Whirlpool (Whirlpool: placed vortex) |
| The Grey Alpha | the hunt | Savage Bite (Cleave), Pounce (Leap), Pack Howl (Howl; the only temporary adds), Frenzy (Pursuit: bounding chase, slower than a sprint), Blood Nova (Nova) |

Kept as tuned: health scaling, armor, cadence numbers and rates, phase shares/sizes/lines,
rites, offerings, advancement keys/titles/seal; damage stays in the same band. Shield subset
(physical, direct only): The Iron Warden Sweep and Iron Charge; The Rift Seer Void Cleave and
Rift Step; The Silk Widow Venom Fang; The Drowned Captain Trident Volley; The Grey Alpha
Savage Bite. Everything
else (all Soul, areas, pulls, cones, falling constructs, zones, waves, chases) is dodge-only
by position. Clean-up: every new shape keeps its displays in `helpers` and removes them in
`clean_up` and on `Done`; no `host.summon` outside `fx::summon_helper`; `sustain` still owns
the wolf pack.

Docs: `docs/BOSSES.md` entries rewritten for all six. Tests on the branch: `cargo test --lib`
62/62 (including the shield matrix and the shape/cue uniqueness tests); `cargo horizon-mod
build --wasm` succeeds. Not version-bumped; the integrator merges and builds 0.2.2.

## Names and dialogue rewrite (0.2.3, branch `session-c-names`)

Player feedback on 0.2.0–0.2.2: the mob bosses' names and lines read as cringe or made no
sense (comma-caption titles, fragment poems, two-sentence "X. Y." turns of phrase). Names and
all dialogue were rewritten; mechanics, stats, config keys, phase keys, advancement keys,
rites and everything else stayed unchanged.

| Old boss name | New boss name | Old advancement title | New advancement title |
| --- | --- | --- | --- |
| The Iron Oath / Warden of the Hearth | **The Iron Warden** | Warden of the Hearth | **Warden of the Graves** |
| The Long Look | **The Rift Seer** | The Long Look | **Eyes of the Rift** |
| The Widow | **The Silk Widow** | The Widow's Web | **The Web of Souls** |
| The Deep Brood | **The Deep Stalker** | What Waits Below | **The Buried Nest** |
| The Drowned Admiral | **The Drowned Captain** | The Last Voyage | **Captain of the Wreck** |
| The Grey Hunt | **The Grey Alpha** | The Long Hunt | **The Tireless Pack** |

- Phase names: The Iron Warden phase 1 → "The Unbound Warden" phase 2 (bar names in game);
  the other five keep one phase named after the boss.
- Dialogue: every rise/death line, the Iron Warden's rise title ("Forged Anew") and subtitle
  rewritten to plain, complete sentences that state the creature's situation in the Rift
  lore. `LORE.md` entries rewritten to match and their pull-quotes are the new greeting
  lines; `README.md` lines and `docs/BOSSES.md` headings/advancement list updated.
- Advancement keys (`iron_golem`, `enderman`, `spider`, `cave_spider`, `drowned`, `wolf`),
  icons, tiers, seal and encounters are unchanged.
- Tests: `cargo test --lib` 62/62; `cargo horizon-mod build --wasm` succeeds.

## One name per boss (0.2.4, branch `session-c-one-name`)

The user saw a different name when summoning a boss: the spawned boss and its bar showed the
boss name while the advancement tab, `/boss` and the rite page showed the advancement
title (two different names per boss). Every Session C boss now has one canonical name, used
for every phase's `name`, the advancement `title`, `own_name`, LORE/README/docs headings
and the advancement list:

| Canonical name | Entity |
| --- | --- |
| **The Iron Warden** | Iron Golem (mini-boss; both phases share the name; its phase-2 rise text "Forged Anew" and subtitle are unchanged) |
| **The Rift Seer** | Enderman |
| **The Silk Widow** | Spider |
| **The Deep Stalker** | Cave Spider |
| **The Drowned Captain** | Drowned |
| **The Grey Alpha** | Wolf |

Advancement keys, icons, tiers, descriptions, encounters/rites, phase keys, stats and
mechanics are unchanged. Old saved config files are handled by the shared
`common/phases.rs` `TEXT_REVISION` fix on main (old files without `text_revision` take the
current name and speech defaults from code while keeping numbers/colours); our bosses
display `phase.name` everywhere through the shared brain (`phases::apply_name`, bar and
`phase.speaker`). README lines now carry the single bold name (the italic duplicate removed).

## Only remaining item

- **In-game play-testing.** The ritual and every attack are verified by compilation and unit
  tests only, not yet by play. Worth checking first: rite alignment (`/boss` page vs the altar),
  The Iron Warden's randomized phase-2 rise, and The Deep Stalker's ceiling drop in a low tunnel
  (it probes for a clear spot, but a 2-block tunnel makes it drop from just above).
- Each boss's config header repeats its stats and summon item, and `docs/BOSSES.md` has the
  shared stats table.
