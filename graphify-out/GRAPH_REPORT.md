# Graph Report - just-another-bosses  (2026-12-21)

## Corpus Check
- 174 files · ~271,384 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 5109 nodes · 14690 edges · 174 communities (153 shown, 21 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 531 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cc03b217`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- mob/attacks.rs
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
- mob/specials.rs
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- husk/mod.rs
- soul_rend.rs
- advancements.rs
- Major bosses
- Skeleton
- arrow_rain.rs
- souls.rs
- lib.rs
- budget.rs
- Kind
- shape.rs
- skeleton/mod.rs
- zombie/mod.rs
- tick
- warden/rebirth.rs
- step.rs
- health.rs
- common/fx.rs
- reset_config.sh
- piglin_brute/mod.rs
- passive/fx.rs
- Variant
- slime/mod.rs
- lattice.rs
- vindicator/mod.rs
- lift
- Kind
- breeze/kit.rs
- stray/mod.rs
- Skeleton
- paint
- turning_eye.rs
- session_a/attacks.rs
- neutral/boss.rs
- parched/mod.rs
- Rot
- Cadence
- session_d/rite.rs
- Cadence
- souls_power.rs
- neutrals.rs
- drowned/mod.rs
- stage.rs
- Score
- arrow_rain.rs
- The Corrupted
- health.rs
- lift
- .tick
- Choir
- files
- stomp.rs
- Phase
- Cue
- Encounter
- Altar
- config_text
- warden/mod.rs
- discard_on
- common/rite.rs
- play
- Ctx
- Cue
- starless.rs
- spider.rs
- Mob bosses
- wither_skeleton/mod.rs
- Mire
- neutral/profile.rs
- strikes.rs
- Warden
- smoke.rs
- passives.rs
- EnderDragon
- armor.rs
- prop.rs
- void_cascade.rs
- blaze/kit.rs
- discard_on
- mob/boss.rs
- wing_gale.rs
- bogged/kit.rs
- vex/mod.rs
- points
- art.rs
- AGENT_COMMS — shared coordination log
- discard_helper
- breath.rs
- zoglin/mod.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Bosses: every ability
- bosses/mod.rs
- Wither
- gate.rs
- .tick
- Pillager
- speech.rs
- ender_dragon/effects.rs
- creaking/mod.rs
- sonic_wave.rs
- PhaseSpec
- soul_rift.rs
- Mini-bosses
- State
- ender_storm.rs
- crystal_lance.rs
- ServerHost
- skyfall.rs
- .tick
- ItemStack
- Session B progress — hostile-mob bosses
- .start
- passive/effects.rs
- Design
- Session C progress — mob bosses
- minis.rs
- altar_flesh
- Frenzied
- State
- Tier
- Ctx
- .tick
- Step
- State
- burrow.rs
- yielding.rs
- NovaAttack
- Tuning
- Move
- death.rs
- Step
- mob/effects.rs
- common/mod.rs
- State
- .tick
- Tuning
- common/mod.rs
- tag
- Outcome
- Swarm
- SoulRift
- State
- sustain.rs
- Boss redesign plan

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 816 edges
2. `Rng` - 408 edges
3. `Attack` - 241 edges
4. `Cue` - 239 edges
5. `sound()` - 199 edges
6. `lift()` - 192 edges
7. `Progress` - 176 edges
8. `burst()` - 172 edges
9. `discard_helper()` - 147 edges
10. `BossAdvancement` - 130 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/cave_spider/mod.rs → src/common/advancements.rs
- `PHASES` --references--> `PhaseSpec`  [EXTRACTED]
  src/bosses/cave_spider/mod.rs → src/common/phases.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/copper_golem/mod.rs → src/common/advancements.rs
- `PHASE` --references--> `PhaseSpec`  [EXTRACTED]
  src/bosses/copper_golem/mod.rs → src/common/phases.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/bogged/kit.rs -> src/bosses/bogged/moves.rs -> src/bosses/bogged/kit.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (174 total, 21 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.16
Nodes (20): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.06
Nodes (33): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+25 more)

### Community 3 - "compendium.rs"
Cohesion: 0.08
Nodes (42): a_defeated_boss_shines_and_its_tooltip_shows_its_bonus(), arrow_fill(), BACK_ICON, BACK_SLOT, block_name(), closed(), COMMAND, defeated() (+34 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.14
Nodes (10): CUE, display_nbt(), lerp(), Phase, Aim, Done, Fall, Return (+2 more)

### Community 5 - "steps"
Cohesion: 0.05
Nodes (43): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+35 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.14
Nodes (13): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+5 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.22
Nodes (6): The Dragon's Vigil, The Last Flight, The Lore of the Rift, The Rift, The Seal, The Undying

### Community 12 - "soul_tether.rs"
Cohesion: 0.08
Nodes (24): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+16 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (26): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+18 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (47): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+39 more)

### Community 15 - "mob/specials.rs"
Cohesion: 0.08
Nodes (17): spawn_display(), PillarSpec, CageAttack, ChainAttack, ground_center(), ground_of(), offset(), OrbitAttack (+9 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (27): HILT_OFFSET, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+19 more)

### Community 17 - "Zombie"
Cohesion: 0.20
Nodes (3): set_immune(), Zombie, clear_size()

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.07
Nodes (25): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+17 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "husk/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, ALTAR, ARMOR, BOW, GEAR, KIND, NAME, PHASE (+17 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (20): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+12 more)

### Community 22 - "advancements.rs"
Cohesion: 0.09
Nodes (33): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+25 more)

### Community 23 - "Major bosses"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "Skeleton"
Cohesion: 0.14
Nodes (24): tick(), altar_at(), consume_altar(), forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.23
Nodes (8): ArrowRain, Phase, Aim, Done, Rain, Recover, Signal, Wave

### Community 26 - "souls.rs"
Cohesion: 0.16
Nodes (15): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+7 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (6): BossKey, is_player(), load_config(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "budget.rs"
Cohesion: 0.14
Nodes (19): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+11 more)

### Community 29 - "Kind"
Cohesion: 0.05
Nodes (85): Kind, Physical, Soul, Ability, Aura, BladesSpec, BurrowSpec, CageSpec (+77 more)

### Community 30 - "shape.rs"
Cohesion: 0.08
Nodes (46): Rootsnare, ground(), Heartbeat, PaleGrove, Rootsquares, Square, square_points(), Stillbreak (+38 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.09
Nodes (23): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+15 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (46): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+38 more)

### Community 33 - "tick"
Cohesion: 0.12
Nodes (25): Book, BOOK, book(), cache(), CACHE, CacheKey, clicked(), enqueue() (+17 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "step.rs"
Cohesion: 0.10
Nodes (17): BEHIND, BURST, CONFIG, FlareStep, KINDLE, Step, Hidden, Out (+9 more)

### Community 36 - "health.rs"
Cohesion: 0.13
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.09
Nodes (31): block_display(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), float(), floats() (+23 more)

### Community 39 - "piglin_brute/mod.rs"
Cohesion: 0.02
Nodes (83): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+75 more)

### Community 40 - "passive/fx.rs"
Cohesion: 0.20
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 41 - "Variant"
Cohesion: 0.09
Nodes (19): Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, no_drop(), RISE, RISE_SHOCKWAVE (+11 more)

### Community 42 - "slime/mod.rs"
Cohesion: 0.03
Nodes (64): new(), new(), new(), new(), RITE, ADVANCEMENT, ALTAR, BROOD_CUE (+56 more)

### Community 43 - "lattice.rs"
Cohesion: 0.14
Nodes (12): CALL, CONFIG, EmberLattice, ERUPT, FireWall, HALF, LENGTH, SECOND_AFTER (+4 more)

### Community 44 - "vindicator/mod.rs"
Cohesion: 0.04
Nodes (42): ADVANCEMENT, ALTAR, BELLOW_CUE, CHARGE_CUE, EARTHBREAK_CUE, ESCORT_CUE, FIGHT_SCALE, FRENZY (+34 more)

### Community 45 - "lift"
Cohesion: 0.18
Nodes (14): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), points() (+6 more)

### Community 46 - "Kind"
Cohesion: 0.06
Nodes (60): Values, Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display (+52 more)

### Community 47 - "breeze/kit.rs"
Cohesion: 0.07
Nodes (23): ARRIVE, BreezeKit, DEATH, GaleGathers, Gyre, gyre_point(), KIT, PALETTE (+15 more)

### Community 48 - "stray/mod.rs"
Cohesion: 0.04
Nodes (50): LINE, FIREBOMB, MIRE, ADVANCEMENT, ALTAR, ARROW, BOW, FIGHT_SCALE (+42 more)

### Community 50 - "paint"
Cohesion: 0.07
Nodes (16): VOLLEY, Burst, Charge, ChargeSettings, Leap, LeapSettings, lunge_spot(), paint() (+8 more)

### Community 51 - "turning_eye.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.05
Nodes (32): BurrowAttack, CageAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, DebuffAttack, FissureAttack (+24 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 54 - "parched/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP (+7 more)

### Community 55 - "Rot"
Cohesion: 0.15
Nodes (3): MiniRise, MobBoss, Settings

### Community 56 - "Cadence"
Cohesion: 0.14
Nodes (21): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+13 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.15
Nodes (17): Keystone, check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item() (+9 more)

### Community 58 - "Cadence"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 59 - "souls_power.rs"
Cohesion: 0.20
Nodes (16): BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power() (+8 more)

### Community 60 - "neutrals.rs"
Cohesion: 0.16
Nodes (7): advancement_for_kind(), create(), forget(), is_marked(), on_item(), PROFILES, REACH

### Community 61 - "drowned/mod.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME (+6 more)

### Community 62 - "stage.rs"
Cohesion: 0.09
Nodes (26): points(), ease_out(), Beam, clear(), Debris, DEBRIS_COUNT, Delayed, Effect (+18 more)

### Community 63 - "Score"
Cohesion: 0.03
Nodes (106): ARRIVE, DEATH, FIRE_BLAST, RITE_DRUMS, RITE_FINALE, RITE_OPEN, TURN, FEN_BLAST (+98 more)

### Community 64 - "arrow_rain.rs"
Cohesion: 0.14
Nodes (7): ARROW_SCALE, CUE, GRID, SIGNAL_RISE, SIGNAL_SCALE, SIGNAL_TICKS, WARN_ORANGE

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "health.rs"
Cohesion: 0.09
Nodes (12): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+4 more)

### Community 67 - "lift"
Cohesion: 0.17
Nodes (25): lift(), Progress, Done, Running, dust_points(), line(), ring(), Cleave (+17 more)

### Community 68 - ".tick"
Cohesion: 0.17
Nodes (8): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, Spot, strike_in_air()

### Community 69 - "Choir"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 70 - "files"
Cohesion: 0.08
Nodes (20): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+12 more)

### Community 71 - "stomp.rs"
Cohesion: 0.21
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "Cue"
Cohesion: 0.02
Nodes (120): ABILITIES, ADVANCEMENT, ALTAR, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME (+112 more)

### Community 74 - "Encounter"
Cohesion: 0.02
Nodes (86): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+78 more)

### Community 75 - "Altar"
Cohesion: 0.15
Nodes (13): block_id(), forget(), KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE, on_place(), Placed (+5 more)

### Community 76 - "config_text"
Cohesion: 0.11
Nodes (35): config_text(), WAR_CRY, config_text(), BELLOW, config_text(), config_text(), config_text(), NOVA (+27 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (28): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+20 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (19): body_at(), Drop, DROPS, drops(), forget(), is_keystone(), MAX_DROPS, MAX_RITUALS (+11 more)

### Community 80 - "play"
Cohesion: 0.06
Nodes (23): Crown, shape_axis(), windup(), Shroud, arrow_pose(), ground(), value(), Heartwood (+15 more)

### Community 81 - "Ctx"
Cohesion: 0.03
Nodes (47): Brute, Settings, Pillager, Ravager, Swarm, Mire, Settings, Watch (+39 more)

### Community 82 - "Cue"
Cohesion: 0.07
Nodes (27): Shape, Ambush, Anchor, Blink, Bloom, Cage, Cleave, Collapse (+19 more)

### Community 83 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 84 - "spider.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "wither_skeleton/mod.rs"
Cohesion: 0.05
Nodes (20): ADVANCEMENT, ALTAR, CINDER_CUE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked() (+12 more)

### Community 87 - "Mire"
Cohesion: 0.07
Nodes (22): spot(), BUG_FUSE, BUG_LIFE, BUG_SPEED, CONE_HALF_ANGLE, CORE_TICKS, CROSS_HALF_WIDTH, DropOne (+14 more)

### Community 88 - "neutral/profile.rs"
Cohesion: 0.21
Nodes (4): Ability, Profile, SUMMONED_LIFETIME, Tuning

### Community 89 - "strikes.rs"
Cohesion: 0.27
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 90 - "Warden"
Cohesion: 0.15
Nodes (8): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Warden

### Community 91 - "smoke.rs"
Cohesion: 0.13
Nodes (8): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 92 - "passives.rs"
Cohesion: 0.12
Nodes (9): advancement_for_kind(), config_text(), configs(), create(), forget(), on_item(), PROFILES, register() (+1 more)

### Community 93 - "EnderDragon"
Cohesion: 0.07
Nodes (35): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+27 more)

### Community 94 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 95 - "prop.rs"
Cohesion: 0.12
Nodes (10): a_pose_writes_valid_snbt(), block_nbt(), block_states_split_into_name_and_properties(), compound(), floats(), NO_TURN, remove_all(), split_state() (+2 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "blaze/kit.rs"
Cohesion: 0.04
Nodes (43): AIM, BlazeKit, CROWN, CROWN_BLOCK, CROWN_HOT, danger(), EMBER, FLAME (+35 more)

### Community 98 - "discard_on"
Cohesion: 0.13
Nodes (16): aim(), Anchor, Blink, Bloom, Boxed, Cage, Collapse, Cone (+8 more)

### Community 99 - "mob/boss.rs"
Cohesion: 0.33
Nodes (5): compound(), defuse_nbt(), gear_piece(), item_stack(), no_gear_drops()

### Community 100 - "wing_gale.rs"
Cohesion: 0.10
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "bogged/kit.rs"
Cohesion: 0.04
Nodes (24): ARRIVE, BILE, BoggedKit, DEATH, FenGivesBack, KIT, MOSS, MUSHROOMS (+16 more)

### Community 102 - "vex/mod.rs"
Cohesion: 0.04
Nodes (49): MARK, GLOBS, ADVANCEMENT, ALTAR, BLADES, BLADES_CUE, BROOD_CUE, FIGHT_SCALE (+41 more)

### Community 103 - "points"
Cohesion: 0.12
Nodes (5): SoulBlade, SoulWhirl, Meteor, METEOR_GLOW, points()

### Community 104 - "art.rs"
Cohesion: 0.14
Nodes (13): annulus(), GROUND_DOWN, GROUND_UP, line(), move_shard(), segment_distance(), shard(), SHARD (+5 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "discard_helper"
Cohesion: 0.11
Nodes (7): discard_helper(), BladesAttack, BladeState, Aim, Fall, Wait, NovaAttack

### Community 107 - "breath.rs"
Cohesion: 0.12
Nodes (10): display(), Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE (+2 more)

### Community 108 - "zoglin/mod.rs"
Cohesion: 0.19
Nodes (13): Attack, Dart, Dash, glow(), Hex, Howl, Leap, mark() (+5 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.21
Nodes (14): disc(), impact(), mark_disc(), mark_lane(), place(), push(), burst(), dense() (+6 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "bosses/mod.rs"
Cohesion: 0.22
Nodes (5): advancement_for_kind(), ADVANCEMENTS, create(), END_ONLY, tick_keystones()

### Community 115 - "gate.rs"
Cohesion: 0.16
Nodes (16): sample(), DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy() (+8 more)

### Community 116 - ".tick"
Cohesion: 0.42
Nodes (3): dir_at(), in_lane(), SweepAttack

### Community 117 - "Pillager"
Cohesion: 0.08
Nodes (16): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+8 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "ender_dragon/effects.rs"
Cohesion: 0.24
Nodes (7): LIGHT, register(), set_health(), Sparks, SPARKS, tagged(), VOID

### Community 120 - "creaking/mod.rs"
Cohesion: 0.25
Nodes (7): ADVANCEMENT, ALTAR, KIND, NAME, PHASES, PROFILE, TITLE

### Community 121 - "sonic_wave.rs"
Cohesion: 0.21
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 122 - "PhaseSpec"
Cohesion: 0.02
Nodes (106): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+98 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.09
Nodes (21): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+13 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.12
Nodes (15): ground(), under(), AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND (+7 more)

### Community 128 - "ServerHost"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), flesh_start(), forget_rites(), start_spawning(), tick_rites(), weapon() (+1 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - ".tick"
Cohesion: 0.21
Nodes (5): add(), lerp(), orbit(), Rebirth, smooth()

### Community 131 - "ItemStack"
Cohesion: 0.54
Nodes (6): blank(), board_blank(), glint(), hide_equipment_tooltip(), render(), stack()

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 134 - "passive/effects.rs"
Cohesion: 0.20
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.14
Nodes (13): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), One name per boss (0.2.4, branch `session-c-one-name`), Only remaining item (+5 more)

### Community 138 - "minis.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 140 - "Frenzied"
Cohesion: 0.07
Nodes (29): BURST_CALL, BURST_HIT, CONFIG, CRESCENT_CALL, CRESCENT_GO, CRESCENT_TICKS, Cyclone, CYCLONE_CALL (+21 more)

### Community 141 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 142 - "Tier"
Cohesion: 0.29
Nodes (6): bonus_line(), Tier, FinalBoss, MajorBoss, MiniBoss, MobBoss

### Community 143 - "Ctx"
Cohesion: 0.06
Nodes (26): spend_souls(), lunge_ticks(), Settings, SoulRend, Dash, KIND, REAR_BACK, REAR_UP (+18 more)

### Community 144 - ".tick"
Cohesion: 0.29
Nodes (4): LineAttack, LineSpec, normalize(), segment_distance()

### Community 145 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 146 - "State"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "burrow.rs"
Cohesion: 0.25
Nodes (3): Burrow, CUE, Settings

### Community 148 - "yielding.rs"
Cohesion: 0.13
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 149 - "NovaAttack"
Cohesion: 0.40
Nodes (5): PodState, Aim, Grow, Travel, Wait

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 151 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 152 - "death.rs"
Cohesion: 0.27
Nodes (7): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES

### Community 153 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 154 - "mob/effects.rs"
Cohesion: 0.24
Nodes (6): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER

### Community 156 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 157 - ".tick"
Cohesion: 0.29
Nodes (3): ground(), Settings, SoulTether

### Community 158 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 159 - "common/mod.rs"
Cohesion: 0.24
Nodes (8): configs(), config(), config_text(), NAME, Row, row(), ROWS, the_default_text_parses_cleanly()

### Community 160 - "tag"
Cohesion: 0.27
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 161 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 165 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 167 - "sustain.rs"
Cohesion: 0.36
Nodes (6): Add, adds(), ADDS, forget(), MAX_ADDS, tick()

## Knowledge Gaps
- **183 isolated node(s):** `Idle`, `Dead`, `Cleave`, `Volley`, `Dash` (+178 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1551 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `step.rs`, `health.rs`, `common/fx.rs`, `piglin_brute/mod.rs`, `Variant`, `slime/mod.rs`, `lattice.rs`, `vindicator/mod.rs`, `lift`, `breeze/kit.rs`, `stray/mod.rs`, `Skeleton`, `paint`, `turning_eye.rs`, `session_a/attacks.rs`, `neutral/boss.rs`, `Rot`, `Score`, `arrow_rain.rs`, `health.rs`, `lift`, `.tick`, `Choir`, `files`, `stomp.rs`, `Cue`, `config_text`, `warden/mod.rs`, `discard_on`, `play`, `starless.rs`, `spider.rs`, `wither_skeleton/mod.rs`, `Mire`, `Warden`, `smoke.rs`, `EnderDragon`, `armor.rs`, `void_cascade.rs`, `blaze/kit.rs`, `discard_on`, `mob/boss.rs`, `wing_gale.rs`, `bogged/kit.rs`, `vex/mod.rs`, `points`, `art.rs`, `discard_helper`, `breath.rs`, `zoglin/mod.rs`, `ender_dragon/effects.rs`, `Wither`, `.tick`, `sonic_wave.rs`, `soul_rift.rs`, `ender_storm.rs`, `crystal_lance.rs`, `ServerHost`, `skyfall.rs`, `.start`, `passive/effects.rs`, `Frenzied`, `Ctx`, `.tick`, `burrow.rs`, `yielding.rs`, `death.rs`, `mob/effects.rs`, `.tick`, `Swarm`, `SoulRift`?**
  _High betweenness centrality (0.266) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Idle`, `Dead`, `Cleave` to the rest of the system?**
  _183 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0677361853832442 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `play` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `step.rs`, `common/fx.rs`, `piglin_brute/mod.rs`, `Variant`, `slime/mod.rs`, `lattice.rs`, `vindicator/mod.rs`, `lift`, `breeze/kit.rs`, `stray/mod.rs`, `Skeleton`, `paint`, `turning_eye.rs`, `session_a/attacks.rs`, `neutral/boss.rs`, `Rot`, `Cadence`, `Cadence`, `stage.rs`, `Score`, `arrow_rain.rs`, `health.rs`, `lift`, `.tick`, `Choir`, `files`, `stomp.rs`, `Cue`, `config_text`, `warden/mod.rs`, `Ctx`, `starless.rs`, `spider.rs`, `wither_skeleton/mod.rs`, `Mire`, `Warden`, `smoke.rs`, `EnderDragon`, `void_cascade.rs`, `blaze/kit.rs`, `discard_on`, `mob/boss.rs`, `wing_gale.rs`, `bogged/kit.rs`, `vex/mod.rs`, `points`, `discard_helper`, `breath.rs`, `zoglin/mod.rs`, `ender_dragon/effects.rs`, `Wither`, `.tick`, `sonic_wave.rs`, `soul_rift.rs`, `ender_storm.rs`, `crystal_lance.rs`, `skyfall.rs`, `.start`, `Frenzied`, `Ctx`, `.tick`, `burrow.rs`, `yielding.rs`, `common/mod.rs`, `.tick`, `tag`, `SoulRift`?**
  _High betweenness centrality (0.120) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `sound()` (e.g. with `.tick()` and `.detonate()`) actually correct?**
  _`sound()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **Should `mob/attacks.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06016929764355983 - nodes in this community are weakly interconnected._