# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 171 files · ~265,749 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 5101 nodes · 14303 edges · 175 communities (154 shown, 21 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 520 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `058395f9`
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
- fx.rs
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
- neutral/boss.rs
- PhaseSpec
- wither_skeleton/mod.rs
- neutrals.rs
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
- evoker/mod.rs
- common/rite.rs
- Heartwood
- vex/mod.rs
- Shape
- Look
- skyhammer.rs
- Mob bosses
- Warden
- ghast/mod.rs
- Pattern
- sound
- passive/fx.rs
- rods.rs
- discard
- EnderDragon
- shows.rs
- sound.rs
- void_cascade.rs
- breeze/kit.rs
- fly
- strike.rs
- wing_gale.rs
- .tick
- zombie_villager/mod.rs
- tag
- Wither
- AGENT_COMMS — shared coordination log
- Skeleton
- blaze/kit.rs
- iron_golem/mod.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Bosses: every ability
- sonic_wave.rs
- points
- Rot
- smoke.rs
- guard.rs
- speech.rs
- sustain.rs
- art.rs
- burrow.rs
- enderman/mod.rs
- soul_rift.rs
- Mini-bosses
- remove
- ender_storm.rs
- crystal_lance.rs
- ServerHost
- skyfall.rs
- config_text
- yielding.rs
- Session B progress — hostile-mob bosses
- .tick
- .tick
- Design
- Move
- Session C progress — mob bosses
- minis.rs
- .tick
- Score
- Mire
- Settings
- guarding_against
- altar_flesh
- strikes.rs
- kills.rs
- blade_rotation
- PodSpec
- Tuning
- Settings
- stomp.rs
- configs
- Tuning
- PillarAttack
- State
- passives.rs
- Move
- Step
- promote.rs
- Phase
- armored
- State
- tick_spawning
- State
- MarkAttack
- State
- Step

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 816 edges
2. `Rng` - 408 edges
3. `Attack` - 241 edges
4. `Cue` - 241 edges
5. `sound()` - 207 edges
6. `lift()` - 192 edges
7. `burst()` - 179 edges
8. `Progress` - 176 edges
9. `discard_helper()` - 151 edges
10. `BossAdvancement` - 129 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `SoulMeteorBarrage` --references--> `Refund`  [INFERRED]
  src/bosses/wither/soul_meteor_barrage.rs → src/common/souls.rs
- `Wither` --references--> `SoulRift`  [INFERRED]
  src/bosses/wither/mod.rs → src/bosses/wither/soul_rift.rs
- `Wither` --references--> `Scaling`  [INFERRED]
  src/bosses/wither/mod.rs → src/common/health.rs
- `Skeleton` --references--> `Scaling`  [INFERRED]
  src/bosses/skeleton/mod.rs → src/common/health.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/bogged/kit.rs -> src/bosses/bogged/moves.rs -> src/bosses/bogged/kit.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (175 total, 21 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.09
Nodes (28): Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of() (+20 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.06
Nodes (33): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+25 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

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
Cohesion: 0.07
Nodes (26): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+18 more)

### Community 14 - "phases.rs"
Cohesion: 0.08
Nodes (38): an_old_config_file_takes_the_current_name_and_lines(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, clear_size() (+30 more)

### Community 15 - "slime/mod.rs"
Cohesion: 0.04
Nodes (50): FIREBOMB, ADVANCEMENT, BROOD_CUE, FIGHT_SCALE, GLOBS, GLOBS_CUE, is_marked(), KIND (+42 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.17
Nodes (6): set_immune(), State, Attacking, Dead, Idle, Zombie

### Community 18 - "rebirth.rs"
Cohesion: 0.07
Nodes (25): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+17 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "husk/mod.rs"
Cohesion: 0.05
Nodes (34): ADVANCEMENT, ARMOR, BOW, GEAR, KIND, NAME, OFFERING, OFFERING_COUNT (+26 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (22): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+14 more)

### Community 22 - "advancements.rs"
Cohesion: 0.05
Nodes (55): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+47 more)

### Community 23 - "Wither"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "neutral/rite.rs"
Cohesion: 0.15
Nodes (24): altar_at(), consume_altar(), EMPTY_GRID, forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 25 - "Warden"
Cohesion: 0.15
Nodes (9): ARROW_SCALE, ArrowRain, CUE, GRID, SIGNAL_RISE, SIGNAL_SCALE, SIGNAL_TICKS, WARN_ORANGE (+1 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (6): is_helper(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "passive/boss.rs"
Cohesion: 0.11
Nodes (7): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings

### Community 29 - "P"
Cohesion: 0.05
Nodes (73): Ability, Aura, CageSpec, DeathFx, DebuffSpec, Display, display_id(), GearPiece (+65 more)

### Community 30 - "Ctx"
Cohesion: 0.03
Nodes (31): Crown, danger(), windup(), FlareStep, GaleCrescents, ground(), value(), square_points() (+23 more)

### Community 31 - "fx.rs"
Cohesion: 0.08
Nodes (24): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, ARROW, BONE_BLOCK, BOW_ENCHANTMENTS (+16 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (42): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+34 more)

### Community 33 - "stage.rs"
Cohesion: 0.09
Nodes (26): points(), Beam, clear(), Column, Debris, DEBRIS_COUNT, Delayed, Effect (+18 more)

### Community 34 - "speech.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Score"
Cohesion: 0.07
Nodes (29): BEAT_GAP, BEAT_TELL, BREAK, CONFIG, DASH, ground(), GROVE_CALL, GROVE_TICKS (+21 more)

### Community 36 - "discard_helper"
Cohesion: 0.12
Nodes (9): discard_helper(), BladesAttack, BladeState, Aim, Fall, Wait, SpokesAttack, BladesSpec (+1 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.09
Nodes (32): block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+24 more)

### Community 39 - "bogged/moves.rs"
Cohesion: 0.08
Nodes (26): arrow_pose(), Bloom, BLOOM_BURST, BLOOM_CALL, CONFIG, DRAW, DROP, DrowningShot (+18 more)

### Community 40 - "mob/specials.rs"
Cohesion: 0.07
Nodes (17): spawn_display(), ChainSpec, display_id(), is_block(), OrbitSpec, PillarSpec, PoolSpec, CageAttack (+9 more)

### Community 41 - "variant.rs"
Cohesion: 0.08
Nodes (21): Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), no_drop(), RISE (+13 more)

### Community 42 - "creeper/kit.rs"
Cohesion: 0.09
Nodes (14): ARRIVE, CHARGE, CreeperKit, DEATH, FLASH, FuseIsLit, GREEN, KIT (+6 more)

### Community 43 - "stray/mod.rs"
Cohesion: 0.02
Nodes (84): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+76 more)

### Community 44 - "BossAdvancement"
Cohesion: 0.07
Nodes (31): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+23 more)

### Community 45 - "hurt"
Cohesion: 0.19
Nodes (14): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), ring() (+6 more)

### Community 46 - "Kind"
Cohesion: 0.10
Nodes (37): every_ritual_is_the_same_ring_and_matches_its_advancement(), Kind, Physical, Soul, Ability, Aura, CageSpec, DeathFx (+29 more)

### Community 47 - "bogged/kit.rs"
Cohesion: 0.06
Nodes (18): ARRIVE, BILE, BoggedKit, DEATH, FenGivesBack, KIT, MOSS, MUSHROOMS (+10 more)

### Community 48 - "summoned/specials.rs"
Cohesion: 0.11
Nodes (20): Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch, launch_source() (+12 more)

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
Nodes (33): Attack, BurrowAttack, CageAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, cue_of() (+25 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.15
Nodes (4): glow(), MobBoss, Settings, Transition

### Community 54 - "Prop"
Cohesion: 0.08
Nodes (17): spend_command(), a_pose_writes_valid_snbt(), block_nbt(), block_states_split_into_name_and_properties(), Body, Block, Item, compound() (+9 more)

### Community 55 - "MobBoss"
Cohesion: 0.07
Nodes (20): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+12 more)

### Community 56 - "mob/rite.rs"
Cohesion: 0.12
Nodes (23): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+15 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "neutral/boss.rs"
Cohesion: 0.14
Nodes (12): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), AGGRO_EVERY, is_player(), REFRESH_EVERY (+4 more)

### Community 59 - "PhaseSpec"
Cohesion: 0.03
Nodes (76): ADVANCEMENT, KIND, NAME, OFFERING, OFFERING_COUNT, PHASE, PROFILE, RITE (+68 more)

### Community 60 - "wither_skeleton/mod.rs"
Cohesion: 0.07
Nodes (26): MARK, IRE, HEX, ADVANCEMENT, BLACKSTONE, CINDER_CUE, CLEAVE_CUE, FIGHT_SCALE (+18 more)

### Community 61 - "neutrals.rs"
Cohesion: 0.11
Nodes (16): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick(), Burst (+8 more)

### Community 62 - "shape.rs"
Cohesion: 0.13
Nodes (31): a_crack_keeps_its_ends(), add(), ahead(), arc(), crack(), easing_runs_zero_to_one(), flat_dir(), flat_distance() (+23 more)

### Community 63 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 64 - "summoned/moves.rs"
Cohesion: 0.04
Nodes (49): VOLLEY, FRENZY, GNAW, QUAKE, CLEAVE, CLEAVE, ADVANCEMENT, BELLOW_CUE (+41 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "health.rs"
Cohesion: 0.12
Nodes (21): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, config(), default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void() (+13 more)

### Community 67 - "lift"
Cohesion: 0.11
Nodes (24): rise(), lift(), Progress, Done, Running, dust_points(), line(), ring() (+16 more)

### Community 68 - "BossAdvancement"
Cohesion: 0.19
Nodes (15): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power(), POWER (+7 more)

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
Nodes (121): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CALL, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL (+113 more)

### Community 74 - "piglin/mod.rs"
Cohesion: 0.02
Nodes (102): ABILITIES, ADVANCEMENT, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME, PHASES (+94 more)

### Community 76 - "endermite/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (28): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+20 more)

### Community 78 - "evoker/mod.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CHAIN, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_VEXES (+10 more)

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
Cohesion: 0.04
Nodes (44): ABILITIES, ADVANCEMENT, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME, NOVA_CUE (+36 more)

### Community 83 - "Look"
Cohesion: 0.11
Nodes (10): blast(), flash(), draw(), key(), KEYS, Look, particles!, puff() (+2 more)

### Community 84 - "skyhammer.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 87 - "ghast/mod.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_CAGE, CUE_ORBIT, CUE_TEARS, CUE_WALL, KIND (+8 more)

### Community 88 - "Pattern"
Cohesion: 0.18
Nodes (18): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+10 more)

### Community 89 - "sound"
Cohesion: 0.07
Nodes (26): shard(), exhausted(), SoulBlade, land(), spend_souls(), summon_meteor(), orbit(), SoulRift (+18 more)

### Community 90 - "passive/fx.rs"
Cohesion: 0.23
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 91 - "rods.rs"
Cohesion: 0.11
Nodes (17): ARM, ARM_HALF, BURST, CinderRods, CONFIG, Flight, FLIGHT, Aim (+9 more)

### Community 92 - "discard"
Cohesion: 0.08
Nodes (3): Brute, Settings, discard()

### Community 93 - "EnderDragon"
Cohesion: 0.13
Nodes (11): Anchor, EnderDragon, Settings, State, Attacking, Dead, Idle, Recovering (+3 more)

### Community 94 - "shows.rs"
Cohesion: 0.07
Nodes (56): aim(), Cleave, Dart, Dash, glow(), ground(), Hex, Howl (+48 more)

### Community 95 - "sound.rs"
Cohesion: 0.09
Nodes (25): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+17 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "breeze/kit.rs"
Cohesion: 0.10
Nodes (15): ARRIVE, BreezeKit, DEATH, GaleGathers, Gyre, gyre_point(), KIT, PALETTE (+7 more)

### Community 98 - "fly"
Cohesion: 0.18
Nodes (7): fly(), height(), hit(), Settings, SoulMeteorBarrage, Spot, strike_in_air()

### Community 99 - "strike.rs"
Cohesion: 0.38
Nodes (9): a_lane_holds_exactly_its_strip(), band(), Blow, disc(), land(), lane(), near(), on_lane() (+1 more)

### Community 100 - "wing_gale.rs"
Cohesion: 0.10
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - ".tick"
Cohesion: 0.14
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 102 - "zombie_villager/mod.rs"
Cohesion: 0.02
Nodes (89): CHARGE, RITE, TRIBUTE, BARRAGE, RITE, ADVANCEMENT, BELLOW_CUE, CHARGE (+81 more)

### Community 103 - "tag"
Cohesion: 0.18
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 107 - "blaze/kit.rs"
Cohesion: 0.04
Nodes (44): AIM, ARRIVE, BlazeKit, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, EMBER (+36 more)

### Community 108 - "iron_golem/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, CAGE_CUE, CHARGE_CUE, KIND, MARKER, NAME, PHASES (+5 more)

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

### Community 113 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 114 - "points"
Cohesion: 0.29
Nodes (4): dir_at(), in_lane(), points(), SweepAttack

### Community 116 - "smoke.rs"
Cohesion: 0.15
Nodes (8): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 117 - "guard.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 120 - "art.rs"
Cohesion: 0.15
Nodes (11): GROUND_DOWN, GROUND_UP, line(), move_shard(), segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE (+3 more)

### Community 122 - "enderman/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER, NAME (+5 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.07
Nodes (25): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+17 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "remove"
Cohesion: 0.39
Nodes (8): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), forget(), guard(), insert(), no_loot(), on_death(), remove(), take_died()

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "ServerHost"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_deaths(), tick_rites(), weapon() (+1 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "config_text"
Cohesion: 0.25
Nodes (22): config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text() (+14 more)

### Community 131 - "yielding.rs"
Cohesion: 0.14
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - ".tick"
Cohesion: 0.26
Nodes (5): clear_dash_path(), LineAttack, LineSpec, normalize(), segment_distance()

### Community 134 - ".tick"
Cohesion: 0.21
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

### Community 140 - "Score"
Cohesion: 0.05
Nodes (46): BURST_CALL, BURST_HIT, CONFIG, CRESCENT_CALL, CRESCENT_GO, CRESCENT_TICKS, Cyclone, CYCLONE_CALL (+38 more)

### Community 142 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 143 - "guarding_against"
Cohesion: 0.06
Nodes (22): annulus(), SoulRend, Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge (+14 more)

### Community 144 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 145 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 146 - "kills.rs"
Cohesion: 0.21
Nodes (9): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take(), same_seed_same_sequence() (+1 more)

### Community 147 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

### Community 149 - "PodSpec"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 154 - "stomp.rs"
Cohesion: 0.36
Nodes (3): CUE, KIND, Stomp

### Community 156 - "configs"
Cohesion: 0.20
Nodes (4): configs(), configs(), configs(), load_config()

### Community 157 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 158 - "PillarAttack"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

### Community 159 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 161 - "passives.rs"
Cohesion: 0.19
Nodes (9): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick() (+1 more)

### Community 162 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 163 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 164 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 165 - "Phase"
Cohesion: 0.33
Nodes (6): Phase, Aim, Done, Rain, Recover, Signal

### Community 167 - "armored"
Cohesion: 0.60
Nodes (3): armored(), bow(), worn_down()

### Community 168 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 169 - "tick_spawning"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 170 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 172 - "MarkAttack"
Cohesion: 0.22
Nodes (7): MarkAttack, MarkState, Aim, Done, Fall, Wait, Shot

### Community 173 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 177 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

## Knowledge Gaps
- **180 isolated node(s):** `Number`, `Hidden`, `Out`, `Block`, `Item` (+175 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1586 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `slime/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `husk/mod.rs`, `soul_rend.rs`, `Warden`, `souls.rs`, `lib.rs`, `passive/boss.rs`, `fx.rs`, `zombie/mod.rs`, `Score`, `discard_helper`, `common/fx.rs`, `bogged/moves.rs`, `mob/specials.rs`, `variant.rs`, `creeper/kit.rs`, `stray/mod.rs`, `BossAdvancement`, `hurt`, `bogged/kit.rs`, `summoned/specials.rs`, `Step`, `ServerHost`, `Attack`, `neutral/boss.rs`, `MobBoss`, `neutral/boss.rs`, `wither_skeleton/mod.rs`, `neutrals.rs`, `armor.rs`, `summoned/moves.rs`, `health.rs`, `lift`, `transition.rs`, `pillager/mod.rs`, `tier`, `Cue`, `warden/mod.rs`, `Heartwood`, `vex/mod.rs`, `skyhammer.rs`, `Warden`, `sound`, `rods.rs`, `discard`, `EnderDragon`, `shows.rs`, `void_cascade.rs`, `breeze/kit.rs`, `fly`, `strike.rs`, `wing_gale.rs`, `.tick`, `zombie_villager/mod.rs`, `tag`, `Wither`, `Skeleton`, `blaze/kit.rs`, `ender_dragon/effects.rs`, `sonic_wave.rs`, `points`, `Rot`, `smoke.rs`, `art.rs`, `burrow.rs`, `soul_rift.rs`, `ender_storm.rs`, `crystal_lance.rs`, `ServerHost`, `skyfall.rs`, `yielding.rs`, `.tick`, `Move`, `.tick`, `Score`, `Mire`, `guarding_against`, `PodSpec`, `stomp.rs`, `armored`, `MarkAttack`?**
  _High betweenness centrality (0.257) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Number`, `Hidden`, `Out` to the rest of the system?**
  _180 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09309309309309309 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Ctx` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `slime/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `husk/mod.rs`, `soul_rend.rs`, `Warden`, `passive/boss.rs`, `fx.rs`, `zombie/mod.rs`, `stage.rs`, `Score`, `discard_helper`, `bogged/moves.rs`, `mob/specials.rs`, `variant.rs`, `creeper/kit.rs`, `stray/mod.rs`, `hurt`, `bogged/kit.rs`, `summoned/specials.rs`, `Step`, `ServerHost`, `Attack`, `neutral/boss.rs`, `Prop`, `MobBoss`, `mob/rite.rs`, `neutral/boss.rs`, `wither_skeleton/mod.rs`, `shape.rs`, `summoned/moves.rs`, `lift`, `transition.rs`, `pillager/mod.rs`, `tier`, `Cue`, `warden/mod.rs`, `Heartwood`, `vex/mod.rs`, `skyhammer.rs`, `Warden`, `sound`, `rods.rs`, `discard`, `EnderDragon`, `shows.rs`, `void_cascade.rs`, `breeze/kit.rs`, `fly`, `strike.rs`, `wing_gale.rs`, `.tick`, `zombie_villager/mod.rs`, `Wither`, `Skeleton`, `blaze/kit.rs`, `ender_dragon/effects.rs`, `sonic_wave.rs`, `points`, `Rot`, `smoke.rs`, `burrow.rs`, `soul_rift.rs`, `ender_storm.rs`, `crystal_lance.rs`, `skyfall.rs`, `yielding.rs`, `.tick`, `.tick`, `Score`, `Mire`, `guarding_against`, `kills.rs`, `PodSpec`, `stomp.rs`, `promote.rs`, `MarkAttack`?**
  _High betweenness centrality (0.108) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `sound()` (e.g. with `.tick()` and `.detonate()`) actually correct?**
  _`sound()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0677361853832442 - nodes in this community are weakly interconnected._