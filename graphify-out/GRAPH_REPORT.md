# Graph Report - just-another-bosses-session-d  (2026-12-15)

## Corpus Check
- 143 files · ~195,122 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 3973 nodes · 10142 edges · 155 communities (137 shown, 18 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 285 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3ff0002e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- soul_rift.rs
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
- skeleton/mod.rs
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
- damage.rs
- dash.rs
- Skeleton
- zombie/mod.rs
- vex/mod.rs
- warden/rebirth.rs
- .load
- Wither
- common/fx.rs
- reset_config.sh
- lift
- Summons
- variant.rs
- session_d/attacks.rs
- Warden
- session_d/attacks.rs
- .living_damage_pre
- Kind
- burrow.rs
- sonic_wave.rs
- Step
- Step
- lift
- session_a/attacks.rs
- ravager/mod.rs
- stomp.rs
- compound
- piglin_brute/mod.rs
- rite.rs
- burst
- Rot
- parched.rs
- session_a/profile.rs
- ring
- block
- P
- The Corrupted
- health.rs
- Tier
- BossAdvancement
- .tick
- bogged.rs
- breeze.rs
- Session A — Hostile Mob Bosses: progress
- minis.rs
- magma_cube.rs
- guardian.rs
- forget
- MobBoss
- husk.rs
- distance
- moves.rs
- zombified_piglin.rs
- copper_golem.rs
- evoker.rs
- PhaseSpec
- Session A: hostile mob bosses
- Charge
- ravager/mod.rs
- creaking.rs
- .tick
- endermite.rs
- blaze.rs
- creeper.rs
- EnderDragon
- ghast.rs
- ender_dragon/effects.rs
- State
- session_a/rite.rs
- Pattern
- Values
- burst
- art.rs
- session_d/effects.rs
- Pattern
- settings
- AGENT_COMMS — shared coordination log
- Mire
- Session D: the summoned
- Settings
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- session_d/fx.rs
- Wither
- distance
- Encounter
- Pattern
- State
- ServerHost
- helper_nbt
- .clean_up
- Hex
- starless.rs
- session_b/mod.rs
- session_a/boss.rs
- Session B: hostile mob bosses
- .tick
- ender_storm.rs
- crystal_lance.rs
- helpers
- damage.rs
- Ravager
- skyhammer.rs
- Session B progress — hostile-mob bosses
- field.rs
- wing_gale.rs
- Design
- strikes.rs
- Session C progress — mob bosses
- Mob bosses (Session C)
- promote.rs
- turning_eye.rs
- Burst
- session_d/mod.rs
- discard_helper
- common/mod.rs
- State
- Sweep
- Move
- Rebirth
- State
- State
- Phase
- State
- blade_rotation
- .tick

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 574 edges
2. `Cue` - 280 edges
3. `Rng` - 215 edges
4. `Attack` - 164 edges
5. `lift()` - 142 edges
6. `BossAdvancement` - 131 edges
7. `sound()` - 127 edges
8. `Progress` - 108 edges
9. `PhaseSpec` - 103 edges
10. `burst()` - 97 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `start_with()` --references--> `Values`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/config.rs
- `hurt()` --calls--> `block()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs
- `hurt()` --calls--> `guarding_against()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs
- `hurt()` --calls--> `lift()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (155 total, 18 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.08
Nodes (29): Settings, Settings, Settings, Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current() (+21 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.08
Nodes (23): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+15 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "SwordThrow"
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
Nodes (26): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+18 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (41): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, clear_size() (+33 more)

### Community 15 - "skeleton/mod.rs"
Cohesion: 0.10
Nodes (22): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+14 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.05
Nodes (35): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+27 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+42 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Advancements, Arrow Rain, Bosses: every ability, Coming later, Souls Power, The arrival, The Bonewright (skeleton), the Last Archer, The dash (+6 more)

### Community 24 - "MobBoss"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.19
Nodes (8): ArrowRain, Phase, Aim, Done, Rain, Recover, Signal, Wave

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (6): BossKey, is_player(), load_config(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.16
Nodes (6): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, Settings

### Community 30 - "dash.rs"
Cohesion: 0.10
Nodes (12): Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp, Meteor (+4 more)

### Community 31 - "Skeleton"
Cohesion: 0.13
Nodes (11): Settings, Skeleton, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+3 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (42): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+34 more)

### Community 33 - "vex/mod.rs"
Cohesion: 0.02
Nodes (134): BurstDefaults, ChargeDefaults, SweepDefaults, CHARGE, RITE, SWEEP, WAR_CRY, RITE (+126 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - ".load"
Cohesion: 0.03
Nodes (25): lunge_spot(), Style, summon_adds(), Brute, Settings, Pillager, Settings, Choir (+17 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.12
Nodes (22): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust(), dust_points(), helpers() (+14 more)

### Community 39 - "lift"
Cohesion: 0.09
Nodes (25): disc(), ground(), impact(), line(), mark_disc(), mark_lane(), move_shard(), push() (+17 more)

### Community 40 - "Summons"
Cohesion: 0.12
Nodes (10): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Warp, CUE, DISTANCE_DEFAULT (+2 more)

### Community 41 - "variant.rs"
Cohesion: 0.09
Nodes (20): Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), no_drop(), RISE, RISE_SHOCKWAVE (+12 more)

### Community 42 - "session_d/attacks.rs"
Cohesion: 0.11
Nodes (23): burst(), clear_dash_path(), cue_of(), discard(), horizontal(), hurt(), LineAttack, LineSpec (+15 more)

### Community 43 - "Warden"
Cohesion: 0.16
Nodes (8): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Warden

### Community 44 - "session_d/attacks.rs"
Cohesion: 0.09
Nodes (8): Flicker, FlickerSettings, DebuffAttack, helper_nbt(), PullAttack, SummonAttack, WaveAttack, Playing

### Community 45 - ".living_damage_pre"
Cohesion: 0.09
Nodes (34): forget(), on_item(), tick(), altar_at(), consume_altar(), EMPTY_GRID, forget(), glow() (+26 more)

### Community 46 - "Kind"
Cohesion: 0.16
Nodes (19): SUMMONED_LIFETIME, Tuning, Ability, Aura, DeathFx, DebuffSpec, Display, GearPiece (+11 more)

### Community 47 - "burrow.rs"
Cohesion: 0.25
Nodes (3): Burrow, CUE, Settings

### Community 48 - "sonic_wave.rs"
Cohesion: 0.29
Nodes (4): CONFIG, horizontal(), LOCK, WALL

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - "lift"
Cohesion: 0.19
Nodes (14): Cleave, discard(), glide(), hurt_zone(), impact(), lay_effect(), push(), ring_tell() (+6 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.06
Nodes (32): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), LineAttack, LineSpec, MarkAttack (+24 more)

### Community 53 - "ravager/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, ESCORT_CUE, FIGHT_SCALE, FRENZY_CUE, HAY (+11 more)

### Community 54 - "stomp.rs"
Cohesion: 0.20
Nodes (7): CUE, KIND, Step, Crouch, Done, Fall, Jump

### Community 55 - "compound"
Cohesion: 0.29
Nodes (11): block_display(), compound(), float(), floats(), helper_mob(), item_display_of(), marker(), persistent() (+3 more)

### Community 56 - "piglin_brute/mod.rs"
Cohesion: 0.02
Nodes (110): RainDefaults, RingDefaults, ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+102 more)

### Community 57 - "rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "burst"
Cohesion: 0.07
Nodes (25): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+17 more)

### Community 60 - "parched.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+10 more)

### Community 61 - "session_a/profile.rs"
Cohesion: 0.11
Nodes (29): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+21 more)

### Community 62 - "ring"
Cohesion: 0.10
Nodes (9): SonicWave, rise(), Rebirth, SoulBlade, ritual_lightning(), Stomp, line(), points() (+1 more)

### Community 63 - "block"
Cohesion: 0.16
Nodes (8): a_guard_holds_toward_the_blow_or_up(), block(), BREAK_INSET, faces(), guarding(), guarding_against(), NEAR_WEIGHT_BLOCKS, REPEAT_TARGET_WEIGHT

### Community 64 - "P"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "The Corrupted"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (19): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+11 more)

### Community 67 - "Tier"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BITE_CUE, BROOD_CUE, KIND, MARKER, NAME, PHASES (+10 more)

### Community 68 - "BossAdvancement"
Cohesion: 0.19
Nodes (17): ADVANCEMENT, BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted() (+9 more)

### Community 69 - ".tick"
Cohesion: 0.20
Nodes (9): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, Spot, strike_in_air() (+1 more)

### Community 70 - "bogged.rs"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 71 - "breeze.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_BURST, CUE_LEAP, CUE_TEMPEST, CUE_VORTEX, KIND (+8 more)

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (19): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+11 more)

### Community 73 - "minis.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 74 - "magma_cube.rs"
Cohesion: 0.02
Nodes (90): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+82 more)

### Community 75 - "guardian.rs"
Cohesion: 0.03
Nodes (76): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+68 more)

### Community 76 - "forget"
Cohesion: 0.17
Nodes (18): aim(), Dart, Dash, glow(), ground(), Hex, Howl, Leap (+10 more)

### Community 78 - "husk.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+10 more)

### Community 79 - "distance"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "moves.rs"
Cohesion: 0.10
Nodes (10): add_nbt(), BURST_LOCK, Leap, LeapSettings, paint(), Rain, RainSettings, Ring (+2 more)

### Community 82 - "copper_golem.rs"
Cohesion: 0.05
Nodes (53): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+45 more)

### Community 83 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+10 more)

### Community 84 - "PhaseSpec"
Cohesion: 0.04
Nodes (61): PHASES, ABILITIES, ADVANCEMENT, BROOD_CUE, DROP_CUE, FRENZY_CUE, KIND, MARKER (+53 more)

### Community 85 - "Session A: hostile mob bosses"
Cohesion: 0.12
Nodes (16): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Creaking: The Heartless Wood (mini-boss), Creeper: The Last Fuse, Elder Guardian: Tyrant of the Deep (mini-boss), Endermite: The Pearl's Debt, Evoker: The Rite Unspoken (mini-boss) (+8 more)

### Community 86 - "Charge"
Cohesion: 0.33
Nodes (3): Charge, ChargeSettings, segment_distance()

### Community 87 - "ravager/mod.rs"
Cohesion: 0.05
Nodes (42): LeapDefaults, LEAP, ADVANCEMENT, BROOD_CUE, DOWNPOUR_CUE, FIGHT_SCALE, is_marked(), KIND (+34 more)

### Community 88 - "creaking.rs"
Cohesion: 0.15
Nodes (22): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+14 more)

### Community 89 - ".tick"
Cohesion: 0.18
Nodes (6): spend_souls(), Settings, SoulRend, ground(), Refund, spend()

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_BURROW, CUE_MOLT, CUE_RUSH, KIND (+8 more)

### Community 91 - "blaze.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, BLACKSTONE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked(), KIND (+11 more)

### Community 92 - "creeper.rs"
Cohesion: 0.11
Nodes (14): Ability, Profile, Shape, Ambush, Cleave, Dash, Hex, Howl (+6 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - "ghast.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+8 more)

### Community 95 - "ender_dragon/effects.rs"
Cohesion: 0.20
Nodes (8): LIGHT, register(), set_health(), Sparks, SPARKS, tagged(), VOID, FX_TAG

### Community 96 - "State"
Cohesion: 0.10
Nodes (16): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+8 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.06
Nodes (39): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+31 more)

### Community 98 - "Pattern"
Cohesion: 0.23
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 99 - "Values"
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 100 - "burst"
Cohesion: 0.11
Nodes (7): orbit(), SoulRift, star_nbt(), start_death(), burst(), item_display(), summon_helper()

### Community 101 - "art.rs"
Cohesion: 0.10
Nodes (13): GROUND_DOWN, GROUND_UP, segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE, CONFIG, INTERVAL (+5 more)

### Community 103 - "Pattern"
Cohesion: 0.24
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 104 - "settings"
Cohesion: 0.11
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "Mire"
Cohesion: 0.26
Nodes (3): Mire, Settings, size_one()

### Community 107 - "Session D: the summoned"
Cohesion: 0.22
Nodes (9): Session D: the summoned, Stats, The First Root (sniffer, optional), The Gilded (piglin), The Hourkeeper (copper golem), The Long Cold (polar bear, mini-boss), The Snowbound Sentinel (snow golem), The Unquiet (zombified piglin) (+1 more)

### Community 108 - "Settings"
Cohesion: 0.32
Nodes (20): burst_config(), charge_config(), leap_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text() (+12 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.22
Nodes (8): Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Session D — Wither upgrade + neutral/passive mob bosses, Shared files touched (append/bottom only), Status

### Community 111 - "session_d/fx.rs"
Cohesion: 0.21
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 112 - "Wither"
Cohesion: 0.33
Nodes (6): Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, The fight, The rebirth, Wither

### Community 114 - "Encounter"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+8 more)

### Community 115 - "Pattern"
Cohesion: 0.36
Nodes (4): create(), is_marked(), PROFILES, REACH

### Community 116 - "State"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_FADE, CUE_HUNT, CUE_SCREECH, CUE_SWOOP, CUE_TALONS (+9 more)

### Community 117 - "ServerHost"
Cohesion: 0.08
Nodes (19): create(), forget_rites(), on_item(), RITES, tick_rites(), new(), new(), new() (+11 more)

### Community 118 - "helper_nbt"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - ".clean_up"
Cohesion: 0.16
Nodes (13): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), forget(), is_marked() (+5 more)

### Community 121 - "starless.rs"
Cohesion: 0.13
Nodes (11): AFTER, CONFIG, FALL, KIND, RADIUS, Settings, Spot, SPREAD_MAX (+3 more)

### Community 122 - "session_b/mod.rs"
Cohesion: 0.18
Nodes (9): advancement_for_kind(), ADVANCEMENTS, configs(), create(), advancement_for_kind(), configs(), advancement_for_kind(), configs() (+1 more)

### Community 123 - "session_a/boss.rs"
Cohesion: 0.18
Nodes (7): ARROW_SCALE, CUE, GRID, SIGNAL_RISE, SIGNAL_SCALE, SIGNAL_TICKS, WARN_ORANGE

### Community 124 - "Session B: hostile mob bosses"
Cohesion: 0.13
Nodes (15): Piglin Brute: The Gilded Brute (mini-boss), Pillager: The Red Hand, Ravager: The Unyoked (mini-boss), Rites and stats at a glance, Session B: hostile mob bosses, Shulker: The Sealed Choir, Silverfish: The Quiet Swarm, Slime: The Swallowing Mire (+7 more)

### Community 125 - ".tick"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 126 - "ender_storm.rs"
Cohesion: 0.16
Nodes (10): AFTER, COLUMNS, CONFIG, EnderStorm, HALF_WIDTH, KIND, Lane, LENGTH (+2 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.18
Nodes (9): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LOCK, MAX_BEAMS (+1 more)

### Community 128 - "helpers"
Cohesion: 0.33
Nodes (8): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_rites(), weapon(), worn_down()

### Community 129 - "damage.rs"
Cohesion: 0.17
Nodes (9): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+1 more)

### Community 131 - "skyhammer.rs"
Cohesion: 0.11
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, Settings, Skyhammer, CONFIG (+5 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.17
Nodes (11): Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final), Session B progress — hostile-mob bosses (+3 more)

### Community 133 - "field.rs"
Cohesion: 0.29
Nodes (3): CUE, Field, Settings

### Community 134 - "wing_gale.rs"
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
Cohesion: 0.17
Nodes (8): AFTER, CONFIG, HALF_WIDTH, KIND, PIVOT, RADIUS, Settings, TurningEye

### Community 142 - "session_d/mod.rs"
Cohesion: 0.18
Nodes (10): reset_points(), config_text(), configs(), create(), forget(), is_marked(), on_item(), PROFILES (+2 more)

### Community 143 - "discard_helper"
Cohesion: 0.16
Nodes (4): Transition, SoulTether, tick_deaths(), discard_helper()

### Community 144 - "common/mod.rs"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 145 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 148 - "Rebirth"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 149 - "State"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 150 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 151 - "Phase"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 152 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 153 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

## Knowledge Gaps
- **142 isolated node(s):** `Aim`, `Fall`, `Wait`, `Done`, `LineSpec` (+137 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1333 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `.load` to `helpers`, `damage.rs`, `Ravager`, `skyhammer.rs`, `soul_meteor_barrage.rs`, `field.rs`, `wing_gale.rs`, `soul_rift.rs`, `SwordThrow`, `turning_eye.rs`, `Burst`, `wither/mod.rs`, `discard_helper`, `skeleton/mod.rs`, `soul_tether.rs`, `Sweep`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `soul_whirl.rs`, `Zombie`, `MobBoss`, `arrow_rain.rs`, `souls.rs`, `.tick`, `session_d/boss.rs`, `lib.rs`, `dash.rs`, `Skeleton`, `zombie/mod.rs`, `vex/mod.rs`, `Wither`, `lift`, `Summons`, `variant.rs`, `session_d/attacks.rs`, `Warden`, `session_d/attacks.rs`, `burrow.rs`, `sonic_wave.rs`, `lift`, `session_a/attacks.rs`, `ravager/mod.rs`, `stomp.rs`, `piglin_brute/mod.rs`, `burst`, `Rot`, `ring`, `block`, `health.rs`, `.tick`, `phases.rs`, `forget`, `MobBoss`, `moves.rs`, `copper_golem.rs`, `Charge`, `ravager/mod.rs`, `.tick`, `blaze.rs`, `EnderDragon`, `State`, `session_a/rite.rs`, `burst`, `art.rs`, `settings`, `Mire`, `distance`, `ServerHost`, `Hex`, `starless.rs`, `session_a/boss.rs`, `ender_storm.rs`, `crystal_lance.rs`?**
  _High betweenness centrality (0.253) - this node is a cross-community bridge._
- **Are the 108 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 108 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Aim`, `Fall`, `Wait` to the rest of the system?**
  _142 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08392603129445235 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `copper_golem.rs` to `SwordThrow`, `field.rs`, `wither/mod.rs`, `vex/mod.rs`, `.load`, `Summons`, `session_d/attacks.rs`, `session_d/attacks.rs`, `Kind`, `burrow.rs`, `ravager/mod.rs`, `stomp.rs`, `piglin_brute/mod.rs`, `parched.rs`, `session_a/profile.rs`, `Tier`, `bogged.rs`, `breeze.rs`, `magma_cube.rs`, `guardian.rs`, `husk.rs`, `moves.rs`, `evoker.rs`, `PhaseSpec`, `ravager/mod.rs`, `endermite.rs`, `blaze.rs`, `creeper.rs`, `EnderDragon`, `ghast.rs`, `Encounter`, `State`, `session_a/boss.rs`?**
  _High betweenness centrality (0.105) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0677361853832442 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `BossAdvancement` to `compendium.rs`, `wither/mod.rs`, `session_d/mod.rs`, `skeleton/mod.rs`, `warden/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `zombie/mod.rs`, `vex/mod.rs`, `variant.rs`, `Kind`, `ravager/mod.rs`, `piglin_brute/mod.rs`, `parched.rs`, `session_a/profile.rs`, `Tier`, `bogged.rs`, `breeze.rs`, `magma_cube.rs`, `guardian.rs`, `husk.rs`, `copper_golem.rs`, `evoker.rs`, `PhaseSpec`, `ravager/mod.rs`, `endermite.rs`, `blaze.rs`, `creeper.rs`, `ghast.rs`, `Encounter`, `Pattern`, `State`, `ServerHost`, `.clean_up`, `session_b/mod.rs`?**
  _High betweenness centrality (0.068) - this node is a cross-community bridge._