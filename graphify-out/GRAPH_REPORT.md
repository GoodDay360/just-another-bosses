# Graph Report - just-another-bosses  (2026-12-11)

## Corpus Check
- 43 files · ~52,766 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 1062 nodes · 2214 edges · 33 communities (26 shown, 7 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 108 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `098ae219`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- speech.rs
- soul_meteor_barrage.rs
- soul_rift.rs
- Ctx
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
- armor.rs
- advancements.rs
- Wither
- health.rs
- soul_rend.rs
- State
- lib.rs
- helper_nbt
- souls.rs
- warden/rebirth.rs
- reset_config.sh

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

## Communities (33 total, 7 thin omitted)

### Community 0 - "speech.rs"
Cohesion: 0.09
Nodes (28): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), DAMAGE_SHARE, forget(), is_mini() (+20 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.05
Nodes (43): key, BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL (+35 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.06
Nodes (32): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+24 more)

### Community 3 - "Ctx"
Cohesion: 0.07
Nodes (18): create(), Settings, Warden, lunge_ticks(), Settings, SoulRend, ground(), a_guard_holds_toward_the_blow_or_up() (+10 more)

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
Nodes (16): The Corrupted, The Dragon's Vigil, The Elder Guardian, Tyrant of the Deep, The Last Flight, The Lore of the Rift, The Rift, The Seal, The Undying (+8 more)

### Community 12 - "soul_tether.rs"
Cohesion: 0.08
Nodes (25): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (44): BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, exhausted(), FIRST_COOLDOWN, KIND, Move (+36 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (46): PHASES, PHASES, a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), BAR_MAX, BAR_PREFIX, BAR_RANGE (+38 more)

### Community 15 - "gate.rs"
Cohesion: 0.17
Nodes (15): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, JSON, notice(), NOTICE_EVERY, player_worthy() (+7 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.06
Nodes (34): HILT_OFFSET, SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG (+26 more)

### Community 17 - "fx.rs"
Cohesion: 0.07
Nodes (43): land(), summon_meteor(), SoulRift, star_nbt(), SoulTether, show(), lift(), block_display() (+35 more)

### Community 18 - "rebirth.rs"
Cohesion: 0.05
Nodes (33): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+25 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.06
Nodes (36): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+28 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.07
Nodes (25): Absorb, ABSORB_REACH, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE, FIRST_COOLDOWN (+17 more)

### Community 21 - "armor.rs"
Cohesion: 0.18
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (46): ADVANCEMENTS, ELDER_GUARDIAN, ENDER_DRAGON, ADVANCEMENT, ADVANCEMENT, BACKGROUND, bonus_line(), BossAdvancement (+38 more)

### Community 23 - "Wither"
Cohesion: 0.15
Nodes (12): Advancements, Bosses: every ability, Coming later, Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Souls Power, The Ender Dragon's seal (+4 more)

### Community 24 - "health.rs"
Cohesion: 0.09
Nodes (27): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+19 more)

### Community 25 - "soul_rend.rs"
Cohesion: 0.05
Nodes (31): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, CONFIG, CRASH_KNOCKBACK (+23 more)

### Community 26 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (7): is_helper(), BossKey, is_player(), load_config(), Mod, SWEEP_EVERY, Tracker

### Community 29 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 37 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

## Knowledge Gaps
- **36 isolated node(s):** `MobBoss`, `MiniBoss`, `MajorBoss`, `FinalBoss`, `mod-just-another-bosses` (+31 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 419 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `soul_whirl.rs`, `fx.rs`, `soul_blade.rs`, `warden/mod.rs`, `armor.rs`, `health.rs`, `soul_rend.rs`, `lib.rs`, `souls.rs`?**
  _High betweenness centrality (0.246) - this node is a cross-community bridge._
- **Are the 34 inferred relationships involving `lift()` (e.g. with `.tick()` and `.charge()`) actually correct?**
  _`lift()` has 34 INFERRED edges - model-reasoned connections that need verification._
- **What connects `MobBoss`, `MiniBoss`, `MajorBoss` to the rest of the system?**
  _36 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `speech.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08780487804878048 - nodes in this community are weakly interconnected._
- **Why does `lift()` connect `fx.rs` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `Ctx`, `warden/rebirth.rs`, `soul_tether.rs`, `wither/mod.rs`, `soul_whirl.rs`, `rebirth.rs`, `soul_blade.rs`, `armor.rs`, `soul_rend.rs`, `souls.rs`?**
  _High betweenness centrality (0.059) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Wither` (e.g. with `SoulRift` and `Scaling`) actually correct?**
  _`Wither` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05064935064935065 - nodes in this community are weakly interconnected._