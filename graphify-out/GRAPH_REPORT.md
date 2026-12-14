# Graph Report - just-another-bosses-session-d  (2026-12-15)

## Corpus Check
- 146 files · ~234,765 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 4411 nodes · 11312 edges · 166 communities (148 shown, 18 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 525 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9c83968d`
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
- witch/mod.rs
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
- moves.rs
- Mod
- session_d/boss.rs
- vex/mod.rs
- piglin_brute/mod.rs
- skeleton/mod.rs
- zombie/mod.rs
- shows.rs
- warden/rebirth.rs
- block
- LeapAttack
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
- Wither
- sonic_wave.rs
- Step
- witch/mod.rs
- lift
- session_a/attacks.rs
- ravager/mod.rs
- vindicator/mod.rs
- zombie_villager/mod.rs
- piglin.rs
- session_d/rite.rs
- burst
- Skeleton
- parched.rs
- session_a/profile.rs
- ring
- fx
- .key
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
- PhaseSpec
- Cue
- zombified_piglin.rs
- config
- Session A: hostile mob bosses
- vex/mod.rs
- slime/mod.rs
- creaking.rs
- sound
- zombified_piglin.rs
- silverfish/mod.rs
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
- lib.rs
- AGENT_COMMS — shared coordination log
- blaze.rs
- elder_guardian.rs
- Settings
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Wither
- discard_on
- Encounter
- distance
- Ctx
- pillager/mod.rs
- helper_nbt
- .clean_up
- Tier
- starless.rs
- BossAdvancement
- soul_rift.rs
- Session B: hostile mob bosses
- creeper.rs
- ender_storm.rs
- crystal_lance.rs
- Encounter
- damage.rs
- wither_skeleton/mod.rs
- yielding.rs
- Session B progress — hostile-mob bosses
- profile
- field.rs
- Design
- blaze.rs
- Session C progress — mob bosses
- phantom.rs
- shulker/mod.rs
- zoglin/mod.rs
- drowned.rs
- Brute
- iron_golem.rs
- Verdict
- Rot
- Move
- Hex
- .tick
- .start
- .tracker
- PodAttack
- MarkState
- .tick
- stomp.rs
- .tick
- HostSide
- strikes.rs
- Cadence
- NovaAttack
- State
- State
- Settings
- Step
- blade_rotation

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
- `EnderDragon` --references--> `Finale`  [INFERRED]
  src/bosses/ender_dragon/mod.rs → src/bosses/ender_dragon/finale.rs
- `EnderDragon` --references--> `Playing`  [INFERRED]
  src/bosses/ender_dragon/mod.rs → src/common/cue.rs
- `EnderDragon` --references--> `Scaling`  [INFERRED]
  src/bosses/ender_dragon/mod.rs → src/common/health.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/session_a/blaze.rs → src/common/advancements.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`
- 2-file cycle: `src/bosses/session_c/attacks.rs -> src/bosses/session_c/shows.rs -> src/bosses/session_c/attacks.rs`

## Communities (166 total, 18 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.13
Nodes (21): Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of() (+13 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.05
Nodes (44): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+36 more)

### Community 2 - "Ability"
Cohesion: 0.08
Nodes (42): aim(), mark(), Anchor, Blink, Bloom, Boxed, Bug, BUG_FUSE (+34 more)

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
Cohesion: 0.08
Nodes (21): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+13 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.06
Nodes (31): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+23 more)

### Community 14 - "phases.rs"
Cohesion: 0.06
Nodes (46): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+38 more)

### Community 15 - "witch/mod.rs"
Cohesion: 0.06
Nodes (33): RITE, RITE, RITE, RITE, RITE, RITE, RITE, RITE (+25 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.12
Nodes (11): set_immune(), Settings, start_death(), State, Attacking, Dead, Idle, Tuning (+3 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.06
Nodes (27): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+19 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (23): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+15 more)

### Community 22 - "advancements.rs"
Cohesion: 0.08
Nodes (35): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+27 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash, The fight (+6 more)

### Community 24 - "MobBoss"
Cohesion: 0.10
Nodes (14): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, showpiece_prop() (+6 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "moves.rs"
Cohesion: 0.06
Nodes (28): add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, discard(), Leap (+20 more)

### Community 28 - "session_d/boss.rs"
Cohesion: 0.11
Nodes (7): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings

### Community 29 - "vex/mod.rs"
Cohesion: 0.07
Nodes (27): ring_config(), RingDefaults, MARK, ADVANCEMENT, BLADES_CUE, BROOD_CUE, CRYING, EMERALD (+19 more)

### Community 30 - "piglin_brute/mod.rs"
Cohesion: 0.06
Nodes (33): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+25 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (31): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+23 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.04
Nodes (63): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+55 more)

### Community 33 - "shows.rs"
Cohesion: 0.21
Nodes (14): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), ring() (+6 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "block"
Cohesion: 0.05
Nodes (26): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, Dash, KIND (+18 more)

### Community 36 - "LeapAttack"
Cohesion: 0.33
Nodes (5): LeapAttack, LeapState, Aim, Flight, LeapSpec

### Community 37 - "common/fx.rs"
Cohesion: 0.09
Nodes (34): block_display(), compound(), DIMENSIONS, discard_all(), discard_helper(), discard_if_unused(), discard_unused(), discard_unused_some() (+26 more)

### Community 39 - "lift"
Cohesion: 0.07
Nodes (12): CageAttack, ChainAttack, ground_center(), ground_of(), PillarAttack, PillarState, Aim, Done (+4 more)

### Community 40 - "Playing"
Cohesion: 0.06
Nodes (11): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Warp, CUE, DISTANCE_DEFAULT (+3 more)

### Community 41 - "variant.rs"
Cohesion: 0.08
Nodes (22): config_text(), Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), gear(), no_drop() (+14 more)

### Community 42 - "Playing"
Cohesion: 0.06
Nodes (23): BurrowAttack, CageAttack, ClockAttack, ClockZone, ConeAttack, cue_of(), DebuffAttack, FissureAttack (+15 more)

### Community 43 - "Warden"
Cohesion: 0.21
Nodes (3): helper_nbt(), Warden, clear()

### Community 44 - "lift"
Cohesion: 0.11
Nodes (23): configs(), create(), configs(), create(), forget_rites(), on_item(), RITES, tick_rites() (+15 more)

### Community 45 - ".living_damage_pre"
Cohesion: 0.05
Nodes (46): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+38 more)

### Community 46 - "Kind"
Cohesion: 0.06
Nodes (50): ConstructAttack, TetherAttack, Ability, Aura, CageSpec, ConstructSpec, DeathFx, DebuffSpec (+42 more)

### Community 47 - "Wither"
Cohesion: 0.17
Nodes (7): State, Attacking, Dead, Idle, Recovering, Rising, Wither

### Community 48 - "sonic_wave.rs"
Cohesion: 0.09
Nodes (21): Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch, launch_source() (+13 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "witch/mod.rs"
Cohesion: 0.12
Nodes (10): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+2 more)

### Community 51 - "lift"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.05
Nodes (37): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+29 more)

### Community 53 - "ravager/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL, KIND (+8 more)

### Community 54 - "vindicator/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, AXE, CLEAVE_CUE, COBBLE, FIGHT_SCALE, GUARD_CUE, is_marked(), KIND (+12 more)

### Community 55 - "zombie_villager/mod.rs"
Cohesion: 0.06
Nodes (32): charge_config(), ChargeDefaults, CHARGE, FIREBOMB, CHARGE, CRAWL, MIRE, zone_config() (+24 more)

### Community 56 - "piglin.rs"
Cohesion: 0.10
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHAIN, CUE_CLEAVE, CUE_RAIN, CUE_TOLL, GEAR (+7 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "burst"
Cohesion: 0.11
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 59 - "Skeleton"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME, NOVA_CUE (+5 more)

### Community 60 - "parched.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP, CUE_VOLLEY (+10 more)

### Community 61 - "session_a/profile.rs"
Cohesion: 0.11
Nodes (40): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, display_id() (+32 more)

### Community 62 - "ring"
Cohesion: 0.16
Nodes (16): sample(), DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy() (+8 more)

### Community 63 - "fx"
Cohesion: 0.23
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 64 - ".key"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_CAGE, CUE_ORBIT, CUE_TEARS, CUE_WALL, KIND (+8 more)

### Community 65 - "The Corrupted"
Cohesion: 0.04
Nodes (45): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (19): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+11 more)

### Community 67 - "Tier"
Cohesion: 0.15
Nodes (18): discard(), glide(), hurt_annulus(), hurt_zone(), hurt_zone_from(), hurt_zone_fx(), impact(), lay_effect() (+10 more)

### Community 68 - "BossAdvancement"
Cohesion: 0.19
Nodes (15): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power(), POWER (+7 more)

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
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER, NAME (+10 more)

### Community 74 - "sniffer.rs"
Cohesion: 0.03
Nodes (71): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES, CUT_COPPER (+63 more)

### Community 75 - "session_d/fx.rs"
Cohesion: 0.18
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 76 - "forget"
Cohesion: 0.13
Nodes (16): Cleave, Dart, Dash, glow(), ground(), Hex, Howl, Leap (+8 more)

### Community 77 - "MobBoss"
Cohesion: 0.13
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 78 - "husk.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL, GEAR (+10 more)

### Community 79 - "pillager/mod.rs"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "moves.rs"
Cohesion: 0.15
Nodes (3): Flicker, FlickerSettings, Summons

### Community 81 - "PhaseSpec"
Cohesion: 0.11
Nodes (17): PHASES, ABILITIES, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL, KIND (+9 more)

### Community 82 - "Cue"
Cohesion: 0.06
Nodes (41): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+33 more)

### Community 83 - "zombified_piglin.rs"
Cohesion: 0.28
Nodes (3): dir_at(), points(), SweepAttack

### Community 84 - "config"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Session A: hostile mob bosses"
Cohesion: 0.06
Nodes (33): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+25 more)

### Community 86 - "vex/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_PILLARS, CUE_STARE, KIND (+8 more)

### Community 87 - "slime/mod.rs"
Cohesion: 0.07
Nodes (22): ADVANCEMENT, BROOD_CUE, FIGHT_SCALE, GLOBS_CUE, is_marked(), KIND, MARKER_TAG, MAX_HEALTH (+14 more)

### Community 88 - "creaking.rs"
Cohesion: 0.08
Nodes (39): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+31 more)

### Community 89 - "sound"
Cohesion: 0.10
Nodes (18): exhausted(), rise(), Rebirth, Settings, SoulBlade, summon_meteor(), ground(), Meteor (+10 more)

### Community 90 - "zombified_piglin.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 91 - "silverfish/mod.rs"
Cohesion: 0.05
Nodes (29): TRIBUTE, BARRAGE, EARTHBREAK, ADVANCEMENT, CRAWL_CUE, FIGHT_SCALE, GNAW_CUE, INFESTED (+21 more)

### Community 92 - "creeper.rs"
Cohesion: 0.07
Nodes (27): Shape, Ambush, Anchor, Blink, Bloom, Cage, Cleave, Collapse (+19 more)

### Community 93 - "EnderDragon"
Cohesion: 0.13
Nodes (11): Anchor, EnderDragon, Settings, State, Attacking, Dead, Idle, Recovering (+3 more)

### Community 94 - "ghast.rs"
Cohesion: 0.26
Nodes (5): clear_dash_path(), LineAttack, LineSpec, normalize(), segment_distance()

### Community 95 - "ender_dragon/effects.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 96 - "State"
Cohesion: 0.08
Nodes (20): Settings, ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height() (+12 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.14
Nodes (20): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+12 more)

### Community 98 - "Pattern"
Cohesion: 0.12
Nodes (27): kind(), kind_name(), num(), Pattern, Blades, Burrow, Cage, Clock (+19 more)

### Community 99 - "Skeleton"
Cohesion: 0.19
Nodes (7): effect(), flag(), num(), ticks(), effect(), flag(), Values

### Community 100 - "burst"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 101 - "art.rs"
Cohesion: 0.14
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 102 - "stray/mod.rs"
Cohesion: 0.05
Nodes (32): burst_config(), BurstDefaults, WAR_CRY, BELLOW, BLOOM, NOVA, ADVANCEMENT, ARROW (+24 more)

### Community 103 - "field.rs"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 104 - "lib.rs"
Cohesion: 0.12
Nodes (3): BossKey, SWEEP_EVERY, Tracker

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "blaze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLAR, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 107 - "elder_guardian.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CALL, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL (+9 more)

### Community 108 - "Settings"
Cohesion: 0.05
Nodes (29): sweep_config(), SweepDefaults, ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, EARTHBREAK_CUE, ESCORT_CUE (+21 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.19
Nodes (14): burst(), dense(), dust(), dust_dense(), LIGHT, points(), register(), set_health() (+6 more)

### Community 112 - "Wither"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 114 - "Encounter"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_STAMPEDE, CUE_WALL, KIND (+8 more)

### Community 115 - "distance"
Cohesion: 0.22
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 116 - "Ctx"
Cohesion: 0.11
Nodes (22): annulus(), disc(), display(), ground(), GROUND_DOWN, GROUND_UP, impact(), line() (+14 more)

### Community 117 - "pillager/mod.rs"
Cohesion: 0.07
Nodes (22): ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE (+14 more)

### Community 118 - "helper_nbt"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - ".clean_up"
Cohesion: 0.15
Nodes (13): config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), is_marked(), on_item() (+5 more)

### Community 120 - "Tier"
Cohesion: 0.21
Nodes (8): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick()

### Community 121 - "starless.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, CUE_SWOOP, KIND (+8 more)

### Community 122 - "BossAdvancement"
Cohesion: 0.14
Nodes (13): ADVANCEMENT, advancement_for_kind(), ADVANCEMENTS, ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), Ability (+5 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.07
Nodes (29): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+21 more)

### Community 124 - "Session B: hostile mob bosses"
Cohesion: 0.22
Nodes (9): Creaking: Pale Creaking (mini-boss), Elder Guardian: Ancient Guardian (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss) (+1 more)

### Community 125 - "creeper.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHAIN, CUE_CHARGE, CUE_ORBIT, CUE_POOL, CUE_WALL, KIND (+8 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "Encounter"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME, PHASES (+8 more)

### Community 129 - "damage.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "wither_skeleton/mod.rs"
Cohesion: 0.05
Nodes (27): LINE, line_config(), LineDefaults, GLACIAL, VERDICT, ADVANCEMENT, BLACKSTONE, CINDER (+19 more)

### Community 131 - "yielding.rs"
Cohesion: 0.13
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "profile"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME, PHASES (+5 more)

### Community 134 - "field.rs"
Cohesion: 0.13
Nodes (6): CUE, Field, Settings, Burrow, CUE, Settings

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "blaze.rs"
Cohesion: 0.18
Nodes (7): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick()

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.15
Nodes (12): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), Only remaining item, Session C progress — mob bosses (+4 more)

### Community 138 - "phantom.rs"
Cohesion: 0.21
Nodes (9): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note(), same_seed_same_sequence() (+1 more)

### Community 139 - "shulker/mod.rs"
Cohesion: 0.06
Nodes (24): ADVANCEMENT, AMETHYST, BLOOM_CUE, Choir, CHOIR, CHOIR_CUE, DEEPSLATE, FIGHT_SCALE (+16 more)

### Community 140 - "zoglin/mod.rs"
Cohesion: 0.06
Nodes (23): LAST_MOMENT, LENGTH, PIVOT, ADVANCEMENT, BELLOW_CUE, CRIMSON, FIGHT_SCALE, FLESH (+15 more)

### Community 141 - "drowned.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME, PHASES (+6 more)

### Community 143 - "iron_golem.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, CAGE_CUE, CHARGE_CUE, KIND, MARKER, NAME, PHASES (+5 more)

### Community 146 - "Move"
Cohesion: 0.17
Nodes (10): Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer, Starless, TurningEye (+2 more)

### Community 148 - ".tick"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 151 - "PodAttack"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 152 - "MarkState"
Cohesion: 0.22
Nodes (7): MarkAttack, MarkState, Aim, Done, Fall, Wait, Shot

### Community 154 - "stomp.rs"
Cohesion: 0.22
Nodes (4): CUE, KIND, Layer, layer()

### Community 158 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 159 - "Cadence"
Cohesion: 0.43
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 161 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 162 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 163 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 164 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 165 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

## Knowledge Gaps
- **170 isolated node(s):** `mod-just-another-bosses`, `VoidCascade`, `WingGale`, `EnderStorm`, `Breath` (+165 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1477 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `Ability`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `witch/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `MobBoss`, `arrow_rain.rs`, `moves.rs`, `session_d/boss.rs`, `vex/mod.rs`, `piglin_brute/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `shows.rs`, `block`, `LeapAttack`, `common/fx.rs`, `lift`, `Playing`, `variant.rs`, `Playing`, `Warden`, `lift`, `.living_damage_pre`, `Kind`, `Wither`, `sonic_wave.rs`, `witch/mod.rs`, `lift`, `session_a/attacks.rs`, `vindicator/mod.rs`, `zombie_villager/mod.rs`, `burst`, `fx`, `health.rs`, `Tier`, `transition.rs`, `forget`, `MobBoss`, `moves.rs`, `Cue`, `zombified_piglin.rs`, `config`, `slime/mod.rs`, `creaking.rs`, `sound`, `silverfish/mod.rs`, `EnderDragon`, `ghast.rs`, `State`, `burst`, `art.rs`, `stray/mod.rs`, `lib.rs`, `Settings`, `ender_dragon/effects.rs`, `distance`, `pillager/mod.rs`, `soul_rift.rs`, `ender_storm.rs`, `crystal_lance.rs`, `damage.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `field.rs`, `shulker/mod.rs`, `zoglin/mod.rs`, `Brute`, `Verdict`, `Rot`, `Move`, `Hex`, `.start`, `PodAttack`, `MarkState`, `.tick`, `stomp.rs`, `.tick`, `NovaAttack`?**
  _High betweenness centrality (0.301) - this node is a cross-community bridge._
- **Are the 158 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 158 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `VoidCascade`, `WingGale` to the rest of the system?**
  _170 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13230769230769232 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Playing` to `damage.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `Ability`, `soul_meteor_barrage.rs`, `field.rs`, `.tick`, `stomp.rs`, `SwordThrow`, `shulker/mod.rs`, `zoglin/mod.rs`, `wither/mod.rs`, `Brute`, `witch/mod.rs`, `Verdict`, `Rot`, `Move`, `Hex`, `warden/mod.rs`, `.start`, `soul_blade.rs`, `PodAttack`, `MobBoss`, `MarkState`, `moves.rs`, `arrow_rain.rs`, `session_d/boss.rs`, `vex/mod.rs`, `piglin_brute/mod.rs`, `skeleton/mod.rs`, `NovaAttack`, `shows.rs`, `State`, `State`, `LeapAttack`, `block`, `zombie/mod.rs`, `lift`, `variant.rs`, `Playing`, `Kind`, `Wither`, `sonic_wave.rs`, `witch/mod.rs`, `lift`, `session_a/attacks.rs`, `vindicator/mod.rs`, `zombie_villager/mod.rs`, `burst`, `soul_tether.rs`, `.tick`, `Tier`, `forget`, `MobBoss`, `moves.rs`, `soul_whirl.rs`, `Cue`, `zombified_piglin.rs`, `config`, `Zombie`, `slime/mod.rs`, `sound`, `silverfish/mod.rs`, `EnderDragon`, `ghast.rs`, `State`, `art.rs`, `stray/mod.rs`, `soul_rend.rs`, `Settings`, `distance`, `Ctx`, `pillager/mod.rs`, `ender_storm.rs`, `crystal_lance.rs`?**
  _High betweenness centrality (0.077) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05263157894736842 - nodes in this community are weakly interconnected._
- **Why does `Kind` connect `session_a/profile.rs` to `Encounter`, `wither_skeleton/mod.rs`, `SwordThrow`, `profile`, `field.rs`, `shulker/mod.rs`, `zoglin/mod.rs`, `drowned.rs`, `witch/mod.rs`, `iron_golem.rs`, `wither/rebirth.rs`, `PodAttack`, `arrow_rain.rs`, `moves.rs`, `vex/mod.rs`, `piglin_brute/mod.rs`, `shows.rs`, `block`, `LeapAttack`, `lift`, `Playing`, `Kind`, `sonic_wave.rs`, `witch/mod.rs`, `session_a/attacks.rs`, `ravager/mod.rs`, `vindicator/mod.rs`, `zombie_villager/mod.rs`, `piglin.rs`, `Skeleton`, `parched.rs`, `.key`, `Tier`, `bogged.rs`, `breeze.rs`, `Tier`, `sniffer.rs`, `forget`, `husk.rs`, `PhaseSpec`, `Cue`, `vex/mod.rs`, `slime/mod.rs`, `zombified_piglin.rs`, `silverfish/mod.rs`, `stray/mod.rs`, `blaze.rs`, `elder_guardian.rs`, `Settings`, `Encounter`, `distance`, `Ctx`, `pillager/mod.rs`, `starless.rs`, `BossAdvancement`, `creeper.rs`?**
  _High betweenness centrality (0.077) - this node is a cross-community bridge._