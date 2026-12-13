# Graph Report - just-another-bosses  (2026-12-13)

## Corpus Check
- 50 files · ~69,655 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 1366 nodes · 3361 edges · 65 communities (52 shown, 13 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 146 edges (avg confidence: 0.81)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2452e8b9`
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
- Ctx
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Bosses: every ability
- stomp.rs
- Settings
- souls.rs
- Mod
- gate.rs
- health.rs
- distance
- skeleton/mod.rs
- zombie/mod.rs
- altar_flesh
- speech.rs
- .load
- Wither
- fx.rs
- reset_config.sh
- .start
- lib.rs
- armor.rs
- ServerHost
- Bar
- strikes.rs
- .register_configs
- .living_damage_pre
- Playing
- cadence.rs
- Step
- Step
- State
- .living_heal
- drowned_reset
- PhaseSpec
- ServerHost
- blade_rotation
- State
- Attack
- Move
- Phase
- Outcome
- Step
- helper_nbt

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 177 edges
2. `sound()` - 63 edges
3. `particles()` - 61 edges
4. `lift()` - 60 edges
5. `Rng` - 53 edges
6. `burst()` - 51 edges
7. `points()` - 42 edges
8. `Attack` - 33 edges
9. `Warden` - 31 edges
10. `Zombie` - 31 edges

## Surprising Connections (you probably didn't know these)
- `every_default_config_parses_cleanly()` --calls--> `parse()`  [EXTRACTED]
  src/bosses/mod.rs → src/common/config.rs
- `Skeleton` --references--> `Scaling`  [INFERRED]
  src/bosses/skeleton/mod.rs → src/common/health.rs
- `Warden` --references--> `Scaling`  [INFERRED]
  src/bosses/warden/mod.rs → src/common/health.rs
- `Wither` --references--> `SoulRift`  [INFERRED]
  src/bosses/wither/mod.rs → src/bosses/wither/soul_rift.rs
- `Wither` --references--> `Scaling`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/health.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (65 total, 13 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.05
Nodes (39): with, cache-bin, if-no-files-found, key, name, path, CONFIG, horizontal() (+31 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (36): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+28 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.09
Nodes (20): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+12 more)

### Community 3 - "compendium.rs"
Cohesion: 0.09
Nodes (34): BACK_ICON, BACK_SLOT, blank(), build(), clicked(), closed(), COMMAND, entry_slots() (+26 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.21
Nodes (5): CUE, display_nbt(), lerp(), SWORD_SCALE, SwordThrow

### Community 5 - "steps"
Cohesion: 0.05
Nodes (37): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+29 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.10
Nodes (19): The Bonewright, the Last Archer, The Corrupted, The Dragon's Vigil, The Elder Guardian, Tyrant of the Deep, The Hollow, Undead Lord, The Last Flight, The Lore of the Rift, The Rift (+11 more)

### Community 12 - "soul_tether.rs"
Cohesion: 0.07
Nodes (26): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+18 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.10
Nodes (24): BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME, OWN_NAME (+16 more)

### Community 14 - "phases.rs"
Cohesion: 0.12
Nodes (24): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_size(), BAR_MAX, BAR_PREFIX, BAR_RANGE, DIED, FAIR, FINAL (+16 more)

### Community 15 - "Ctx"
Cohesion: 0.05
Nodes (43): Warden, SonicWave, exhausted(), rise(), SoulBlade, fly(), height(), land() (+35 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.24
Nodes (3): set_immune(), Zombie, clear()

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.05
Nodes (33): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+25 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.08
Nodes (25): Absorb, ABSORB_REACH, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE, FIRST_COOLDOWN (+17 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (18): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+10 more)

### Community 22 - "advancements.rs"
Cohesion: 0.05
Nodes (53): ADVANCEMENTS, create(), ELDER_GUARDIAN, ENDER_DRAGON, every_default_config_parses_cleanly(), ADVANCEMENT, ADVANCEMENT, ADVANCEMENT (+45 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.11
Nodes (18): Advancements, Bosses: every ability, Coming later, Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Souls Power, The arrival (+10 more)

### Community 24 - "stomp.rs"
Cohesion: 0.21
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 26 - "souls.rs"
Cohesion: 0.11
Nodes (24): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take(), ARC (+16 more)

### Community 27 - "Mod"
Cohesion: 0.13
Nodes (3): is_helper(), is_player(), Mod

### Community 28 - "gate.rs"
Cohesion: 0.08
Nodes (24): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, JSON, notice(), NOTICE_EVERY, player_worthy() (+16 more)

### Community 29 - "health.rs"
Cohesion: 0.11
Nodes (22): config_text(), config_text(), config_text(), an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, config(), default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE (+14 more)

### Community 30 - "distance"
Cohesion: 0.08
Nodes (18): Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp, METEOR_GLOW (+10 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.08
Nodes (23): ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS, BREAK_LINES (+15 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (43): ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE, DEATH_FLESH (+35 more)

### Community 33 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 34 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 35 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 36 - "Wither"
Cohesion: 0.23
Nodes (3): Settings, Wither, clear_size()

### Community 37 - "fx.rs"
Cohesion: 0.06
Nodes (43): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+35 more)

### Community 40 - "lib.rs"
Cohesion: 0.13
Nodes (4): Boss, BossKey, SWEEP_EVERY, Tracker

### Community 41 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 42 - "ServerHost"
Cohesion: 0.22
Nodes (11): apply_name(), flush_pending(), mark_phase(), pending(), Prelude, raise(), Rise, saved_phase() (+3 more)

### Community 43 - "Bar"
Cohesion: 0.22
Nodes (7): Bar, color(), display_name(), load_all(), Phase, phase_shares_are_scaled_to_add_up_to_the_whole(), sweep_bars()

### Community 44 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 47 - "Playing"
Cohesion: 0.36
Nodes (3): Layer, layer(), Playing

### Community 48 - "cadence.rs"
Cohesion: 0.43
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 52 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 55 - "PhaseSpec"
Cohesion: 0.33
Nodes (5): PHASES, PHASES, PHASES, PHASES, PhaseSpec

### Community 56 - "ServerHost"
Cohesion: 0.33
Nodes (8): armored(), consume_altar(), face(), flesh_start(), start_spawning(), tick_rites(), weapon(), worn_down()

### Community 57 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

### Community 58 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 59 - "Attack"
Cohesion: 0.33
Nodes (5): State, Attacking, Dead, Idle, Attack

### Community 60 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 61 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Aim, Done, Fall, Return

### Community 62 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 63 - "Step"
Cohesion: 0.67
Nodes (3): Step, Lunge, WindUp

## Knowledge Gaps
- **49 isolated node(s):** `mod-just-another-bosses`, `Idle`, `Recovering`, `Rising`, `Dead` (+44 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 505 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `config.rs`, `soul_meteor_barrage.rs`, `soul_rift.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `stomp.rs`, `souls.rs`, `health.rs`, `distance`, `skeleton/mod.rs`, `zombie/mod.rs`, `Wither`, `.start`, `lib.rs`, `armor.rs`, `Bar`, `ServerHost`?**
  _High betweenness centrality (0.245) - this node is a cross-community bridge._
- **Are the 43 inferred relationships involving `lift()` (e.g. with `.tick()` and `.charge()`) actually correct?**
  _`lift()` has 43 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Idle`, `Recovering` to the rest of the system?**
  _49 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05384150030248034 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Ctx` to `config.rs`, `soul_meteor_barrage.rs`, `soul_rift.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `stomp.rs`, `gate.rs`, `distance`, `skeleton/mod.rs`, `zombie/mod.rs`, `Wither`, `.start`, `cadence.rs`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05758582502768549 - nodes in this community are weakly interconnected._
- **Why does `lift()` connect `Ctx` to `config.rs`, `soul_meteor_barrage.rs`, `soul_rift.rs`, `zombie/mod.rs`, `fx.rs`, `armor.rs`, `soul_tether.rs`, `wither/mod.rs`, `soul_whirl.rs`, `wither/rebirth.rs`, `soul_blade.rs`, `soul_rend.rs`, `stomp.rs`, `souls.rs`, `distance`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._