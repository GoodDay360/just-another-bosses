# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 143 files · ~198,636 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 4016 nodes · 10075 edges · 155 communities (142 shown, 13 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 278 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5f777b5f`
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
- pillager/mod.rs
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Major bosses
- Skeleton
- arrow_rain.rs
- souls.rs
- Mod
- session_d/boss.rs
- witch/mod.rs
- vindicator/mod.rs
- skeleton/mod.rs
- zombie/mod.rs
- silverfish/mod.rs
- warden/rebirth.rs
- Ctx
- Wither
- common/fx.rs
- reset_config.sh
- ender_dragon/effects.rs
- Rng
- Variant
- session_d/attacks.rs
- SoulTether
- Boss
- session_c/rite.rs
- hurt
- discard_helper
- lib.rs
- Step
- piglin_brute/mod.rs
- elder_guardian.rs
- session_a/attacks.rs
- guardian.rs
- Step
- zoglin/mod.rs
- stray/mod.rs
- session_d/rite.rs
- session_c/boss.rs
- zombie_villager/mod.rs
- Move
- tick_spawning
- .tick
- Step
- .tick
- ServerHost
- health.rs
- Progress
- souls_power.rs
- shulker/mod.rs
- files
- armor.rs
- Phase
- Skeleton
- polar_bear.rs
- piglin.rs
- Attack
- .tracker
- Tuning
- common/rite.rs
- Progress
- Tier
- Cue
- evoker.rs
- PhaseSpec
- Mob bosses
- creaking.rs
- slime/mod.rs
- starless.rs
- sound
- endermite.rs
- wither_skeleton/mod.rs
- Shape
- EnderDragon
- ghast.rs
- sustain.rs
- void_cascade.rs
- session_a/rite.rs
- Pattern
- Values
- HostSide
- breath.rs
- discard
- death.rs
- transition.rs
- AGENT_COMMS — shared coordination log
- zombified_piglin.rs
- config_text
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- session_d/fx.rs
- Bosses: every ability
- State
- hoglin.rs
- creeper.rs
- blaze.rs
- vex/mod.rs
- speech.rs
- session_a/mod.rs
- session_d/mod.rs
- phantom.rs
- Encounter
- SoulRift
- Mini-bosses
- magma_cube.rs
- ender_storm.rs
- art.rs
- snow_golem.rs
- skyfall.rs
- copper_golem.rs
- yielding.rs
- Session B progress — hostile-mob bosses
- profile
- fx
- Design
- session_c/mod.rs
- Session C progress — mob bosses
- Kind
- ServerHost
- .tick
- ravager/mod.rs
- promote.rs
- BossAdvancement
- strikes.rs
- State
- altar_flesh
- Move
- sparks
- current
- .load
- .tick
- MarkState
- finale.rs
- .drop_sword

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 583 edges
2. `Cue` - 280 edges
3. `Rng` - 216 edges
4. `Attack` - 164 edges
5. `lift()` - 143 edges
6. `BossAdvancement` - 131 edges
7. `Progress` - 108 edges
8. `PhaseSpec` - 103 edges
9. `sound()` - 100 edges
10. `burst()` - 91 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `disc()` --calls--> `block()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs
- `disc()` --calls--> `guarding_against()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs
- `disc()` --references--> `Kind`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/damage.rs
- `line()` --calls--> `block()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (155 total, 13 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.14
Nodes (21): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), CURRENT, file_names_round_trip(), file_of(), load(), lock() (+13 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (41): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+33 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.09
Nodes (20): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+12 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.13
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
Cohesion: 0.07
Nodes (25): CALL, CONFIG, ground(), GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (27): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+19 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (40): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, clear_size() (+32 more)

### Community 15 - "pillager/mod.rs"
Cohesion: 0.05
Nodes (32): RainDefaults, RainSettings, GOLD_TOSS, ADVANCEMENT, ARROW, CALL_CUE, COBBLESTONE, CROSSBOW (+24 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, SWORD, a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.16
Nodes (7): set_immune(), State, Attacking, Dead, Idle, Zombie, forget()

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (29): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+21 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.06
Nodes (32): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+24 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (20): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+12 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+42 more)

### Community 23 - "Major bosses"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, the Last Archer, The arrival, The dash, The fight (+6 more)

### Community 24 - "Skeleton"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 28 - "session_d/boss.rs"
Cohesion: 0.09
Nodes (13): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 29 - "witch/mod.rs"
Cohesion: 0.06
Nodes (32): RingDefaults, RingSettings, SLAM, MARK, QUAKE, MIRE, MARK, IRE (+24 more)

### Community 30 - "vindicator/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, AXE, CLEAVE_CUE, COBBLE, FIGHT_SCALE, GUARD_CUE, HURL_CUE, is_marked() (+11 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.10
Nodes (22): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+14 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (45): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+37 more)

### Community 33 - "silverfish/mod.rs"
Cohesion: 0.06
Nodes (29): SweepDefaults, SweepSettings, SWEEP, FRENZY, SHARDS, ADVANCEMENT, CRAWL_CUE, FIGHT_SCALE (+21 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Ctx"
Cohesion: 0.04
Nodes (14): summon_adds(), Brute, Settings, Ravager, Swarm, Watch, Summons, Verdict (+6 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.12
Nodes (23): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust(), dust_points(), float() (+15 more)

### Community 39 - "ender_dragon/effects.rs"
Cohesion: 0.20
Nodes (11): dense(), dust(), dust_dense(), LIGHT, points(), register(), set_health(), Sparks (+3 more)

### Community 40 - "Rng"
Cohesion: 0.06
Nodes (14): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Warp, CUE, DISTANCE_DEFAULT (+6 more)

### Community 41 - "Variant"
Cohesion: 0.06
Nodes (33): SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC (+25 more)

### Community 42 - "session_d/attacks.rs"
Cohesion: 0.06
Nodes (33): burst(), clear_dash_path(), cue_of(), DebuffAttack, discard(), helper_nbt(), horizontal(), hurt() (+25 more)

### Community 43 - "SoulTether"
Cohesion: 0.17
Nodes (4): helper_nbt(), Settings, Warden, persistent()

### Community 44 - "Boss"
Cohesion: 0.08
Nodes (20): create(), create(), forget_rites(), on_item(), RITES, tick_rites(), new(), new() (+12 more)

### Community 45 - "session_c/rite.rs"
Cohesion: 0.06
Nodes (43): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+35 more)

### Community 46 - "hurt"
Cohesion: 0.26
Nodes (13): Ability, Aura, DeathFx, Display, display_id(), GearPiece, is_block(), LineSpec (+5 more)

### Community 47 - "discard_helper"
Cohesion: 0.13
Nodes (15): shield_stack(), SoulTether, start_death(), block_display(), compound(), discard_helper(), floats(), helper_mob() (+7 more)

### Community 48 - "lib.rs"
Cohesion: 0.11
Nodes (4): BossKey, MOD_ID, SWEEP_EVERY, Tracker

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "piglin_brute/mod.rs"
Cohesion: 0.07
Nodes (28): ChargeDefaults, ADVANCEMENT, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+20 more)

### Community 51 - "elder_guardian.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_ABYSS, CUE_CALL, CUE_LANCE, CUE_PULL, CUE_SWEEP, CUE_WHIRL (+9 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.07
Nodes (29): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+21 more)

### Community 53 - "guardian.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_LOCK, CUE_PULL, CUE_SHOT, CUE_SPIKES, CUE_SWEEP, KIND (+7 more)

### Community 54 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 55 - "zoglin/mod.rs"
Cohesion: 0.08
Nodes (21): ADVANCEMENT, BELLOW_CUE, CRIMSON, FIGHT_SCALE, FLESH, Frenzied, FRENZY_CUE, FUNGUS (+13 more)

### Community 56 - "stray/mod.rs"
Cohesion: 0.06
Nodes (33): RITE, RITE, RITE, RITE, RITE, RITE, ADVANCEMENT, ARROW (+25 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "session_c/boss.rs"
Cohesion: 0.06
Nodes (27): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+19 more)

### Community 59 - "zombie_villager/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, CALL_CUE, DIRT, EMERALD, FIGHT_SCALE, GRAVE_CUE, GRAVEL, is_marked() (+11 more)

### Community 60 - "Move"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.12
Nodes (28): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+20 more)

### Community 63 - "Step"
Cohesion: 0.07
Nodes (24): Charge, ChargeSettings, lunge_spot(), Flicker, FlickerSettings, CONFIG, horizontal(), LOCK (+16 more)

### Community 64 - ".tick"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "ServerHost"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 67 - "Progress"
Cohesion: 0.17
Nodes (14): discard(), hurt_zone(), hurt_zone_from(), impact(), lay_effect(), line_tell(), push(), ring_tell() (+6 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.16
Nodes (15): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power(), POWER (+7 more)

### Community 69 - "shulker/mod.rs"
Cohesion: 0.08
Nodes (19): ADVANCEMENT, AMETHYST, BLOOM_CUE, Choir, DEEPSLATE, FIGHT_SCALE, HOMING_CUE, is_marked() (+11 more)

### Community 70 - "files"
Cohesion: 0.11
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 71 - "armor.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_BURST, CUE_LEAP, CUE_TEMPEST, CUE_VORTEX, KIND (+7 more)

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (19): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+11 more)

### Community 73 - "Skeleton"
Cohesion: 0.14
Nodes (9): Settings, Skeleton, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+1 more)

### Community 74 - "polar_bear.rs"
Cohesion: 0.06
Nodes (28): ABILITIES, ADVANCEMENT, COD, CUE_AVALANCHE, CUE_CHARGE, CUE_MAUL, CUE_ROAR, CUE_SHARDS (+20 more)

### Community 75 - "piglin.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLEAVE, CUE_PULL, CUE_RAIN, CUE_TOLL, GEAR (+7 more)

### Community 76 - "Attack"
Cohesion: 0.12
Nodes (22): aim(), Cleave, Dart, Dash, discard_on(), glide(), glow(), ground() (+14 more)

### Community 78 - "Tuning"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+10 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "Progress"
Cohesion: 0.11
Nodes (7): Burst, Leap, paint(), Rain, Ring, Style, Sweep

### Community 81 - "Tier"
Cohesion: 0.09
Nodes (19): ABILITIES, ADVANCEMENT, BROOD_CUE, DROP_CUE, FRENZY_CUE, KIND, MARKER, NAME (+11 more)

### Community 82 - "Cue"
Cohesion: 0.05
Nodes (49): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+41 more)

### Community 83 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+10 more)

### Community 84 - "PhaseSpec"
Cohesion: 0.09
Nodes (23): PHASES, PHASE, PHASE, PHASE, ABILITIES, ADVANCEMENT, ANCHOR_CUE, CREW_CUE (+15 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (33): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Cave Spider: Deep Brood, what the mine buried, Copper Golem: The Hourkeeper, Creeper: The Last Fuse, Drowned: Drowned Admiral, captain of the last crew, Enderman: Long Look, Unblinking Enderman (+25 more)

### Community 86 - "creaking.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+8 more)

### Community 87 - "slime/mod.rs"
Cohesion: 0.07
Nodes (23): ADVANCEMENT, BROOD_CUE, DOWNPOUR_CUE, FIGHT_SCALE, is_marked(), KIND, MARKER_TAG, MAX_HEALTH (+15 more)

### Community 88 - "starless.rs"
Cohesion: 0.06
Nodes (43): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+35 more)

### Community 89 - "sound"
Cohesion: 0.08
Nodes (22): Settings, SonicWave, exhausted(), rise(), spend_souls(), summon_meteor(), lunge_ticks(), Settings (+14 more)

### Community 90 - "endermite.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_BURROW, CUE_MOLT, CUE_RUSH, KIND (+8 more)

### Community 91 - "wither_skeleton/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, BLACKSTONE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked(), KIND (+12 more)

### Community 92 - "Shape"
Cohesion: 0.10
Nodes (16): Ability, Profile, Shape, Ambush, Cleave, Dash, Hex, Howl (+8 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - "ghast.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+8 more)

### Community 95 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.14
Nodes (20): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+12 more)

### Community 98 - "Pattern"
Cohesion: 0.23
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 99 - "Values"
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 101 - "breath.rs"
Cohesion: 0.13
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 103 - "death.rs"
Cohesion: 0.24
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 104 - "transition.rs"
Cohesion: 0.11
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "zombified_piglin.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CLEAVE, CUE_FLURRY, CUE_LEAP, CUE_ROAR, CUE_ROT, GEAR (+7 more)

### Community 108 - "config_text"
Cohesion: 0.21
Nodes (24): add_nbt(), burst_config(), BURST_LOCK, charge_config(), leap_config(), rain_config(), ring_config(), segment_distance() (+16 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.22
Nodes (8): Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Session D — Wither upgrade + neutral/passive mob bosses, Shared files touched (append/bottom only), Status

### Community 111 - "session_d/fx.rs"
Cohesion: 0.20
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 114 - "hoglin.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+8 more)

### Community 115 - "creeper.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLUSTER, CUE_CORE, CUE_LINE, CUE_RING, KIND (+8 more)

### Community 116 - "blaze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 117 - "vex/mod.rs"
Cohesion: 0.05
Nodes (34): BurstDefaults, BurstSettings, WAR_CRY, BELLOW, BLOOM, SHATTER, NOVA, SNAP (+26 more)

### Community 118 - "speech.rs"
Cohesion: 0.27
Nodes (16): tick_pending(), a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near() (+8 more)

### Community 119 - "session_a/mod.rs"
Cohesion: 0.15
Nodes (13): config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), is_marked(), on_item() (+5 more)

### Community 120 - "session_d/mod.rs"
Cohesion: 0.15
Nodes (12): configs(), configs(), configs(), reset_points(), config_text(), configs(), forget(), is_marked() (+4 more)

### Community 121 - "phantom.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_FADE, CUE_HUNT, CUE_SCREECH, CUE_SWOOP, CUE_TALONS (+9 more)

### Community 122 - "Encounter"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CLEAVE_CUE, KIND, MARKER, NAME, NOVA_CUE, PHASES (+8 more)

### Community 123 - "SoulRift"
Cohesion: 0.22
Nodes (6): Outcome, Open, Sated, Sealed, SoulRift, star_nbt()

### Community 124 - "Mini-bosses"
Cohesion: 0.22
Nodes (9): Creaking: The Heartless Wood (mini-boss), Elder Guardian: Tyrant of the Deep (mini-boss), Evoker: The Rite Unspoken (mini-boss), Iron Golem: Iron Oath, Warden of the Hearth (mini-boss), Mini-bosses, Piglin Brute: The Gilded Brute (mini-boss), Polar Bear: The Long Cold (mini-boss), Ravager: The Unyoked (mini-boss) (+1 more)

### Community 125 - "magma_cube.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_ERUPT, CUE_LEAP, CUE_MELT, CUE_SPLIT, CUE_WAVE, KIND (+7 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.12
Nodes (14): annulus(), AFTER, CONFIG, EnderStorm, KIND, LOCK, mark_band(), MAX_BOLTS (+6 more)

### Community 127 - "art.rs"
Cohesion: 0.05
Nodes (42): disc(), ground(), GROUND_DOWN, GROUND_UP, impact(), line(), mark_disc(), mark_lane() (+34 more)

### Community 128 - "snow_golem.rs"
Cohesion: 0.12
Nodes (14): ABILITIES, ADVANCEMENT, CUE_BLIZZARD, CUE_LANCE, CUE_NOVA, CUE_ROLL, CUE_VOLLEY, KIND (+6 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "copper_golem.rs"
Cohesion: 0.12
Nodes (14): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_CHARGE, CUE_LANCE, CUE_PULL, CUE_SPIN, CUT_COPPER (+6 more)

### Community 131 - "yielding.rs"
Cohesion: 0.07
Nodes (22): display(), AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM (+14 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.17
Nodes (11): Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final), Session B progress — hostile-mob bosses (+3 more)

### Community 133 - "profile"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, CHARGE_CUE, KIND, MARKER, NAME, PHASES, PROFILE (+5 more)

### Community 134 - "fx"
Cohesion: 0.06
Nodes (20): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+12 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "session_c/mod.rs"
Cohesion: 0.20
Nodes (7): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick()

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.18
Nodes (10): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal), Stats (defaults; see each boss's config for the same numbers) (+2 more)

### Community 138 - "Kind"
Cohesion: 0.18
Nodes (7): PullSpec, DebuffSpec, PullSpec, WaveSpec, Kind, Physical, Soul

### Community 139 - "ServerHost"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), flesh_start(), forget_rites(), start_spawning(), tick_rites(), weapon() (+1 more)

### Community 140 - ".tick"
Cohesion: 0.25
Nodes (4): Dash, Step, Lunge, WindUp

### Community 141 - "ravager/mod.rs"
Cohesion: 0.07
Nodes (25): LeapDefaults, LeapSettings, ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, ESCORT_CUE, FIGHT_SCALE (+17 more)

### Community 142 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 143 - "BossAdvancement"
Cohesion: 0.33
Nodes (8): ADVANCEMENT, advancement_for_kind(), ADVANCEMENTS, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), BossAdvancement

### Community 144 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 145 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 146 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 148 - "sparks"
Cohesion: 0.43
Nodes (3): burst(), sparks(), Finale

### Community 149 - "current"
Cohesion: 0.29
Nodes (4): orbit(), Settings, Settings, current()

### Community 150 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 152 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 153 - "finale.rs"
Cohesion: 0.50
Nodes (3): LAST_MOMENT, LENGTH, PIVOT

### Community 155 - ".drop_sword"
Cohesion: 0.22
Nodes (6): SoulWhirl, Step, Draw, Shatter, Spin, WindUp

## Knowledge Gaps
- **142 isolated node(s):** `VoidCascade`, `WingGale`, `EnderStorm`, `Breath`, `Skyhammer` (+137 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1360 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `skyfall.rs`, `soul_meteor_barrage.rs`, `yielding.rs`, `soul_rift.rs`, `sword_throw.rs`, `fx`, `ServerHost`, `soul_tether.rs`, `ravager/mod.rs`, `wither/mod.rs`, `pillager/mod.rs`, `soul_whirl.rs`, `.tick`, `Zombie`, `soul_blade.rs`, `sparks`, `warden/mod.rs`, `soul_rend.rs`, `.tick`, `Skeleton`, `finale.rs`, `arrow_rain.rs`, `current`, `session_d/boss.rs`, `witch/mod.rs`, `vindicator/mod.rs`, `skeleton/mod.rs`, `.drop_sword`, `silverfish/mod.rs`, `zombie/mod.rs`, `souls.rs`, `Wither`, `Rng`, `Variant`, `session_d/attacks.rs`, `SoulTether`, `Boss`, `session_c/rite.rs`, `discard_helper`, `lib.rs`, `piglin_brute/mod.rs`, `session_a/attacks.rs`, `zoglin/mod.rs`, `stray/mod.rs`, `session_c/boss.rs`, `zombie_villager/mod.rs`, `.tick`, `Step`, `health.rs`, `Progress`, `shulker/mod.rs`, `phases.rs`, `Skeleton`, `Attack`, `Progress`, `Cue`, `slime/mod.rs`, `starless.rs`, `sound`, `wither_skeleton/mod.rs`, `EnderDragon`, `void_cascade.rs`, `breath.rs`, `transition.rs`, `config_text`, `vex/mod.rs`, `SoulRift`, `ender_storm.rs`, `art.rs`?**
  _High betweenness centrality (0.259) - this node is a cross-community bridge._
- **Are the 109 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 109 INFERRED edges - model-reasoned connections that need verification._
- **What connects `VoidCascade`, `WingGale`, `EnderStorm` to the rest of the system?**
  _142 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.14130434782608695 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `BossAdvancement` to `snow_golem.rs`, `copper_golem.rs`, `compendium.rs`, `profile`, `session_c/mod.rs`, `ravager/mod.rs`, `wither/mod.rs`, `pillager/mod.rs`, `warden/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `witch/mod.rs`, `vindicator/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `silverfish/mod.rs`, `Variant`, `Boss`, `hurt`, `piglin_brute/mod.rs`, `elder_guardian.rs`, `guardian.rs`, `zoglin/mod.rs`, `stray/mod.rs`, `zombie_villager/mod.rs`, `Move`, `tick_spawning`, `souls_power.rs`, `shulker/mod.rs`, `files`, `armor.rs`, `polar_bear.rs`, `piglin.rs`, `Tuning`, `Tier`, `Cue`, `evoker.rs`, `PhaseSpec`, `creaking.rs`, `slime/mod.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `ghast.rs`, `zombified_piglin.rs`, `hoglin.rs`, `creeper.rs`, `blaze.rs`, `vex/mod.rs`, `session_a/mod.rs`, `session_d/mod.rs`, `phantom.rs`, `Encounter`, `magma_cube.rs`?**
  _High betweenness centrality (0.086) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05587808417997097 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `skyfall.rs`, `soul_meteor_barrage.rs`, `yielding.rs`, `sword_throw.rs`, `fx`, `soul_tether.rs`, `ravager/mod.rs`, `wither/mod.rs`, `pillager/mod.rs`, `soul_whirl.rs`, `State`, `.tick`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Zombie`, `Skeleton`, `arrow_rain.rs`, `.drop_sword`, `session_d/boss.rs`, `witch/mod.rs`, `vindicator/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `silverfish/mod.rs`, `Ctx`, `Wither`, `Rng`, `Variant`, `session_d/attacks.rs`, `discard_helper`, `piglin_brute/mod.rs`, `session_a/attacks.rs`, `zoglin/mod.rs`, `stray/mod.rs`, `session_c/boss.rs`, `zombie_villager/mod.rs`, `.tick`, `Step`, `Progress`, `shulker/mod.rs`, `Skeleton`, `Progress`, `Cue`, `slime/mod.rs`, `starless.rs`, `sound`, `wither_skeleton/mod.rs`, `EnderDragon`, `void_cascade.rs`, `breath.rs`, `config_text`, `State`, `vex/mod.rs`, `ender_storm.rs`, `art.rs`?**
  _High betweenness centrality (0.083) - this node is a cross-community bridge._