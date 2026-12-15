# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 171 files · ~265,805 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 5103 nodes · 14304 edges · 174 communities (158 shown, 16 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 520 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `6d0db1a6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- mob/attacks.rs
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
- slime/mod.rs
- soul_whirl.rs
- Zombie
- rebirth.rs
- soul_blade.rs
- husk/mod.rs
- soul_rend.rs
- advancements.rs
- Wither
- neutral/rite.rs
- Warden
- souls.rs
- lib.rs
- passive/boss.rs
- P
- Ctx
- skeleton/mod.rs
- zombie/mod.rs
- stage.rs
- speech.rs
- Score
- discard_helper
- common/fx.rs
- reset_config.sh
- bogged/moves.rs
- mob/specials.rs
- variant.rs
- creeper/kit.rs
- stray/mod.rs
- BossAdvancement
- hurt
- Kind
- bogged/kit.rs
- summoned/specials.rs
- Step
- Step
- ServerHost
- Attack
- neutral/boss.rs
- Prop
- MobBoss
- mob/rite.rs
- passive/rite.rs
- Cadence
- PhaseSpec
- wither_skeleton/mod.rs
- blaze/kit.rs
- shape.rs
- armor.rs
- summoned/moves.rs
- The Corrupted
- health.rs
- lift
- BossAdvancement
- transition.rs
- pillager/mod.rs
- tier
- Session A — Hostile Mob Bosses: progress
- Cue
- piglin/mod.rs
- discard_on
- endermite/mod.rs
- warden/mod.rs
- shows.rs
- common/rite.rs
- Heartwood
- vex/mod.rs
- Shape
- Look
- skyhammer.rs
- Mob bosses
- stray/mod.rs
- ghast/mod.rs
- Pattern
- points
- passive/fx.rs
- rods.rs
- discard
- EnderDragon
- Ability
- prop.rs
- void_cascade.rs
- breeze/kit.rs
- .tick
- strike.rs
- wing_gale.rs
- .tick
- zombie_villager/mod.rs
- tag
- witch/mod.rs
- AGENT_COMMS — shared coordination log
- summon_helper
- blaze/kit.rs
- Attack
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Bosses: every ability
- sonic_wave.rs
- paint
- sound
- smoke.rs
- mobs.rs
- speech.rs
- clicked
- SoulRift
- burrow.rs
- enderman/mod.rs
- soul_rift.rs
- Mini-bosses
- gate.rs
- ender_storm.rs
- art.rs
- armored
- skyfall.rs
- hoglin/mod.rs
- yielding.rs
- Session B progress — hostile-mob bosses
- .tick
- .tick
- Design
- Move
- Session C progress — mob bosses
- minis.rs
- magma_cube/mod.rs
- Score
- Mire
- Settings
- guarding_against
- ServerHost
- strikes.rs
- kills.rs
- phantom/mod.rs
- Values
- PodSpec
- Tuning
- Brute
- .start
- vanish.rs
- recorded
- Tier
- configs
- LeapAttack
- PillarAttack
- render
- State
- on_item
- common/mod.rs
- Step
- tag
- State
- drowned_reset
- MarkState
- Step

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 816 edges
2. `Rng` - 408 edges
3. `Attack` - 241 edges
4. `Cue` - 241 edges
5. `sound()` - 206 edges
6. `lift()` - 192 edges
7. `burst()` - 179 edges
8. `Progress` - 176 edges
9. `discard_helper()` - 151 edges
10. `BossAdvancement` - 129 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `AIM` --references--> `Look`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/look.rs
- `FLAME` --references--> `Look`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/look.rs
- `LOCKED` --references--> `Look`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/look.rs
- `grant()` --calls--> `distance()`  [INFERRED]
  src/common/advancements.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/bogged/kit.rs -> src/bosses/bogged/moves.rs -> src/bosses/bogged/kit.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (174 total, 16 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.16
Nodes (20): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.06
Nodes (32): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+24 more)

### Community 3 - "compendium.rs"
Cohesion: 0.07
Nodes (37): BACK_ICON, BACK_SLOT, Book, BOOK, book(), cache(), CACHE, closed() (+29 more)

### Community 4 - "SwordThrow"
Cohesion: 0.15
Nodes (7): lerp(), Phase, Aim, Done, Fall, Return, SwordThrow

### Community 5 - "steps"
Cohesion: 0.05
Nodes (43): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+35 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.15
Nodes (12): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+4 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.22
Nodes (6): The Dragon's Vigil, The Last Flight, The Lore of the Rift, The Rift, The Seal, The Undying

### Community 12 - "soul_tether.rs"
Cohesion: 0.08
Nodes (22): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+14 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (38): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+30 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (46): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+38 more)

### Community 15 - "slime/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, BROOD_CUE, FIGHT_SCALE, GLOBS, GLOBS_CUE, is_marked(), KIND, MARKER_TAG (+17 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.06
Nodes (28): HILT_OFFSET, SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG (+20 more)

### Community 17 - "Zombie"
Cohesion: 0.22
Nodes (3): set_immune(), Zombie, clear_size()

### Community 18 - "rebirth.rs"
Cohesion: 0.07
Nodes (25): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+17 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (29): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+21 more)

### Community 20 - "husk/mod.rs"
Cohesion: 0.05
Nodes (34): ADVANCEMENT, ARMOR, BOW, GEAR, KIND, NAME, OFFERING, OFFERING_COUNT (+26 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 22 - "advancements.rs"
Cohesion: 0.11
Nodes (27): BACKGROUND, COMPENDIUM_LINE, defeat(), escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files(), grant(), has_earned() (+19 more)

### Community 23 - "Wither"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "neutral/rite.rs"
Cohesion: 0.06
Nodes (46): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick(), Burst (+38 more)

### Community 25 - "Warden"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (7): is_helper(), BossKey, is_player(), Mod, MOD_ID, SWEEP_EVERY, Tracker

### Community 28 - "passive/boss.rs"
Cohesion: 0.09
Nodes (13): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 29 - "P"
Cohesion: 0.05
Nodes (85): Kind, Physical, Soul, Ability, Aura, BladesSpec, BurrowSpec, CageSpec (+77 more)

### Community 30 - "Ctx"
Cohesion: 0.05
Nodes (14): danger(), windup(), FlareStep, ground(), value(), ground(), square_points(), value() (+6 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.05
Nodes (37): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), ARROW, BONE_BLOCK (+29 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (43): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+35 more)

### Community 33 - "stage.rs"
Cohesion: 0.08
Nodes (26): points(), Beam, clear(), Column, Debris, DEBRIS_COUNT, Delayed, Effect (+18 more)

### Community 34 - "speech.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Score"
Cohesion: 0.05
Nodes (53): BURST_CALL, BURST_HIT, CONFIG, CRESCENT_CALL, CRESCENT_GO, CRESCENT_TICKS, CYCLONE_CALL, CYCLONE_GO (+45 more)

### Community 36 - "discard_helper"
Cohesion: 0.16
Nodes (6): discard_helper(), BladesAttack, BladeState, Aim, Fall, Wait

### Community 37 - "common/fx.rs"
Cohesion: 0.13
Nodes (17): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), helpers(), HELPERS, is_fx() (+9 more)

### Community 39 - "bogged/moves.rs"
Cohesion: 0.08
Nodes (28): arrow_pose(), Bloom, BLOOM_BURST, BLOOM_CALL, CONFIG, DRAW, DROP, DrowningShot (+20 more)

### Community 40 - "mob/specials.rs"
Cohesion: 0.09
Nodes (12): spawn_display(), ChainSpec, display_id(), is_block(), OrbitSpec, CageAttack, ChainAttack, ground_center() (+4 more)

### Community 41 - "variant.rs"
Cohesion: 0.08
Nodes (21): Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), no_drop(), RISE (+13 more)

### Community 42 - "creeper/kit.rs"
Cohesion: 0.06
Nodes (18): ARRIVE, CHARGE, CreeperKit, DEATH, FLASH, FuseIsLit, GREEN, KIT (+10 more)

### Community 43 - "stray/mod.rs"
Cohesion: 0.04
Nodes (52): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+44 more)

### Community 44 - "BossAdvancement"
Cohesion: 0.08
Nodes (21): ADVANCEMENTS, create(), config_text(), configs(), create(), PROFILES, register(), new() (+13 more)

### Community 45 - "hurt"
Cohesion: 0.14
Nodes (17): burst(), dir_at(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), in_lane() (+9 more)

### Community 46 - "Kind"
Cohesion: 0.10
Nodes (32): Ability, Aura, CageSpec, DeathFx, DebuffSpec, Display, GearPiece, LineSpec (+24 more)

### Community 47 - "bogged/kit.rs"
Cohesion: 0.10
Nodes (14): ARRIVE, BILE, BoggedKit, DEATH, FenGivesBack, KIT, MOSS, MUSHROOMS (+6 more)

### Community 48 - "summoned/specials.rs"
Cohesion: 0.10
Nodes (21): Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch, launch_source() (+13 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 51 - "ServerHost"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "Attack"
Cohesion: 0.06
Nodes (25): BurrowAttack, CageAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, cue_of(), DebuffAttack (+17 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 54 - "Prop"
Cohesion: 0.08
Nodes (23): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+15 more)

### Community 55 - "MobBoss"
Cohesion: 0.13
Nodes (5): gear_piece(), item_stack(), MiniRise, MobBoss, Settings

### Community 56 - "mob/rite.rs"
Cohesion: 0.12
Nodes (23): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+15 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "Cadence"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 59 - "PhaseSpec"
Cohesion: 0.03
Nodes (60): ADVANCEMENT, KIND, NAME, OFFERING, OFFERING_COUNT, PHASE, PROFILE, RITE (+52 more)

### Community 60 - "wither_skeleton/mod.rs"
Cohesion: 0.03
Nodes (57): SPEC, SPEC, FRENZY, SPEC, ADVANCEMENT, CRAWL_CUE, FIGHT_SCALE, GNAW (+49 more)

### Community 61 - "blaze/kit.rs"
Cohesion: 0.09
Nodes (19): AIM, ARRIVE, BlazeKit, Crown, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH (+11 more)

### Community 62 - "shape.rs"
Cohesion: 0.13
Nodes (31): a_crack_keeps_its_ends(), add(), ahead(), arc(), crack(), easing_runs_zero_to_one(), flat_dir(), flat_distance() (+23 more)

### Community 63 - "armor.rs"
Cohesion: 0.18
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 64 - "summoned/moves.rs"
Cohesion: 0.07
Nodes (40): config_text(), config_text(), VOLLEY, config_text(), config_text(), config_text(), QUAKE, config_text() (+32 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "health.rs"
Cohesion: 0.12
Nodes (21): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, config(), default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void() (+13 more)

### Community 67 - "lift"
Cohesion: 0.16
Nodes (25): lift(), Progress, Done, Running, dust(), dust_points(), line(), particles() (+17 more)

### Community 68 - "BossAdvancement"
Cohesion: 0.16
Nodes (21): ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), BossAdvancement, announce(), apply_toughness() (+13 more)

### Community 69 - "transition.rs"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 70 - "pillager/mod.rs"
Cohesion: 0.08
Nodes (21): ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE (+13 more)

### Community 71 - "tier"
Cohesion: 0.14
Nodes (12): CALL, CONFIG, EmberLattice, ERUPT, FireWall, HALF, LENGTH, SECOND_AFTER (+4 more)

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "Cue"
Cohesion: 0.02
Nodes (131): ABILITIES, ADVANCEMENT, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME, PHASES (+123 more)

### Community 74 - "piglin/mod.rs"
Cohesion: 0.02
Nodes (99): ABILITIES, ADVANCEMENT, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME, PHASES (+91 more)

### Community 75 - "discard_on"
Cohesion: 0.09
Nodes (8): discard_on(), Anchor, Bloom, Cage, Cross, Gaze, Verdict, Wave

### Community 76 - "endermite/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (36): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+28 more)

### Community 78 - "shows.rs"
Cohesion: 0.07
Nodes (24): Boxed, Bug, BUG_FUSE, BUG_LIFE, BUG_SPEED, CONE_HALF_ANGLE, CORE_TICKS, CROSS_HALF_WIDTH (+16 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "Heartwood"
Cohesion: 0.08
Nodes (20): ARRIVE, BARK, BEAT, CreakingKit, Eyes, EyesInThePale, HEART, HEART_BLOCK (+12 more)

### Community 81 - "vex/mod.rs"
Cohesion: 0.07
Nodes (22): ADVANCEMENT, BLADES_CUE, BROOD_CUE, CRYING, EMERALD, FIGHT_SCALE, Flicker, FLICKER_CUE (+14 more)

### Community 82 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "Look"
Cohesion: 0.13
Nodes (8): draw(), key(), KEYS, Look, particles!, puff(), register(), rgb_f()

### Community 84 - "skyhammer.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "stray/mod.rs"
Cohesion: 0.07
Nodes (26): FIREBOMB, MIRE, ADVANCEMENT, ARROW, BOW, FIGHT_SCALE, GLACIAL_CUE, GUARD_CUE (+18 more)

### Community 87 - "ghast/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_CAGE, CUE_ORBIT, CUE_TEARS, CUE_WALL, KIND (+8 more)

### Community 88 - "Pattern"
Cohesion: 0.18
Nodes (18): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+10 more)

### Community 89 - "points"
Cohesion: 0.11
Nodes (6): SoulBlade, SoulWhirl, Meteor, METEOR_GLOW, Particles, points()

### Community 90 - "passive/fx.rs"
Cohesion: 0.21
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 91 - "rods.rs"
Cohesion: 0.09
Nodes (20): ARM, ARM_HALF, BURST, CinderRods, CONFIG, Flight, FLIGHT, Aim (+12 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (25): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+17 more)

### Community 94 - "Ability"
Cohesion: 0.23
Nodes (12): aim(), ground(), mark(), spot(), Blink, Collapse, Cone, Pursuit (+4 more)

### Community 95 - "prop.rs"
Cohesion: 0.14
Nodes (9): a_pose_writes_valid_snbt(), block_nbt(), block_states_split_into_name_and_properties(), compound(), floats(), NO_TURN, split_state(), Style (+1 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "breeze/kit.rs"
Cohesion: 0.10
Nodes (15): ARRIVE, BreezeKit, DEATH, GaleGathers, Gyre, gyre_point(), KIT, PALETTE (+7 more)

### Community 98 - ".tick"
Cohesion: 0.11
Nodes (14): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, spend_souls(), Spot (+6 more)

### Community 99 - "strike.rs"
Cohesion: 0.18
Nodes (13): Cyclone, CycloneLanes, draw_tornado(), GaleCrescents, a_lane_holds_exactly_its_strip(), band(), Blow, disc() (+5 more)

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - ".tick"
Cohesion: 0.15
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 102 - "zombie_villager/mod.rs"
Cohesion: 0.02
Nodes (90): CHARGE, RITE, TRIBUTE, BARRAGE, RITE, ADVANCEMENT, BELLOW_CUE, CHARGE (+82 more)

### Community 103 - "tag"
Cohesion: 0.19
Nodes (11): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+3 more)

### Community 104 - "witch/mod.rs"
Cohesion: 0.07
Nodes (25): MARK, IRE, ADVANCEMENT, COVEN_CUE, FIGHT_SCALE, FLASKS_CUE, HEX, HEX_CUE (+17 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "summon_helper"
Cohesion: 0.15
Nodes (20): shard(), start_death(), block_display(), compound(), float(), floats(), helper_mob(), item_display() (+12 more)

### Community 107 - "blaze/kit.rs"
Cohesion: 0.06
Nodes (28): EMBER, FIRE_BLAST, WHITE_HOT, BEHIND, BURST, CONFIG, KINDLE, Step (+20 more)

### Community 108 - "Attack"
Cohesion: 0.20
Nodes (12): Attack, Dart, Dash, glow(), Hex, Howl, Leap, Nova (+4 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.14
Nodes (21): disc(), impact(), mark_disc(), mark_lane(), place(), push(), burst(), dense() (+13 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 114 - "paint"
Cohesion: 0.14
Nodes (7): Burst, Charge, ChargeSettings, Leap, lunge_spot(), paint(), Ring

### Community 115 - "sound"
Cohesion: 0.04
Nodes (20): Ravager, Swarm, Watch, Summons, Verdict, Hex, exhausted(), rise() (+12 more)

### Community 116 - "smoke.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 117 - "mobs.rs"
Cohesion: 0.14
Nodes (17): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+9 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "clicked"
Cohesion: 0.18
Nodes (19): arrow_fill(), clicked(), enqueue(), entry_slots(), every_boss_gets_a_page(), every_list_page_plans_distinct_slots_inside_the_menu(), Fill, Job (+11 more)

### Community 120 - "SoulRift"
Cohesion: 0.19
Nodes (7): orbit(), Outcome, Open, Sated, Sealed, Settings, SoulRift

### Community 121 - "burrow.rs"
Cohesion: 0.19
Nodes (3): Burrow, CUE, Settings

### Community 122 - "enderman/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER, NAME (+5 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.08
Nodes (20): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+12 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "gate.rs"
Cohesion: 0.19
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+5 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.10
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "art.rs"
Cohesion: 0.07
Nodes (28): annulus(), display(), ground(), GROUND_DOWN, GROUND_UP, line(), move_shard(), segment_distance() (+20 more)

### Community 128 - "armored"
Cohesion: 0.53
Nodes (4): armored(), face(), weapon(), worn_down()

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "hoglin/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_STAMPEDE, CUE_WALL, KIND (+8 more)

### Community 131 - "yielding.rs"
Cohesion: 0.13
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - ".tick"
Cohesion: 0.23
Nodes (5): clear_dash_path(), LineAttack, LineSpec, normalize(), segment_distance()

### Community 134 - ".tick"
Cohesion: 0.20
Nodes (5): add(), lerp(), orbit(), Rebirth, smooth()

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "Move"
Cohesion: 0.17
Nodes (10): Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer, Starless, TurningEye (+2 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.14
Nodes (13): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), One name per boss (0.2.4, branch `session-c-one-name`), Only remaining item (+5 more)

### Community 138 - "minis.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "magma_cube/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL, KIND (+8 more)

### Community 140 - "Score"
Cohesion: 0.07
Nodes (28): Downburst, EyeOfTheStorm, ASCEND, BLOOM, CLIMB, CONFIG, CRATER, FUSE_DELAY (+20 more)

### Community 142 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 143 - "guarding_against"
Cohesion: 0.06
Nodes (24): ground(), SoulTether, Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge (+16 more)

### Community 144 - "ServerHost"
Cohesion: 0.21
Nodes (12): altar_at(), altar_flesh(), consume_altar(), flesh_start(), flesh_target(), forget_rites(), on_item(), ritual_lightning() (+4 more)

### Community 145 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 146 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "phantom/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, CUE_SWOOP, KIND (+8 more)

### Community 148 - "Values"
Cohesion: 0.19
Nodes (7): Values, effect(), flag(), num(), ticks(), effect(), flag()

### Community 149 - "PodSpec"
Cohesion: 0.25
Nodes (6): PodAttack, PodState, Aim, Grow, Travel, Wait

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 153 - "vanish.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 154 - "recorded"
Cohesion: 0.36
Nodes (7): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), record(), recorded(), sample(), wins(), reads_saved_wins_only(), the_dragons_own_advancement_is_not_required()

### Community 155 - "Tier"
Cohesion: 0.29
Nodes (6): bonus_line(), Tier, FinalBoss, MajorBoss, MiniBoss, MobBoss

### Community 156 - "configs"
Cohesion: 0.20
Nodes (4): configs(), configs(), configs(), load_config()

### Community 157 - "LeapAttack"
Cohesion: 0.33
Nodes (5): LeapAttack, LeapState, Aim, Flight, LeapSpec

### Community 158 - "PillarAttack"
Cohesion: 0.22
Nodes (8): PillarSpec, ground_of(), PillarAttack, PillarState, Aim, Done, Rise, Wait

### Community 159 - "render"
Cohesion: 0.67
Nodes (4): blank(), hide_equipment_tooltip(), render(), stack()

### Community 160 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 161 - "on_item"
Cohesion: 0.33
Nodes (4): forget(), on_item(), tick(), reset_points()

### Community 163 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 164 - "tag"
Cohesion: 0.14
Nodes (9): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, find(), MAX_SCAN (+1 more)

### Community 165 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 172 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 177 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

## Knowledge Gaps
- **180 isolated node(s):** `mod-just-another-bosses`, `Danger`, `Show`, `Ambient`, `Running` (+175 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1587 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `slime/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `husk/mod.rs`, `soul_rend.rs`, `neutral/rite.rs`, `Warden`, `souls.rs`, `lib.rs`, `passive/boss.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `Score`, `discard_helper`, `bogged/moves.rs`, `mob/specials.rs`, `variant.rs`, `creeper/kit.rs`, `stray/mod.rs`, `BossAdvancement`, `hurt`, `bogged/kit.rs`, `summoned/specials.rs`, `Step`, `ServerHost`, `Attack`, `neutral/boss.rs`, `MobBoss`, `wither_skeleton/mod.rs`, `blaze/kit.rs`, `armor.rs`, `summoned/moves.rs`, `health.rs`, `lift`, `transition.rs`, `pillager/mod.rs`, `tier`, `Cue`, `warden/mod.rs`, `shows.rs`, `Heartwood`, `vex/mod.rs`, `skyhammer.rs`, `stray/mod.rs`, `points`, `rods.rs`, `EnderDragon`, `Ability`, `void_cascade.rs`, `breeze/kit.rs`, `.tick`, `strike.rs`, `wing_gale.rs`, `.tick`, `zombie_villager/mod.rs`, `tag`, `witch/mod.rs`, `summon_helper`, `blaze/kit.rs`, `Attack`, `ender_dragon/effects.rs`, `sonic_wave.rs`, `paint`, `sound`, `smoke.rs`, `SoulRift`, `burrow.rs`, `soul_rift.rs`, `ender_storm.rs`, `art.rs`, `armored`, `skyfall.rs`, `yielding.rs`, `.tick`, `Move`, `Score`, `Mire`, `guarding_against`, `PodSpec`, `Brute`, `.start`, `vanish.rs`, `LeapAttack`, `PillarAttack`, `tag`?**
  _High betweenness centrality (0.241) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Danger`, `Show` to the rest of the system?**
  _180 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06349206349206349 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Ctx` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `slime/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `husk/mod.rs`, `soul_rend.rs`, `Warden`, `passive/boss.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `stage.rs`, `Score`, `discard_helper`, `bogged/moves.rs`, `mob/specials.rs`, `variant.rs`, `creeper/kit.rs`, `stray/mod.rs`, `hurt`, `bogged/kit.rs`, `summoned/specials.rs`, `Step`, `ServerHost`, `Attack`, `neutral/boss.rs`, `MobBoss`, `mob/rite.rs`, `Cadence`, `wither_skeleton/mod.rs`, `blaze/kit.rs`, `shape.rs`, `summoned/moves.rs`, `lift`, `transition.rs`, `pillager/mod.rs`, `tier`, `Cue`, `warden/mod.rs`, `shows.rs`, `Heartwood`, `vex/mod.rs`, `skyhammer.rs`, `stray/mod.rs`, `points`, `rods.rs`, `EnderDragon`, `Ability`, `void_cascade.rs`, `breeze/kit.rs`, `.tick`, `strike.rs`, `wing_gale.rs`, `.tick`, `zombie_villager/mod.rs`, `witch/mod.rs`, `summon_helper`, `blaze/kit.rs`, `Attack`, `ender_dragon/effects.rs`, `sonic_wave.rs`, `paint`, `sound`, `smoke.rs`, `SoulRift`, `burrow.rs`, `soul_rift.rs`, `ender_storm.rs`, `art.rs`, `skyfall.rs`, `yielding.rs`, `.tick`, `Score`, `Mire`, `guarding_against`, `PodSpec`, `Brute`, `.start`, `vanish.rs`, `LeapAttack`, `PillarAttack`, `common/mod.rs`, `tag`?**
  _High betweenness centrality (0.110) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `sound()` (e.g. with `.tick()` and `.detonate()`) actually correct?**
  _`sound()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **Should `mob/attacks.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06320109439124487 - nodes in this community are weakly interconnected._