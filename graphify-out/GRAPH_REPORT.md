# Graph Report - just-another-bosses-session-d  (2026-12-15)

## Corpus Check
- 146 files · ~232,730 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 4406 nodes · 11447 edges · 154 communities (140 shown, 14 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 524 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `34f4bd39`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- Ability
- compendium.rs
- SwordThrow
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
- slime/mod.rs
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Bosses: every ability
- MobBoss
- arrow_rain.rs
- souls.rs
- lib.rs
- session_d/boss.rs
- vex/mod.rs
- dash.rs
- skeleton/mod.rs
- zombie/mod.rs
- shows.rs
- warden/rebirth.rs
- Ctx
- Wither
- common/fx.rs
- reset_config.sh
- lift
- Playing
- variant.rs
- Playing
- Warden
- lift
- .living_damage_pre
- Kind
- discard_on
- sonic_wave.rs
- Step
- witch/mod.rs
- lift
- session_a/attacks.rs
- ravager/mod.rs
- stomp.rs
- compound
- Cadence
- session_d/rite.rs
- burst
- Skeleton
- parched.rs
- session_a/profile.rs
- ring
- fx
- The Corrupted
- health.rs
- Tier
- BossAdvancement
- transition.rs
- bogged.rs
- breeze.rs
- Session A — Hostile Mob Bosses: progress
- Tier
- sniffer.rs
- session_d/fx.rs
- forget
- MobBoss
- husk.rs
- pillager/mod.rs
- moves.rs
- Encounter
- Cue
- zombified_piglin.rs
- config
- Session A: hostile mob bosses
- vex/mod.rs
- discard
- creaking.rs
- sound
- zombified_piglin.rs
- blaze.rs
- creeper.rs
- EnderDragon
- ghast.rs
- ender_dragon/effects.rs
- State
- session_a/rite.rs
- Pattern
- Skeleton
- burst
- art.rs
- stray/mod.rs
- field.rs
- elder_guardian.rs
- AGENT_COMMS — shared coordination log
- blaze.rs
- drowned.rs
- Settings
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Wither
- session_d/effects.rs
- Encounter
- distance
- Ctx
- RingDefaults
- helper_nbt
- .clean_up
- Tier
- starless.rs
- session_a/effects.rs
- soul_rift.rs
- Session B: hostile mob bosses
- .tick
- ender_storm.rs
- crystal_lance.rs
- ServerHost
- damage.rs
- wither_skeleton/mod.rs
- yielding.rs
- Session B progress — hostile-mob bosses
- kills.rs
- field.rs
- Design
- blaze.rs
- Session C progress — mob bosses
- phantom.rs
- spawn_display
- OrbitDefaults
- HostSide
- copper_golem.rs
- dash.rs
- altar_flesh
- sonic_wave.rs
- Field
- Move
- .tick
- .start
- .load
- PodAttack
- MarkState
- .tick

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 711 edges
2. `Rng` - 291 edges
3. `Cue` - 278 edges
4. `Attack` - 207 edges
5. `lift()` - 194 edges
6. `Progress` - 151 edges
7. `Playing` - 143 edges
8. `BossAdvancement` - 131 edges
9. `Kind` - 113 edges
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
- `line()` --calls--> `block()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`
- 2-file cycle: `src/bosses/session_c/attacks.rs -> src/bosses/session_c/shows.rs -> src/bosses/session_c/attacks.rs`

## Communities (154 total, 14 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.12
Nodes (25): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+17 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (40): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+32 more)

### Community 2 - "Ability"
Cohesion: 0.18
Nodes (18): aim(), ground(), mark(), Anchor, Blink, Bloom, Cage, Collapse (+10 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "SwordThrow"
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
Cohesion: 0.06
Nodes (28): CALL, CONFIG, ground(), GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH (+20 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (26): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+18 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (40): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, clear_size() (+32 more)

### Community 15 - "slime/mod.rs"
Cohesion: 0.04
Nodes (50): BurstDefaults, WAR_CRY, BELLOW, BLOOM, ADVANCEMENT, BROOD_CUE, FIGHT_SCALE, GLOBS_CUE (+42 more)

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
Nodes (29): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+21 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.06
Nodes (32): ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE, FIRST_COOLDOWN (+24 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (23): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+15 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (49): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+41 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, the Last Archer, The arrival, The dash, The fight (+6 more)

### Community 24 - "MobBoss"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (5): BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.09
Nodes (13): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 29 - "vex/mod.rs"
Cohesion: 0.06
Nodes (25): ADVANCEMENT, BLADES_CUE, BROOD_CUE, CRYING, EMERALD, FIGHT_SCALE, Flicker, FLICKER_CUE (+17 more)

### Community 30 - "dash.rs"
Cohesion: 0.04
Nodes (53): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+45 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.10
Nodes (22): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+14 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (46): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+38 more)

### Community 33 - "shows.rs"
Cohesion: 0.07
Nodes (24): Boxed, Bug, BUG_FUSE, BUG_LIFE, BUG_SPEED, CONE_HALF_ANGLE, CORE_TICKS, CROSS_HALF_WIDTH (+16 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Ctx"
Cohesion: 0.08
Nodes (20): annulus(), Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp (+12 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.09
Nodes (34): block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+26 more)

### Community 39 - "lift"
Cohesion: 0.07
Nodes (11): ChainAttack, offset(), PillarAttack, PillarState, Aim, Done, Rise, Wait (+3 more)

### Community 40 - "Playing"
Cohesion: 0.08
Nodes (18): CageAttack, CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Warp, CUE (+10 more)

### Community 41 - "variant.rs"
Cohesion: 0.08
Nodes (24): Brain, config_text(), Death, death_burst(), DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget() (+16 more)

### Community 42 - "Playing"
Cohesion: 0.04
Nodes (45): BladesAttack, BladeState, Aim, Fall, Wait, BurrowAttack, burst(), CageAttack (+37 more)

### Community 43 - "Warden"
Cohesion: 0.14
Nodes (11): Absorb, Settings, State, Attacking, Dead, Idle, Recovering, Rising (+3 more)

### Community 44 - "lift"
Cohesion: 0.09
Nodes (16): ADVANCEMENTS, create(), create(), new(), new(), new(), new(), new() (+8 more)

### Community 45 - ".living_damage_pre"
Cohesion: 0.15
Nodes (24): altar_at(), consume_altar(), EMPTY_GRID, forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 46 - "Kind"
Cohesion: 0.07
Nodes (59): Ability, Aura, BladesSpec, BurrowSpec, CageSpec, ClockSpec, ConeSpec, ConstructSpec (+51 more)

### Community 48 - "sonic_wave.rs"
Cohesion: 0.10
Nodes (19): Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch, launch_source() (+11 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "witch/mod.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 51 - "lift"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.06
Nodes (33): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+25 more)

### Community 53 - "ravager/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL, KIND (+8 more)

### Community 54 - "stomp.rs"
Cohesion: 0.21
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 55 - "compound"
Cohesion: 0.07
Nodes (26): ChargeDefaults, CHARGE, CHARGE, CRAWL, GORE, ADVANCEMENT, CALL_CUE, DIRT (+18 more)

### Community 56 - "Cadence"
Cohesion: 0.23
Nodes (7): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), same_seed_same_sequence(), unit_stays_in_range()

### Community 57 - "session_d/rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "burst"
Cohesion: 0.08
Nodes (20): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+12 more)

### Community 59 - "Skeleton"
Cohesion: 0.13
Nodes (10): Settings, Skeleton, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+2 more)

### Community 60 - "parched.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP, CUE_VOLLEY (+10 more)

### Community 61 - "session_a/profile.rs"
Cohesion: 0.10
Nodes (36): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, GearPiece (+28 more)

### Community 63 - "fx"
Cohesion: 0.10
Nodes (17): GROUND_DOWN, GROUND_UP, line(), segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE, CONFIG (+9 more)

### Community 65 - "The Corrupted"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Copper Timekeeper (Copper Golem), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 67 - "Tier"
Cohesion: 0.08
Nodes (30): disc(), impact(), mark_disc(), mark_lane(), move_shard(), place(), push(), shard() (+22 more)

### Community 68 - "BossAdvancement"
Cohesion: 0.19
Nodes (17): ADVANCEMENT, BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted() (+9 more)

### Community 69 - "transition.rs"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 70 - "bogged.rs"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_FAN, CUE_PILLARS, CUE_POOL, CUE_VOLLEY (+11 more)

### Community 71 - "breeze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_CAGE, CUE_ORBIT, CUE_SHEAR, CUE_WALL, KIND (+8 more)

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "Tier"
Cohesion: 0.09
Nodes (19): ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER, NAME (+11 more)

### Community 74 - "sniffer.rs"
Cohesion: 0.03
Nodes (71): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES, CUT_COPPER (+63 more)

### Community 75 - "session_d/fx.rs"
Cohesion: 0.18
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 76 - "forget"
Cohesion: 0.20
Nodes (15): Cleave, Dart, Dash, glow(), Hex, Howl, Leap, Nova (+7 more)

### Community 77 - "MobBoss"
Cohesion: 0.13
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 78 - "husk.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL, GEAR (+10 more)

### Community 79 - "pillager/mod.rs"
Cohesion: 0.05
Nodes (45): ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE (+37 more)

### Community 80 - "moves.rs"
Cohesion: 0.08
Nodes (18): add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, Leap, leap_config() (+10 more)

### Community 81 - "Encounter"
Cohesion: 0.06
Nodes (29): ABILITIES, ADVANCEMENT, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME, PHASES (+21 more)

### Community 82 - "Cue"
Cohesion: 0.03
Nodes (70): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+62 more)

### Community 83 - "zombified_piglin.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, CUE_HAUNT, CUE_LEAP, CUE_REAP, CUE_ROAR, CUE_ROT, GEAR (+7 more)

### Community 84 - "config"
Cohesion: 0.11
Nodes (14): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+6 more)

### Community 85 - "Session A: hostile mob bosses"
Cohesion: 0.06
Nodes (33): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Cave Spider: Deep Brood, what the mine buried, Copper Golem: The Copper Timekeeper, Creeper: The Last Fuse, Drowned: Drowned Admiral, captain of the last crew, Enderman: Long Look, Unblinking Enderman (+25 more)

### Community 86 - "vex/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_PILLARS, CUE_STARE, KIND (+8 more)

### Community 87 - "discard"
Cohesion: 0.08
Nodes (4): discard(), Mire, Settings, size_one()

### Community 88 - "creaking.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 89 - "sound"
Cohesion: 0.09
Nodes (25): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, exhausted(), rise() (+17 more)

### Community 90 - "zombified_piglin.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 91 - "blaze.rs"
Cohesion: 0.03
Nodes (78): SweepDefaults, SPEC, SPEC, ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, EARTHBREAK_CUE (+70 more)

### Community 92 - "creeper.rs"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - "ghast.rs"
Cohesion: 0.27
Nodes (4): clear_dash_path(), LineAttack, LineSpec, segment_distance()

### Community 95 - "ender_dragon/effects.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 96 - "State"
Cohesion: 0.09
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.14
Nodes (20): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+12 more)

### Community 98 - "Pattern"
Cohesion: 0.13
Nodes (26): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+18 more)

### Community 99 - "Skeleton"
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 100 - "burst"
Cohesion: 0.26
Nodes (5): Rain, RainDefaults, RainSettings, Shot, VOLLEY

### Community 102 - "stray/mod.rs"
Cohesion: 0.04
Nodes (47): FIREBOMB, MIRE, ZoneDefaults, ADVANCEMENT, ARROW, BOW, FIGHT_SCALE, GLACIAL_CUE (+39 more)

### Community 103 - "field.rs"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 104 - "elder_guardian.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CALL, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL (+9 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "blaze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLAR, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 107 - "drowned.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME, PHASES (+6 more)

### Community 108 - "Settings"
Cohesion: 0.20
Nodes (22): burst_config(), charge_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text(), config_text() (+14 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (17): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), Checks, Checks, Commits, Design decisions, Files updated, Inventory at start (historical) (+9 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.19
Nodes (14): burst(), dense(), dust(), dust_dense(), LIGHT, points(), register(), set_health() (+6 more)

### Community 112 - "Wither"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "session_d/effects.rs"
Cohesion: 0.19
Nodes (11): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+3 more)

### Community 114 - "Encounter"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_STAMPEDE, CUE_WALL, KIND (+8 more)

### Community 115 - "distance"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHAIN, CUE_CHARGE, CUE_ORBIT, CUE_POOL, CUE_WALL, KIND (+8 more)

### Community 116 - "Ctx"
Cohesion: 0.04
Nodes (16): display(), ground(), under(), summon_adds(), Brute, Settings, Ravager, Choir (+8 more)

### Community 117 - "RingDefaults"
Cohesion: 0.17
Nodes (8): Ring, RingDefaults, RingSettings, MARK, IRE, HEX, FLAME, ROT

### Community 118 - "helper_nbt"
Cohesion: 0.27
Nodes (16): tick_pending(), a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near() (+8 more)

### Community 119 - ".clean_up"
Cohesion: 0.13
Nodes (15): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget() (+7 more)

### Community 120 - "Tier"
Cohesion: 0.21
Nodes (8): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick()

### Community 121 - "starless.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, CUE_SWOOP, KIND (+8 more)

### Community 122 - "session_a/effects.rs"
Cohesion: 0.22
Nodes (8): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick()

### Community 123 - "soul_rift.rs"
Cohesion: 0.06
Nodes (35): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+27 more)

### Community 124 - "Session B: hostile mob bosses"
Cohesion: 0.22
Nodes (9): Creaking: The Heartless Wood (mini-boss), Elder Guardian: Tyrant of the Deep (mini-boss), Evoker: The Rite Unspoken (mini-boss), Iron Golem: Iron Oath, Warden of the Hearth (mini-boss), Mini-bosses, Piglin Brute: The Gilded Brute (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked (mini-boss) (+1 more)

### Community 125 - ".tick"
Cohesion: 0.06
Nodes (31): PHASES, ABILITIES, ADVANCEMENT, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL (+23 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "ServerHost"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), flesh_start(), forget_rites(), start_spawning(), tick_rites(), weapon() (+1 more)

### Community 129 - "damage.rs"
Cohesion: 0.09
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "wither_skeleton/mod.rs"
Cohesion: 0.09
Nodes (21): ADVANCEMENT, BLACKSTONE, CINDER_CUE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked() (+13 more)

### Community 131 - "yielding.rs"
Cohesion: 0.14
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.15
Nodes (12): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final) (+4 more)

### Community 133 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 134 - "field.rs"
Cohesion: 0.17
Nodes (4): CUE, Burrow, CUE, Settings

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "blaze.rs"
Cohesion: 0.18
Nodes (7): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick()

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.17
Nodes (11): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal) (+3 more)

### Community 138 - "phantom.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "spawn_display"
Cohesion: 0.25
Nodes (6): spawn_display(), showpiece_prop(), display_id(), is_block(), ground_center(), ground_of()

### Community 140 - "OrbitDefaults"
Cohesion: 0.22
Nodes (7): CHOIR, GLOBS, orbit_at(), OrbitDefaults, OrbitSettings, BLADES, FLASKS

### Community 142 - "copper_golem.rs"
Cohesion: 0.31
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 143 - "dash.rs"
Cohesion: 0.19
Nodes (11): advancement_for_kind(), configs(), advancement_for_kind(), configs(), forget_rites(), on_item(), RITES, tick_rites() (+3 more)

### Community 144 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 145 - "sonic_wave.rs"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 148 - ".tick"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 150 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 151 - "PodAttack"
Cohesion: 0.33
Nodes (6): PodAttack, PodState, Aim, Grow, Travel, Wait

### Community 152 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

## Knowledge Gaps
- **170 isolated node(s):** `mod-just-another-bosses`, `VoidCascade`, `WingGale`, `EnderStorm`, `Breath` (+165 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1459 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `Ability`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `slime/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `MobBoss`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `session_d/boss.rs`, `vex/mod.rs`, `dash.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `shows.rs`, `Ctx`, `Wither`, `common/fx.rs`, `lift`, `Playing`, `variant.rs`, `Playing`, `Warden`, `lift`, `sonic_wave.rs`, `witch/mod.rs`, `lift`, `session_a/attacks.rs`, `stomp.rs`, `compound`, `burst`, `Skeleton`, `session_a/profile.rs`, `ring`, `fx`, `health.rs`, `Tier`, `transition.rs`, `forget`, `MobBoss`, `pillager/mod.rs`, `moves.rs`, `Cue`, `config`, `discard`, `sound`, `blaze.rs`, `EnderDragon`, `ghast.rs`, `State`, `burst`, `art.rs`, `stray/mod.rs`, `ender_dragon/effects.rs`, `session_d/effects.rs`, `RingDefaults`, `session_a/effects.rs`, `soul_rift.rs`, `ender_storm.rs`, `crystal_lance.rs`, `ServerHost`, `damage.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `field.rs`, `spawn_display`, `OrbitDefaults`, `Field`, `.start`, `.tick`?**
  _High betweenness centrality (0.235) - this node is a cross-community bridge._
- **Are the 158 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 158 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `VoidCascade`, `WingGale` to the rest of the system?**
  _170 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11724137931034483 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `wither_skeleton/mod.rs`, `SwordThrow`, `field.rs`, `wither/mod.rs`, `slime/mod.rs`, `arrow_rain.rs`, `vex/mod.rs`, `dash.rs`, `Playing`, `Playing`, `Kind`, `ravager/mod.rs`, `stomp.rs`, `compound`, `parched.rs`, `session_a/profile.rs`, `bogged.rs`, `breeze.rs`, `Tier`, `sniffer.rs`, `husk.rs`, `pillager/mod.rs`, `moves.rs`, `Encounter`, `zombified_piglin.rs`, `vex/mod.rs`, `zombified_piglin.rs`, `blaze.rs`, `creeper.rs`, `EnderDragon`, `stray/mod.rs`, `elder_guardian.rs`, `blaze.rs`, `drowned.rs`, `Encounter`, `distance`, `starless.rs`, `.tick`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05568627450980392 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Tier` to `damage.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `Ability`, `soul_meteor_barrage.rs`, `field.rs`, `SwordThrow`, `spawn_display`, `OrbitDefaults`, `wither/mod.rs`, `copper_golem.rs`, `slime/mod.rs`, `soul_tether.rs`, `soul_whirl.rs`, `Field`, `soul_blade.rs`, `warden/mod.rs`, `.start`, `soul_rend.rs`, `Zombie`, `MobBoss`, `arrow_rain.rs`, `.tick`, `session_d/boss.rs`, `vex/mod.rs`, `dash.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `shows.rs`, `Ctx`, `Wither`, `common/fx.rs`, `lift`, `Playing`, `variant.rs`, `Playing`, `Warden`, `sonic_wave.rs`, `witch/mod.rs`, `lift`, `session_a/attacks.rs`, `stomp.rs`, `compound`, `Cadence`, `burst`, `Skeleton`, `ring`, `fx`, `transition.rs`, `forget`, `MobBoss`, `pillager/mod.rs`, `moves.rs`, `Cue`, `config`, `discard`, `sound`, `blaze.rs`, `EnderDragon`, `ghast.rs`, `State`, `burst`, `art.rs`, `stray/mod.rs`, `Ctx`, `RingDefaults`, `soul_rift.rs`, `ender_storm.rs`, `crystal_lance.rs`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._