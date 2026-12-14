# Graph Report - just-another-bosses-b  (2026-12-15)

## Corpus Check
- 146 files · ~232,689 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 4401 nodes · 11355 edges · 167 communities (144 shown, 23 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 514 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `34f4bd39`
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
- slime/mod.rs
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
- lib.rs
- MobBoss
- soul_rift.rs
- zoglin/mod.rs
- skeleton/mod.rs
- zombie/mod.rs
- fx
- warden/rebirth.rs
- Ctx
- current
- common/fx.rs
- reset_config.sh
- PillarState
- field.rs
- Variant
- ServerHost
- specials.rs
- Rng
- .living_damage_post
- transition.rs
- zoglin/mod.rs
- session_d/mod.rs
- Step
- Step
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
- Attack
- ServerHost
- rite.rs
- Mod
- moves.rs
- moves.rs
- Cue
- pillager/mod.rs
- gate.rs
- Ability
- bogged.rs
- session_d/boss.rs
- wither_skeleton/mod.rs
- points
- endermite.rs
- vex/mod.rs
- zombie_villager/mod.rs
- silverfish/mod.rs
- Session A — Hostile Mob Bosses: progress
- Style
- Session A: hostile mob bosses
- BurstDefaults
- Session B: hostile mob bosses
- session_a/mod.rs
- VariantSpec
- phantom.rs
- stray/mod.rs
- evoker.rs
- vindicator/mod.rs
- magma_cube.rs
- blaze.rs
- hoglin.rs
- ghast.rs
- AGENT_COMMS — shared coordination log
- Session B progress — hostile-mob bosses
- ender_dragon/effects.rs
- compound
- session_d/effects.rs
- magma_cube.rs
- Kind
- variant.rs
- field.rs
- .living_damage_pre
- promote.rs
- yielding.rs
- wolf.rs
- Encounter
- sound
- The Hollow (zombie), Undead Lord
- PhaseSpec
- session_c/mod.rs
- ServerHost
- strikes.rs
- skyfall.rs
- wither_skeleton/mod.rs
- yielding.rs
- Session B progress — hostile-mob bosses
- session_b/mod.rs
- altar_flesh
- Design
- ServerHost
- Session C progress — mob bosses
- State
- .tick
- turning_eye.rs
- kills.rs
- .start
- .load
- State
- State
- State
- Move
- MarkState
- session_c/profile.rs
- files
- HostSide
- MarkState
- Steps
- PodSpec
- .tick
- .tick
- recorded
- Ring
- .start
- VolleyAttack
- Cadence
- State
- State
- Phase
- common/mod.rs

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
- `line()` --references--> `Kind`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/damage.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`
- 2-file cycle: `src/bosses/session_c/attacks.rs -> src/bosses/session_c/shows.rs -> src/bosses/session_c/attacks.rs`

## Communities (167 total, 23 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.12
Nodes (25): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+17 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.05
Nodes (45): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+37 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.07
Nodes (43): aim(), discard_on(), Anchor, Blink, Bloom, Boxed, Bug, BUG_FUSE (+35 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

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
Nodes (29): CALL, CONFIG, ground(), GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH (+21 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (26): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+18 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (40): is_boss(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+32 more)

### Community 15 - "slime/mod.rs"
Cohesion: 0.03
Nodes (62): SPEC, FIREBOMB, SPEC, SPEC, SPEC, SPEC, ADVANCEMENT, BROOD_CUE (+54 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.08
Nodes (25): SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW, DRIFT (+17 more)

### Community 17 - "Zombie"
Cohesion: 0.11
Nodes (13): set_immune(), Settings, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+5 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.07
Nodes (27): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+19 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 22 - "advancements.rs"
Cohesion: 0.12
Nodes (20): BACKGROUND, COMPENDIUM_LINE, grant(), has_earned(), hurt(), HURT, hurt_players_are_kept_per_boss_and_spent_once(), mark() (+12 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, the Last Archer, The arrival, The dash, The fight (+6 more)

### Community 24 - "Ctx"
Cohesion: 0.09
Nodes (14): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, showpiece_prop() (+6 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (5): BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "MobBoss"
Cohesion: 0.11
Nodes (7): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings

### Community 29 - "soul_rift.rs"
Cohesion: 0.07
Nodes (25): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+17 more)

### Community 30 - "zoglin/mod.rs"
Cohesion: 0.02
Nodes (100): charge_config(), ChargeDefaults, sweep_config(), SweepDefaults, ADVANCEMENT, CALL_CUE, CHARGE, CHARGE_CUE (+92 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.07
Nodes (31): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+23 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.04
Nodes (60): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+52 more)

### Community 33 - "fx"
Cohesion: 0.09
Nodes (16): GROUND_DOWN, GROUND_UP, segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE, CONFIG, INTERVAL (+8 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Ctx"
Cohesion: 0.03
Nodes (29): annulus(), line(), move_shard(), Pillager, Ravager, Watch, Flicker, FlickerSettings (+21 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.10
Nodes (33): block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+25 more)

### Community 39 - "PillarState"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

### Community 41 - "Variant"
Cohesion: 0.22
Nodes (3): Brain, Settings, Variant

### Community 42 - "ServerHost"
Cohesion: 0.05
Nodes (29): CageAttack, ClockAttack, ClockZone, ConeAttack, cue_of(), DebuffAttack, in_fan(), LeapAttack (+21 more)

### Community 43 - "specials.rs"
Cohesion: 0.18
Nodes (3): helper_nbt(), Settings, Warden

### Community 44 - "Rng"
Cohesion: 0.17
Nodes (17): ADVANCEMENTS, create(), create(), new(), new(), new(), new(), new() (+9 more)

### Community 45 - ".living_damage_post"
Cohesion: 0.06
Nodes (43): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+35 more)

### Community 46 - "transition.rs"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 47 - "zoglin/mod.rs"
Cohesion: 0.18
Nodes (13): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), points() (+5 more)

### Community 48 - "session_d/mod.rs"
Cohesion: 0.10
Nodes (18): drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch, launch_source(), Line (+10 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.09
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 51 - "discard_helper"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "SwordThrow"
Cohesion: 0.04
Nodes (39): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+31 more)

### Community 53 - "session_d/fx.rs"
Cohesion: 0.18
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 54 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CHAIN, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_VEXES (+10 more)

### Community 55 - "zombie_villager/mod.rs"
Cohesion: 0.06
Nodes (27): ring_config(), RingDefaults, MARK, IRE, HEX, FLAME, ADVANCEMENT, CALL_CUE (+19 more)

### Community 56 - "slime/mod.rs"
Cohesion: 0.13
Nodes (10): AGGRO_EVERY, glow(), is_player(), REFRESH_EVERY, Settings, State, Attacking, Dead (+2 more)

### Community 57 - "variant.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 60 - "Tier"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER, NAME (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.10
Nodes (41): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, display_id() (+33 more)

### Community 62 - "config"
Cohesion: 0.11
Nodes (14): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+6 more)

### Community 63 - "distance"
Cohesion: 0.13
Nodes (12): Settings, SoulRend, Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge (+4 more)

### Community 64 - "P"
Cohesion: 0.05
Nodes (57): BurrowAttack, ConstructAttack, FissureAttack, spawn_display(), SpokesAttack, TetherAttack, Ability, Aura (+49 more)

### Community 65 - "witch/mod.rs"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Knight (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Coven Matriarch (Witch), The Deep Brood, what the mine buried, The Devouring Slime (Slime) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count() (+10 more)

### Community 67 - "common/mod.rs"
Cohesion: 0.10
Nodes (29): disc(), impact(), mark_disc(), mark_lane(), place(), push(), shard(), mark_band() (+21 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.19
Nodes (15): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power(), POWER (+7 more)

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
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 74 - "guardian.rs"
Cohesion: 0.02
Nodes (89): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES, CUT_COPPER (+81 more)

### Community 76 - "Attack"
Cohesion: 0.13
Nodes (15): Cleave, Dart, Dash, glow(), Hex, Howl, Leap, mark() (+7 more)

### Community 77 - "ServerHost"
Cohesion: 0.13
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 78 - "rite.rs"
Cohesion: 0.08
Nodes (21): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL, GEAR (+13 more)

### Community 79 - "Mod"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "moves.rs"
Cohesion: 0.14
Nodes (9): add_nbt(), BURST_LOCK, discard(), paint(), segment_distance(), Shot, summon_adds(), Sweep (+1 more)

### Community 81 - "moves.rs"
Cohesion: 0.04
Nodes (47): ADVANCEMENT, advancement_for_kind(), ADVANCEMENT, advancement_for_kind(), ABILITIES, ADVANCEMENT, COLLAPSE_CUE, DROP_CUE (+39 more)

### Community 82 - "Cue"
Cohesion: 0.03
Nodes (90): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+82 more)

### Community 83 - "pillager/mod.rs"
Cohesion: 0.07
Nodes (22): ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE (+14 more)

### Community 84 - "gate.rs"
Cohesion: 0.19
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+5 more)

### Community 85 - "Ability"
Cohesion: 0.06
Nodes (33): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Cave Spider: Deep Brood, what the mine buried, Copper Golem: The Hourkeeper, Creeper: The Last Fuse, Drowned: Drowned Admiral, captain of the last crew, Enderman: Long Look, Unblinking Enderman (+25 more)

### Community 86 - "bogged.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_PILLARS, CUE_STARE, KIND (+8 more)

### Community 87 - "session_d/boss.rs"
Cohesion: 0.19
Nodes (3): Mire, Settings, size_one()

### Community 88 - "wither_skeleton/mod.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 89 - "points"
Cohesion: 0.08
Nodes (16): horizontal(), Settings, SonicWave, rise(), Settings, SoulBlade, Meteor, Step (+8 more)

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 91 - "vex/mod.rs"
Cohesion: 0.03
Nodes (57): burst_config(), BurstDefaults, WAR_CRY, BELLOW, ADVANCEMENT, AMETHYST, BLOOM, BLOOM_CUE (+49 more)

### Community 92 - "zombie_villager/mod.rs"
Cohesion: 0.07
Nodes (27): Shape, Ambush, Anchor, Blink, Bloom, Cage, Cleave, Collapse (+19 more)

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
Cohesion: 0.12
Nodes (27): kind(), kind_name(), num(), Pattern, Blades, Burrow, Cage, Clock (+19 more)

### Community 99 - "session_a/mod.rs"
Cohesion: 0.21
Nodes (7): effect(), flag(), num(), ticks(), effect(), flag(), Values

### Community 100 - "VariantSpec"
Cohesion: 0.20
Nodes (7): BurstSettings, Rain, rain_config(), RainDefaults, RainSettings, Style, VOLLEY

### Community 102 - "stray/mod.rs"
Cohesion: 0.06
Nodes (27): LINE, line_config(), LineDefaults, ADVANCEMENT, ARROW, BOW, FIGHT_SCALE, GLACIAL (+19 more)

### Community 103 - "evoker.rs"
Cohesion: 0.18
Nodes (18): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+10 more)

### Community 104 - "vindicator/mod.rs"
Cohesion: 0.08
Nodes (21): ADVANCEMENT, AXE, CLEAVE, CLEAVE_CUE, COBBLE, FIGHT_SCALE, GUARD_CUE, is_marked() (+13 more)

### Community 105 - "magma_cube.rs"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "blaze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLAR, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 107 - "hoglin.rs"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 108 - "ghast.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_CAGE, CUE_ORBIT, CUE_TEARS, CUE_WALL, KIND (+8 more)

### Community 109 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session B progress — hostile-mob bosses"
Cohesion: 0.15
Nodes (12): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), Checks, Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Not changed (+4 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.19
Nodes (14): burst(), dense(), dust(), dust_dense(), LIGHT, points(), register(), set_health() (+6 more)

### Community 112 - "compound"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "session_d/effects.rs"
Cohesion: 0.15
Nodes (13): config_text(), Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), gear(), no_drop() (+5 more)

### Community 114 - "magma_cube.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_STAMPEDE, CUE_WALL, KIND (+8 more)

### Community 115 - "Kind"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHAIN, CUE_CHARGE, CUE_ORBIT, CUE_POOL, CUE_WALL, KIND (+8 more)

### Community 117 - "field.rs"
Cohesion: 0.18
Nodes (4): CUE, Field, Settings, METEOR_GLOW

### Community 118 - ".living_damage_pre"
Cohesion: 0.27
Nodes (16): tick_pending(), a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near() (+8 more)

### Community 119 - "promote.rs"
Cohesion: 0.13
Nodes (15): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget() (+7 more)

### Community 120 - "yielding.rs"
Cohesion: 0.21
Nodes (8): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick()

### Community 121 - "wolf.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME, NOVA_CUE (+5 more)

### Community 123 - "sound"
Cohesion: 0.15
Nodes (12): exhausted(), SoulRift, star_nbt(), ritual_lightning(), start_death(), tick_spawning(), show(), burst() (+4 more)

### Community 124 - "The Hollow (zombie), Undead Lord"
Cohesion: 0.22
Nodes (9): Creaking: The Heartless Wood (mini-boss), Elder Guardian: Tyrant of the Deep (mini-boss), Evoker: The Rite Unspoken (mini-boss), Iron Golem: Iron Oath, Warden of the Hearth (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Long Cold (mini-boss), Ravager: The Unyoked Ravager (mini-boss) (+1 more)

### Community 125 - "PhaseSpec"
Cohesion: 0.06
Nodes (30): PHASES, ABILITIES, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL, KIND (+22 more)

### Community 126 - "session_c/mod.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "ServerHost"
Cohesion: 0.12
Nodes (15): ground(), under(), AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND (+7 more)

### Community 128 - "strikes.rs"
Cohesion: 0.36
Nodes (3): Charge, ChargeSettings, lunge_spot()

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (14): display(), AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE (+6 more)

### Community 130 - "wither_skeleton/mod.rs"
Cohesion: 0.07
Nodes (22): ADVANCEMENT, BLACKSTONE, CINDER_CUE, CLEAVE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE (+14 more)

### Community 131 - "yielding.rs"
Cohesion: 0.14
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "session_b/mod.rs"
Cohesion: 0.22
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 134 - "altar_flesh"
Cohesion: 0.07
Nodes (13): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Warp, Burrow, CUE (+5 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "ServerHost"
Cohesion: 0.18
Nodes (7): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick()

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.17
Nodes (11): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal) (+3 more)

### Community 138 - "State"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - ".tick"
Cohesion: 0.23
Nodes (6): Leap, leap_config(), LeapDefaults, LeapSettings, QUAKE, LEAPGORE

### Community 141 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 142 - ".start"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 143 - ".load"
Cohesion: 0.27
Nodes (7): configs(), configs(), forget_rites(), on_item(), RITES, tick_rites(), configs()

### Community 144 - "State"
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

### Community 148 - "MarkState"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 149 - "session_c/profile.rs"
Cohesion: 0.24
Nodes (4): Ability, Profile, SUMMONED_LIFETIME, Tuning

### Community 150 - "files"
Cohesion: 0.25
Nodes (10): bonus_line(), defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files(), path(), root() (+2 more)

### Community 152 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 153 - "Steps"
Cohesion: 0.36
Nodes (3): Drop, Steps, StepsSettings

### Community 154 - "PodSpec"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 156 - ".tick"
Cohesion: 0.46
Nodes (3): dir_at(), in_lane(), SweepAttack

### Community 157 - "recorded"
Cohesion: 0.36
Nodes (7): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), record(), recorded(), sample(), wins(), reads_saved_wins_only(), the_dragons_own_advancement_is_not_required()

### Community 161 - "Cadence"
Cohesion: 0.43
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 162 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 163 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 164 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Aim, Done, Fall, Return

## Knowledge Gaps
- **170 isolated node(s):** `mod-just-another-bosses`, `VoidCascade`, `WingGale`, `EnderStorm`, `Breath` (+165 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1468 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `distance`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `slime/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Ctx`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `MobBoss`, `soul_rift.rs`, `zoglin/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `fx`, `current`, `Variant`, `ServerHost`, `specials.rs`, `Rng`, `.living_damage_post`, `transition.rs`, `zoglin/mod.rs`, `session_d/mod.rs`, `Step`, `discard_helper`, `SwordThrow`, `zombie_villager/mod.rs`, `slime/mod.rs`, `Kind`, `Settings`, `config`, `distance`, `P`, `health.rs`, `common/mod.rs`, `stray/mod.rs`, `minis.rs`, `piglin.rs`, `Attack`, `ServerHost`, `rite.rs`, `moves.rs`, `Cue`, `pillager/mod.rs`, `session_d/boss.rs`, `points`, `vex/mod.rs`, `silverfish/mod.rs`, `Session A — Hostile Mob Bosses: progress`, `Session A: hostile mob bosses`, `VariantSpec`, `phantom.rs`, `stray/mod.rs`, `vindicator/mod.rs`, `hoglin.rs`, `ender_dragon/effects.rs`, `session_d/effects.rs`, `variant.rs`, `field.rs`, `Encounter`, `sound`, `session_c/mod.rs`, `ServerHost`, `strikes.rs`, `skyfall.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `session_b/mod.rs`, `altar_flesh`, `.tick`, `turning_eye.rs`, `Steps`, `PodSpec`, `.tick`, `.tick`, `Ring`, `.start`, `VolleyAttack`?**
  _High betweenness centrality (0.234) - this node is a cross-community bridge._
- **Are the 158 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 158 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `VoidCascade`, `WingGale` to the rest of the system?**
  _170 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11724137931034483 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `soul_rift.rs` to `strikes.rs`, `skyfall.rs`, `wither_skeleton/mod.rs`, `yielding.rs`, `soul_meteor_barrage.rs`, `session_b/mod.rs`, `altar_flesh`, `distance`, `.tick`, `soul_tether.rs`, `wither/mod.rs`, `.tick`, `slime/mod.rs`, `soul_whirl.rs`, `State`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `State`, `Ctx`, `Steps`, `PodSpec`, `arrow_rain.rs`, `.tick`, `MobBoss`, `Ring`, `zoglin/mod.rs`, `.start`, `fx`, `VolleyAttack`, `Ctx`, `State`, `skeleton/mod.rs`, `State`, `current`, `zombie/mod.rs`, `ServerHost`, `session_d/mod.rs`, `Step`, `discard_helper`, `SwordThrow`, `zombie_villager/mod.rs`, `slime/mod.rs`, `Kind`, `Settings`, `config`, `distance`, `P`, `common/mod.rs`, `Attack`, `ServerHost`, `rite.rs`, `moves.rs`, `Cue`, `pillager/mod.rs`, `session_d/boss.rs`, `points`, `vex/mod.rs`, `silverfish/mod.rs`, `Session A — Hostile Mob Bosses: progress`, `Session A: hostile mob bosses`, `VariantSpec`, `phantom.rs`, `stray/mod.rs`, `vindicator/mod.rs`, `session_d/effects.rs`, `variant.rs`, `field.rs`, `Encounter`, `session_c/mod.rs`, `ServerHost`?**
  _High betweenness centrality (0.087) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05376972530683811 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `wither_skeleton/mod.rs`, `soul_rift.rs`, `altar_flesh`, `wither/mod.rs`, `slime/mod.rs`, `session_c/profile.rs`, `arrow_rain.rs`, `zoglin/mod.rs`, `Ctx`, `field.rs`, `ServerHost`, `evoker.rs`, `zombie_villager/mod.rs`, `Tier`, `tick_spawning`, `P`, `shulker/mod.rs`, `breeze.rs`, `guardian.rs`, `rite.rs`, `moves.rs`, `moves.rs`, `pillager/mod.rs`, `bogged.rs`, `endermite.rs`, `vex/mod.rs`, `silverfish/mod.rs`, `VariantSpec`, `stray/mod.rs`, `vindicator/mod.rs`, `blaze.rs`, `ghast.rs`, `magma_cube.rs`, `Kind`, `field.rs`, `wolf.rs`, `PhaseSpec`?**
  _High betweenness centrality (0.082) - this node is a cross-community bridge._