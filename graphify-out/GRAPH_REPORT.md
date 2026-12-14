# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 146 files · ~231,911 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 4400 nodes · 11430 edges · 151 communities (133 shown, 18 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 514 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0019b116`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- Attack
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
- lib.rs
- session_d/boss.rs
- vex/mod.rs
- stray/mod.rs
- skeleton/mod.rs
- zombie/mod.rs
- PhaseSpec
- warden/rebirth.rs
- distance
- Wither
- common/fx.rs
- reset_config.sh
- Playing
- cue.rs
- Variant
- session_d/attacks.rs
- SoulTether
- Boss
- session_c/rite.rs
- Kind
- hurt
- Style
- Step
- turning_eye.rs
- starless.rs
- session_a/attacks.rs
- guardian.rs
- Step
- zoglin/mod.rs
- session_c/boss.rs
- session_d/rite.rs
- MobBoss
- Rot
- Move
- tick_spawning
- .tick
- block
- .tick
- ServerHost
- health.rs
- Rng
- souls_power.rs
- Choir
- files
- armor.rs
- Phase
- armor.rs
- Encounter
- .die
- Attack
- wing_gale.rs
- Tuning
- common/rite.rs
- Progress
- Tier
- Cue
- Pillager
- spider.rs
- Mob bosses
- creaking.rs
- Mire
- guard.rs
- sound
- endermite.rs
- wither_skeleton/mod.rs
- Shape
- EnderDragon
- .tick
- sustain.rs
- void_cascade.rs
- session_a/rite.rs
- Pattern
- Values
- Rain
- breath.rs
- discard
- death.rs
- Verdict
- AGENT_COMMS — shared coordination log
- Hex
- death.rs
- config_text
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- transition.rs
- Bosses: every ability
- variant.rs
- hoglin.rs
- creeper.rs
- Brute
- Summons
- speech.rs
- session_a/mod.rs
- session_d/mod.rs
- phantom.rs
- Swarm
- sound
- Mini-bosses
- magma_cube.rs
- ender_storm.rs
- crystal_lance.rs
- Charge
- skyfall.rs
- Oath
- yielding.rs
- Session B progress — hostile-mob bosses
- BladesAttack
- fx
- Design
- session_c/mod.rs
- Session C progress — mob bosses
- minis.rs
- bosses/mod.rs
- Frenzied
- Ravager
- promote.rs
- session_b/mod.rs
- strikes.rs
- State
- State
- Move
- Step
- MarkState
- .drop_sword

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
- `start_with()` --references--> `Values`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/config.rs
- `hurt()` --calls--> `lift()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs
- `hurt_blockable()` --calls--> `block()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs
- `hurt_blockable()` --calls--> `guarding_against()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/session_c/attacks.rs -> src/bosses/session_c/shows.rs -> src/bosses/session_c/attacks.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (151 total, 18 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.11
Nodes (25): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+17 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (41): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+33 more)

### Community 2 - "Attack"
Cohesion: 0.06
Nodes (43): aim(), discard_on(), mark(), Anchor, Blink, Bloom, Boxed, Bug (+35 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.16
Nodes (7): lerp(), Phase, Aim, Done, Fall, Return, SwordThrow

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
Nodes (28): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+20 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (26): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+18 more)

### Community 14 - "phases.rs"
Cohesion: 0.08
Nodes (40): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, clear_size() (+32 more)

### Community 15 - "pillager/mod.rs"
Cohesion: 0.03
Nodes (58): RITE, ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK (+50 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.12
Nodes (11): set_immune(), Settings, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+3 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (29): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+21 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.06
Nodes (29): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, config_text(), EMERGE_AT, FADE_AT (+21 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.04
Nodes (41): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+33 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+42 more)

### Community 23 - "Major bosses"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, the Last Archer, The arrival, The dash, The fight (+6 more)

### Community 24 - "Skeleton"
Cohesion: 0.09
Nodes (14): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, showpiece_prop() (+6 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.14
Nodes (18): ARC, BIG_HEAL, chest(), Event, Heal, Hit, FLIGHT, forget() (+10 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (6): BossKey, is_player(), load_config(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.09
Nodes (13): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 29 - "vex/mod.rs"
Cohesion: 0.04
Nodes (51): RingDefaults, MARK, CHOIR, GLOBS, OrbitDefaults, ADVANCEMENT, BLADES, BLADES_CUE (+43 more)

### Community 30 - "stray/mod.rs"
Cohesion: 0.03
Nodes (84): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+76 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (34): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+26 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.04
Nodes (61): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+53 more)

### Community 33 - "PhaseSpec"
Cohesion: 0.06
Nodes (31): PHASES, CRAWL_CUE, FIGHT_SCALE, GNAW_CUE, INFESTED, is_marked(), KIND, MARKER_TAG (+23 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "distance"
Cohesion: 0.13
Nodes (9): a_guard_holds_toward_the_blow_or_up(), blocked_by_unbreakable(), BREAK_INSET, break_path(), distance(), faces(), keeps_items(), NEAR_WEIGHT_BLOCKS (+1 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.09
Nodes (36): start_death(), block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some() (+28 more)

### Community 39 - "Playing"
Cohesion: 0.06
Nodes (18): PullAttack, spawn_display(), CageAttack, ChainAttack, ground_center(), ground_of(), offset(), OrbitAttack (+10 more)

### Community 41 - "Variant"
Cohesion: 0.22
Nodes (3): Brain, Settings, Variant

### Community 42 - "session_d/attacks.rs"
Cohesion: 0.03
Nodes (48): BurrowAttack, CageAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, cue_of(), DebuffAttack (+40 more)

### Community 43 - "SoulTether"
Cohesion: 0.15
Nodes (8): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Warden

### Community 44 - "Boss"
Cohesion: 0.10
Nodes (15): create(), new(), new(), new(), new(), new(), new(), new() (+7 more)

### Community 45 - "session_c/rite.rs"
Cohesion: 0.15
Nodes (24): altar_at(), consume_altar(), EMPTY_GRID, forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 46 - "Kind"
Cohesion: 0.11
Nodes (26): DebuffSpec, PillarSpec, Ability, Aura, CageSpec, ConstructSpec, DeathFx, DebuffSpec (+18 more)

### Community 47 - "hurt"
Cohesion: 0.13
Nodes (18): burst(), dir_at(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), in_lane() (+10 more)

### Community 48 - "Style"
Cohesion: 0.09
Nodes (22): Style, Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch (+14 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "turning_eye.rs"
Cohesion: 0.12
Nodes (13): mark_lane(), AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH (+5 more)

### Community 51 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.08
Nodes (28): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+20 more)

### Community 53 - "guardian.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL, KIND (+8 more)

### Community 54 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 55 - "zoglin/mod.rs"
Cohesion: 0.05
Nodes (43): ChargeDefaults, CHARGE, CHARGE, CRAWL, ADVANCEMENT, BELLOW_CUE, CRIMSON, FIGHT_SCALE (+35 more)

### Community 56 - "session_c/boss.rs"
Cohesion: 0.14
Nodes (12): AGGRO_EVERY, is_player(), REFRESH_EVERY, State, Attacking, Dead, Idle, Cadence (+4 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.06
Nodes (39): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+31 more)

### Community 58 - "MobBoss"
Cohesion: 0.15
Nodes (4): glow(), MobBoss, Settings, Transition

### Community 60 - "Move"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.10
Nodes (36): Ability, Aura, CageSpec, ChainSpec, DeathFx, Display, display_id(), GearPiece (+28 more)

### Community 63 - "block"
Cohesion: 0.09
Nodes (17): line(), segment_distance(), hurt_zone_from(), CONFIG, horizontal(), LOCK, Settings, SonicWave (+9 more)

### Community 64 - ".tick"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "ServerHost"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.10
Nodes (21): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+13 more)

### Community 67 - "Rng"
Cohesion: 0.18
Nodes (18): discard(), glide(), hurt_annulus(), hurt_zone(), hurt_zone_fx(), impact(), lay_effect(), line_tell() (+10 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.09
Nodes (31): ADVANCEMENT, ADVANCEMENT, ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND (+23 more)

### Community 70 - "files"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_FAN, CUE_PILLARS, CUE_POOL, CUE_VOLLEY (+11 more)

### Community 71 - "armor.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_CAGE, CUE_ORBIT, CUE_SHEAR, CUE_WALL, KIND (+8 more)

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 74 - "Encounter"
Cohesion: 0.02
Nodes (89): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES, CUT_COPPER (+81 more)

### Community 75 - ".die"
Cohesion: 0.16
Nodes (5): death_burst(), forget(), gear(), tick(), Transition

### Community 76 - "Attack"
Cohesion: 0.13
Nodes (16): Cleave, Dart, Dash, glow(), ground(), Hex, Howl, Leap (+8 more)

### Community 77 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 78 - "Tuning"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL, GEAR (+10 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "Progress"
Cohesion: 0.07
Nodes (16): add_nbt(), Burst, BURST_LOCK, BurstSettings, Leap, leap_config(), LeapDefaults, LeapSettings (+8 more)

### Community 81 - "Tier"
Cohesion: 0.04
Nodes (45): ABILITIES, ADVANCEMENT, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME, PHASES (+37 more)

### Community 82 - "Cue"
Cohesion: 0.03
Nodes (90): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+82 more)

### Community 83 - "Pillager"
Cohesion: 0.17
Nodes (3): Pillager, quiver(), Settings

### Community 84 - "spider.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME, PHASES (+5 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (33): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Cave Spider: Deep Brood, what the mine buried, Copper Golem: The Hourkeeper, Creeper: The Last Fuse, Drowned: Drowned Admiral, captain of the last crew, Enderman: Long Look, Unblinking Enderman (+25 more)

### Community 86 - "creaking.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_PILLARS, CUE_STARE, KIND (+8 more)

### Community 87 - "Mire"
Cohesion: 0.26
Nodes (3): Mire, Settings, size_one()

### Community 88 - "guard.rs"
Cohesion: 0.15
Nodes (22): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+14 more)

### Community 89 - "sound"
Cohesion: 0.08
Nodes (18): spend_souls(), summon_meteor(), lunge_ticks(), Settings, SoulRend, ground(), Dash, Step (+10 more)

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 91 - "wither_skeleton/mod.rs"
Cohesion: 0.03
Nodes (71): BurstDefaults, SweepDefaults, WAR_CRY, ADVANCEMENT, BELLOW, BELLOW_CUE, CHARGE_CUE, DARK_OAK (+63 more)

### Community 92 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - ".tick"
Cohesion: 0.27
Nodes (4): clear_dash_path(), LineAttack, LineSpec, segment_distance()

### Community 95 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 96 - "void_cascade.rs"
Cohesion: 0.07
Nodes (34): disc(), GROUND_DOWN, GROUND_UP, impact(), mark_disc(), move_shard(), place(), push() (+26 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.14
Nodes (20): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+12 more)

### Community 98 - "Pattern"
Cohesion: 0.13
Nodes (25): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+17 more)

### Community 99 - "Values"
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 100 - "Rain"
Cohesion: 0.26
Nodes (5): Rain, RainDefaults, RainSettings, Shot, VOLLEY

### Community 101 - "breath.rs"
Cohesion: 0.13
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 102 - "discard"
Cohesion: 0.10
Nodes (3): discard(), Settings, Watch

### Community 103 - "death.rs"
Cohesion: 0.18
Nodes (18): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+10 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 107 - "death.rs"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 108 - "config_text"
Cohesion: 0.20
Nodes (22): burst_config(), charge_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text(), config_text() (+14 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.15
Nodes (12): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), Checks, Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Not changed (+4 more)

### Community 111 - "transition.rs"
Cohesion: 0.05
Nodes (43): burst(), dense(), dust(), dust_dense(), LIGHT, points(), register(), set_health() (+35 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "variant.rs"
Cohesion: 0.21
Nodes (9): Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, no_drop(), RISE, RISE_SHOCKWAVE, vanilla_armor() (+1 more)

### Community 114 - "hoglin.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_STAMPEDE, CUE_WALL, KIND (+8 more)

### Community 115 - "creeper.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHAIN, CUE_CHARGE, CUE_ORBIT, CUE_POOL, CUE_WALL, KIND (+8 more)

### Community 117 - "Summons"
Cohesion: 0.15
Nodes (4): Flicker, FlickerSettings, Settings, Summons

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "session_a/mod.rs"
Cohesion: 0.14
Nodes (15): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget() (+7 more)

### Community 120 - "session_d/mod.rs"
Cohesion: 0.21
Nodes (8): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick()

### Community 121 - "phantom.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, CUE_SWOOP, KIND (+8 more)

### Community 123 - "sound"
Cohesion: 0.09
Nodes (15): Smoke, Warp, Vanish, exhausted(), orbit(), Outcome, Open, Sated (+7 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.22
Nodes (9): Creaking: The Heartless Wood (mini-boss), Elder Guardian: Tyrant of the Deep (mini-boss), Evoker: The Rite Unspoken (mini-boss), Iron Golem: Iron Oath, Warden of the Hearth (mini-boss), Mini-bosses, Piglin Brute: The Gilded Brute (mini-boss), Polar Bear: The Long Cold (mini-boss), Ravager: The Unyoked (mini-boss) (+1 more)

### Community 125 - "magma_cube.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL, KIND (+8 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.12
Nodes (14): annulus(), AFTER, CONFIG, EnderStorm, KIND, LOCK, mark_band(), MAX_BOLTS (+6 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.12
Nodes (15): ground(), under(), AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND (+7 more)

### Community 128 - "Charge"
Cohesion: 0.31
Nodes (4): Charge, ChargeSettings, lunge_spot(), segment_distance()

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 131 - "yielding.rs"
Cohesion: 0.07
Nodes (22): display(), AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM (+14 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.15
Nodes (12): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final) (+4 more)

### Community 133 - "BladesAttack"
Cohesion: 0.22
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 134 - "fx"
Cohesion: 0.07
Nodes (15): CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, CUE, Field, Settings, CUE, Burrow (+7 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "session_c/mod.rs"
Cohesion: 0.18
Nodes (7): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick()

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.17
Nodes (11): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal) (+3 more)

### Community 138 - "minis.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "bosses/mod.rs"
Cohesion: 0.29
Nodes (5): ADVANCEMENTS, configs(), create(), configs(), configs()

### Community 142 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 143 - "session_b/mod.rs"
Cohesion: 0.27
Nodes (8): advancement_for_kind(), advancement_for_kind(), forget_rites(), on_item(), RITES, tick_rites(), advancement_for_kind(), advancement_for_kind()

### Community 144 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 145 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 146 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 148 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 152 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

## Knowledge Gaps
- **170 isolated node(s):** `mod-just-another-bosses`, `Aim`, `Fall`, `Wait`, `Done` (+165 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1454 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `session_a/attacks.rs` to `soul_meteor_barrage.rs`, `Attack`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `pillager/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Skeleton`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `session_d/boss.rs`, `vex/mod.rs`, `stray/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `PhaseSpec`, `distance`, `Wither`, `common/fx.rs`, `Playing`, `Variant`, `session_d/attacks.rs`, `SoulTether`, `Boss`, `hurt`, `Style`, `turning_eye.rs`, `starless.rs`, `zoglin/mod.rs`, `session_c/boss.rs`, `session_d/rite.rs`, `MobBoss`, `Rot`, `.tick`, `block`, `health.rs`, `Rng`, `Choir`, `armor.rs`, `.die`, `Attack`, `wing_gale.rs`, `Progress`, `Cue`, `Pillager`, `Mire`, `sound`, `wither_skeleton/mod.rs`, `EnderDragon`, `.tick`, `void_cascade.rs`, `Rain`, `breath.rs`, `discard`, `Verdict`, `Hex`, `death.rs`, `transition.rs`, `variant.rs`, `Brute`, `Summons`, `Swarm`, `sound`, `ender_storm.rs`, `crystal_lance.rs`, `Charge`, `skyfall.rs`, `Oath`, `yielding.rs`, `BladesAttack`, `fx`, `Frenzied`, `Ravager`, `.drop_sword`?**
  _High betweenness centrality (0.231) - this node is a cross-community bridge._
- **Are the 158 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 158 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Aim`, `Fall` to the rest of the system?**
  _170 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11182795698924732 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `fx`, `wither/mod.rs`, `pillager/mod.rs`, `arrow_rain.rs`, `vex/mod.rs`, `stray/mod.rs`, `PhaseSpec`, `Playing`, `cue.rs`, `session_d/attacks.rs`, `Kind`, `Style`, `guardian.rs`, `zoglin/mod.rs`, `Move`, `tick_spawning`, `block`, `souls_power.rs`, `files`, `armor.rs`, `Encounter`, `Tuning`, `Progress`, `Tier`, `spider.rs`, `creaking.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `EnderDragon`, `hoglin.rs`, `creeper.rs`, `phantom.rs`, `magma_cube.rs`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05587808417997097 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `souls_power.rs` to `compendium.rs`, `session_c/mod.rs`, `bosses/mod.rs`, `wither/mod.rs`, `session_b/mod.rs`, `pillager/mod.rs`, `warden/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `vex/mod.rs`, `stray/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `PhaseSpec`, `Kind`, `guardian.rs`, `zoglin/mod.rs`, `Move`, `tick_spawning`, `files`, `armor.rs`, `Encounter`, `Tuning`, `Tier`, `Cue`, `spider.rs`, `creaking.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `variant.rs`, `hoglin.rs`, `creeper.rs`, `session_a/mod.rs`, `session_d/mod.rs`, `phantom.rs`, `magma_cube.rs`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._