# Graph Report - just-another-bosses  (2026-12-13)

## Corpus Check
- 51 files · ~73,276 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 1435 nodes · 3352 edges · 80 communities (66 shown, 14 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 148 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1942fd58`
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
- particles
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Bosses: every ability
- Skeleton
- arrow_rain.rs
- souls.rs
- lib.rs
- gate.rs
- Cadence
- boss.rs
- skeleton/mod.rs
- zombie/mod.rs
- altar_flesh
- warden/rebirth.rs
- .load
- Wither
- fx.rs
- reset_config.sh
- sound
- Warden
- armor.rs
- ServerHost
- Settings
- strikes.rs
- scales
- .tick
- Playing
- Progress
- Step
- Step
- discard_helper
- Ctx
- State
- Step
- Scaling
- ServerHost
- blade_rotation
- State
- Settings
- Move
- tick_spawning
- Outcome
- Step
- .tick
- health.rs
- lift
- souls_power.rs
- BossAdvancement
- files
- Tier
- Phase
- dash.rs
- PhaseSpec
- Bar
- remove
- Tuning
- .tick

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 189 edges
2. `lift()` - 60 edges
3. `Rng` - 55 edges
4. `sound()` - 47 edges
5. `particles()` - 46 edges
6. `burst()` - 38 edges
7. `Attack` - 38 edges
8. `points()` - 34 edges
9. `BossAdvancement` - 33 edges
10. `Progress` - 32 edges

## Surprising Connections (you probably didn't know these)
- `Skeleton` --references--> `Scaling`  [INFERRED]
  src/bosses/skeleton/mod.rs → src/common/health.rs
- `grant()` --calls--> `distance()`  [INFERRED]
  src/common/advancements.rs → src/common/boss.rs
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `Zombie` --references--> `Scaling`  [INFERRED]
  src/bosses/zombie/mod.rs → src/common/health.rs
- `guarding_against()` --references--> `Kind`  [INFERRED]
  src/common/boss.rs → src/common/damage.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (80 total, 14 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.09
Nodes (26): key, Settings, Settings, Settings, Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp() (+18 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (36): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+28 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.09
Nodes (21): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+13 more)

### Community 3 - "compendium.rs"
Cohesion: 0.09
Nodes (34): BACK_ICON, BACK_SLOT, blank(), build(), clicked(), closed(), COMMAND, entry_slots() (+26 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.18
Nodes (4): CUE, display_nbt(), lerp(), SWORD_SCALE

### Community 5 - "steps"
Cohesion: 0.05
Nodes (42): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+34 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.10
Nodes (19): The Bonewright, the Last Archer, The Corrupted, The Dragon's Vigil, The Elder Guardian, Tyrant of the Deep, The Hollow, Undead Lord, The Last Flight, The Lore of the Rift, The Rift (+11 more)

### Community 12 - "soul_tether.rs"
Cohesion: 0.08
Nodes (22): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+14 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.09
Nodes (26): BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME, OWN_NAME (+18 more)

### Community 14 - "phases.rs"
Cohesion: 0.11
Nodes (27): apply_name(), apply_size(), BAR_MAX, BAR_PREFIX, BAR_RANGE, clear_size(), DIED, FAIR (+19 more)

### Community 15 - "particles"
Cohesion: 0.17
Nodes (6): SoulBlade, Meteor, Stomp, line(), points(), ring()

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.16
Nodes (7): set_immune(), start_death(), State, Attacking, Dead, Idle, Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.05
Nodes (32): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+24 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.07
Nodes (23): ABSORB_REACH, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE, FIRST_COOLDOWN, helper_nbt() (+15 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.09
Nodes (18): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+10 more)

### Community 22 - "advancements.rs"
Cohesion: 0.11
Nodes (25): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, COMPENDIUM_LINE, grant(), has_earned(), hurt(), HURT, hurt_players_are_kept_per_boss_and_spent_once() (+17 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.10
Nodes (19): Advancements, Arrow Rain, Bosses: every ability, Coming later, Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Souls Power (+11 more)

### Community 24 - "Skeleton"
Cohesion: 0.20
Nodes (6): Skeleton, State, Attacking, Dead, Idle, forget()

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.11
Nodes (24): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take(), ARC (+16 more)

### Community 27 - "lib.rs"
Cohesion: 0.05
Nodes (14): configs(), Boss, is_fx(), is_helper(), player_worthy(), forget(), power(), BossKey (+6 more)

### Community 28 - "gate.rs"
Cohesion: 0.17
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, refuse_entry(), State (+5 more)

### Community 29 - "Cadence"
Cohesion: 0.10
Nodes (29): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), DAMAGE_SHARE, forget(), is_mini() (+21 more)

### Community 30 - "boss.rs"
Cohesion: 0.13
Nodes (12): CUE, KIND, a_guard_holds_toward_the_blow_or_up(), block(), BREAK_INSET, break_path(), faces(), guarding() (+4 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.09
Nodes (20): ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS, BREAK_LINES (+12 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (41): ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE, DEATH_FLESH (+33 more)

### Community 33 - "altar_flesh"
Cohesion: 0.25
Nodes (6): altar_at(), altar_flesh(), is_marked(), on_item(), ritual_lightning(), tick_offerings()

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 37 - "fx.rs"
Cohesion: 0.14
Nodes (19): block_display(), compound(), DIMENSIONS, float(), floats(), HELPERS, item_display(), item_display_of() (+11 more)

### Community 39 - "sound"
Cohesion: 0.21
Nodes (9): orbit(), SoulRift, show(), burst(), particles(), sound(), summon_helper(), chest() (+1 more)

### Community 40 - "Warden"
Cohesion: 0.20
Nodes (4): Absorb, Summon, Tether, Warden

### Community 41 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 42 - "ServerHost"
Cohesion: 0.28
Nodes (8): discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), helpers(), sweep(), sweep_dimensions(), sweep_near_players()

### Community 43 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 44 - "strikes.rs"
Cohesion: 0.27
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 45 - "scales"
Cohesion: 0.31
Nodes (9): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), hits_are_divided_except_kill_and_void(), is_boss(), scaled_damage(), scales(), set_invulnerable(), shrugs_off() (+1 more)

### Community 48 - "Progress"
Cohesion: 0.15
Nodes (10): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, Attack, Progress (+2 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 52 - "Ctx"
Cohesion: 0.22
Nodes (3): SwordThrow, Ctx, distance()

### Community 53 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 54 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 56 - "ServerHost"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_deaths(), tick_rites(), weapon() (+1 more)

### Community 57 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

### Community 58 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 60 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 61 - "tick_spawning"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 62 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 63 - "Step"
Cohesion: 0.67
Nodes (3): Step, Lunge, WindUp

### Community 64 - ".tick"
Cohesion: 0.23
Nodes (9): fly(), height(), land(), SoulMeteorBarrage, spend_souls(), Spot, summon_meteor(), Particles (+1 more)

### Community 66 - "health.rs"
Cohesion: 0.18
Nodes (11): CONFIG, config(), default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count(), RECOUNT (+3 more)

### Community 67 - "lift"
Cohesion: 0.20
Nodes (5): exhausted(), SoulWhirl, METEOR_GLOW, lift(), Rng

### Community 68 - "souls_power.rs"
Cohesion: 0.21
Nodes (13): announce(), apply_toughness(), cached(), ensure(), granted(), POWER, power_map(), power_of() (+5 more)

### Community 69 - "BossAdvancement"
Cohesion: 0.17
Nodes (13): advancement_for_kind(), ADVANCEMENTS, create(), ELDER_GUARDIAN, ENDER_DRAGON, ADVANCEMENT, ADVANCEMENT, ADVANCEMENT (+5 more)

### Community 70 - "files"
Cohesion: 0.33
Nodes (9): defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files(), path(), root(), souls_power() (+1 more)

### Community 71 - "Tier"
Cohesion: 0.29
Nodes (6): bonus_line(), Tier, FinalBoss, MajorBoss, MiniBoss, MobBoss

### Community 72 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Aim, Done, Fall, Return

### Community 73 - "dash.rs"
Cohesion: 0.16
Nodes (9): ground(), Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp (+1 more)

### Community 75 - "PhaseSpec"
Cohesion: 0.21
Nodes (10): PHASES, PHASES, PHASES, PHASES, default_text_reads_back_as_the_defaults(), load_all(), none_turns_the_bar_off_and_junk_keeps_the_default(), phase_shares_are_scaled_to_add_up_to_the_whole() (+2 more)

### Community 76 - "Bar"
Cohesion: 0.27
Nodes (5): Bar, color(), display_name(), Phase, sweep_bars()

### Community 77 - "remove"
Cohesion: 0.33
Nodes (9): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), forget(), guard(), insert(), no_loot(), on_death(), remove(), take_died() (+1 more)

### Community 78 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

## Knowledge Gaps
- **57 isolated node(s):** `mod-just-another-bosses`, `Idle`, `Dead`, `MobBoss`, `MiniBoss` (+52 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 532 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `particles`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Skeleton`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `boss.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `Wither`, `sound`, `Warden`, `armor.rs`, `.tick`, `Progress`, `ServerHost`, `.tick`, `health.rs`, `lift`, `dash.rs`, `Bar`, `.tick`?**
  _High betweenness centrality (0.222) - this node is a cross-community bridge._
- **Are the 43 inferred relationships involving `lift()` (e.g. with `.tick()` and `.charge()`) actually correct?**
  _`lift()` has 43 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Idle`, `Dead` to the rest of the system?**
  _57 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0858974358974359 - nodes in this community are weakly interconnected._
- **Why does `key` connect `config.rs` to `PhaseSpec`, `Settings`, `steps`?**
  _High betweenness centrality (0.055) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.059233449477351915 - nodes in this community are weakly interconnected._
- **Why does `with` connect `steps` to `config.rs`?**
  _High betweenness centrality (0.055) - this node is a cross-community bridge._