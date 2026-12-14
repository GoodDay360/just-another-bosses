# Graph Report - just-another-bosses-b  (2026-12-15)

## Corpus Check
- 146 files · ~234,572 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 4410 nodes · 11336 edges · 167 communities (150 shown, 17 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 524 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9c83968d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- soul_rift.rs
- compendium.rs
- distance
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
- Ctx
- arrow_rain.rs
- souls.rs
- Mod
- MobBoss
- vex/mod.rs
- piglin_brute/mod.rs
- skeleton/mod.rs
- zombie/mod.rs
- fx
- warden/rebirth.rs
- block
- current
- common/fx.rs
- reset_config.sh
- moves.rs
- smoke.rs
- variant.rs
- ServerHost
- vindicator/mod.rs
- Rng
- .living_damage_post
- transition.rs
- distance
- session_d/mod.rs
- Step
- config
- discard_helper
- SwordThrow
- session_d/fx.rs
- evoker.rs
- zombie_villager/mod.rs
- slime/mod.rs
- variant.rs
- Kind
- Settings
- Tier
- tick_spawning
- config
- distance
- P
- witch/mod.rs
- health.rs
- common/mod.rs
- souls_power.rs
- stray/mod.rs
- shulker/mod.rs
- breeze.rs
- The Corrupted
- minis.rs
- guardian.rs
- piglin.rs
- discard_on
- piglin.rs
- rite.rs
- Mod
- lib.rs
- magma_cube.rs
- Cue
- pillager/mod.rs
- gate.rs
- Ability
- bogged.rs
- slime/mod.rs
- wither_skeleton/mod.rs
- sound
- endermite.rs
- silverfish/mod.rs
- zombie_villager/mod.rs
- silverfish/mod.rs
- Session A — Hostile Mob Bosses: progress
- Style
- Session A: hostile mob bosses
- BurstDefaults
- Session B: hostile mob bosses
- session_a/mod.rs
- zombified_piglin.rs
- phantom.rs
- stray/mod.rs
- evoker.rs
- Wither
- magma_cube.rs
- blaze.rs
- creeper.rs
- ghast.rs
- AGENT_COMMS — shared coordination log
- Session B progress — hostile-mob bosses
- ender_dragon/effects.rs
- compound
- Encounter
- magma_cube.rs
- Kind
- variant.rs
- pillager/mod.rs
- .living_damage_pre
- promote.rs
- fx
- wolf.rs
- profile
- sound
- The Hollow (zombie), Undead Lord
- grant
- session_c/mod.rs
- ServerHost
- strikes.rs
- skyfall.rs
- wither_skeleton/mod.rs
- yielding.rs
- Session B progress — hostile-mob bosses
- drowned.rs
- altar_flesh
- Design
- session_c/mod.rs
- Session C progress — mob bosses
- State
- shulker/mod.rs
- zoglin/mod.rs
- kills.rs
- spider.rs
- dash.rs
- State
- common/boss.rs
- kills.rs
- Move
- session_c/profile.rs
- files
- target_ground
- MarkState
- Steps
- PodSpec
- .tick
- HostSide
- LeapAttack
- Cadence
- State
- cue.rs
- Move
- Step
- Phase
- Scaling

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

## Communities (167 total, 17 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.16
Nodes (20): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (41): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+33 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.07
Nodes (54): aim(), Dash, glow(), ground(), Hex, Howl, Leap, mark() (+46 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "distance"
Cohesion: 0.18
Nodes (5): CUE, display_nbt(), lerp(), SWORD_SCALE, SwordThrow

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
Nodes (47): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+39 more)

### Community 15 - "witch/mod.rs"
Cohesion: 0.07
Nodes (20): ADVANCEMENT, COVEN_CUE, FIGHT_SCALE, FLASKS_CUE, Hex, HEX_CUE, is_marked(), KIND (+12 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.20
Nodes (3): set_immune(), start_death(), Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.06
Nodes (37): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+29 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (20): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+12 more)

### Community 22 - "advancements.rs"
Cohesion: 0.09
Nodes (28): BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+20 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash, The fight (+6 more)

### Community 24 - "Ctx"
Cohesion: 0.10
Nodes (14): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, showpiece_prop() (+6 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 28 - "MobBoss"
Cohesion: 0.08
Nodes (14): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+6 more)

### Community 29 - "vex/mod.rs"
Cohesion: 0.05
Nodes (32): burst_config(), BurstDefaults, WAR_CRY, BELLOW, BLOOM, NOVA, SNAP, ADVANCEMENT (+24 more)

### Community 30 - "piglin_brute/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+17 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (31): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+23 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (43): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+35 more)

### Community 33 - "fx"
Cohesion: 0.25
Nodes (11): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), ring() (+3 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "block"
Cohesion: 0.09
Nodes (11): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, CUE, KIND (+3 more)

### Community 36 - "current"
Cohesion: 0.09
Nodes (11): ClockAttack, ClockZone, ConeAttack, cue_of(), DebuffAttack, in_fan(), PullAttack, WALL_RUSH_TICKS (+3 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.09
Nodes (35): block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+27 more)

### Community 39 - "moves.rs"
Cohesion: 0.05
Nodes (35): add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, charge_config(), ChargeDefaults, ChargeSettings (+27 more)

### Community 40 - "smoke.rs"
Cohesion: 0.25
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 41 - "variant.rs"
Cohesion: 0.05
Nodes (38): SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC (+30 more)

### Community 42 - "ServerHost"
Cohesion: 0.09
Nodes (9): BurrowAttack, ConstructAttack, FissureAttack, NovaAttack, RollAttack, spawn_display(), SpokesAttack, start_with() (+1 more)

### Community 43 - "vindicator/mod.rs"
Cohesion: 0.06
Nodes (27): sweep_config(), SweepDefaults, FRENZY, SHARDS, GNAW, ADVANCEMENT, AXE, CLEAVE (+19 more)

### Community 44 - "Rng"
Cohesion: 0.09
Nodes (21): find(), MAX_SCAN, on_spawned(), create(), forget_rites(), on_item(), tick_rites(), new() (+13 more)

### Community 45 - ".living_damage_post"
Cohesion: 0.06
Nodes (43): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+35 more)

### Community 46 - "transition.rs"
Cohesion: 0.07
Nodes (57): Ability, Aura, BladesSpec, BurrowSpec, CageSpec, ClockSpec, ConstructSpec, DeathFx (+49 more)

### Community 48 - "session_d/mod.rs"
Cohesion: 0.08
Nodes (27): CHOIR, GLOBS, Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source() (+19 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "config"
Cohesion: 0.06
Nodes (27): CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK, AFTER (+19 more)

### Community 51 - "discard_helper"
Cohesion: 0.11
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "SwordThrow"
Cohesion: 0.04
Nodes (39): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+31 more)

### Community 53 - "session_d/fx.rs"
Cohesion: 0.11
Nodes (17): PHASES, ABILITIES, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL, KIND (+9 more)

### Community 54 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CHAIN, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_VEXES (+10 more)

### Community 55 - "zombie_villager/mod.rs"
Cohesion: 0.08
Nodes (19): ADVANCEMENT, CALL_CUE, DIRT, EMERALD, FIGHT_SCALE, GRAVE_CUE, GRAVEL, is_marked() (+11 more)

### Community 57 - "variant.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "Kind"
Cohesion: 0.08
Nodes (20): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+12 more)

### Community 59 - "Settings"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME, NOVA_CUE (+5 more)

### Community 60 - "Tier"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.10
Nodes (37): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, display_id() (+29 more)

### Community 62 - "config"
Cohesion: 0.16
Nodes (16): sample(), DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy() (+8 more)

### Community 63 - "distance"
Cohesion: 0.16
Nodes (8): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, show(), TOUGHNESS_MODIFIER

### Community 64 - "P"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_CAGE, CUE_ORBIT, CUE_TEARS, CUE_WALL, KIND (+8 more)

### Community 65 - "witch/mod.rs"
Cohesion: 0.04
Nodes (45): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.15
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+10 more)

### Community 67 - "common/mod.rs"
Cohesion: 0.16
Nodes (22): Cleave, Dart, discard(), glide(), hurt_annulus(), hurt_zone(), hurt_zone_from(), hurt_zone_fx() (+14 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.15
Nodes (22): ADVANCEMENT, advancement_for_kind(), ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), BossAdvancement, announce() (+14 more)

### Community 69 - "stray/mod.rs"
Cohesion: 0.11
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 70 - "shulker/mod.rs"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_FAN, CUE_PILLARS, CUE_POOL, CUE_VOLLEY (+11 more)

### Community 71 - "breeze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_CAGE, CUE_ORBIT, CUE_SHEAR, CUE_WALL, KIND (+8 more)

### Community 72 - "The Corrupted"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "minis.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER, NAME (+10 more)

### Community 74 - "guardian.rs"
Cohesion: 0.03
Nodes (56): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES, CUT_COPPER (+48 more)

### Community 75 - "piglin.rs"
Cohesion: 0.18
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 77 - "piglin.rs"
Cohesion: 0.10
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHAIN, CUE_CLEAVE, CUE_RAIN, CUE_TOLL, GEAR (+7 more)

### Community 78 - "rite.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL, GEAR (+10 more)

### Community 79 - "Mod"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "lib.rs"
Cohesion: 0.12
Nodes (3): BossKey, SWEEP_EVERY, Tracker

### Community 81 - "magma_cube.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL, KIND (+8 more)

### Community 82 - "Cue"
Cohesion: 0.06
Nodes (40): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+32 more)

### Community 83 - "pillager/mod.rs"
Cohesion: 0.25
Nodes (4): dir_at(), in_lane(), points(), SweepAttack

### Community 84 - "gate.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Ability"
Cohesion: 0.06
Nodes (33): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+25 more)

### Community 86 - "bogged.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_PILLARS, CUE_STARE, KIND (+8 more)

### Community 87 - "slime/mod.rs"
Cohesion: 0.07
Nodes (22): ADVANCEMENT, BROOD_CUE, FIGHT_SCALE, GLOBS_CUE, is_marked(), KIND, MARKER_TAG, MAX_HEALTH (+14 more)

### Community 88 - "wither_skeleton/mod.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 89 - "sound"
Cohesion: 0.11
Nodes (13): SoulBlade, spend_souls(), summon_meteor(), lunge_ticks(), Settings, SoulRend, Meteor, line() (+5 more)

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 91 - "silverfish/mod.rs"
Cohesion: 0.05
Nodes (34): RITES, RITE, RITE, RITE, RITE, ADVANCEMENT, CRAWL_CUE, FIGHT_SCALE (+26 more)

### Community 92 - "zombie_villager/mod.rs"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 93 - "silverfish/mod.rs"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.26
Nodes (5): clear_dash_path(), LineAttack, LineSpec, normalize(), segment_distance()

### Community 95 - "Style"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 96 - "Session A: hostile mob bosses"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "BurstDefaults"
Cohesion: 0.14
Nodes (20): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+12 more)

### Community 98 - "Session B: hostile mob bosses"
Cohesion: 0.13
Nodes (26): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+18 more)

### Community 99 - "session_a/mod.rs"
Cohesion: 0.21
Nodes (7): effect(), flag(), effect(), flag(), num(), ticks(), Values

### Community 100 - "zombified_piglin.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, CUE_HAUNT, CUE_LEAP, CUE_REAP, CUE_ROAR, CUE_ROT, GEAR (+7 more)

### Community 102 - "stray/mod.rs"
Cohesion: 0.06
Nodes (27): FIREBOMB, MIRE, zone_config(), ZoneDefaults, ADVANCEMENT, ARROW, BOW, FIGHT_SCALE (+19 more)

### Community 103 - "evoker.rs"
Cohesion: 0.15
Nodes (21): kind(), kind_name(), num(), Pattern, Cage, Chain, Debuff, Line (+13 more)

### Community 104 - "Wither"
Cohesion: 0.24
Nodes (3): exhausted(), rise(), Wither

### Community 105 - "magma_cube.rs"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "blaze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLAR, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 107 - "creeper.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHAIN, CUE_CHARGE, CUE_ORBIT, CUE_POOL, CUE_WALL, KIND (+8 more)

### Community 108 - "ghast.rs"
Cohesion: 0.06
Nodes (29): TRIBUTE, BARRAGE, ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, EARTHBREAK, EARTHBREAK_CUE (+21 more)

### Community 109 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session B progress — hostile-mob bosses"
Cohesion: 0.11
Nodes (17): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), Checks, Checks, Commits, Design decisions, Files updated, Inventory at start (historical) (+9 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.14
Nodes (15): burst(), dense(), dust(), dust_dense(), LIGHT, points(), register(), set_health() (+7 more)

### Community 112 - "compound"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "Encounter"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CAGE_CUE, CHARGE_CUE, KIND, MARKER, NAME, PHASES (+8 more)

### Community 114 - "magma_cube.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_STAMPEDE, CUE_WALL, KIND (+8 more)

### Community 115 - "Kind"
Cohesion: 0.27
Nodes (5): BladesAttack, BladeState, Aim, Fall, Wait

### Community 116 - "variant.rs"
Cohesion: 0.03
Nodes (32): annulus(), disc(), display(), ground(), impact(), line(), mark_disc(), mark_lane() (+24 more)

### Community 117 - "pillager/mod.rs"
Cohesion: 0.07
Nodes (22): ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE (+14 more)

### Community 118 - ".living_damage_pre"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "promote.rs"
Cohesion: 0.14
Nodes (15): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget() (+7 more)

### Community 120 - "fx"
Cohesion: 0.12
Nodes (10): GROUND_DOWN, GROUND_UP, move_shard(), segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE, LAST_MOMENT (+2 more)

### Community 121 - "wolf.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, CUE_SWOOP, KIND (+8 more)

### Community 122 - "profile"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME, PHASES (+5 more)

### Community 123 - "sound"
Cohesion: 0.06
Nodes (35): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+27 more)

### Community 124 - "The Hollow (zombie), Undead Lord"
Cohesion: 0.22
Nodes (9): Creaking: Pale Creaking (mini-boss), Elder Guardian: Ancient Guardian (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss) (+1 more)

### Community 125 - "grant"
Cohesion: 0.31
Nodes (7): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), grant(), has_earned(), mark(), record(), recorded(), wins()

### Community 126 - "session_c/mod.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "ServerHost"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "strikes.rs"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_deaths(), tick_rites(), weapon() (+1 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "wither_skeleton/mod.rs"
Cohesion: 0.06
Nodes (27): ring_config(), RingDefaults, MARK, IRE, HEX, ADVANCEMENT, BLACKSTONE, CINDER_CUE (+19 more)

### Community 131 - "yielding.rs"
Cohesion: 0.14
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "drowned.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME, PHASES (+6 more)

### Community 134 - "altar_flesh"
Cohesion: 0.08
Nodes (9): CUE, Field, Settings, CUE, Warp, Burrow, CUE, Settings (+1 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "session_c/mod.rs"
Cohesion: 0.08
Nodes (20): ADVANCEMENTS, configs(), create(), configs(), configs(), create(), forget(), is_marked() (+12 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.15
Nodes (12): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), Only remaining item, Session C progress — mob bosses (+4 more)

### Community 138 - "State"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "shulker/mod.rs"
Cohesion: 0.08
Nodes (18): ADVANCEMENT, AMETHYST, BLOOM_CUE, Choir, CHOIR_CUE, DEEPSLATE, FIGHT_SCALE, is_marked() (+10 more)

### Community 140 - "zoglin/mod.rs"
Cohesion: 0.07
Nodes (20): ADVANCEMENT, BELLOW_CUE, CRIMSON, FIGHT_SCALE, FLESH, Frenzied, FRENZY_CUE, FUNGUS (+12 more)

### Community 141 - "kills.rs"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 142 - "spider.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME, PHASES (+5 more)

### Community 143 - "dash.rs"
Cohesion: 0.20
Nodes (8): Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp, blocked_by_unbreakable()

### Community 144 - "State"
Cohesion: 0.25
Nodes (6): altar_at(), altar_flesh(), is_marked(), on_item(), ritual_lightning(), tick_offerings()

### Community 145 - "common/boss.rs"
Cohesion: 0.21
Nodes (8): a_guard_holds_toward_the_blow_or_up(), BREAK_INSET, break_path(), faces(), guarding(), keeps_items(), NEAR_WEIGHT_BLOCKS, REPEAT_TARGET_WEIGHT

### Community 146 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 150 - "files"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 151 - "target_ground"
Cohesion: 0.14
Nodes (8): CageAttack, PodAttack, PodState, Aim, Grow, Travel, Wait, target_ground()

### Community 152 - "MarkState"
Cohesion: 0.16
Nodes (8): MarkAttack, MarkState, Aim, Done, Fall, Wait, Shot, VolleyAttack

### Community 153 - "Steps"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

### Community 154 - "PodSpec"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 155 - ".tick"
Cohesion: 0.18
Nodes (7): Settings, SoulWhirl, Step, Draw, Shatter, Spin, WindUp

### Community 158 - "LeapAttack"
Cohesion: 0.33
Nodes (5): LeapAttack, LeapState, Aim, Flight, LeapSpec

### Community 159 - "Cadence"
Cohesion: 0.43
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 160 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 162 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 163 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 164 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Aim, Done, Fall, Return

## Knowledge Gaps
- **170 isolated node(s):** `mod-just-another-bosses`, `VoidCascade`, `WingGale`, `EnderStorm`, `Breath` (+165 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1476 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `variant.rs` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `distance`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `witch/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Ctx`, `arrow_rain.rs`, `souls.rs`, `MobBoss`, `vex/mod.rs`, `piglin_brute/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `fx`, `block`, `current`, `common/fx.rs`, `moves.rs`, `smoke.rs`, `variant.rs`, `ServerHost`, `vindicator/mod.rs`, `Rng`, `.living_damage_post`, `distance`, `session_d/mod.rs`, `config`, `discard_helper`, `SwordThrow`, `zombie_villager/mod.rs`, `Kind`, `distance`, `health.rs`, `common/mod.rs`, `stray/mod.rs`, `lib.rs`, `Cue`, `pillager/mod.rs`, `gate.rs`, `slime/mod.rs`, `sound`, `silverfish/mod.rs`, `silverfish/mod.rs`, `Session A — Hostile Mob Bosses: progress`, `Session A: hostile mob bosses`, `phantom.rs`, `stray/mod.rs`, `Wither`, `ghast.rs`, `ender_dragon/effects.rs`, `Kind`, `pillager/mod.rs`, `fx`, `sound`, `session_c/mod.rs`, `ServerHost`, `strikes.rs`, `skyfall.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `altar_flesh`, `shulker/mod.rs`, `zoglin/mod.rs`, `dash.rs`, `common/boss.rs`, `session_c/profile.rs`, `target_ground`, `MarkState`, `.tick`, `LeapAttack`?**
  _High betweenness centrality (0.254) - this node is a cross-community bridge._
- **Are the 158 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 158 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `VoidCascade`, `WingGale` to the rest of the system?**
  _170 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05587808417997097 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `soul_rift.rs` to `skyfall.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `soul_meteor_barrage.rs`, `distance`, `altar_flesh`, `PodSpec`, `shulker/mod.rs`, `zoglin/mod.rs`, `wither/mod.rs`, `soul_tether.rs`, `witch/mod.rs`, `soul_whirl.rs`, `dash.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `session_c/profile.rs`, `soul_rend.rs`, `target_ground`, `Ctx`, `MarkState`, `arrow_rain.rs`, `.tick`, `MobBoss`, `vex/mod.rs`, `piglin_brute/mod.rs`, `LeapAttack`, `skeleton/mod.rs`, `State`, `zombie/mod.rs`, `block`, `current`, `moves.rs`, `smoke.rs`, `variant.rs`, `ServerHost`, `vindicator/mod.rs`, `session_d/mod.rs`, `config`, `discard_helper`, `SwordThrow`, `zombie_villager/mod.rs`, `Kind`, `common/mod.rs`, `discard_on`, `Cue`, `pillager/mod.rs`, `gate.rs`, `slime/mod.rs`, `sound`, `common/boss.rs`, `silverfish/mod.rs`, `silverfish/mod.rs`, `Session A — Hostile Mob Bosses: progress`, `Session A: hostile mob bosses`, `phantom.rs`, `stray/mod.rs`, `Wither`, `ghast.rs`, `Kind`, `variant.rs`, `pillager/mod.rs`, `session_c/mod.rs`, `ServerHost`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **Should `soul_rift.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07339878447872837 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `variant.rs` to `skyfall.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `soul_rift.rs`, `soul_meteor_barrage.rs`, `altar_flesh`, `distance`, `shulker/mod.rs`, `zoglin/mod.rs`, `wither/mod.rs`, `soul_tether.rs`, `witch/mod.rs`, `soul_whirl.rs`, `dash.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `session_c/profile.rs`, `soul_rend.rs`, `target_ground`, `Ctx`, `MarkState`, `arrow_rain.rs`, `.tick`, `MobBoss`, `vex/mod.rs`, `piglin_brute/mod.rs`, `LeapAttack`, `skeleton/mod.rs`, `fx`, `zombie/mod.rs`, `block`, `current`, `common/fx.rs`, `Cadence`, `moves.rs`, `smoke.rs`, `variant.rs`, `ServerHost`, `vindicator/mod.rs`, `Rng`, `distance`, `session_d/mod.rs`, `config`, `discard_helper`, `SwordThrow`, `zombie_villager/mod.rs`, `slime/mod.rs`, `Kind`, `common/mod.rs`, `stray/mod.rs`, `Cue`, `pillager/mod.rs`, `gate.rs`, `slime/mod.rs`, `sound`, `common/boss.rs`, `silverfish/mod.rs`, `silverfish/mod.rs`, `Session A — Hostile Mob Bosses: progress`, `Session A: hostile mob bosses`, `phantom.rs`, `stray/mod.rs`, `Wither`, `ghast.rs`, `ender_dragon/effects.rs`, `Kind`, `pillager/mod.rs`, `sound`, `session_c/mod.rs`, `ServerHost`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._