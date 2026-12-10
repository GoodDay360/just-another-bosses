# Graph Report - just-another-bosses  (2026-12-10)

## Corpus Check
- 36 files · ~43,402 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 891 nodes · 1981 edges · 34 communities (29 shown, 5 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 98 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4701bd5c`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- soul_rend.rs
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
- speech.rs
- SoulRift
- Wither
- health.rs
- armor.rs
- souls.rs
- lib.rs
- boss.rs
- Ctx
- Step
- strikes.rs
- Step
- blade_rotation

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 94 edges
2. `lift()` - 42 edges
3. `sound()` - 35 edges
4. `Rng` - 34 edges
5. `particles()` - 30 edges
6. `burst()` - 28 edges
7. `Wither` - 26 edges
8. `Mod` - 25 edges
9. `points()` - 22 edges
10. `SoulRift` - 19 edges

## Surprising Connections (you probably didn't know these)
- `Wither` --references--> `SoulRift`  [INFERRED]
  src/bosses/wither/mod.rs → src/bosses/wither/soul_rift.rs
- `Wither` --references--> `Scaling`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/health.rs
- `SoulMeteorBarrage` --references--> `Refund`  [INFERRED]
  src/bosses/wither/soul_meteor_barrage.rs → src/common/souls.rs
- `fly()` --references--> `Particles`  [INFERRED]
  src/bosses/wither/soul_meteor_barrage.rs → src/common/fx.rs
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (34 total, 5 thin omitted)

### Community 0 - "soul_rend.rs"
Cohesion: 0.08
Nodes (18): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+10 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (40): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+32 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.08
Nodes (20): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+12 more)

### Community 3 - "gate.rs"
Cohesion: 0.06
Nodes (44): ADVANCEMENTS, ELDER_GUARDIAN, ENDER_DRAGON, every_default_config_parses_cleanly(), WARDEN, ADVANCEMENT, BACKGROUND, BossAdvancement (+36 more)

### Community 4 - "config.rs"
Cohesion: 0.07
Nodes (30): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp() (+22 more)

### Community 5 - "steps"
Cohesion: 0.04
Nodes (43): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GH_TOKEN (+35 more)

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
Nodes (39): BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move, Barrage (+31 more)

### Community 14 - "phases.rs"
Cohesion: 0.05
Nodes (49): PHASES, Wither, Rebirth, current(), clear(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size() (+41 more)

### Community 15 - "Boss"
Cohesion: 0.12
Nodes (21): block_display(), compound(), DIMENSIONS, discard_all(), discard_unused(), float(), floats(), helpers() (+13 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, SWORD, a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "fx.rs"
Cohesion: 0.08
Nodes (31): exhausted(), rise(), SoulBlade, land(), spend_souls(), summon_meteor(), SoulRend, orbit() (+23 more)

### Community 18 - "rebirth.rs"
Cohesion: 0.05
Nodes (32): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+24 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "armor.rs"
Cohesion: 0.18
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 21 - "speech.rs"
Cohesion: 0.27
Nodes (14): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+6 more)

### Community 22 - "SoulRift"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 23 - "Wither"
Cohesion: 0.18
Nodes (10): Advancements, Bosses: every ability, Coming later, Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, The Ender Dragon's seal, The fight (+2 more)

### Community 24 - "health.rs"
Cohesion: 0.13
Nodes (17): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count() (+9 more)

### Community 25 - "armor.rs"
Cohesion: 0.67
Nodes (3): Step, Lunge, WindUp

### Community 26 - "souls.rs"
Cohesion: 0.14
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (13): configs(), create(), Boss, is_fx(), is_helper(), is_boss(), shrugs_off(), no_loot() (+5 more)

### Community 28 - "boss.rs"
Cohesion: 0.15
Nodes (9): a_guard_holds_toward_the_blow_or_up(), Attack, block(), distance(), faces(), guarding(), guarding_against(), NEAR_WEIGHT_BLOCKS (+1 more)

### Community 31 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 32 - "strikes.rs"
Cohesion: 0.27
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 33 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 34 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

## Knowledge Gaps
- **28 isolated node(s):** `mod-just-another-bosses`, `Barrage`, `Blade`, `Rend`, `Whirl` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 348 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `fx.rs` to `soul_rend.rs`, `soul_meteor_barrage.rs`, `soul_rift.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `soul_whirl.rs`, `soul_blade.rs`, `armor.rs`, `health.rs`, `souls.rs`, `lib.rs`, `boss.rs`?**
  _High betweenness centrality (0.188) - this node is a cross-community bridge._
- **Are the 31 inferred relationships involving `lift()` (e.g. with `exhausted()` and `rise()`) actually correct?**
  _`lift()` has 31 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Barrage`, `Blade` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_rend.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08 - nodes in this community are weakly interconnected._
- **Why does `key` connect `steps` to `soul_tether.rs`, `phases.rs`?**
  _High betweenness centrality (0.081) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05551020408163265 - nodes in this community are weakly interconnected._
- **Should `soul_rift.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08333333333333333 - nodes in this community are weakly interconnected._