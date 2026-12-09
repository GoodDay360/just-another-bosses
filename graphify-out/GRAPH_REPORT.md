# Graph Report - just-another-bosses  (2026-12-10)

## Corpus Check
- 34 files · ~41,529 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 840 nodes · 1755 edges · 29 communities (24 shown, 5 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 90 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Ctx
- soul_meteor_barrage.rs
- soul_rift.rs
- gate.rs
- config.rs
- Just Another Bosses
- Just Another Bosses
- build.sh
- .claude/CLAUDE.md
- play.sh
- mod-just-another-bosses
- soul_tether.rs
- wither/mod.rs
- phases.rs
- soul_whirl.rs
- fx.rs
- rebirth.rs
- soul_blade.rs
- speech.rs
- Wither
- health.rs
- armor.rs
- souls.rs
- lib.rs
- Step
- strikes.rs
- Step
- blade_rotation

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 94 edges
2. `lift()` - 42 edges
3. `Rng` - 34 edges
4. `Wither` - 26 edges
5. `Mod` - 25 edges
6. `SoulRift` - 19 edges
7. `Attack` - 17 edges
8. `Progress` - 15 edges
9. `Values` - 15 edges
10. `sound()` - 15 edges

## Surprising Connections (you probably didn't know these)
- `Wither` --references--> `SoulRift`  [INFERRED]
  src/bosses/wither/mod.rs → src/bosses/wither/soul_rift.rs
- `Wither` --references--> `Scaling`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/health.rs
- `exhausted()` --calls--> `lift()`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/boss.rs
- `rise()` --calls--> `lift()`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/boss.rs
- `SoulMeteorBarrage` --references--> `Refund`  [INFERRED]
  src/bosses/wither/soul_meteor_barrage.rs → src/common/souls.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (29 total, 5 thin omitted)

### Community 0 - "Ctx"
Cohesion: 0.05
Nodes (39): spend_souls(), CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK (+31 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (42): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+34 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.06
Nodes (30): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+22 more)

### Community 3 - "gate.rs"
Cohesion: 0.06
Nodes (44): ADVANCEMENTS, create(), ELDER_GUARDIAN, ENDER_DRAGON, WARDEN, ADVANCEMENT, BACKGROUND, BossAdvancement (+36 more)

### Community 4 - "config.rs"
Cohesion: 0.12
Nodes (21): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+13 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "Just Another Bosses"
Cohesion: 0.29
Nodes (6): Building, Configuration, Just Another Bosses, Server-side only, The Corrupted, The Rift

### Community 12 - "soul_tether.rs"
Cohesion: 0.07
Nodes (26): CALL, CONFIG, ground(), GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH (+18 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (43): BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, exhausted(), FIRST_COOLDOWN, KIND, Move (+35 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (47): PHASES, a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+39 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "fx.rs"
Cohesion: 0.06
Nodes (36): add(), lerp(), orbit(), Rebirth, smooth(), Settings, SoulBlade, SoulTether (+28 more)

### Community 18 - "rebirth.rs"
Cohesion: 0.06
Nodes (28): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+20 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 21 - "speech.rs"
Cohesion: 0.16
Nodes (19): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), a_line_splits_into_big_text_and_chat(), at(), color() (+11 more)

### Community 23 - "Wither"
Cohesion: 0.18
Nodes (10): Advancements, Bosses: every ability, Coming later, Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, The Ender Dragon's seal, The fight (+2 more)

### Community 24 - "health.rs"
Cohesion: 0.13
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 25 - "armor.rs"
Cohesion: 0.17
Nodes (8): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, show(), TOUGHNESS_MODIFIER

### Community 26 - "souls.rs"
Cohesion: 0.13
Nodes (18): ARC, BIG_HEAL, chest(), Event, Heal, Hit, FLIGHT, forget() (+10 more)

### Community 27 - "lib.rs"
Cohesion: 0.05
Nodes (14): discard_all(), discard_unused(), helpers(), is_fx(), sweep(), sweep_dimensions(), sweep_near_players(), request() (+6 more)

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

## Knowledge Gaps
- **28 isolated node(s):** `Barrage`, `Blade`, `Whirl`, `Rend`, `Idle` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 316 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `gate.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `soul_whirl.rs`, `fx.rs`, `soul_blade.rs`, `health.rs`, `armor.rs`, `souls.rs`, `lib.rs`?**
  _High betweenness centrality (0.227) - this node is a cross-community bridge._
- **Are the 31 inferred relationships involving `lift()` (e.g. with `exhausted()` and `rise()`) actually correct?**
  _`lift()` has 31 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Barrage`, `Blade`, `Whirl` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Ctx` be split into smaller, more focused modules?**
  _Cohesion score 0.05189189189189189 - nodes in this community are weakly interconnected._
- **Why does `lift()` connect `fx.rs` to `Ctx`, `soul_meteor_barrage.rs`, `soul_rift.rs`, `soul_tether.rs`, `wither/mod.rs`, `soul_whirl.rs`, `rebirth.rs`, `soul_blade.rs`, `armor.rs`, `souls.rs`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Wither` (e.g. with `SoulRift` and `Scaling`) actually correct?**
  _`Wither` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05589225589225589 - nodes in this community are weakly interconnected._