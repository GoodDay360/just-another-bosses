# Graph Report - just-another-bosses  (2026-12-17)

## Corpus Check
- 172 files · ~267,461 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 5088 nodes · 14746 edges · 176 communities (154 shown, 22 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 530 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `fece8399`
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
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Major bosses
- Skeleton
- arrow_rain.rs
- souls.rs
- lib.rs
- bogged/moves.rs
- Kind
- shape.rs
- skeleton/mod.rs
- zombie/mod.rs
- rods.rs
- warden/rebirth.rs
- Score
- health.rs
- common/fx.rs
- reset_config.sh
- spawn_display
- session_a/specials.rs
- Variant
- zoglin/mod.rs
- Verdict
- stray/mod.rs
- lift
- Kind
- breeze/kit.rs
- stray/mod.rs
- drowned/mod.rs
- paint
- turning_eye.rs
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
- creeper/moves.rs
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
- zombie_villager/mod.rs
- Mire
- hurt
- strikes.rs
- Warden
- smoke.rs
- passives.rs
- EnderDragon
- armor.rs
- prop.rs
- void_cascade.rs
- Look
- discard_on
- ItemStack
- wing_gale.rs
- creeper/kit.rs
- vex/mod.rs
- points
- Rng
- AGENT_COMMS — shared coordination log
- BladesAttack
- breath.rs
- zoglin/mod.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Bosses: every ability
- LeapAttack
- Wither
- gate.rs
- vanish.rs
- Pillager
- speech.rs
- discard
- ground
- sonic_wave.rs
- MarkAttack
- soul_rift.rs
- Mini-bosses
- mob/boss.rs
- ender_storm.rs
- crystal_lance.rs
- ServerHost
- skyfall.rs
- .tick
- LineAttack
- Session B progress — hostile-mob bosses
- ground
- .tick
- Design
- .tick
- Session C progress — mob bosses
- minis.rs
- altar_flesh
- Frenzied
- recorded
- Tier
- Ctx
- Sunfall
- spider/mod.rs
- State
- burrow.rs
- yielding.rs
- NovaAttack
- Tuning
- State
- Step
- grant
- mob/effects.rs
- Move
- configs
- Settings
- Step
- common/mod.rs
- tag
- .ticks
- blade_rotation
- Step
- sound
- Settings
- sustain.rs
- bosses/mod.rs
- Settings
- vindicator/mod.rs
- PillarState

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 816 edges
2. `Rng` - 408 edges
3. `Attack` - 241 edges
4. `Cue` - 239 edges
5. `sound()` - 205 edges
6. `lift()` - 192 edges
7. `burst()` - 177 edges
8. `Progress` - 176 edges
9. `discard_helper()` - 149 edges
10. `BossAdvancement` - 130 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `Encounter` --references--> `Altar`  [INFERRED]
  src/common/advancements.rs → src/common/altar.rs
- `RiteDef` --references--> `Altar`  [INFERRED]
  src/common/passive/profile.rs → src/common/altar.rs
- `on_keystone()` --references--> `Keystone`  [INFERRED]
  src/bosses/variants.rs → src/common/altar.rs
- `SoulMeteorBarrage` --references--> `Refund`  [INFERRED]
  src/bosses/wither/soul_meteor_barrage.rs → src/common/souls.rs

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

## Communities (176 total, 22 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.11
Nodes (25): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+17 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (40): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+32 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.08
Nodes (17): DebuffAttack, helper_nbt(), lane_source(), MarkAttack, MarkState, Aim, Done, Fall (+9 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (67): a_defeated_boss_shines_and_its_tooltip_shows_its_bonus(), arrow_fill(), BACK_ICON, BACK_SLOT, block_name(), Book, BOOK, book() (+59 more)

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
Nodes (22): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+14 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+17 more)

### Community 14 - "phases.rs"
Cohesion: 0.06
Nodes (49): warden_dig_cooldown(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX (+41 more)

### Community 15 - "mob/specials.rs"
Cohesion: 0.08
Nodes (11): ChainSpec, OrbitSpec, CageAttack, ChainAttack, ground_center(), ground_of(), offset(), OrbitAttack (+3 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.16
Nodes (7): face(), set_immune(), State, Attacking, Dead, Idle, Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.07
Nodes (25): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+17 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, ALTAR, ARMOR, BOW, GEAR, KIND, NAME, PHASE (+17 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.05
Nodes (32): GROUND_DOWN, GROUND_UP, move_shard(), segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE, LAST_MOMENT (+24 more)

### Community 22 - "advancements.rs"
Cohesion: 0.10
Nodes (26): BACKGROUND, COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files(), hurt() (+18 more)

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
Nodes (7): tick(), Boss, BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "bogged/moves.rs"
Cohesion: 0.04
Nodes (41): ARRIVE, BILE, BoggedKit, DEATH, FenGivesBack, KIT, MOSS, MUSHROOMS (+33 more)

### Community 29 - "Kind"
Cohesion: 0.06
Nodes (47): Kind, Physical, Soul, Ability, Aura, CageSpec, DeathFx, DebuffSpec (+39 more)

### Community 30 - "shape.rs"
Cohesion: 0.11
Nodes (41): danger(), square_points(), a_crack_keeps_its_ends(), add(), ahead(), arc(), crack(), easing_runs_zero_to_one() (+33 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (32): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+24 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (45): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+37 more)

### Community 33 - "rods.rs"
Cohesion: 0.10
Nodes (18): EMBER, ARM, ARM_HALF, BURST, CinderRods, CONFIG, Flight, FLIGHT (+10 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Score"
Cohesion: 0.03
Nodes (96): ARRIVE, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, FIRE_BLAST, LOCK, RITE_DRUMS (+88 more)

### Community 36 - "health.rs"
Cohesion: 0.13
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.11
Nodes (30): block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+22 more)

### Community 39 - "spawn_display"
Cohesion: 0.12
Nodes (12): ClockAttack, ClockZone, ConstructAttack, spawn_display(), SpokesAttack, TetherAttack, ClockSpec, ConstructSpec (+4 more)

### Community 40 - "session_a/specials.rs"
Cohesion: 0.02
Nodes (119): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+111 more)

### Community 41 - "Variant"
Cohesion: 0.09
Nodes (20): Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), no_drop(), RISE (+12 more)

### Community 42 - "zoglin/mod.rs"
Cohesion: 0.07
Nodes (22): QUAKE, ADVANCEMENT, ALTAR, BELLOW_CUE, FIGHT_SCALE, FLESH, FRENZY_CUE, FUNGUS (+14 more)

### Community 43 - "Verdict"
Cohesion: 0.13
Nodes (27): kind(), kind_name(), num(), Pattern, Blades, Burrow, Cage, Clock (+19 more)

### Community 44 - "stray/mod.rs"
Cohesion: 0.02
Nodes (79): CHARGE, new(), RITE, new(), RITE, ADVANCEMENT, ALTAR, BELLOW_CUE (+71 more)

### Community 45 - "lift"
Cohesion: 0.08
Nodes (24): tick_deaths(), lift(), discard_helper(), segment_distance(), teleport(), PoolAttack, burst(), dir_at() (+16 more)

### Community 46 - "Kind"
Cohesion: 0.07
Nodes (54): Ability, Aura, CageSpec, DeathFx, DebuffSpec, Display, display_id(), GearPiece (+46 more)

### Community 47 - "breeze/kit.rs"
Cohesion: 0.05
Nodes (24): BlazeKit, KIT, WellOfCinders, ARRIVE, BreezeKit, DEATH, GaleGathers, gyre_point() (+16 more)

### Community 48 - "stray/mod.rs"
Cohesion: 0.03
Nodes (66): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE (+58 more)

### Community 49 - "drowned/mod.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME (+6 more)

### Community 50 - "paint"
Cohesion: 0.09
Nodes (10): Burst, Charge, ChargeSettings, Leap, lunge_spot(), paint(), Rain, Ring (+2 more)

### Community 51 - "turning_eye.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.08
Nodes (22): Attack, BurrowAttack, ConeAttack, DebuffAttack, FissureAttack, flat_dir(), helper_nbt(), in_fan() (+14 more)

### Community 53 - "guardian.rs"
Cohesion: 0.11
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 54 - "evoker.rs"
Cohesion: 0.17
Nodes (19): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+11 more)

### Community 55 - "Rot"
Cohesion: 0.14
Nodes (3): MiniRise, MobBoss, Settings

### Community 56 - "Cadence"
Cohesion: 0.14
Nodes (21): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+13 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.16
Nodes (19): Keystone, check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item() (+11 more)

### Community 58 - "Cadence"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 59 - "souls_power.rs"
Cohesion: 0.19
Nodes (15): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power(), POWER (+7 more)

### Community 60 - "neutrals.rs"
Cohesion: 0.11
Nodes (15): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick(), Burst (+7 more)

### Community 61 - "wolf/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME (+5 more)

### Community 62 - "stage.rs"
Cohesion: 0.08
Nodes (27): points(), ease_out(), Beam, clear(), Column, Debris, DEBRIS_COUNT, Delayed (+19 more)

### Community 63 - "creeper/moves.rs"
Cohesion: 0.09
Nodes (22): ASCEND, BLOOM, CLIMB, CONFIG, CRATER, FUSE_DELAY, FuseLine, ground() (+14 more)

### Community 64 - "paint"
Cohesion: 0.21
Nodes (3): drop_prop(), hit(), move_prop()

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "health.rs"
Cohesion: 0.09
Nodes (12): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+4 more)

### Community 67 - "lift"
Cohesion: 0.16
Nodes (22): Progress, Done, Running, dust_points(), line(), ring(), discard(), glide() (+14 more)

### Community 68 - "wither_skeleton/mod.rs"
Cohesion: 0.07
Nodes (25): MARK, IRE, HEX, ADVANCEMENT, ALTAR, CINDER_CUE, CLEAVE_CUE, FIGHT_SCALE (+17 more)

### Community 69 - "Choir"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 70 - "files"
Cohesion: 0.09
Nodes (19): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+11 more)

### Community 71 - "slime/mod.rs"
Cohesion: 0.04
Nodes (54): SPEC, SPEC, SPEC, SPEC, ADVANCEMENT, ALTAR, BROOD_CUE, FIGHT_SCALE (+46 more)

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
Cohesion: 0.13
Nodes (16): Altar, block_id(), cells_turns_and_board(), check(), forget(), KEYSTONE_NOTE, MAX_PLACED, offering_at() (+8 more)

### Community 76 - "config_text"
Cohesion: 0.13
Nodes (30): config_text(), config_text(), VOLLEY, config_text(), config_text(), config_text(), config_text(), config_text() (+22 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (28): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+20 more)

### Community 78 - "Tuning"
Cohesion: 0.20
Nodes (17): aim(), Anchor, Blink, Bloom, Cage, Collapse, Cone, Gaze (+9 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (19): body_at(), Drop, DROPS, drops(), forget(), is_keystone(), MAX_DROPS, MAX_RITUALS (+11 more)

### Community 80 - "play"
Cohesion: 0.06
Nodes (20): Crown, windup(), Shroud, arrow_pose(), Gyre, Heartwood, Knot, UnlitFuse (+12 more)

### Community 81 - "Ctx"
Cohesion: 0.04
Nodes (16): Brute, Settings, Pillager, Ravager, Swarm, Mire, Watch, Summons (+8 more)

### Community 82 - "Cue"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "starless.rs"
Cohesion: 0.11
Nodes (12): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Spot, SPREAD_MAX (+4 more)

### Community 84 - "spider.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "zombie_villager/mod.rs"
Cohesion: 0.07
Nodes (24): FIREBOMB, MIRE, RIME, OVERBOIL, ADVANCEMENT, ALTAR, CALL_CUE, DIRT (+16 more)

### Community 87 - "Mire"
Cohesion: 0.08
Nodes (22): Boxed, Bug, BUG_FUSE, BUG_LIFE, BUG_SPEED, CONE_HALF_ANGLE, CORE_TICKS, CROSS_HALF_WIDTH (+14 more)

### Community 88 - "hurt"
Cohesion: 0.21
Nodes (12): burst(), horizontal(), hurt(), hurt_blockable(), launch_source(), play_cue(), ring(), sound() (+4 more)

### Community 89 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 90 - "Warden"
Cohesion: 0.15
Nodes (8): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Warden

### Community 91 - "smoke.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 92 - "passives.rs"
Cohesion: 0.07
Nodes (31): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick() (+23 more)

### Community 93 - "EnderDragon"
Cohesion: 0.07
Nodes (35): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+27 more)

### Community 94 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 95 - "prop.rs"
Cohesion: 0.11
Nodes (10): a_pose_writes_valid_snbt(), block_nbt(), block_states_split_into_name_and_properties(), compound(), floats(), NO_TURN, remove_all(), split_state() (+2 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "Look"
Cohesion: 0.10
Nodes (11): AIM, FLAME, LOCKED, draw(), key(), KEYS, Look, particles! (+3 more)

### Community 99 - "ItemStack"
Cohesion: 0.54
Nodes (6): blank(), board_blank(), glint(), hide_equipment_tooltip(), render(), stack()

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "creeper/kit.rs"
Cohesion: 0.10
Nodes (13): ARRIVE, CHARGE, CreeperKit, DEATH, FLASH, FuseIsLit, GREEN, KIT (+5 more)

### Community 102 - "vex/mod.rs"
Cohesion: 0.08
Nodes (19): ADVANCEMENT, ALTAR, BLADES_CUE, BROOD_CUE, FIGHT_SCALE, Flicker, FLICKER_CUE, FlickerSettings (+11 more)

### Community 103 - "points"
Cohesion: 0.10
Nodes (7): SoulBlade, Meteor, METEOR_GLOW, CUE, KIND, Stomp, points()

### Community 104 - "Rng"
Cohesion: 0.08
Nodes (7): display(), ground(), line(), under(), Settings, Starless, Rng

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "BladesAttack"
Cohesion: 0.29
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 107 - "breath.rs"
Cohesion: 0.14
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 108 - "zoglin/mod.rs"
Cohesion: 0.16
Nodes (12): Cleave, Dart, Dash, Hex, Howl, Leap, Nova, Pull (+4 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.15
Nodes (21): disc(), impact(), mark_disc(), mark_lane(), place(), push(), burst(), dense() (+13 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "LeapAttack"
Cohesion: 0.18
Nodes (7): CageAttack, LeapAttack, LeapState, Aim, Flight, target_ground(), LeapSpec

### Community 115 - "gate.rs"
Cohesion: 0.19
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+5 more)

### Community 116 - "vanish.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 117 - "Pillager"
Cohesion: 0.07
Nodes (15): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+7 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 120 - "ground"
Cohesion: 0.19
Nodes (7): ground(), Heartbeat, PaleGrove, Rootsquares, Square, Stillbreak, value()

### Community 121 - "sonic_wave.rs"
Cohesion: 0.18
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 122 - "MarkAttack"
Cohesion: 0.22
Nodes (7): MarkAttack, MarkState, Aim, Done, Fall, Wait, Shot

### Community 123 - "soul_rift.rs"
Cohesion: 0.07
Nodes (24): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+16 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "mob/boss.rs"
Cohesion: 0.19
Nodes (10): defuse_nbt(), gear_piece(), item_stack(), no_gear_drops(), State, Attacking, Dead, Enrage (+2 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "ServerHost"
Cohesion: 0.31
Nodes (8): armored(), consume_altar(), flesh_start(), forget_rites(), start_spawning(), tick_rites(), weapon(), worn_down()

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - ".tick"
Cohesion: 0.21
Nodes (5): add(), lerp(), orbit(), Rebirth, smooth()

### Community 131 - "LineAttack"
Cohesion: 0.32
Nodes (3): LineAttack, LineSpec, normalize()

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "ground"
Cohesion: 0.32
Nodes (5): glow(), ground(), mark(), spot(), Cross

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
Nodes (27): BURST_CALL, BURST_HIT, CONFIG, CRESCENT_CALL, CRESCENT_GO, CRESCENT_TICKS, Cyclone, CYCLONE_CALL (+19 more)

### Community 141 - "recorded"
Cohesion: 0.36
Nodes (7): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), record(), recorded(), sample(), wins(), reads_saved_wins_only(), the_dragons_own_advancement_is_not_required()

### Community 142 - "Tier"
Cohesion: 0.29
Nodes (6): bonus_line(), Tier, FinalBoss, MajorBoss, MiniBoss, MobBoss

### Community 143 - "Ctx"
Cohesion: 0.07
Nodes (23): annulus(), SoulRend, ground(), Dash, KIND, REAR_BACK, REAR_UP, Step (+15 more)

### Community 145 - "spider/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME (+5 more)

### Community 146 - "State"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 148 - "yielding.rs"
Cohesion: 0.14
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 149 - "NovaAttack"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 151 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 152 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 153 - "grant"
Cohesion: 0.60
Nodes (3): grant(), has_earned(), mark()

### Community 154 - "mob/effects.rs"
Cohesion: 0.23
Nodes (7): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, tick()

### Community 155 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 157 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 158 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 160 - "tag"
Cohesion: 0.24
Nodes (4): config(), find(), MAX_SCAN, on_spawned()

### Community 162 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

### Community 163 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 164 - "sound"
Cohesion: 0.07
Nodes (29): shard(), Burrow, exhausted(), rise(), land(), spend_souls(), summon_meteor(), orbit() (+21 more)

### Community 167 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 168 - "bosses/mod.rs"
Cohesion: 0.14
Nodes (11): ADVANCEMENTS, configs(), create(), END_ONLY, every_altar_is_valid_its_own_and_reachable_before_the_end(), tick_keystones(), configs(), configs() (+3 more)

### Community 174 - "vindicator/mod.rs"
Cohesion: 0.06
Nodes (27): WAR_CRY, BELLOW, NOVA, SNAP, WAIL, ADVANCEMENT, ALTAR, AXE (+19 more)

### Community 186 - "PillarState"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

## Knowledge Gaps
- **183 isolated node(s):** `mod-just-another-bosses`, `Offering`, `Keystone`, `Idle`, `Number` (+178 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1534 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `bogged/moves.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `rods.rs`, `Score`, `health.rs`, `spawn_display`, `Variant`, `zoglin/mod.rs`, `stray/mod.rs`, `lift`, `breeze/kit.rs`, `stray/mod.rs`, `paint`, `turning_eye.rs`, `session_a/attacks.rs`, `guardian.rs`, `Rot`, `neutrals.rs`, `creeper/moves.rs`, `paint`, `health.rs`, `lift`, `wither_skeleton/mod.rs`, `Choir`, `files`, `slime/mod.rs`, `PhaseSpec`, `config_text`, `warden/mod.rs`, `Tuning`, `play`, `starless.rs`, `spider.rs`, `zombie_villager/mod.rs`, `Mire`, `hurt`, `Warden`, `smoke.rs`, `passives.rs`, `EnderDragon`, `armor.rs`, `void_cascade.rs`, `Look`, `wing_gale.rs`, `creeper/kit.rs`, `vex/mod.rs`, `points`, `Rng`, `BladesAttack`, `breath.rs`, `zoglin/mod.rs`, `ender_dragon/effects.rs`, `LeapAttack`, `Wither`, `vanish.rs`, `ground`, `sonic_wave.rs`, `MarkAttack`, `soul_rift.rs`, `mob/boss.rs`, `ender_storm.rs`, `crystal_lance.rs`, `ServerHost`, `skyfall.rs`, `LineAttack`, `ground`, `.tick`, `.tick`, `Frenzied`, `Ctx`, `Sunfall`, `burrow.rs`, `yielding.rs`, `NovaAttack`, `mob/effects.rs`, `sound`, `vindicator/mod.rs`?**
  _High betweenness centrality (0.267) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Offering`, `Keystone` to the rest of the system?**
  _183 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10795454545454546 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Rng` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `bogged/moves.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `rods.rs`, `Score`, `spawn_display`, `Variant`, `zoglin/mod.rs`, `stray/mod.rs`, `lift`, `breeze/kit.rs`, `stray/mod.rs`, `paint`, `turning_eye.rs`, `session_a/attacks.rs`, `guardian.rs`, `Rot`, `Cadence`, `Cadence`, `stage.rs`, `creeper/moves.rs`, `paint`, `health.rs`, `lift`, `wither_skeleton/mod.rs`, `Choir`, `files`, `slime/mod.rs`, `PhaseSpec`, `config_text`, `warden/mod.rs`, `Tuning`, `play`, `Ctx`, `starless.rs`, `spider.rs`, `zombie_villager/mod.rs`, `Mire`, `hurt`, `Warden`, `smoke.rs`, `EnderDragon`, `void_cascade.rs`, `wing_gale.rs`, `creeper/kit.rs`, `vex/mod.rs`, `points`, `BladesAttack`, `breath.rs`, `zoglin/mod.rs`, `ender_dragon/effects.rs`, `LeapAttack`, `Wither`, `vanish.rs`, `ground`, `sonic_wave.rs`, `MarkAttack`, `soul_rift.rs`, `mob/boss.rs`, `ender_storm.rs`, `crystal_lance.rs`, `skyfall.rs`, `LineAttack`, `ground`, `.tick`, `.tick`, `Frenzied`, `Ctx`, `Sunfall`, `burrow.rs`, `yielding.rs`, `NovaAttack`, `common/mod.rs`, `tag`, `sound`, `vindicator/mod.rs`?**
  _High betweenness centrality (0.116) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `sound()` (e.g. with `.tick()` and `.detonate()`) actually correct?**
  _`sound()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05568627450980392 - nodes in this community are weakly interconnected._