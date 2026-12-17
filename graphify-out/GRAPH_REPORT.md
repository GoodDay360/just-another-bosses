# Graph Report - just-another-bosses  (2026-12-17)

## Corpus Check
- 172 files · ~267,219 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 5069 nodes · 14745 edges · 171 communities (150 shown, 21 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 530 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ecf53c5a`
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
- mob/specials.rs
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
- lattice.rs
- Kind
- shape.rs
- skeleton/mod.rs
- zombie/mod.rs
- blaze/kit.rs
- warden/rebirth.rs
- Score
- health.rs
- common/fx.rs
- reset_config.sh
- points
- session_a/specials.rs
- Variant
- summoned/moves.rs
- Verdict
- stray/mod.rs
- hurt
- Kind
- bogged/kit.rs
- stray/mod.rs
- drowned/mod.rs
- iron_golem/mod.rs
- starless.rs
- session_a/attacks.rs
- guardian.rs
- evoker.rs
- Rot
- Cadence
- session_d/rite.rs
- Cadence
- souls_power.rs
- neutrals.rs
- wolf/mod.rs
- stage.rs
- .tick
- paint
- The Corrupted
- health.rs
- lift
- wither_skeleton/mod.rs
- Choir
- files
- slime/mod.rs
- Phase
- PhaseSpec
- Encounter
- Altar
- config_text
- warden/mod.rs
- Tuning
- common/rite.rs
- play
- Ctx
- Cue
- starless.rs
- spider.rs
- Mob bosses
- witch/mod.rs
- Mire
- guard.rs
- strikes.rs
- Warden
- smoke.rs
- Shape
- EnderDragon
- .tick
- prop.rs
- void_cascade.rs
- session_a/rite.rs
- discard_on
- ItemStack
- wing_gale.rs
- fly
- vex/mod.rs
- points
- step.rs
- AGENT_COMMS — shared coordination log
- BladesAttack
- .start
- zoglin/mod.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- art.rs
- Bosses: every ability
- LeapAttack
- Phase
- guard.rs
- burrow.rs
- Pillager
- speech.rs
- armored
- NovaAttack
- CageAttack
- MarkState
- soul_rift.rs
- Mini-bosses
- .start
- ender_storm.rs
- crystal_lance.rs
- ServerHost
- skyfall.rs
- passive/effects.rs
- Outcome
- Session B progress — hostile-mob bosses
- Settings
- discard_helper
- Design
- tick
- Session C progress — mob bosses
- minis.rs
- Step
- Frenzied
- tick_spawning
- drowned_reset
- Ctx
- spider/mod.rs
- State
- Move
- yielding.rs
- NovaAttack
- Tuning
- remove
- State
- State
- mob/effects.rs
- configs
- tag
- stomp.rs
- sound
- sustain.rs
- passives.rs
- tick_keystones
- vindicator/mod.rs
- settings
- death.rs
- PillarState

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 816 edges
2. `Rng` - 408 edges
3. `Attack` - 241 edges
4. `Cue` - 239 edges
5. `sound()` - 207 edges
6. `lift()` - 192 edges
7. `burst()` - 179 edges
8. `Progress` - 176 edges
9. `discard_helper()` - 151 edges
10. `BossAdvancement` - 130 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `CUE_BLINK` --references--> `Cue`  [EXTRACTED]
  src/bosses/endermite/mod.rs → src/common/cue.rs
- `CUE_CHAIN` --references--> `Cue`  [EXTRACTED]
  src/bosses/endermite/mod.rs → src/common/cue.rs
- `CUE_ORBIT` --references--> `Cue`  [EXTRACTED]
  src/bosses/endermite/mod.rs → src/common/cue.rs
- `CUE_CAGE` --references--> `Cue`  [EXTRACTED]
  src/bosses/endermite/mod.rs → src/common/cue.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/bogged/kit.rs -> src/bosses/bogged/moves.rs -> src/bosses/bogged/kit.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (171 total, 21 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.16
Nodes (20): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (27): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, DROP_HEIGHT, FALL, FALL_DELAYED, GROUND_DOWN (+19 more)

### Community 2 - "Attack"
Cohesion: 0.06
Nodes (33): burst(), DebuffAttack, horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source(), LineAttack (+25 more)

### Community 3 - "compendium.rs"
Cohesion: 0.08
Nodes (41): a_defeated_boss_shines_and_its_tooltip_shows_its_bonus(), arrow_fill(), BACK_ICON, BACK_SLOT, block_name(), COMMAND, defeated(), entry_slots() (+33 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.16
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
Cohesion: 0.07
Nodes (25): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (38): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+30 more)

### Community 14 - "phases.rs"
Cohesion: 0.10
Nodes (29): apply_name(), apply_size(), BAR_MAX, BAR_PREFIX, BAR_RANGE, clear_size(), DIED, FAIR (+21 more)

### Community 15 - "mob/specials.rs"
Cohesion: 0.08
Nodes (11): ChainSpec, OrbitSpec, PoolSpec, CageAttack, ChainAttack, ground_center(), offset(), OrbitAttack (+3 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.06
Nodes (32): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+24 more)

### Community 17 - "Zombie"
Cohesion: 0.18
Nodes (6): set_immune(), State, Attacking, Dead, Idle, Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.06
Nodes (36): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+28 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL (+7 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.09
Nodes (18): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+10 more)

### Community 22 - "advancements.rs"
Cohesion: 0.05
Nodes (55): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+47 more)

### Community 23 - "Major bosses"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "Skeleton"
Cohesion: 0.15
Nodes (23): altar_at(), consume_altar(), forget(), glow(), MAX_WATCHED, Offering, OFFERINGS, offerings() (+15 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (5): BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "lattice.rs"
Cohesion: 0.14
Nodes (12): CALL, CONFIG, EmberLattice, ERUPT, FireWall, HALF, LENGTH, SECOND_AFTER (+4 more)

### Community 29 - "Kind"
Cohesion: 0.07
Nodes (57): Kind, Physical, Soul, Ability, Aura, BladesSpec, BurrowSpec, CageSpec (+49 more)

### Community 30 - "shape.rs"
Cohesion: 0.08
Nodes (46): Rootsnare, ground(), Heartbeat, PaleGrove, Rootsquares, Square, square_points(), Stillbreak (+38 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (32): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+24 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (43): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+35 more)

### Community 33 - "blaze/kit.rs"
Cohesion: 0.04
Nodes (43): AIM, BlazeKit, CROWN, CROWN_BLOCK, CROWN_HOT, danger(), EMBER, FLAME (+35 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Score"
Cohesion: 0.03
Nodes (106): ARRIVE, DEATH, FIRE_BLAST, RITE_DRUMS, RITE_FINALE, RITE_OPEN, TURN, FEN_BLAST (+98 more)

### Community 36 - "health.rs"
Cohesion: 0.12
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.09
Nodes (32): helper_nbt(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+24 more)

### Community 39 - "points"
Cohesion: 0.22
Nodes (5): dir_at(), in_lane(), points(), SpokesAttack, SweepAttack

### Community 40 - "session_a/specials.rs"
Cohesion: 0.02
Nodes (116): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+108 more)

### Community 41 - "Variant"
Cohesion: 0.07
Nodes (21): Boss, Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), no_drop() (+13 more)

### Community 42 - "summoned/moves.rs"
Cohesion: 0.04
Nodes (51): CHARGE, CHARGE, FRENZY, CRAWL, GNAW, QUAKE, CLEAVE, CLEAVE (+43 more)

### Community 43 - "Verdict"
Cohesion: 0.13
Nodes (26): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+18 more)

### Community 44 - "stray/mod.rs"
Cohesion: 0.03
Nodes (67): new(), RITE, new(), RITE, new(), RITE, ADVANCEMENT, ALTAR (+59 more)

### Community 45 - "hurt"
Cohesion: 0.23
Nodes (13): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), ring() (+5 more)

### Community 46 - "Kind"
Cohesion: 0.10
Nodes (33): spawn_display(), Ability, Aura, CageSpec, DeathFx, DebuffSpec, Display, display_id() (+25 more)

### Community 47 - "bogged/kit.rs"
Cohesion: 0.04
Nodes (24): ARRIVE, BILE, BoggedKit, DEATH, FenGivesBack, KIT, MOSS, MUSHROOMS (+16 more)

### Community 48 - "stray/mod.rs"
Cohesion: 0.03
Nodes (70): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE (+62 more)

### Community 49 - "drowned/mod.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME (+6 more)

### Community 50 - "iron_golem/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CAGE_CUE, CHARGE_CUE, KIND, MARKER, NAME (+5 more)

### Community 51 - "starless.rs"
Cohesion: 0.08
Nodes (18): CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK, AFTER (+10 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.08
Nodes (21): Attack, BurrowAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, DebuffAttack, FissureAttack (+13 more)

### Community 53 - "guardian.rs"
Cohesion: 0.10
Nodes (12): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+4 more)

### Community 54 - "evoker.rs"
Cohesion: 0.13
Nodes (19): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+11 more)

### Community 55 - "Rot"
Cohesion: 0.09
Nodes (14): forget(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings (+6 more)

### Community 56 - "Cadence"
Cohesion: 0.14
Nodes (20): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+12 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.16
Nodes (19): Keystone, check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item() (+11 more)

### Community 58 - "Cadence"
Cohesion: 0.21
Nodes (7): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), same_seed_same_sequence(), unit_stays_in_range()

### Community 59 - "souls_power.rs"
Cohesion: 0.10
Nodes (21): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), TOUGHNESS_MODIFIER, announce(), apply_toughness() (+13 more)

### Community 60 - "neutrals.rs"
Cohesion: 0.18
Nodes (7): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick()

### Community 61 - "wolf/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME (+5 more)

### Community 62 - "stage.rs"
Cohesion: 0.09
Nodes (26): points(), ease_out(), Beam, clear(), Debris, DEBRIS_COUNT, Delayed, Effect (+18 more)

### Community 63 - ".tick"
Cohesion: 0.29
Nodes (4): LineAttack, LineSpec, normalize(), segment_distance()

### Community 64 - "paint"
Cohesion: 0.13
Nodes (9): Burst, paint(), drop_prop(), flat_distance(), hit(), lane_source(), launch_source(), move_prop() (+1 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "health.rs"
Cohesion: 0.09
Nodes (12): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+4 more)

### Community 67 - "lift"
Cohesion: 0.16
Nodes (24): rise(), lift(), Progress, Done, Running, dust_points(), line(), ring() (+16 more)

### Community 68 - "wither_skeleton/mod.rs"
Cohesion: 0.03
Nodes (58): SPEC, WAR_CRY, SPEC, ADVANCEMENT, ALTAR, BELLOW, BELLOW_CUE, CHARGE_CUE (+50 more)

### Community 69 - "Choir"
Cohesion: 0.10
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 70 - "files"
Cohesion: 0.08
Nodes (20): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+12 more)

### Community 71 - "slime/mod.rs"
Cohesion: 0.08
Nodes (24): ADVANCEMENT, ALTAR, BROOD_CUE, FIGHT_SCALE, GLOBS, GLOBS_CUE, is_marked(), KIND (+16 more)

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "PhaseSpec"
Cohesion: 0.02
Nodes (105): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CALL, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL (+97 more)

### Community 74 - "Encounter"
Cohesion: 0.02
Nodes (86): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+78 more)

### Community 75 - "Altar"
Cohesion: 0.14
Nodes (14): Altar, block_id(), cells_turns_and_board(), check(), KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE (+6 more)

### Community 76 - "config_text"
Cohesion: 0.25
Nodes (22): config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text() (+14 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.07
Nodes (27): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+19 more)

### Community 78 - "Tuning"
Cohesion: 0.18
Nodes (17): aim(), Anchor, Blink, Bloom, Cage, Collapse, Cone, Cross (+9 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.16
Nodes (19): body_at(), Drop, DROPS, drops(), forget(), MAX_DROPS, MAX_RITUALS, on_item() (+11 more)

### Community 80 - "play"
Cohesion: 0.06
Nodes (23): Crown, shape_axis(), windup(), Shroud, arrow_pose(), ground(), value(), Heartwood (+15 more)

### Community 81 - "Ctx"
Cohesion: 0.03
Nodes (17): Brute, Pillager, Ravager, Burrow, Swarm, Watch, Summons, Verdict (+9 more)

### Community 82 - "Cue"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 84 - "spider.rs"
Cohesion: 0.17
Nodes (9): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+1 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "witch/mod.rs"
Cohesion: 0.07
Nodes (24): MARK, IRE, ADVANCEMENT, ALTAR, COVEN_CUE, FIGHT_SCALE, FLASKS_CUE, HEX (+16 more)

### Community 87 - "Mire"
Cohesion: 0.08
Nodes (23): Boxed, Bug, BUG_FUSE, BUG_LIFE, BUG_SPEED, CONE_HALF_ANGLE, CORE_TICKS, CROSS_HALF_WIDTH (+15 more)

### Community 88 - "guard.rs"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 89 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 91 - "smoke.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 92 - "Shape"
Cohesion: 0.23
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 93 - "EnderDragon"
Cohesion: 0.20
Nodes (4): forget(), Anchor, EnderDragon, Settings

### Community 94 - ".tick"
Cohesion: 0.16
Nodes (10): Settings, Values, effect(), flag(), num(), ticks(), effect(), flag() (+2 more)

### Community 95 - "prop.rs"
Cohesion: 0.12
Nodes (10): a_pose_writes_valid_snbt(), block_nbt(), block_states_split_into_name_and_properties(), compound(), floats(), NO_TURN, remove_all(), split_state() (+2 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.07
Nodes (23): ARRIVE, BreezeKit, DEATH, GaleGathers, Gyre, gyre_point(), KIT, PALETTE (+15 more)

### Community 99 - "ItemStack"
Cohesion: 0.54
Nodes (6): blank(), board_blank(), glint(), hide_equipment_tooltip(), render(), stack()

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "fly"
Cohesion: 0.15
Nodes (12): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, spend_souls(), Spot (+4 more)

### Community 102 - "vex/mod.rs"
Cohesion: 0.08
Nodes (19): ADVANCEMENT, ALTAR, BLADES_CUE, BROOD_CUE, FIGHT_SCALE, Flicker, FLICKER_CUE, FlickerSettings (+11 more)

### Community 103 - "points"
Cohesion: 0.11
Nodes (5): SoulBlade, SoulWhirl, Meteor, METEOR_GLOW, points()

### Community 104 - "step.rs"
Cohesion: 0.10
Nodes (17): BEHIND, BURST, CONFIG, FlareStep, KINDLE, Step, Hidden, Out (+9 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "BladesAttack"
Cohesion: 0.29
Nodes (5): BladesAttack, BladeState, Aim, Fall, Wait

### Community 108 - "zoglin/mod.rs"
Cohesion: 0.20
Nodes (15): Cleave, Dart, Dash, glow(), Hex, Howl, Leap, mark() (+7 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "art.rs"
Cohesion: 0.06
Nodes (43): annulus(), disc(), display(), ground(), GROUND_DOWN, GROUND_UP, impact(), line() (+35 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "LeapAttack"
Cohesion: 0.33
Nodes (5): LeapAttack, LeapState, Aim, Flight, LeapSpec

### Community 114 - "Phase"
Cohesion: 0.16
Nodes (9): an_old_config_file_takes_the_current_name_and_lines(), color(), default_text_reads_back_as_the_defaults(), display_name(), load_all(), none_turns_the_bar_off_and_junk_keeps_the_default(), Phase, phase_shares_are_scaled_to_add_up_to_the_whole() (+1 more)

### Community 115 - "guard.rs"
Cohesion: 0.28
Nodes (14): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, hold(), holds_death(), KEEP_ALIVE, note_damage(), observe() (+6 more)

### Community 116 - "burrow.rs"
Cohesion: 0.12
Nodes (6): CUE, Settings, CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 117 - "Pillager"
Cohesion: 0.16
Nodes (15): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+7 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "armored"
Cohesion: 0.53
Nodes (4): armored(), face(), weapon(), worn_down()

### Community 122 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 123 - "soul_rift.rs"
Cohesion: 0.10
Nodes (19): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+11 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.14
Nodes (12): AFTER, Beam, CONFIG, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT, LANCE_ITEM (+4 more)

### Community 128 - "ServerHost"
Cohesion: 0.21
Nodes (12): altar_at(), altar_flesh(), consume_altar(), flesh_start(), flesh_target(), forget_rites(), on_item(), ritual_lightning() (+4 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+4 more)

### Community 130 - "passive/effects.rs"
Cohesion: 0.20
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 131 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 134 - "discard_helper"
Cohesion: 0.08
Nodes (8): Settings, Yielding, SoulTether, tick_deaths(), discard_helper(), tick(), Ring, tick()

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "tick"
Cohesion: 0.11
Nodes (26): Book, BOOK, book(), cache(), CACHE, CacheKey, clicked(), closed() (+18 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.14
Nodes (13): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), One name per boss (0.2.4, branch `session-c-one-name`), Only remaining item (+5 more)

### Community 138 - "minis.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "Step"
Cohesion: 0.67
Nodes (3): Step, Lunge, WindUp

### Community 140 - "Frenzied"
Cohesion: 0.07
Nodes (29): BURST_CALL, BURST_HIT, CONFIG, CRESCENT_CALL, CRESCENT_GO, CRESCENT_TICKS, Cyclone, CYCLONE_CALL (+21 more)

### Community 143 - "Ctx"
Cohesion: 0.06
Nodes (27): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, SoulRend, Dash (+19 more)

### Community 145 - "spider/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME (+5 more)

### Community 146 - "State"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "Move"
Cohesion: 0.17
Nodes (10): Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer, Starless, TurningEye (+2 more)

### Community 148 - "yielding.rs"
Cohesion: 0.18
Nodes (9): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+1 more)

### Community 149 - "NovaAttack"
Cohesion: 0.40
Nodes (5): PodState, Aim, Grow, Travel, Wait

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 151 - "remove"
Cohesion: 0.29
Nodes (9): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), forget(), guard(), insert(), no_loot(), on_death(), remove(), take_died() (+1 more)

### Community 152 - "State"
Cohesion: 0.29
Nodes (6): State, Attacking, Dead, Idle, Recovering, Transition

### Community 153 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 154 - "mob/effects.rs"
Cohesion: 0.24
Nodes (6): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER

### Community 160 - "tag"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 163 - "stomp.rs"
Cohesion: 0.21
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 164 - "sound"
Cohesion: 0.07
Nodes (19): shard(), exhausted(), Rebirth, SoulRift, star_nbt(), start_death(), block_display(), burst() (+11 more)

### Community 167 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 168 - "passives.rs"
Cohesion: 0.11
Nodes (16): ADVANCEMENTS, configs(), create(), END_ONLY, every_altar_is_valid_its_own_and_reachable_before_the_end(), configs(), config_text(), configs() (+8 more)

### Community 171 - "tick_keystones"
Cohesion: 0.33
Nodes (5): tick_keystones(), is_keystone(), is_keystone(), is_keystone(), is_keystone()

### Community 174 - "vindicator/mod.rs"
Cohesion: 0.05
Nodes (18): ADVANCEMENT, ALTAR, AXE, CLEAVE_CUE, FIGHT_SCALE, GUARD_CUE, is_marked(), KIND (+10 more)

### Community 177 - "settings"
Cohesion: 0.33
Nodes (6): damage_falls_off_to_the_edge(), full_rate_gives_every_player_a_full_set(), half_rate_shares_out_the_extra(), settings(), the_cap_holds_in_a_crowd(), zero_rate_keeps_the_total_but_never_below_the_minimum()

### Community 180 - "death.rs"
Cohesion: 0.27
Nodes (8): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, tick()

### Community 186 - "PillarState"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

## Knowledge Gaps
- **183 isolated node(s):** `mod-just-another-bosses`, `Number`, `Hidden`, `Out`, `Aim` (+178 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1520 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `Attack`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `lattice.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `blaze/kit.rs`, `Score`, `health.rs`, `points`, `Variant`, `summoned/moves.rs`, `stray/mod.rs`, `hurt`, `Kind`, `bogged/kit.rs`, `stray/mod.rs`, `starless.rs`, `session_a/attacks.rs`, `guardian.rs`, `Rot`, `souls_power.rs`, `.tick`, `paint`, `health.rs`, `lift`, `wither_skeleton/mod.rs`, `Choir`, `files`, `slime/mod.rs`, `PhaseSpec`, `warden/mod.rs`, `Tuning`, `play`, `starless.rs`, `spider.rs`, `witch/mod.rs`, `Mire`, `Warden`, `smoke.rs`, `EnderDragon`, `void_cascade.rs`, `session_a/rite.rs`, `wing_gale.rs`, `fly`, `vex/mod.rs`, `points`, `step.rs`, `BladesAttack`, `.start`, `zoglin/mod.rs`, `art.rs`, `LeapAttack`, `Phase`, `burrow.rs`, `armored`, `NovaAttack`, `CageAttack`, `soul_rift.rs`, `.start`, `ender_storm.rs`, `crystal_lance.rs`, `skyfall.rs`, `passive/effects.rs`, `discard_helper`, `Frenzied`, `tick_spawning`, `Ctx`, `Move`, `yielding.rs`, `mob/effects.rs`, `stomp.rs`, `sound`, `vindicator/mod.rs`, `death.rs`?**
  _High betweenness centrality (0.242) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Number`, `Hidden` to the rest of the system?**
  _183 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07142857142857142 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `play` to `soul_meteor_barrage.rs`, `Attack`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `lattice.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `blaze/kit.rs`, `Score`, `points`, `Variant`, `summoned/moves.rs`, `stray/mod.rs`, `hurt`, `bogged/kit.rs`, `stray/mod.rs`, `starless.rs`, `session_a/attacks.rs`, `guardian.rs`, `Rot`, `Cadence`, `Cadence`, `stage.rs`, `.tick`, `paint`, `health.rs`, `lift`, `wither_skeleton/mod.rs`, `Choir`, `files`, `slime/mod.rs`, `PhaseSpec`, `warden/mod.rs`, `Tuning`, `Ctx`, `starless.rs`, `spider.rs`, `witch/mod.rs`, `Mire`, `Warden`, `smoke.rs`, `EnderDragon`, `void_cascade.rs`, `session_a/rite.rs`, `wing_gale.rs`, `fly`, `vex/mod.rs`, `points`, `step.rs`, `BladesAttack`, `.start`, `zoglin/mod.rs`, `art.rs`, `LeapAttack`, `burrow.rs`, `NovaAttack`, `CageAttack`, `soul_rift.rs`, `.start`, `ender_storm.rs`, `crystal_lance.rs`, `skyfall.rs`, `discard_helper`, `Frenzied`, `tick_spawning`, `Ctx`, `yielding.rs`, `tag`, `stomp.rs`, `sound`, `vindicator/mod.rs`?**
  _High betweenness centrality (0.113) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `sound()` (e.g. with `.tick()` and `.detonate()`) actually correct?**
  _`sound()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **Should `Attack` be split into smaller, more focused modules?**
  _Cohesion score 0.05555555555555555 - nodes in this community are weakly interconnected._