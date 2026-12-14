# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 143 files · ~194,920 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 3973 nodes · 10451 edges · 157 communities (141 shown, 16 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 281 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `998a8494`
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
- block
- skeleton/mod.rs
- zombie/mod.rs
- stray/mod.rs
- warden/rebirth.rs
- Ctx
- Wither
- common/fx.rs
- reset_config.sh
- art.rs
- Attack
- Variant
- session_d/attacks.rs
- SoulTether
- session_d/attacks.rs
- session_c/rite.rs
- hurt
- burrow.rs
- Progress
- Step
- Step
- lift
- session_a/attacks.rs
- vex/mod.rs
- Step
- summon_helper
- piglin_brute/mod.rs
- session_d/rite.rs
- session_c/boss.rs
- Settings
- Move
- tick_spawning
- sound
- Step
- .tick
- ServerHost
- health.rs
- Tier
- souls_power.rs
- pillager/mod.rs
- files
- armor.rs
- Phase
- dash.rs
- guardian.rs
- breeze.rs
- session_c/attacks.rs
- magma_cube.rs
- Tuning
- common/rite.rs
- Rng
- discard_helper
- PhaseSpec
- evoker.rs
- PhaseSpec
- Session A: hostile mob bosses
- moves.rs
- zoglin/mod.rs
- guard.rs
- session_d/effects.rs
- endermite.rs
- wither_skeleton/mod.rs
- Shape
- EnderDragon
- ghast.rs
- tag
- void_cascade.rs
- session_a/rite.rs
- Pattern
- Values
- vindicator/mod.rs
- Kind
- discard
- death.rs
- transition.rs
- AGENT_COMMS — shared coordination log
- configs
- Session D: the summoned
- config_text
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- session_d/fx.rs
- Wither
- MarkState
- hoglin.rs
- session_c/mod.rs
- phantom.rs
- Boss
- speech.rs
- session_a/mod.rs
- guard.rs
- starless.rs
- session_b/mod.rs
- arrow_rain.rs
- Session B: hostile mob bosses
- MarkState
- ender_storm.rs
- crystal_lance.rs
- ServerHost
- skyfall.rs
- sustain.rs
- skyhammer.rs
- Session B progress — hostile-mob bosses
- .tick
- hashset
- Design
- strikes.rs
- Session C progress — mob bosses
- Mob bosses (Session C)
- promote.rs
- turning_eye.rs
- yielding.rs
- .register
- .tick
- altar_flesh
- State
- smoke.rs
- Move
- .load
- tick_spawning
- MarkState
- Settings
- Outcome
- blade_rotation
- Step
- Settings

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 574 edges
2. `Cue` - 280 edges
3. `Rng` - 215 edges
4. `sound()` - 178 edges
5. `Attack` - 164 edges
6. `burst()` - 160 edges
7. `lift()` - 142 edges
8. `BossAdvancement` - 131 edges
9. `Progress` - 108 edges
10. `PhaseSpec` - 103 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `disc()` --calls--> `block()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs
- `disc()` --calls--> `guarding_against()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs
- `disc()` --references--> `Kind`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/damage.rs
- `line()` --references--> `Kind`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/damage.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (157 total, 16 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.11
Nodes (24): Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of() (+16 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (40): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+32 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.08
Nodes (22): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+14 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.14
Nodes (10): CUE, display_nbt(), lerp(), Phase, Aim, Done, Fall, Return (+2 more)

### Community 5 - "steps"
Cohesion: 0.05
Nodes (43): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+35 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.22
Nodes (6): The Dragon's Vigil, The Last Flight, The Lore of the Rift, The Rift, The Seal, The Undying

### Community 12 - "soul_tether.rs"
Cohesion: 0.08
Nodes (22): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+14 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+17 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (42): warden_dig_cooldown(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+34 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.17
Nodes (6): set_immune(), State, Attacking, Dead, Idle, Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.06
Nodes (37): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+29 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (19): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+11 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+42 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Advancements, Arrow Rain, Bosses: every ability, Coming later, Souls Power, The arrival, The Bonewright (skeleton), the Last Archer, The dash (+6 more)

### Community 24 - "Skeleton"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.22
Nodes (8): ArrowRain, Phase, Aim, Done, Rain, Recover, Signal, Wave

### Community 26 - "souls.rs"
Cohesion: 0.14
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (6): is_helper(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "gate.rs"
Cohesion: 0.09
Nodes (13): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 29 - "Cadence"
Cohesion: 0.23
Nodes (7): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), same_seed_same_sequence(), unit_stays_in_range()

### Community 30 - "block"
Cohesion: 0.08
Nodes (18): segment_distance(), Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp (+10 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (33): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+25 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (43): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+35 more)

### Community 33 - "stray/mod.rs"
Cohesion: 0.02
Nodes (115): BurstDefaults, RITE, SPEC, WAR_CRY, RITE, SPEC, BELLOW, RITE (+107 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Ctx"
Cohesion: 0.04
Nodes (15): ground(), under(), summon_adds(), Pillager, Ravager, Choir, Swarm, Watch (+7 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.13
Nodes (20): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust(), helpers(), HELPERS (+12 more)

### Community 39 - "art.rs"
Cohesion: 0.14
Nodes (20): disc(), impact(), mark_disc(), move_shard(), push(), burst(), dense(), dust() (+12 more)

### Community 40 - "Attack"
Cohesion: 0.12
Nodes (11): Ring, CUE, Warp, Flicker, FlickerSettings, CUE, DISTANCE_DEFAULT, TICKS_DEFAULT (+3 more)

### Community 41 - "Variant"
Cohesion: 0.08
Nodes (21): Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), no_drop(), RISE (+13 more)

### Community 42 - "session_d/attacks.rs"
Cohesion: 0.09
Nodes (25): burst(), clear_dash_path(), cue_of(), discard(), helper_nbt(), horizontal(), hurt(), LineAttack (+17 more)

### Community 44 - "session_d/attacks.rs"
Cohesion: 0.17
Nodes (4): DebuffAttack, PullAttack, WaveAttack, Playing

### Community 45 - "session_c/rite.rs"
Cohesion: 0.14
Nodes (24): tick(), altar_at(), consume_altar(), EMPTY_GRID, forget(), glow(), MAX_WATCHED, Offering (+16 more)

### Community 46 - "hurt"
Cohesion: 0.16
Nodes (12): burst(), horizontal(), hurt(), LineAttack, LineSpec, play_cue(), points(), ring() (+4 more)

### Community 47 - "burrow.rs"
Cohesion: 0.12
Nodes (6): CUE, Field, Settings, Burrow, CUE, Settings

### Community 48 - "Progress"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - "lift"
Cohesion: 0.12
Nodes (17): discard(), glide(), hurt_zone(), impact(), lay_effect(), line_tell(), push(), ring_tell() (+9 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.09
Nodes (11): DebuffAttack, helper_nbt(), MarkAttack, normalize(), NovaAttack, PullAttack, Shot, start_with() (+3 more)

### Community 53 - "vex/mod.rs"
Cohesion: 0.09
Nodes (21): ADVANCEMENT, BROOD_CUE, CRYING, EMERALD, FIGHT_SCALE, FLICKER_CUE, IRE_CUE, is_marked() (+13 more)

### Community 54 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 55 - "summon_helper"
Cohesion: 0.21
Nodes (16): shard(), spawn_display(), start_death(), tick(), start_death(), block_display(), compound(), float() (+8 more)

### Community 56 - "piglin_brute/mod.rs"
Cohesion: 0.03
Nodes (73): ChargeDefaults, Sweep, SweepDefaults, SweepSettings, ADVANCEMENT, CALL_CUE, CHARGE, CHARGE_CUE (+65 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "session_c/boss.rs"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 59 - "Settings"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, CALL_CUE, DIRT, EMERALD, FIGHT_SCALE, GRAVE_CUE, GRAVEL, is_marked() (+12 more)

### Community 60 - "Move"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.11
Nodes (29): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+21 more)

### Community 62 - "sound"
Cohesion: 0.07
Nodes (27): line(), mark_lane(), Charge, tick_rituals(), exhausted(), rise(), SoulBlade, land() (+19 more)

### Community 63 - "Step"
Cohesion: 0.40
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 64 - ".tick"
Cohesion: 0.07
Nodes (45): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+37 more)

### Community 65 - "ServerHost"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 67 - "Tier"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BITE_CUE, BROOD_CUE, KIND, MARKER, NAME, PHASES (+10 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.19
Nodes (17): ADVANCEMENT, BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted() (+9 more)

### Community 69 - "pillager/mod.rs"
Cohesion: 0.08
Nodes (21): ADVANCEMENT, ARROW, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE, FIRE_CUE (+13 more)

### Community 70 - "files"
Cohesion: 0.11
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 71 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (19): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+11 more)

### Community 73 - "dash.rs"
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 74 - "guardian.rs"
Cohesion: 0.06
Nodes (30): ABILITIES, ADVANCEMENT, CUE_LOCK, CUE_PULL, CUE_SHOT, CUE_SPIKES, CUE_SWEEP, KIND (+22 more)

### Community 75 - "breeze.rs"
Cohesion: 0.02
Nodes (136): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+128 more)

### Community 76 - "session_c/attacks.rs"
Cohesion: 0.17
Nodes (17): aim(), Cleave, Dart, Dash, glow(), ground(), Hex, Leap (+9 more)

### Community 77 - "magma_cube.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ERUPT, CUE_LEAP, CUE_MELT, CUE_SPLIT, CUE_WAVE, KIND (+8 more)

### Community 78 - "Tuning"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+10 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "Rng"
Cohesion: 0.07
Nodes (12): Burst, BurstSettings, ChargeSettings, Leap, lunge_spot(), paint(), Rain, Style (+4 more)

### Community 82 - "PhaseSpec"
Cohesion: 0.04
Nodes (66): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+58 more)

### Community 83 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+10 more)

### Community 84 - "PhaseSpec"
Cohesion: 0.05
Nodes (43): PHASES, ABILITIES, ADVANCEMENT, BROOD_CUE, DROP_CUE, FRENZY_CUE, KIND, MARKER (+35 more)

### Community 85 - "Session A: hostile mob bosses"
Cohesion: 0.12
Nodes (16): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Creaking: The Heartless Wood (mini-boss), Creeper: The Last Fuse, Elder Guardian: Tyrant of the Deep (mini-boss), Endermite: The Pearl's Debt, Evoker: The Rite Unspoken (mini-boss) (+8 more)

### Community 86 - "moves.rs"
Cohesion: 0.14
Nodes (11): add_nbt(), BURST_LOCK, leap_config(), LeapDefaults, LeapSettings, RingSettings, segment_distance(), Shot (+3 more)

### Community 87 - "zoglin/mod.rs"
Cohesion: 0.04
Nodes (51): RingDefaults, SLAM, MARK, QUAKE, ADVANCEMENT, BROOD_CUE, DOWNPOUR_CUE, FIGHT_SCALE (+43 more)

### Community 88 - "guard.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 89 - "session_d/effects.rs"
Cohesion: 0.20
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_BURROW, CUE_MOLT, CUE_RUSH, KIND (+8 more)

### Community 91 - "wither_skeleton/mod.rs"
Cohesion: 0.09
Nodes (21): ADVANCEMENT, BLACKSTONE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked(), KIND (+13 more)

### Community 92 - "Shape"
Cohesion: 0.10
Nodes (16): Ability, Profile, Shape, Ambush, Cleave, Dash, Hex, Howl (+8 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - "ghast.rs"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+11 more)

### Community 95 - "tag"
Cohesion: 0.21
Nodes (7): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, tick()

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (16): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+8 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.14
Nodes (20): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+12 more)

### Community 98 - "Pattern"
Cohesion: 0.23
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 99 - "Values"
Cohesion: 0.12
Nodes (21): effect(), flag(), kind(), kind_name(), num(), Pattern, Debuff, Line (+13 more)

### Community 101 - "Kind"
Cohesion: 0.13
Nodes (9): GROUND_DOWN, GROUND_UP, segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE, LAST_MOMENT, LENGTH (+1 more)

### Community 102 - "discard"
Cohesion: 0.07
Nodes (5): discard(), Mire, new(), Settings, size_one()

### Community 103 - "death.rs"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 104 - "transition.rs"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 107 - "Session D: the summoned"
Cohesion: 0.22
Nodes (9): Session D: the summoned, Stats, The First Root (sniffer, optional), The Gilded (piglin), The Hourkeeper (copper golem), The Long Cold (polar bear, mini-boss), The Snowbound Sentinel (snow golem), The Unquiet (zombified piglin) (+1 more)

### Community 108 - "config_text"
Cohesion: 0.34
Nodes (19): burst_config(), charge_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text(), config_text() (+11 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.22
Nodes (8): Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Session D — Wither upgrade + neutral/passive mob bosses, Shared files touched (append/bottom only), Status

### Community 111 - "session_d/fx.rs"
Cohesion: 0.20
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 112 - "Wither"
Cohesion: 0.33
Nodes (6): Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, The fight, The rebirth, Wither

### Community 113 - "MarkState"
Cohesion: 0.20
Nodes (6): Breath, CONFIG, INTERVAL, KIND, LOCK, Settings

### Community 114 - "hoglin.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+8 more)

### Community 115 - "session_c/mod.rs"
Cohesion: 0.23
Nodes (6): create(), forget(), is_marked(), on_item(), PROFILES, REACH

### Community 116 - "phantom.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_FADE, CUE_HUNT, CUE_SCREECH, CUE_SWOOP, CUE_TALONS (+9 more)

### Community 117 - "Boss"
Cohesion: 0.06
Nodes (23): create(), new(), new(), new(), new(), new(), new(), new() (+15 more)

### Community 118 - "speech.rs"
Cohesion: 0.27
Nodes (16): tick_pending(), a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near() (+8 more)

### Community 119 - "session_a/mod.rs"
Cohesion: 0.16
Nodes (13): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), forget(), is_marked() (+5 more)

### Community 120 - "guard.rs"
Cohesion: 0.17
Nodes (10): RainDefaults, RainSettings, GOLD_TOSS, FIREBOLT, STORM, VOLLEY, HOMING, DOWNPOUR (+2 more)

### Community 121 - "starless.rs"
Cohesion: 0.15
Nodes (11): AFTER, CONFIG, FALL, KIND, RADIUS, Settings, Spot, SPREAD_MAX (+3 more)

### Community 122 - "session_b/mod.rs"
Cohesion: 0.14
Nodes (13): advancement_for_kind(), ADVANCEMENTS, configs(), create(), advancement_for_kind(), configs(), forget_rites(), on_item() (+5 more)

### Community 123 - "arrow_rain.rs"
Cohesion: 0.15
Nodes (7): ARROW_SCALE, CUE, GRID, SIGNAL_RISE, SIGNAL_SCALE, SIGNAL_TICKS, WARN_ORANGE

### Community 124 - "Session B: hostile mob bosses"
Cohesion: 0.13
Nodes (15): Piglin Brute: The Gilded Brute (mini-boss), Pillager: The Red Hand, Ravager: The Unyoked (mini-boss), Rites and stats at a glance, Session B: hostile mob bosses, Shulker: The Sealed Choir, Silverfish: The Quiet Swarm, Slime: The Swallowing Mire (+7 more)

### Community 125 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 126 - "ender_storm.rs"
Cohesion: 0.16
Nodes (10): AFTER, COLUMNS, CONFIG, EnderStorm, HALF_WIDTH, KIND, Lane, LENGTH (+2 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.18
Nodes (9): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LOCK, MAX_BEAMS (+1 more)

### Community 128 - "ServerHost"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_deaths(), tick_rites(), weapon() (+1 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.17
Nodes (9): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+1 more)

### Community 130 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 131 - "skyhammer.rs"
Cohesion: 0.15
Nodes (7): AFTER, CONFIG, DIVE, KIND, LOCK, Settings, Skyhammer

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.17
Nodes (11): Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final), Session B progress — hostile-mob bosses (+3 more)

### Community 134 - "hashset"
Cohesion: 0.15
Nodes (10): AFTER, CONFIG, KIND, LOCK, Settings, WingGale, config_text(), config_text() (+2 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.18
Nodes (10): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal), Stats (defaults; see each boss's config for the same numbers) (+2 more)

### Community 138 - "Mob bosses (Session C)"
Cohesion: 0.22
Nodes (9): Advancements, Deep Brood, what the mine buried (Cave Spider, normal), Drowned Admiral, captain of the last crew (Drowned, normal), Grey Hunt, the pack that does not tire (Wolf, normal), Iron Oath, Warden of the Hearth (Iron Golem, mini-boss), Long Look, Unblinking Enderman (normal), Mob bosses (Session C), Stats (+1 more)

### Community 139 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 140 - "turning_eye.rs"
Cohesion: 0.12
Nodes (8): AFTER, CONFIG, HALF_WIDTH, KIND, PIVOT, RADIUS, Settings, TurningEye

### Community 141 - "yielding.rs"
Cohesion: 0.17
Nodes (7): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, PERCH, Settings

### Community 144 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 145 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 146 - "smoke.rs"
Cohesion: 0.33
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 148 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 149 - "tick_spawning"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 150 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 151 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 152 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 153 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

### Community 154 - "Step"
Cohesion: 0.67
Nodes (3): Step, Lunge, WindUp

## Knowledge Gaps
- **142 isolated node(s):** `VoidCascade`, `WingGale`, `EnderStorm`, `Breath`, `Skyhammer` (+137 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1333 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `ServerHost`, `skyfall.rs`, `soul_meteor_barrage.rs`, `skyhammer.rs`, `soul_rift.rs`, `.tick`, `hashset`, `sword_throw.rs`, `turning_eye.rs`, `yielding.rs`, `wither/mod.rs`, `soul_tether.rs`, `.tick`, `soul_whirl.rs`, `smoke.rs`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Zombie`, `phases.rs`, `Skeleton`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `gate.rs`, `block`, `skeleton/mod.rs`, `zombie/mod.rs`, `stray/mod.rs`, `Wither`, `art.rs`, `Attack`, `Variant`, `session_d/attacks.rs`, `session_d/attacks.rs`, `hurt`, `burrow.rs`, `Progress`, `lift`, `session_a/attacks.rs`, `vex/mod.rs`, `summon_helper`, `piglin_brute/mod.rs`, `session_c/boss.rs`, `Settings`, `sound`, `health.rs`, `pillager/mod.rs`, `armor.rs`, `session_c/attacks.rs`, `Rng`, `PhaseSpec`, `moves.rs`, `zoglin/mod.rs`, `session_d/effects.rs`, `wither_skeleton/mod.rs`, `EnderDragon`, `tag`, `void_cascade.rs`, `vindicator/mod.rs`, `Kind`, `discard`, `death.rs`, `transition.rs`, `MarkState`, `Boss`, `starless.rs`, `arrow_rain.rs`, `ender_storm.rs`, `crystal_lance.rs`?**
  _High betweenness centrality (0.205) - this node is a cross-community bridge._
- **What connects `VoidCascade`, `WingGale`, `EnderStorm` to the rest of the system?**
  _142 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11494252873563218 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `PhaseSpec` to `sword_throw.rs`, `wither/mod.rs`, `smoke.rs`, `stray/mod.rs`, `Attack`, `session_d/attacks.rs`, `session_d/attacks.rs`, `burrow.rs`, `vex/mod.rs`, `piglin_brute/mod.rs`, `Settings`, `Move`, `tick_spawning`, `sound`, `.tick`, `Tier`, `pillager/mod.rs`, `files`, `guardian.rs`, `breeze.rs`, `magma_cube.rs`, `Tuning`, `Rng`, `evoker.rs`, `PhaseSpec`, `moves.rs`, `zoglin/mod.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `EnderDragon`, `ghast.rs`, `hoglin.rs`, `phantom.rs`, `arrow_rain.rs`?**
  _High betweenness centrality (0.087) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05568627450980392 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `souls_power.rs` to `compendium.rs`, `wither/mod.rs`, `warden/mod.rs`, `advancements.rs`, `gate.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `stray/mod.rs`, `Variant`, `vex/mod.rs`, `piglin_brute/mod.rs`, `Settings`, `Move`, `tick_spawning`, `.tick`, `Tier`, `pillager/mod.rs`, `files`, `guardian.rs`, `breeze.rs`, `magma_cube.rs`, `Tuning`, `PhaseSpec`, `evoker.rs`, `PhaseSpec`, `zoglin/mod.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `ghast.rs`, `hoglin.rs`, `session_c/mod.rs`, `phantom.rs`, `Boss`, `session_a/mod.rs`, `session_b/mod.rs`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._
- **Should `soul_rift.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07692307692307693 - nodes in this community are weakly interconnected._