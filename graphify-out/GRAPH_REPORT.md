# Graph Report - just-another-bosses  (2026-12-11)

## Corpus Check
- 43 files · ~53,011 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 1063 nodes · 2219 edges · 46 communities (34 shown, 12 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 110 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `30b79d54`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- speech.rs
- soul_meteor_barrage.rs
- soul_rift.rs
- Warden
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
- gate.rs
- soul_whirl.rs
- fx.rs
- rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Wither
- health.rs
- Attack
- Rng
- lib.rs
- SoulWhirl
- souls.rs
- minis.rs
- strikes.rs
- Step
- .start
- Outcome
- Step
- warden/rebirth.rs
- reset_config.sh
- boss.rs
- Ctx
- SoulRend
- cadence.rs
- State
- .start

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 118 edges
2. `lift()` - 47 edges
3. `Rng` - 38 edges
4. `Warden` - 31 edges
5. `Wither` - 27 edges
6. `Mod` - 26 edges
7. `sound()` - 22 edges
8. `Attack` - 21 edges
9. `Progress` - 20 edges
10. `burst()` - 20 edges

## Surprising Connections (you probably didn't know these)
- `SoulRend` --references--> `Refund`  [INFERRED]
  src/bosses/wither/soul_rend.rs → src/common/souls.rs
- `Wither` --references--> `SoulRift`  [INFERRED]
  src/bosses/wither/mod.rs → src/bosses/wither/soul_rift.rs
- `Wither` --references--> `Scaling`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/health.rs
- `fly()` --references--> `Particles`  [INFERRED]
  src/bosses/wither/soul_meteor_barrage.rs → src/common/fx.rs
- `Warden` --references--> `Scaling`  [INFERRED]
  src/bosses/warden/mod.rs → src/common/health.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 1-file cycle: `src/common/health.rs -> src/common/health.rs`

## Communities (46 total, 12 thin omitted)

### Community 0 - "speech.rs"
Cohesion: 0.27
Nodes (14): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+6 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.05
Nodes (43): key, BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL (+35 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.09
Nodes (20): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+12 more)

### Community 4 - "config.rs"
Cohesion: 0.12
Nodes (21): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+13 more)

### Community 5 - "steps"
Cohesion: 0.05
Nodes (42): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+34 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.11
Nodes (17): The Corrupted, The Dragon's Vigil, The Elder Guardian, Tyrant of the Deep, The Last Flight, The Lore of the Rift, The Rift, The Seal, The Undying (+9 more)

### Community 12 - "soul_tether.rs"
Cohesion: 0.07
Nodes (25): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (43): BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, exhausted(), FIRST_COOLDOWN, KIND, Move (+35 more)

### Community 14 - "phases.rs"
Cohesion: 0.06
Nodes (48): PHASES, PHASES, a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX (+40 more)

### Community 15 - "gate.rs"
Cohesion: 0.17
Nodes (15): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, JSON, notice(), NOTICE_EVERY, player_worthy() (+7 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, SWORD, a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "fx.rs"
Cohesion: 0.06
Nodes (43): Rebirth, land(), summon_meteor(), SoulRift, star_nbt(), SoulTether, show(), lift() (+35 more)

### Community 18 - "rebirth.rs"
Cohesion: 0.05
Nodes (32): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+24 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.06
Nodes (36): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+28 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.05
Nodes (33): Absorb, ABSORB_REACH, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE, FIRST_COOLDOWN (+25 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.09
Nodes (17): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+9 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (46): ADVANCEMENTS, ELDER_GUARDIAN, ENDER_DRAGON, ADVANCEMENT, ADVANCEMENT, BACKGROUND, bonus_line(), BossAdvancement (+38 more)

### Community 23 - "Wither"
Cohesion: 0.15
Nodes (12): Advancements, Bosses: every ability, Coming later, Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Souls Power, The Ender Dragon's seal (+4 more)

### Community 24 - "health.rs"
Cohesion: 0.09
Nodes (27): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+19 more)

### Community 25 - "Attack"
Cohesion: 0.13
Nodes (11): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, Attack, Progress (+3 more)

### Community 26 - "Rng"
Cohesion: 0.36
Nodes (3): Rng, same_seed_same_sequence(), unit_stays_in_range()

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (7): is_helper(), BossKey, is_player(), load_config(), Mod, SWEEP_EVERY, Tracker

### Community 29 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 30 - "minis.rs"
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 31 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 32 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 34 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 35 - "Step"
Cohesion: 0.67
Nodes (3): Step, Lunge, WindUp

### Community 37 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 39 - "boss.rs"
Cohesion: 0.17
Nodes (9): create(), a_guard_holds_toward_the_blow_or_up(), block(), Boss, faces(), guarding(), guarding_against(), NEAR_WEIGHT_BLOCKS (+1 more)

### Community 41 - "SoulRend"
Cohesion: 0.27
Nodes (4): lunge_ticks(), Settings, SoulRend, ground()

### Community 43 - "cadence.rs"
Cohesion: 0.43
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 44 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

## Knowledge Gaps
- **36 isolated node(s):** `mod-just-another-bosses`, `Barrage`, `Blade`, `Rend`, `Whirl` (+31 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 420 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `Warden`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `soul_whirl.rs`, `fx.rs`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `health.rs`, `Attack`, `lib.rs`, `SoulWhirl`, `souls.rs`, `.start`, `boss.rs`, `SoulRend`, `.start`?**
  _High betweenness centrality (0.191) - this node is a cross-community bridge._
- **Are the 34 inferred relationships involving `lift()` (e.g. with `.tick()` and `.charge()`) actually correct?**
  _`lift()` has 34 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Barrage`, `Blade` to the rest of the system?**
  _36 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05064935064935065 - nodes in this community are weakly interconnected._
- **Why does `lift()` connect `fx.rs` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `warden/rebirth.rs`, `boss.rs`, `SoulRend`, `soul_tether.rs`, `wither/mod.rs`, `.start`, `soul_whirl.rs`, `rebirth.rs`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Attack`, `SoulWhirl`, `souls.rs`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Wither` (e.g. with `SoulRift` and `Scaling`) actually correct?**
  _`Wither` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `soul_rift.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08695652173913043 - nodes in this community are weakly interconnected._