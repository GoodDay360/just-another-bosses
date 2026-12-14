# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 143 files · ~195,956 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 3975 nodes · 10100 edges · 137 communities (122 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 275 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `39f8178e`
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
- Cadence
- vindicator/mod.rs
- skeleton/mod.rs
- zombie/mod.rs
- piglin_brute/mod.rs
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
- Summons
- session_c/rite.rs
- hurt
- session_c/boss.rs
- lib.rs
- Step
- Step
- elder_guardian.rs
- session_a/attacks.rs
- guardian.rs
- Step
- armor.rs
- witch/mod.rs
- session_d/rite.rs
- MobBoss
- zombie_villager/mod.rs
- Move
- tick_spawning
- lift
- Step
- .tick
- ServerHost
- health.rs
- death.rs
- souls_power.rs
- RainDefaults
- files
- armor.rs
- Phase
- dash.rs
- guardian.rs
- piglin.rs
- Attack
- .tracker
- Tuning
- common/rite.rs
- Progress
- kills.rs
- Cue
- evoker.rs
- PhaseSpec
- Mob bosses
- Move
- slime/mod.rs
- guard.rs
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
- configs
- config_text
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- session_d/fx.rs
- Bosses: every ability
- State
- hoglin.rs
- quiver
- Boss
- speech.rs
- session_a/mod.rs
- starless.rs
- BossAdvancement
- Mini-bosses
- MarkState
- ender_storm.rs
- art.rs
- skyfall.rs
- skyhammer.rs
- Session B progress — hostile-mob bosses
- hashset
- Design
- Session C progress — mob bosses
- turning_eye.rs
- moves.rs
- State
- Move
- blade_rotation
- .drop_sword

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 577 edges
2. `Cue` - 280 edges
3. `Rng` - 216 edges
4. `Attack` - 164 edges
5. `lift()` - 141 edges
6. `BossAdvancement` - 131 edges
7. `sound()` - 123 edges
8. `Progress` - 108 edges
9. `PhaseSpec` - 103 edges
10. `burst()` - 91 edges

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
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (137 total, 15 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.12
Nodes (20): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), lock() (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (42): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+34 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.06
Nodes (34): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+26 more)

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
Cohesion: 0.06
Nodes (26): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+18 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+17 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (48): load(), is_boss(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX (+40 more)

### Community 15 - "pillager/mod.rs"
Cohesion: 0.06
Nodes (32): RingDefaults, SLAM, ADVANCEMENT, ARROW, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK (+24 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.12
Nodes (10): set_immune(), Settings, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+2 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.07
Nodes (27): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+19 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (23): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+15 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (49): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+41 more)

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
Cohesion: 0.07
Nodes (24): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+16 more)

### Community 29 - "Cadence"
Cohesion: 0.21
Nodes (7): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), same_seed_same_sequence(), unit_stays_in_range()

### Community 30 - "vindicator/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, AXE, CLEAVE_CUE, COBBLE, FIGHT_SCALE, GUARD_CUE, HURL_CUE, is_marked() (+12 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (33): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+25 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.04
Nodes (59): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+51 more)

### Community 33 - "piglin_brute/mod.rs"
Cohesion: 0.02
Nodes (102): BurstDefaults, ChargeDefaults, SweepDefaults, ADVANCEMENT, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE (+94 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Ctx"
Cohesion: 0.04
Nodes (14): summon_adds(), Brute, Settings, Pillager, Ravager, Swarm, Watch, Verdict (+6 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.07
Nodes (37): shield_stack(), start_death(), summon_nbt(), block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused() (+29 more)

### Community 39 - "ender_dragon/effects.rs"
Cohesion: 0.15
Nodes (20): disc(), impact(), mark_disc(), mark_lane(), move_shard(), push(), shard(), burst() (+12 more)

### Community 40 - "Rng"
Cohesion: 0.05
Nodes (17): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Field, Settings, CUE (+9 more)

### Community 41 - "Variant"
Cohesion: 0.06
Nodes (23): Choir, Frenzied, Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget() (+15 more)

### Community 42 - "session_d/attacks.rs"
Cohesion: 0.07
Nodes (28): burst(), clear_dash_path(), cue_of(), DebuffAttack, helper_nbt(), horizontal(), hurt(), LineAttack (+20 more)

### Community 43 - "SoulTether"
Cohesion: 0.17
Nodes (4): helper_nbt(), Settings, Warden, persistent()

### Community 44 - "Summons"
Cohesion: 0.19
Nodes (3): Flicker, FlickerSettings, Summons

### Community 45 - "session_c/rite.rs"
Cohesion: 0.07
Nodes (35): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+27 more)

### Community 46 - "hurt"
Cohesion: 0.17
Nodes (20): WaveSpec, Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece (+12 more)

### Community 47 - "session_c/boss.rs"
Cohesion: 0.12
Nodes (10): AGGRO_EVERY, glow(), is_player(), REFRESH_EVERY, Settings, State, Attacking, Dead (+2 more)

### Community 48 - "lib.rs"
Cohesion: 0.12
Nodes (3): BossKey, SWEEP_EVERY, Tracker

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - "elder_guardian.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_ABYSS, CUE_CALL, CUE_LANCE, CUE_PULL, CUE_SWEEP, CUE_WHIRL (+9 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.06
Nodes (33): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+25 more)

### Community 53 - "guardian.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_LOCK, CUE_PULL, CUE_SHOT, CUE_SPIKES, CUE_SWEEP, KIND (+8 more)

### Community 54 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 55 - "armor.rs"
Cohesion: 0.18
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 56 - "witch/mod.rs"
Cohesion: 0.02
Nodes (87): RITE, SPEC, RITE, SPEC, RITE, SPEC, ADVANCEMENT, AMETHYST (+79 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 59 - "zombie_villager/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, CALL_CUE, DIRT, EMERALD, FIGHT_SCALE, GRAVE_CUE, GRAVEL, is_marked() (+12 more)

### Community 60 - "Move"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.12
Nodes (28): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+20 more)

### Community 62 - "lift"
Cohesion: 0.08
Nodes (21): rise(), Settings, SoulBlade, spend_souls(), ground(), Dash, KIND, REAR_BACK (+13 more)

### Community 63 - "Step"
Cohesion: 0.10
Nodes (15): CONFIG, LOCK, WALL, METEOR_GLOW, CUE, KIND, a_guard_holds_toward_the_blow_or_up(), block() (+7 more)

### Community 64 - ".tick"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "ServerHost"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.16
Nodes (17): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count() (+9 more)

### Community 67 - "death.rs"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.19
Nodes (15): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power(), POWER (+7 more)

### Community 69 - "RainDefaults"
Cohesion: 0.17
Nodes (10): RainDefaults, RainSettings, GOLD_TOSS, FIREBOLT, STORM, VOLLEY, HOMING, DOWNPOUR (+2 more)

### Community 70 - "files"
Cohesion: 0.11
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 71 - "armor.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_BURST, CUE_LEAP, CUE_TEMPEST, CUE_VORTEX, KIND (+8 more)

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (19): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+11 more)

### Community 73 - "dash.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 74 - "guardian.rs"
Cohesion: 0.02
Nodes (119): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+111 more)

### Community 75 - "piglin.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLEAVE, CUE_PULL, CUE_RAIN, CUE_TOLL, GEAR (+7 more)

### Community 76 - "Attack"
Cohesion: 0.08
Nodes (32): aim(), Cleave, Dart, Dash, discard(), discard_on(), glide(), glow() (+24 more)

### Community 78 - "Tuning"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+10 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "Progress"
Cohesion: 0.08
Nodes (13): Burst, Charge, ChargeSettings, Leap, lunge_spot(), paint(), Rain, Ring (+5 more)

### Community 81 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 82 - "Cue"
Cohesion: 0.04
Nodes (66): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+58 more)

### Community 83 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+10 more)

### Community 84 - "PhaseSpec"
Cohesion: 0.07
Nodes (28): PHASES, ABILITIES, ADVANCEMENT, BROOD_CUE, DROP_CUE, FRENZY_CUE, KIND, MARKER (+20 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (33): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Cave Spider: Deep Brood, what the mine buried, Copper Golem: The Hourkeeper, Creeper: The Last Fuse, Drowned: Drowned Admiral, captain of the last crew, Enderman: Long Look, Unblinking Enderman (+25 more)

### Community 86 - "Move"
Cohesion: 0.18
Nodes (10): Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer, Starless, TurningEye (+2 more)

### Community 87 - "slime/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, BROOD_CUE, DOWNPOUR_CUE, FIGHT_SCALE, is_marked(), KIND, MARKER_TAG, MAX_HEALTH (+12 more)

### Community 88 - "guard.rs"
Cohesion: 0.12
Nodes (23): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+15 more)

### Community 89 - "sound"
Cohesion: 0.11
Nodes (13): horizontal(), Settings, SonicWave, exhausted(), ritual_lightning(), tick_deaths(), tick_spawning(), show() (+5 more)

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
Cohesion: 0.13
Nodes (10): set_health(), Anchor, EnderDragon, Settings, State, Attacking, Dead, Idle (+2 more)

### Community 94 - "ghast.rs"
Cohesion: 0.08
Nodes (22): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+14 more)

### Community 95 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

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
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 101 - "breath.rs"
Cohesion: 0.20
Nodes (6): Breath, CONFIG, INTERVAL, KIND, LOCK, Settings

### Community 103 - "death.rs"
Cohesion: 0.24
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 104 - "transition.rs"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 108 - "config_text"
Cohesion: 0.31
Nodes (20): burst_config(), charge_config(), leap_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text() (+12 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.22
Nodes (8): Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Session D — Wither upgrade + neutral/passive mob bosses, Shared files touched (append/bottom only), Status

### Community 111 - "session_d/fx.rs"
Cohesion: 0.06
Nodes (31): configs(), configs(), configs(), create(), forget(), is_marked(), on_item(), PROFILES (+23 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 114 - "hoglin.rs"
Cohesion: 0.06
Nodes (32): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+24 more)

### Community 117 - "Boss"
Cohesion: 0.06
Nodes (43): ADVANCEMENTS, create(), create(), forget_rites(), on_item(), RITES, tick_rites(), new() (+35 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "session_a/mod.rs"
Cohesion: 0.15
Nodes (13): config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), is_marked(), on_item() (+5 more)

### Community 121 - "starless.rs"
Cohesion: 0.15
Nodes (11): AFTER, CONFIG, FALL, KIND, RADIUS, Settings, Spot, SPREAD_MAX (+3 more)

### Community 122 - "BossAdvancement"
Cohesion: 0.06
Nodes (37): ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), ADVANCEMENT, ABILITIES, ADVANCEMENT, CLEAVE_CUE (+29 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.22
Nodes (9): Creaking: The Heartless Wood (mini-boss), Elder Guardian: Tyrant of the Deep (mini-boss), Evoker: The Rite Unspoken (mini-boss), Iron Golem: Iron Oath, Warden of the Hearth (mini-boss), Mini-bosses, Piglin Brute: The Gilded Brute (mini-boss), Polar Bear: The Long Cold (mini-boss), Ravager: The Unyoked (mini-boss) (+1 more)

### Community 125 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 126 - "ender_storm.rs"
Cohesion: 0.16
Nodes (10): AFTER, COLUMNS, CONFIG, EnderStorm, HALF_WIDTH, KIND, Lane, LENGTH (+2 more)

### Community 127 - "art.rs"
Cohesion: 0.09
Nodes (21): ground(), GROUND_DOWN, GROUND_UP, line(), segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE (+13 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 131 - "skyhammer.rs"
Cohesion: 0.12
Nodes (7): AFTER, CONFIG, DIVE, KIND, LOCK, Settings, Skyhammer

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.17
Nodes (11): Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final), Session B progress — hostile-mob bosses (+3 more)

### Community 134 - "hashset"
Cohesion: 0.20
Nodes (6): AFTER, CONFIG, KIND, LOCK, Settings, WingGale

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.18
Nodes (10): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal), Stats (defaults; see each boss's config for the same numbers) (+2 more)

### Community 140 - "turning_eye.rs"
Cohesion: 0.16
Nodes (8): AFTER, CONFIG, HALF_WIDTH, KIND, PIVOT, RADIUS, Settings, TurningEye

### Community 141 - "moves.rs"
Cohesion: 0.11
Nodes (12): add_nbt(), BURST_LOCK, BurstSettings, LeapDefaults, LeapSettings, RingSettings, segment_distance(), Shot (+4 more)

### Community 145 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 153 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

## Knowledge Gaps
- **142 isolated node(s):** `mod-just-another-bosses`, `Aim`, `Fall`, `Wait`, `Done` (+137 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1328 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `config.rs`, `skyfall.rs`, `soul_meteor_barrage.rs`, `skyhammer.rs`, `soul_rift.rs`, `sword_throw.rs`, `hashset`, `turning_eye.rs`, `soul_tether.rs`, `moves.rs`, `pillager/mod.rs`, `wither/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `phases.rs`, `Skeleton`, `arrow_rain.rs`, `souls.rs`, `.drop_sword`, `session_d/boss.rs`, `vindicator/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `piglin_brute/mod.rs`, `Wither`, `common/fx.rs`, `ender_dragon/effects.rs`, `Rng`, `Variant`, `session_d/attacks.rs`, `SoulTether`, `Summons`, `session_c/rite.rs`, `session_c/boss.rs`, `lib.rs`, `session_a/attacks.rs`, `armor.rs`, `witch/mod.rs`, `MobBoss`, `zombie_villager/mod.rs`, `lift`, `Step`, `health.rs`, `death.rs`, `Attack`, `Progress`, `Cue`, `slime/mod.rs`, `guard.rs`, `sound`, `wither_skeleton/mod.rs`, `EnderDragon`, `void_cascade.rs`, `breath.rs`, `transition.rs`, `configs`, `quiver`, `Boss`, `starless.rs`, `ender_storm.rs`, `art.rs`?**
  _High betweenness centrality (0.228) - this node is a cross-community bridge._
- **Are the 107 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 107 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Aim`, `Fall` to the rest of the system?**
  _142 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11965811965811966 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `sword_throw.rs`, `moves.rs`, `wither/mod.rs`, `pillager/mod.rs`, `arrow_rain.rs`, `vindicator/mod.rs`, `piglin_brute/mod.rs`, `Rng`, `session_d/attacks.rs`, `hurt`, `elder_guardian.rs`, `guardian.rs`, `witch/mod.rs`, `zombie_villager/mod.rs`, `Move`, `tick_spawning`, `Step`, `files`, `armor.rs`, `guardian.rs`, `piglin.rs`, `Tuning`, `Progress`, `evoker.rs`, `PhaseSpec`, `Move`, `slime/mod.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `ghast.rs`, `hoglin.rs`, `Boss`, `BossAdvancement`?**
  _High betweenness centrality (0.099) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05723905723905724 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `BossAdvancement` to `compendium.rs`, `wither/mod.rs`, `pillager/mod.rs`, `warden/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `vindicator/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `piglin_brute/mod.rs`, `Variant`, `hurt`, `elder_guardian.rs`, `guardian.rs`, `witch/mod.rs`, `zombie_villager/mod.rs`, `Move`, `tick_spawning`, `souls_power.rs`, `files`, `armor.rs`, `guardian.rs`, `piglin.rs`, `Tuning`, `Cue`, `evoker.rs`, `PhaseSpec`, `slime/mod.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `ghast.rs`, `session_d/fx.rs`, `hoglin.rs`, `Boss`, `session_a/mod.rs`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._