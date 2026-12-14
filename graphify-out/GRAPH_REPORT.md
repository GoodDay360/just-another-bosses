# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 143 files · ~232,887 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 4360 nodes · 11207 edges · 166 communities (150 shown, 16 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 523 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `26893884`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- Attack
- compendium.rs
- discard_helper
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
- lib.rs
- session_d/boss.rs
- vex/mod.rs
- Brute
- skeleton/mod.rs
- zombie/mod.rs
- hurt
- warden/rebirth.rs
- sound
- Playing
- common/fx.rs
- reset_config.sh
- moves.rs
- session_a/specials.rs
- Variant
- .tick
- Verdict
- Boss
- session_c/rite.rs
- Kind
- phantom.rs
- Style
- Step
- turning_eye.rs
- starless.rs
- session_a/attacks.rs
- guardian.rs
- evoker.rs
- Rot
- Cadence
- session_d/rite.rs
- MobBoss
- Tier
- Move
- tick_spawning
- Oath
- armor.rs
- ghast.rs
- The Corrupted
- health.rs
- Rng
- souls_power.rs
- Choir
- files
- armor.rs
- Phase
- PhaseSpec
- Encounter
- .die
- Attack
- warden/mod.rs
- Tuning
- common/rite.rs
- Summons
- Tier
- Cue
- session_c/boss.rs
- spider.rs
- Mob bosses
- creaking.rs
- Mire
- guard.rs
- points
- endermite.rs
- Swarm
- Shape
- EnderDragon
- .tick
- sustain.rs
- void_cascade.rs
- session_a/rite.rs
- Pattern
- Values
- wing_gale.rs
- breath.rs
- stray/mod.rs
- death.rs
- variant.rs
- AGENT_COMMS — shared coordination log
- Hex
- Ravager
- zoglin/mod.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- transition.rs
- Bosses: every ability
- session_d/mod.rs
- hoglin.rs
- Watch
- burrow.rs
- Pillager
- speech.rs
- session_a/mod.rs
- art.rs
- Hex
- death.rs
- sound
- Mini-bosses
- Style
- ender_storm.rs
- crystal_lance.rs
- Charge
- skyfall.rs
- Oath
- yielding.rs
- Session B progress — hostile-mob bosses
- Brain
- .tick
- Design
- session_c/mod.rs
- Session C progress — mob bosses
- minis.rs
- PodSpec
- Frenzied
- tick_spawning
- variant.rs
- Ctx
- strikes.rs
- strikes.rs
- State
- Charge
- .start
- NovaAttack
- Tuning
- Settings
- ServerHost
- Phase
- State
- .drop_sword
- configs
- SweepAttack
- .tick
- Cadence
- cue.rs
- promote.rs
- OrbitDefaults
- State
- State
- Step

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 698 edges
2. `Rng` - 282 edges
3. `Cue` - 272 edges
4. `Attack` - 201 edges
5. `lift()` - 192 edges
6. `Progress` - 147 edges
7. `Playing` - 139 edges
8. `BossAdvancement` - 129 edges
9. `Kind` - 111 edges
10. `PhaseSpec` - 101 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/session_a/blaze.rs → src/common/advancements.rs
- `PHASE` --references--> `PhaseSpec`  [EXTRACTED]
  src/bosses/session_a/blaze.rs → src/common/phases.rs
- `CUE_ORBIT` --references--> `Cue`  [EXTRACTED]
  src/bosses/session_a/blaze.rs → src/common/cue.rs
- `CUE_CAGE` --references--> `Cue`  [EXTRACTED]
  src/bosses/session_a/blaze.rs → src/common/cue.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/session_c/attacks.rs -> src/bosses/session_c/shows.rs -> src/bosses/session_c/attacks.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (166 total, 16 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.16
Nodes (20): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "Attack"
Cohesion: 0.07
Nodes (54): aim(), Dash, glow(), ground(), Hex, Howl, Leap, mark() (+46 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "discard_helper"
Cohesion: 0.14
Nodes (3): SoulTether, SwordThrow, discard_helper()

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
Cohesion: 0.06
Nodes (31): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+23 more)

### Community 14 - "phases.rs"
Cohesion: 0.09
Nodes (31): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, color() (+23 more)

### Community 15 - "pillager/mod.rs"
Cohesion: 0.08
Nodes (20): ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE (+12 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.20
Nodes (3): set_immune(), start_death(), Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (29): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+21 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.21
Nodes (3): helper_nbt(), Warden, clear()

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (23): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+15 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+42 more)

### Community 23 - "Major bosses"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "Skeleton"
Cohesion: 0.10
Nodes (14): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, showpiece_prop() (+6 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (8): no_loot(), sweep_bars(), power(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.10
Nodes (8): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, clear_size()

### Community 29 - "vex/mod.rs"
Cohesion: 0.03
Nodes (76): ring_config(), RingDefaults, RITE, MARK, RITE, RITE, RITE, RITE (+68 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.05
Nodes (38): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), ARROW, BONE_BLOCK (+30 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (43): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+35 more)

### Community 33 - "hurt"
Cohesion: 0.16
Nodes (15): burst(), dir_at(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), in_lane() (+7 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "sound"
Cohesion: 0.09
Nodes (14): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, exhausted(), SoulRift (+6 more)

### Community 36 - "Playing"
Cohesion: 0.05
Nodes (32): CageAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, cue_of(), DebuffAttack, FissureAttack (+24 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.10
Nodes (33): block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+25 more)

### Community 39 - "moves.rs"
Cohesion: 0.10
Nodes (13): add_nbt(), Burst, BURST_LOCK, BurstSettings, discard(), paint(), Ring, RingSettings (+5 more)

### Community 40 - "session_a/specials.rs"
Cohesion: 0.06
Nodes (16): spawn_display(), CageAttack, ChainAttack, ground_center(), ground_of(), offset(), OrbitAttack, PillarAttack (+8 more)

### Community 41 - "Variant"
Cohesion: 0.19
Nodes (3): Brain, Settings, Variant

### Community 42 - ".tick"
Cohesion: 0.15
Nodes (12): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, spend_souls(), Spot (+4 more)

### Community 43 - "Verdict"
Cohesion: 0.16
Nodes (3): new(), Settings, Verdict

### Community 44 - "Boss"
Cohesion: 0.13
Nodes (15): advancement_for_kind(), ADVANCEMENTS, create(), advancement_for_kind(), create(), forget_rites(), on_item(), RITES (+7 more)

### Community 45 - "session_c/rite.rs"
Cohesion: 0.15
Nodes (24): altar_at(), consume_altar(), EMPTY_GRID, forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 46 - "Kind"
Cohesion: 0.05
Nodes (54): BurrowAttack, RollAttack, SpokesAttack, TetherAttack, Ability, Aura, BurrowSpec, CageSpec (+46 more)

### Community 47 - "phantom.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, CUE_SWOOP, KIND (+8 more)

### Community 48 - "Style"
Cohesion: 0.08
Nodes (26): FIREBOMB, MIRE, Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source() (+18 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "turning_eye.rs"
Cohesion: 0.09
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 51 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.06
Nodes (33): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+25 more)

### Community 53 - "guardian.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL, KIND (+8 more)

### Community 54 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CHAIN, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_VEXES (+10 more)

### Community 55 - "Rot"
Cohesion: 0.16
Nodes (3): new(), Rot, Settings

### Community 56 - "Cadence"
Cohesion: 0.23
Nodes (7): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), same_seed_same_sequence(), unit_stays_in_range()

### Community 57 - "session_d/rite.rs"
Cohesion: 0.06
Nodes (39): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+31 more)

### Community 58 - "MobBoss"
Cohesion: 0.18
Nodes (3): MobBoss, Settings, Transition

### Community 59 - "Tier"
Cohesion: 0.06
Nodes (31): ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER, NAME (+23 more)

### Community 60 - "Move"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.11
Nodes (40): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, display_id() (+32 more)

### Community 62 - "Oath"
Cohesion: 0.16
Nodes (3): new(), Oath, Settings

### Community 63 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 64 - "ghast.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_CAGE, CUE_ORBIT, CUE_TEARS, CUE_WALL, KIND (+8 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (19): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+11 more)

### Community 67 - "Rng"
Cohesion: 0.12
Nodes (24): mark_lane(), mark_band(), Cleave, Dart, discard(), glide(), hurt_annulus(), hurt_zone() (+16 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.20
Nodes (16): ADVANCEMENT, BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted() (+8 more)

### Community 69 - "Choir"
Cohesion: 0.11
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 70 - "files"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_FAN, CUE_PILLARS, CUE_POOL, CUE_VOLLEY (+11 more)

### Community 71 - "armor.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_CAGE, CUE_ORBIT, CUE_SHEAR, CUE_WALL, KIND (+8 more)

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "PhaseSpec"
Cohesion: 0.07
Nodes (28): PHASES, ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CALL, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP (+20 more)

### Community 74 - "Encounter"
Cohesion: 0.02
Nodes (89): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES, CUT_COPPER (+81 more)

### Community 75 - ".die"
Cohesion: 0.18
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.05
Nodes (34): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+26 more)

### Community 78 - "Tuning"
Cohesion: 0.07
Nodes (22): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL, GEAR (+14 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "Summons"
Cohesion: 0.13
Nodes (5): Flicker, FlickerSettings, new(), Settings, Summons

### Community 81 - "Tier"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL, KIND (+8 more)

### Community 82 - "Cue"
Cohesion: 0.04
Nodes (65): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+57 more)

### Community 83 - "session_c/boss.rs"
Cohesion: 0.16
Nodes (8): AGGRO_EVERY, glow(), is_player(), REFRESH_EVERY, State, Attacking, Dead, Idle

### Community 84 - "spider.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+4 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "creaking.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_PILLARS, CUE_STARE, KIND (+8 more)

### Community 87 - "Mire"
Cohesion: 0.07
Nodes (23): ADVANCEMENT, BROOD_CUE, FIGHT_SCALE, GLOBS_CUE, is_marked(), KIND, MARKER_TAG, MAX_HEALTH (+15 more)

### Community 88 - "guard.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 89 - "points"
Cohesion: 0.09
Nodes (16): rise(), Rebirth, Settings, SoulBlade, Meteor, CUE, KIND, Step (+8 more)

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 91 - "Swarm"
Cohesion: 0.18
Nodes (3): new(), Settings, Swarm

### Community 92 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - ".tick"
Cohesion: 0.26
Nodes (5): clear_dash_path(), LineAttack, LineSpec, normalize(), segment_distance()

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
Cohesion: 0.12
Nodes (27): kind(), kind_name(), num(), Pattern, Blades, Burrow, Cage, Clock (+19 more)

### Community 99 - "Values"
Cohesion: 0.21
Nodes (7): effect(), flag(), num(), ticks(), effect(), flag(), Values

### Community 100 - "wing_gale.rs"
Cohesion: 0.13
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "breath.rs"
Cohesion: 0.14
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 102 - "stray/mod.rs"
Cohesion: 0.04
Nodes (51): burst_config(), BurstDefaults, WAR_CRY, BELLOW, NOVA, line_config(), LineDefaults, ADVANCEMENT (+43 more)

### Community 103 - "death.rs"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 104 - "variant.rs"
Cohesion: 0.17
Nodes (7): State, Attacking, Dead, Idle, Recovering, Rising, Wither

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "Hex"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLAR, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 108 - "zoglin/mod.rs"
Cohesion: 0.02
Nodes (112): charge_config(), ChargeDefaults, sweep_config(), SweepDefaults, ADVANCEMENT, CALL_CUE, CHARGE, CHARGE_CUE (+104 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "transition.rs"
Cohesion: 0.11
Nodes (17): burst(), dense(), dust(), dust_dense(), LIGHT, points(), register(), set_health() (+9 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "session_d/mod.rs"
Cohesion: 0.19
Nodes (9): advancement_for_kind(), config_text(), configs(), create(), forget(), on_item(), PROFILES, register() (+1 more)

### Community 114 - "hoglin.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_STAMPEDE, CUE_WALL, KIND (+8 more)

### Community 115 - "Watch"
Cohesion: 0.16
Nodes (3): new(), Settings, Watch

### Community 116 - "burrow.rs"
Cohesion: 0.09
Nodes (11): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, Burrow, CUE, Settings, CUE (+3 more)

### Community 117 - "Pillager"
Cohesion: 0.21
Nodes (3): new(), Pillager, Settings

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "session_a/mod.rs"
Cohesion: 0.14
Nodes (15): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget() (+7 more)

### Community 120 - "art.rs"
Cohesion: 0.18
Nodes (14): disc(), GROUND_DOWN, GROUND_UP, impact(), mark_disc(), move_shard(), place(), push() (+6 more)

### Community 122 - "death.rs"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 123 - "sound"
Cohesion: 0.06
Nodes (27): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+19 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "Style"
Cohesion: 0.24
Nodes (6): Rain, rain_config(), RainDefaults, RainSettings, Shot, VOLLEY

### Community 126 - "ender_storm.rs"
Cohesion: 0.12
Nodes (13): display(), AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring (+5 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.12
Nodes (15): ground(), under(), AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND (+7 more)

### Community 128 - "Charge"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_deaths(), tick_rites(), weapon() (+1 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "Oath"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, BLACKSTONE, CINDER, CINDER_CUE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE (+12 more)

### Community 131 - "yielding.rs"
Cohesion: 0.13
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "Brain"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME, PHASES (+6 more)

### Community 134 - ".tick"
Cohesion: 0.25
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "session_c/mod.rs"
Cohesion: 0.17
Nodes (7): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick()

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.14
Nodes (13): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), One name per boss (0.2.4, branch `session-c-one-name`), Only remaining item (+5 more)

### Community 138 - "minis.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "PodSpec"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 141 - "tick_spawning"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 142 - "variant.rs"
Cohesion: 0.16
Nodes (12): Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), gear(), no_drop(), RISE (+4 more)

### Community 143 - "Ctx"
Cohesion: 0.08
Nodes (25): annulus(), line(), hurt_zone_from(), ground(), Dash, KIND, REAR_BACK, REAR_UP (+17 more)

### Community 144 - "strikes.rs"
Cohesion: 0.25
Nodes (6): altar_at(), altar_flesh(), is_marked(), on_item(), ritual_lightning(), tick_offerings()

### Community 145 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 146 - "State"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "Charge"
Cohesion: 0.43
Nodes (3): Charge, ChargeSettings, lunge_spot()

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 151 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 153 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Aim, Done, Fall, Return

### Community 154 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 156 - "configs"
Cohesion: 0.20
Nodes (4): configs(), configs(), configs(), load_config()

### Community 158 - ".tick"
Cohesion: 0.21
Nodes (6): Leap, leap_config(), LeapDefaults, LeapSettings, QUAKE, LEAPGORE

### Community 159 - "Cadence"
Cohesion: 0.15
Nodes (13): apply_name(), flush_pending(), mark_phase(), PENDING, pending(), Prelude, raise(), Rise (+5 more)

### Community 164 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 167 - "OrbitDefaults"
Cohesion: 0.22
Nodes (7): GLOBS, orbit_at(), orbit_config(), OrbitDefaults, OrbitSettings, BLADES, FLASKS

### Community 173 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 176 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 177 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

## Knowledge Gaps
- **170 isolated node(s):** `mod-just-another-bosses`, `Flame`, `Soul`, `SoulFire`, `Sculk` (+165 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1463 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `Attack`, `discard_helper`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `pillager/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Skeleton`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `session_d/boss.rs`, `vex/mod.rs`, `Brute`, `skeleton/mod.rs`, `zombie/mod.rs`, `hurt`, `sound`, `Playing`, `common/fx.rs`, `moves.rs`, `session_a/specials.rs`, `Variant`, `.tick`, `Verdict`, `Boss`, `Kind`, `Style`, `turning_eye.rs`, `starless.rs`, `session_a/attacks.rs`, `Rot`, `session_d/rite.rs`, `MobBoss`, `Oath`, `armor.rs`, `health.rs`, `Rng`, `Choir`, `warden/mod.rs`, `Tuning`, `Summons`, `Cue`, `session_c/boss.rs`, `spider.rs`, `Mire`, `points`, `Swarm`, `EnderDragon`, `.tick`, `void_cascade.rs`, `wing_gale.rs`, `breath.rs`, `stray/mod.rs`, `variant.rs`, `Ravager`, `zoglin/mod.rs`, `transition.rs`, `Watch`, `burrow.rs`, `Pillager`, `art.rs`, `Hex`, `death.rs`, `sound`, `Style`, `ender_storm.rs`, `crystal_lance.rs`, `Charge`, `skyfall.rs`, `Oath`, `yielding.rs`, `.tick`, `PodSpec`, `Frenzied`, `variant.rs`, `Charge`, `.start`, `NovaAttack`, `ServerHost`, `.drop_sword`, `SweepAttack`, `.tick`, `OrbitDefaults`?**
  _High betweenness centrality (0.235) - this node is a cross-community bridge._
- **Are the 157 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 157 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Flame`, `Soul` to the rest of the system?**
  _170 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06554621848739496 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `skyfall.rs`, `Oath`, `yielding.rs`, `soul_meteor_barrage.rs`, `discard_helper`, `.tick`, `PodSpec`, `Frenzied`, `wither/mod.rs`, `soul_tether.rs`, `pillager/mod.rs`, `soul_whirl.rs`, `Ctx`, `Zombie`, `Charge`, `.start`, `NovaAttack`, `soul_blade.rs`, `soul_rend.rs`, `Skeleton`, `arrow_rain.rs`, `State`, `.drop_sword`, `session_d/boss.rs`, `vex/mod.rs`, `.tick`, `Brute`, `SweepAttack`, `skeleton/mod.rs`, `zombie/mod.rs`, `sound`, `Playing`, `moves.rs`, `session_a/specials.rs`, `Variant`, `.tick`, `Verdict`, `State`, `Kind`, `Style`, `State`, `turning_eye.rs`, `starless.rs`, `session_a/attacks.rs`, `Rot`, `MobBoss`, `Oath`, `Rng`, `variant.rs`, `Attack`, `warden/mod.rs`, `Tuning`, `Summons`, `Cue`, `session_c/boss.rs`, `spider.rs`, `Mire`, `points`, `Swarm`, `EnderDragon`, `.tick`, `void_cascade.rs`, `wing_gale.rs`, `breath.rs`, `stray/mod.rs`, `variant.rs`, `Ravager`, `zoglin/mod.rs`, `Watch`, `burrow.rs`, `Pillager`, `Hex`, `Style`, `ender_storm.rs`, `crystal_lance.rs`?**
  _High betweenness centrality (0.097) - this node is a cross-community bridge._
- **Should `Attack` be split into smaller, more focused modules?**
  _Cohesion score 0.07339878447872837 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `souls_power.rs` to `Oath`, `compendium.rs`, `Brain`, `session_c/mod.rs`, `wither/mod.rs`, `variant.rs`, `pillager/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `vex/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `Boss`, `Kind`, `phantom.rs`, `guardian.rs`, `evoker.rs`, `Tier`, `Move`, `tick_spawning`, `ghast.rs`, `files`, `armor.rs`, `PhaseSpec`, `Encounter`, `warden/mod.rs`, `Tuning`, `Tier`, `Cue`, `creaking.rs`, `Mire`, `endermite.rs`, `Shape`, `stray/mod.rs`, `Hex`, `zoglin/mod.rs`, `session_d/mod.rs`, `hoglin.rs`, `session_a/mod.rs`?**
  _High betweenness centrality (0.086) - this node is a cross-community bridge._