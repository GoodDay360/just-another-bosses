# Graph Report - just-another-bosses  (2026-12-10)

## Corpus Check
- 37 files · ~44,582 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 912 nodes · 1967 edges · 40 communities (33 shown, 7 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 100 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `b02c38d7`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- advancements.rs
- soul_meteor_barrage.rs
- soul_rift.rs
- gate.rs
- config.rs
- steps
- Just Another Bosses
- The Lore of the Rift
- build.sh
- .claude/CLAUDE.md
- play.sh
- mod-just-another-bosses
- soul_tether.rs
- wither/mod.rs
- phases.rs
- Boss
- soul_whirl.rs
- fx.rs
- rebirth.rs
- soul_blade.rs
- armor.rs
- soul_rend.rs
- speech.rs
- Wither
- health.rs
- damage.rs
- souls.rs
- lib.rs
- boss.rs
- kills.rs
- common/mod.rs
- Step
- strikes.rs
- Step
- blade_rotation
- Outcome
- cadence.rs
- Step
- star_nbt

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 95 edges
2. `lift()` - 42 edges
3. `Rng` - 34 edges
4. `sound()` - 32 edges
5. `particles()` - 28 edges
6. `Wither` - 27 edges
7. `Mod` - 26 edges
8. `burst()` - 26 edges
9. `points()` - 21 edges
10. `SoulRift` - 19 edges

## Surprising Connections (you probably didn't know these)
- `create()` --references--> `Boss`  [EXTRACTED]
  src/bosses/mod.rs → src/common/boss.rs
- `Wither` --references--> `SoulRift`  [INFERRED]
  src/bosses/wither/mod.rs → src/bosses/wither/soul_rift.rs
- `Wither` --references--> `Scaling`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/health.rs
- `fly()` --references--> `Particles`  [INFERRED]
  src/bosses/wither/soul_meteor_barrage.rs → src/common/fx.rs
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (40 total, 7 thin omitted)

### Community 0 - "advancements.rs"
Cohesion: 0.11
Nodes (20): ADVANCEMENTS, create(), ELDER_GUARDIAN, ENDER_DRAGON, WARDEN, ADVANCEMENT, BACKGROUND, BossAdvancement (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (39): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+31 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.09
Nodes (20): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+12 more)

### Community 3 - "gate.rs"
Cohesion: 0.12
Nodes (26): ALWAYS, done(), DRAGON, DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, JSON (+18 more)

### Community 4 - "config.rs"
Cohesion: 0.09
Nodes (26): key, Settings, Settings, Settings, Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp() (+18 more)

### Community 5 - "steps"
Cohesion: 0.05
Nodes (42): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+34 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.11
Nodes (16): The Corrupted, The Dragon's Vigil, The Elder Guardian, Tyrant of the Deep, The Last Flight, The Lore of the Rift, The Rift, The Seal, The Undying (+8 more)

### Community 12 - "soul_tether.rs"
Cohesion: 0.07
Nodes (25): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (42): BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move, Barrage (+34 more)

### Community 14 - "phases.rs"
Cohesion: 0.06
Nodes (46): PHASES, a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+38 more)

### Community 15 - "Boss"
Cohesion: 0.13
Nodes (22): block_display(), compound(), DIMENSIONS, discard_all(), discard_unused(), float(), floats(), helpers() (+14 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "fx.rs"
Cohesion: 0.07
Nodes (33): exhausted(), Rebirth, SoulBlade, land(), SoulMeteorBarrage, spend_souls(), summon_meteor(), SoulRend (+25 more)

### Community 18 - "rebirth.rs"
Cohesion: 0.07
Nodes (28): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+20 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "armor.rs"
Cohesion: 0.18
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 21 - "soul_rend.rs"
Cohesion: 0.09
Nodes (18): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+10 more)

### Community 22 - "speech.rs"
Cohesion: 0.26
Nodes (15): tick_pending(), a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near() (+7 more)

### Community 23 - "Wither"
Cohesion: 0.18
Nodes (10): Advancements, Bosses: every ability, Coming later, Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, The Ender Dragon's seal, The fight (+2 more)

### Community 24 - "health.rs"
Cohesion: 0.13
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 25 - "damage.rs"
Cohesion: 0.24
Nodes (4): AURA_KIND, Kind, Physical, Soul

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (9): Boss, is_helper(), request(), BossKey, is_player(), load_config(), Mod, SWEEP_EVERY (+1 more)

### Community 28 - "boss.rs"
Cohesion: 0.16
Nodes (8): a_guard_holds_toward_the_blow_or_up(), block(), distance(), faces(), guarding(), guarding_against(), NEAR_WEIGHT_BLOCKS, REPEAT_TARGET_WEIGHT

### Community 29 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 31 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 32 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 33 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 34 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

### Community 35 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 36 - "cadence.rs"
Cohesion: 0.43
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 37 - "Step"
Cohesion: 0.67
Nodes (3): Step, Lunge, WindUp

## Knowledge Gaps
- **28 isolated node(s):** `mod-just-another-bosses`, `Barrage`, `Blade`, `Rend`, `Whirl` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 355 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `fx.rs` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `soul_whirl.rs`, `soul_blade.rs`, `armor.rs`, `soul_rend.rs`, `health.rs`, `souls.rs`, `lib.rs`, `boss.rs`?**
  _High betweenness centrality (0.195) - this node is a cross-community bridge._
- **Are the 31 inferred relationships involving `lift()` (e.g. with `exhausted()` and `rise()`) actually correct?**
  _`lift()` has 31 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Barrage`, `Blade` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `advancements.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11396011396011396 - nodes in this community are weakly interconnected._
- **Why does `key` connect `config.rs` to `soul_tether.rs`, `steps`, `phases.rs`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05735430157261795 - nodes in this community are weakly interconnected._
- **Why does `with` connect `steps` to `config.rs`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._