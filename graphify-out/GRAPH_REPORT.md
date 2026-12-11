# Graph Report - just-another-bosses  (2026-12-12)

## Corpus Check
- 49 files · ~67,573 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 1315 nodes · 2875 edges · 58 communities (48 shown, 10 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 144 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `efd64444`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- soul_rift.rs
- compendium.rs
- sword_throw.rs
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
- sound
- soul_whirl.rs
- Zombie
- rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Wither
- stomp.rs
- Warden
- souls.rs
- lib.rs
- gate.rs
- health.rs
- boss.rs
- fx.rs
- zombie/mod.rs
- ServerHost
- speech.rs
- Ctx
- minis.rs
- warden/rebirth.rs
- reset_config.sh
- Rng
- dash.rs
- lift
- Progress
- .tick
- Mutex
- .tick
- distance
- .tick
- Step
- Step
- ServerHost
- Attack
- meteor.rs
- tick_spawning
- SoulBlade
- ServerHost
- blade_rotation

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 166 edges
2. `lift()` - 60 edges
3. `Rng` - 51 edges
4. `Attack` - 33 edges
5. `Zombie` - 31 edges
6. `distance()` - 31 edges
7. `Warden` - 31 edges
8. `BossAdvancement` - 30 edges
9. `Mod` - 30 edges
10. `Progress` - 29 edges

## Surprising Connections (you probably didn't know these)
- `Zombie` --references--> `Scaling`  [INFERRED]
  src/bosses/zombie/mod.rs → src/common/health.rs
- `grant()` --calls--> `distance()`  [INFERRED]
  src/common/advancements.rs → src/common/boss.rs
- `granted()` --calls--> `distance()`  [INFERRED]
  src/common/souls_power.rs → src/common/boss.rs
- `exhausted()` --calls--> `lift()`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/boss.rs
- `rise()` --calls--> `lift()`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/health.rs -> src/common/health.rs`
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (58 total, 10 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.08
Nodes (28): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp() (+20 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (44): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+36 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.06
Nodes (30): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+22 more)

### Community 3 - "compendium.rs"
Cohesion: 0.09
Nodes (34): BACK_ICON, BACK_SLOT, blank(), build(), clicked(), closed(), COMMAND, entry_slots() (+26 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.13
Nodes (10): CUE, display_nbt(), lerp(), Phase, Aim, Done, Fall, Return (+2 more)

### Community 5 - "steps"
Cohesion: 0.05
Nodes (42): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+34 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.10
Nodes (18): The Corrupted, The Dragon's Vigil, The Elder Guardian, Tyrant of the Deep, The Hollow, Undead Lord, The Last Flight, The Lore of the Rift, The Rift, The Seal (+10 more)

### Community 12 - "soul_tether.rs"
Cohesion: 0.08
Nodes (24): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+16 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (43): BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, exhausted(), FIRST_COOLDOWN, KIND, Move (+35 more)

### Community 14 - "phases.rs"
Cohesion: 0.06
Nodes (49): PHASES, PHASES, PHASES, a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX (+41 more)

### Community 15 - "sound"
Cohesion: 0.24
Nodes (8): SoulRift, show(), burst(), line(), particles(), sound(), chest(), spend()

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.18
Nodes (3): set_immune(), Settings, Zombie

### Community 18 - "rebirth.rs"
Cohesion: 0.06
Nodes (28): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+20 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.05
Nodes (33): Absorb, ABSORB_REACH, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE, FIRST_COOLDOWN (+25 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 22 - "advancements.rs"
Cohesion: 0.05
Nodes (54): ADVANCEMENTS, create(), ELDER_GUARDIAN, ENDER_DRAGON, ADVANCEMENT, ADVANCEMENT, ADVANCEMENT, is_marked() (+46 more)

### Community 23 - "Wither"
Cohesion: 0.11
Nodes (17): Advancements, Bosses: every ability, Coming later, Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Souls Power, The arrival (+9 more)

### Community 24 - "stomp.rs"
Cohesion: 0.19
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.05
Nodes (10): forget_rites(), Boss, is_fx(), is_helper(), BossKey, is_player(), load_config(), Mod (+2 more)

### Community 28 - "gate.rs"
Cohesion: 0.17
Nodes (15): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, JSON, notice(), NOTICE_EVERY, player_worthy() (+7 more)

### Community 29 - "health.rs"
Cohesion: 0.12
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 30 - "boss.rs"
Cohesion: 0.16
Nodes (10): a_guard_holds_toward_the_blow_or_up(), block(), BREAK_INSET, break_path(), faces(), guarding(), guarding_against(), keeps_items() (+2 more)

### Community 31 - "fx.rs"
Cohesion: 0.16
Nodes (18): block_display(), compound(), DIMENSIONS, float(), floats(), HELPERS, item_display(), item_display_of() (+10 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (34): ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE, DEATH_FLESH (+26 more)

### Community 33 - "ServerHost"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), on_item(), ritual_lightning(), tick_offerings()

### Community 34 - "speech.rs"
Cohesion: 0.16
Nodes (22): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take(), a_line_splits_into_big_text_and_chat() (+14 more)

### Community 35 - "Ctx"
Cohesion: 0.22
Nodes (5): Meteor, Tuning, .ATTACK_TEXT, .BOSS_TEXT, Ctx

### Community 36 - "minis.rs"
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 37 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 39 - "Rng"
Cohesion: 0.18
Nodes (6): key, orbit(), Settings, ground(), Settings, Rng

### Community 40 - "dash.rs"
Cohesion: 0.20
Nodes (8): Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp, blocked_by_unbreakable()

### Community 41 - "lift"
Cohesion: 0.29
Nodes (3): Settings, SoulWhirl, lift()

### Community 43 - "Progress"
Cohesion: 0.13
Nodes (10): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, Progress, Done (+2 more)

### Community 44 - ".tick"
Cohesion: 0.21
Nodes (5): add(), lerp(), orbit(), Rebirth, smooth()

### Community 45 - "Mutex"
Cohesion: 0.22
Nodes (8): DeathBurst, DEATHS, IMMUNE, Offering, OFFERINGS, PENDING, Spawning, SPAWNING

### Community 46 - ".tick"
Cohesion: 0.29
Nodes (4): shield_stack(), SoulTether, discard_helper(), summon_helper()

### Community 48 - ".tick"
Cohesion: 0.33
Nodes (4): Settings, SoulRend, points(), ring()

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - "ServerHost"
Cohesion: 0.33
Nodes (6): discard_all(), discard_unused(), helpers(), sweep(), sweep_dimensions(), sweep_near_players()

### Community 52 - "Attack"
Cohesion: 0.14
Nodes (11): State, Attacking, Dead, Idle, Recovering, Rising, State, Attacking (+3 more)

### Community 54 - "tick_spawning"
Cohesion: 0.40
Nodes (4): drowned_reset(), flesh_target(), summon_nbt(), tick_spawning()

### Community 56 - "ServerHost"
Cohesion: 0.24
Nodes (9): armored(), consume_altar(), face(), flesh_start(), start_spawning(), tick_deaths(), tick_rites(), weapon() (+1 more)

### Community 57 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

## Knowledge Gaps
- **49 isolated node(s):** `Idle`, `Dead`, `Running`, `Done`, `Number` (+44 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 495 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `sound`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `stomp.rs`, `Warden`, `souls.rs`, `lib.rs`, `health.rs`, `boss.rs`, `zombie/mod.rs`, `Rng`, `dash.rs`, `lift`, `Progress`, `.tick`, `distance`, `.tick`, `Attack`, `meteor.rs`, `SoulBlade`, `ServerHost`?**
  _High betweenness centrality (0.256) - this node is a cross-community bridge._
- **Are the 43 inferred relationships involving `lift()` (e.g. with `.tick()` and `.charge()`) actually correct?**
  _`lift()` has 43 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Idle`, `Dead`, `Running` to the rest of the system?**
  _49 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08246225319396051 - nodes in this community are weakly interconnected._
- **Why does `key` connect `Rng` to `.tick`, `lift`, `steps`, `phases.rs`?**
  _High betweenness centrality (0.067) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05519480519480519 - nodes in this community are weakly interconnected._
- **Why does `with` connect `steps` to `Rng`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._