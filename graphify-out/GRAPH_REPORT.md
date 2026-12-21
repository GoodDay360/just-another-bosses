# Graph Report - jab-s2  (2026-12-21)

## Corpus Check
- 257 files · ~354,707 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 6648 nodes · 19741 edges · 241 communities (214 shown, 27 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 532 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `8c82aa94`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Kind
- soul_meteor_barrage.rs
- mob/attacks.rs
- compendium.rs
- bogged/moves.rs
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
- Quiver
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- Ctx
- soul_rend.rs
- advancements.rs
- Major bosses
- neutral/rite.rs
- hoglin/hit.rs
- souls.rs
- lib.rs
- budget.rs
- P
- up
- skeleton/mod.rs
- zombie/mod.rs
- discard_helper
- warden/rebirth.rs
- shape.rs
- health.rs
- common/fx.rs
- reset_config.sh
- silverfish/mod.rs
- passive/fx.rs
- variant.rs
- slime/mod.rs
- blaze/kit.rs
- variant.rs
- guarding_against
- mob/profile.rs
- Gyre
- summoned/specials.rs
- Look
- summoned/moves.rs
- turning_eye.rs
- passive/attacks.rs
- neutral/boss.rs
- oath_line.rs
- mob/boss.rs
- mob/rite.rs
- passive/rite.rs
- sizes.rs
- BossAdvancement
- VerdictCleave
- hurt
- ServerHost
- Score
- Herd
- The Corrupted
- passive/boss.rs
- Progress
- fly
- transition.rs
- pillager/mod.rs
- Gore
- Session A — Hostile Mob Bosses: progress
- zombified_piglin/mod.rs
- Cue
- Altar
- Rotting
- warden/mod.rs
- SandTomb
- RiteSpec
- Heartwood
- burst
- Shape
- starless.rs
- skyhammer.rs
- Mob bosses
- .tick
- CourtCharge
- Pattern
- strikes.rs
- .enrage
- smoke.rs
- Boss
- EnderDragon
- armor.rs
- prop.rs
- void_cascade.rs
- rods.rs
- shows.rs
- within
- wing_gale.rs
- look.rs
- vex/mod.rs
- SoulWhirl
- current
- AGENT_COMMS — shared coordination log
- .tick
- court.rs
- Attack
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- art.rs
- Bosses: every ability
- ground
- thirst.rs
- gate.rs
- ravager/hit.rs
- mobs.rs
- speech.rs
- .tick
- .tick
- wrath.rs
- PhaseSpec
- soul_rift.rs
- Mini-bosses
- config.rs
- husk/hit.rs
- crystal_lance.rs
- ServerHost
- skyfall.rs
- parched/mod.rs
- zombie/hit.rs
- Session B progress — hostile-mob bosses
- DryCleave
- passive/effects.rs
- Design
- piglin/hit.rs
- Session C progress — mob bosses
- forget
- Fury
- Voices
- zoglin/hit.rs
- yielding.rs
- common/boss.rs
- piglin_brute/hit.rs
- Step
- hashmap
- knock.rs
- shot.rs
- Blow
- .load
- StuckVolley
- Wheel
- slam.rs
- tag
- HollowScepter
- .tick
- Warden
- EmeraldToss
- Boss redesign — S2 (melee / brute / undead)
- Warden
- skeleton/hit.rs
- zombified_piglin/hit.rs
- ender_storm.rs
- magma_cube/mod.rs
- State
- coin_toll.rs
- spider/mod.rs
- Vindicator
- Boss redesign plan
- .tick
- StampedeRun
- Shroud
- .tick
- FearlessCharge
- GoldenRush
- ZoglinTusks
- Audience
- Boss redesign — live progress (resume state)
- mark.rs
- DuneWalk
- GildedCage
- toll.rs
- compound
- enderman/mod.rs
- FrenzyLeap
- FuseIsLit
- TusksShove
- GoldenLanes
- Executioner
- Trample
- .tick
- ReapingArc
- GraveMiasma
- guardian/mod.rs
- AxeCyclone
- CrownGuard
- RiteShow
- ironhide.rs
- iron_golem/mod.rs
- vanish.rs
- trade.rs
- ShieldWall
- chain.rs
- Step
- Step
- ravager/gore.rs
- sonic_wave.rs
- Step
- wolf/mod.rs
- sound.rs
- .tick
- PlateBreak
- Roar
- WrathUnbound
- WitheringGrip
- FistSlam
- RavagerLeap
- distance
- strike_one
- damage.rs
- FenRain
- BladesAttack
- .living_damage_post
- .tick
- PodSpec
- burrow.rs
- watcher.rs
- .start
- VolleyAttack
- NovaAttack
- Style
- Step
- IronKit
- FissureSpec
- SlamStep

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 1248 edges
2. `Rng` - 611 edges
3. `Attack` - 343 edges
4. `Score` - 330 edges
5. `Progress` - 276 edges
6. `lift()` - 189 edges
7. `Cue` - 187 edges
8. `Kind` - 184 edges
9. `sound()` - 177 edges
10. `Look` - 169 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/creaking/mod.rs → src/common/advancements.rs
- `CUE` --references--> `Score`  [EXTRACTED]
  src/bosses/iron_golem/fist.rs → src/common/cine/sound.rs
- `SLAM` --references--> `Score`  [EXTRACTED]
  src/bosses/iron_golem/fist.rs → src/common/cine/sound.rs
- `bulk()` --references--> `Ctx`  [EXTRACTED]
  src/bosses/iron_golem/hit.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/ravager/brain.rs -> src/bosses/ravager/leap.rs -> src/bosses/ravager/brain.rs`
- 2-file cycle: `src/bosses/ravager/brain.rs -> src/bosses/ravager/stomp.rs -> src/bosses/ravager/brain.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/vindicator/brain.rs -> src/bosses/vindicator/mark.rs -> src/bosses/vindicator/brain.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (241 total, 27 thin omitted)

### Community 0 - "Kind"
Cohesion: 0.03
Nodes (121): CONFIG, CUE, SETTLE, THRUST, CONFIG, CRASH, CUE, LAUNCH (+113 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.04
Nodes (50): points(), burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source() (+42 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (73): a_defeated_boss_shines_and_its_tooltip_shows_its_bonus(), arrow_fill(), BACK_ICON, BACK_SLOT, blank(), block_name(), board_blank(), Book (+65 more)

### Community 4 - "bogged/moves.rs"
Cohesion: 0.03
Nodes (83): ARRIVE, BILE, DEATH, FEN_BLAST, MOSS, MUSHROOMS, PALETTE, RITE_FINALE (+75 more)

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
Nodes (39): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+31 more)

### Community 14 - "phases.rs"
Cohesion: 0.08
Nodes (36): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, color(), DIED, display_name() (+28 more)

### Community 15 - "Quiver"
Cohesion: 0.17
Nodes (11): lock(), new_pending(), Pending, Phase, Waiting, Wind, Quiver, remove_helpers() (+3 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.06
Nodes (32): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+24 more)

### Community 17 - "Zombie"
Cohesion: 0.18
Nodes (4): clear(), set_immune(), start_death(), Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "Ctx"
Cohesion: 0.02
Nodes (27): danger(), windup(), FlareStep, arrow_pose(), ground(), value(), draw_tornado(), GaleCrescents (+19 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (24): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+16 more)

### Community 22 - "advancements.rs"
Cohesion: 0.07
Nodes (39): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+31 more)

### Community 23 - "Major bosses"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "neutral/rite.rs"
Cohesion: 0.06
Nodes (44): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick(), Burst (+36 more)

### Community 25 - "hoglin/hit.rs"
Cohesion: 0.21
Nodes (17): AIM, arc_hit(), arc_points(), around(), body_height(), bulk(), danger(), GLOW (+9 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (9): forget_rites(), forget(), is_helper(), no_loot(), BossKey, is_player(), Mod, SWEEP_EVERY (+1 more)

### Community 28 - "budget.rs"
Cohesion: 0.17
Nodes (19): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+11 more)

### Community 29 - "P"
Cohesion: 0.06
Nodes (48): ConstructAttack, Ability, Aura, CageSpec, ConstructSpec, DeathFx, DebuffSpec, Display (+40 more)

### Community 30 - "up"
Cohesion: 0.22
Nodes (29): lane_points(), lane_points(), lane_points(), lane_points(), lane_points(), arc_points(), lane_points(), lane_points() (+21 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (33): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+25 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.04
Nodes (50): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY (+42 more)

### Community 33 - "discard_helper"
Cohesion: 0.07
Nodes (8): ground(), SoulTether, discard_helper(), tick(), drop_prop(), move_prop(), orbit_at(), tick()

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "shape.rs"
Cohesion: 0.04
Nodes (64): CONFIG, CUE, FOLLOW, GRAB, SLASH, CONFIG, CUE, IRON_BLAST (+56 more)

### Community 36 - "health.rs"
Cohesion: 0.13
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+10 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.15
Nodes (17): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), helpers(), HELPERS, is_fx() (+9 more)

### Community 39 - "silverfish/mod.rs"
Cohesion: 0.05
Nodes (43): config_text(), BARRAGE, config_text(), ADVANCEMENT, ALTAR, config_text(), CRAWL, CRAWL_CUE (+35 more)

### Community 40 - "passive/fx.rs"
Cohesion: 0.23
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 41 - "variant.rs"
Cohesion: 0.12
Nodes (12): apply_name(), apply_size(), Brain, Settings, State, Attacking, Dead, Idle (+4 more)

### Community 42 - "slime/mod.rs"
Cohesion: 0.07
Nodes (24): ADVANCEMENT, ALTAR, BROOD_CUE, FIGHT_SCALE, GLOBS, GLOBS_CUE, is_marked(), KIND (+16 more)

### Community 43 - "blaze/kit.rs"
Cohesion: 0.04
Nodes (43): AIM, ARRIVE, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, EMBER, FIRE_BLAST (+35 more)

### Community 44 - "variant.rs"
Cohesion: 0.03
Nodes (69): ADVANCEMENT, ALTAR, FIGHT_SCALE, GOLDEN_AXE, is_marked(), KIND, MARKER_TAG, NAME (+61 more)

### Community 45 - "guarding_against"
Cohesion: 0.27
Nodes (13): AIM, around(), bulk(), danger(), disc_hit(), disc_points(), guarded(), Hit (+5 more)

### Community 46 - "mob/profile.rs"
Cohesion: 0.06
Nodes (61): Values, Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display (+53 more)

### Community 47 - "Gyre"
Cohesion: 0.14
Nodes (5): BreezeKit, GaleGathers, Gyre, gyre_point(), KIT

### Community 48 - "summoned/specials.rs"
Cohesion: 0.05
Nodes (42): NOVA, ADVANCEMENT, ALTAR, ARROW, BOW, FIGHT_SCALE, GLACIAL, GLACIAL_CUE (+34 more)

### Community 49 - "Look"
Cohesion: 0.05
Nodes (34): AIM, LOCKED, VINES, CALL, CONFIG, CUE, SHATTER, ECHO_AIM (+26 more)

### Community 50 - "summoned/moves.rs"
Cohesion: 0.06
Nodes (24): QUAKE, add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, Leap (+16 more)

### Community 51 - "turning_eye.rs"
Cohesion: 0.15
Nodes (11): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+3 more)

### Community 52 - "passive/attacks.rs"
Cohesion: 0.06
Nodes (34): BurrowAttack, CageAttack, ClockAttack, ClockZone, ConeAttack, DebuffAttack, in_fan(), LeapAttack (+26 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.11
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 54 - "oath_line.rs"
Cohesion: 0.06
Nodes (28): ARRIVE, DEATH, TURN, BLIGHT, SOUL_FLAME, CONFIG, CUE, line_from() (+20 more)

### Community 55 - "mob/boss.rs"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 56 - "mob/rite.rs"
Cohesion: 0.14
Nodes (21): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+13 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.12
Nodes (23): tick_keystones(), is_keystone(), is_keystone(), is_keystone(), check_offerings(), forget(), is_keystone(), Offering (+15 more)

### Community 58 - "sizes.rs"
Cohesion: 0.36
Nodes (6): config_text(), NAME, Row, row(), ROWS, the_default_text_parses_cleanly()

### Community 59 - "BossAdvancement"
Cohesion: 0.10
Nodes (30): ADVANCEMENT, ALTAR, ARMOR, BOW, GEAR, KIND, NAME, PHASE (+22 more)

### Community 60 - "VerdictCleave"
Cohesion: 0.13
Nodes (11): cross_off(), CutKind, Arc, Overhead, Verdict, Settings, Step, Leave (+3 more)

### Community 61 - "hurt"
Cohesion: 0.20
Nodes (13): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), points() (+5 more)

### Community 62 - "ServerHost"
Cohesion: 0.08
Nodes (25): points(), ease_out(), in_disc(), quat(), quat_then(), quaternions_compose(), Beam, clear() (+17 more)

### Community 63 - "Score"
Cohesion: 0.02
Nodes (120): ARRIVE, DEATH, PALETTE, PER_RING, RITE_FINALE, RITE_OPEN, RITE_TICKS, SKY (+112 more)

### Community 64 - "Herd"
Cohesion: 0.20
Nodes (3): Herd, HoglinKit, KIT

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "passive/boss.rs"
Cohesion: 0.09
Nodes (13): forget(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 67 - "Progress"
Cohesion: 0.13
Nodes (25): rise(), SoulBlade, spend_souls(), lift(), Progress, Done, Running, dust_points() (+17 more)

### Community 68 - "fly"
Cohesion: 0.17
Nodes (10): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, Spot, strike_in_air() (+2 more)

### Community 69 - "transition.rs"
Cohesion: 0.11
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 70 - "pillager/mod.rs"
Cohesion: 0.04
Nodes (44): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+36 more)

### Community 71 - "Gore"
Cohesion: 0.18
Nodes (5): Gore, Settings, Step, Settle, Wind

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "zombified_piglin/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_HAUNT, CUE_LEAP, CUE_REAP, CUE_ROAR, CUE_ROT (+7 more)

### Community 74 - "Cue"
Cohesion: 0.01
Nodes (161): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+153 more)

### Community 75 - "Altar"
Cohesion: 0.13
Nodes (17): Altar, block_id(), cells_turns_and_board(), check(), KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE (+9 more)

### Community 76 - "Rotting"
Cohesion: 0.09
Nodes (7): lock(), new_pending(), Pending, Unyoked, Rotting, stage_sound(), TradeSettings

### Community 77 - "warden/mod.rs"
Cohesion: 0.05
Nodes (41): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, config_text(), EMERGE_AT, FADE_AT (+33 more)

### Community 78 - "SandTomb"
Cohesion: 0.22
Nodes (3): drain(), SandTomb, Settings

### Community 79 - "RiteSpec"
Cohesion: 0.06
Nodes (47): RITE, RITE, RITE, RITE, RITE, forget_rites(), on_item(), on_keystone() (+39 more)

### Community 80 - "Heartwood"
Cohesion: 0.12
Nodes (6): CreakingKit, Eyes, EyesInThePale, Heartwood, KIT, Knot

### Community 81 - "burst"
Cohesion: 0.06
Nodes (23): shard(), Warden, exhausted(), orbit(), SoulRift, star_nbt(), show(), block_display() (+15 more)

### Community 82 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "starless.rs"
Cohesion: 0.13
Nodes (13): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+5 more)

### Community 84 - "skyhammer.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - ".tick"
Cohesion: 0.17
Nodes (11): frozen_mist(), ground(), PaleGrove, phase_of(), RootSnare, Square, square_points(), StillnessAdvance (+3 more)

### Community 87 - "CourtCharge"
Cohesion: 0.20
Nodes (6): CourtCharge, Settings, Step, Lunge, Settle, WindUp

### Community 88 - "Pattern"
Cohesion: 0.13
Nodes (27): kind(), kind_name(), num(), Pattern, Blades, Burrow, Cage, Clock (+19 more)

### Community 89 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 90 - ".enrage"
Cohesion: 0.13
Nodes (5): BlazeKit, Crown, KIT, shape_axis(), WellOfCinders

### Community 91 - "smoke.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 92 - "Boss"
Cohesion: 0.05
Nodes (44): ADVANCEMENTS, configs(), create(), END_ONLY, every_altar_is_valid_its_own_and_reachable_before_the_end(), every_default_config_parses_cleanly(), configs(), config_text() (+36 more)

### Community 93 - "EnderDragon"
Cohesion: 0.06
Nodes (37): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+29 more)

### Community 94 - "armor.rs"
Cohesion: 0.21
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 95 - "prop.rs"
Cohesion: 0.15
Nodes (7): a_pose_writes_valid_snbt(), block_states_split_into_name_and_properties(), floats(), NO_TURN, remove_all(), split_state(), FX_TAG

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "rods.rs"
Cohesion: 0.11
Nodes (17): ARM, ARM_HALF, BURST, CinderRods, CONFIG, Flight, FLIGHT, Aim (+9 more)

### Community 98 - "shows.rs"
Cohesion: 0.05
Nodes (57): aim(), Cleave, Dart, Dash, discard_on(), glow(), ground(), Hex (+49 more)

### Community 99 - "within"
Cohesion: 0.19
Nodes (20): AIM, arc_hit(), bulk(), danger(), disc_hit(), GLOW, guarded(), hit_sparks() (+12 more)

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "look.rs"
Cohesion: 0.18
Nodes (9): burn_him(), Settings, tick(), draw(), key(), KEYS, particles!, puff() (+1 more)

### Community 102 - "vex/mod.rs"
Cohesion: 0.09
Nodes (18): ADVANCEMENT, ALTAR, BLADES_CUE, BROOD_CUE, FIGHT_SCALE, Flicker, FLICKER_CUE, FlickerSettings (+10 more)

### Community 104 - "current"
Cohesion: 0.11
Nodes (18): Settings, Settings, Settings, Settings, Settings, Settings, bosses_keep_their_own_values(), current() (+10 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - ".tick"
Cohesion: 0.18
Nodes (3): Hoard, KIT, PiglinKit

### Community 107 - "court.rs"
Cohesion: 0.19
Nodes (16): active(), advance(), call(), Court, Courtier, COURTS, Echo, EchoKind (+8 more)

### Community 108 - "Attack"
Cohesion: 0.08
Nodes (19): CONFIG, CUE, FLING, Settings, SETTLE, Step, Settle, Wind (+11 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "art.rs"
Cohesion: 0.05
Nodes (50): annulus(), disc(), display(), ground(), GROUND_DOWN, GROUND_UP, impact(), line() (+42 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "ground"
Cohesion: 0.16
Nodes (8): FuseLine, ground(), LastFuse, Mine, Minefield, ShrapnelBloom, Stretch, value()

### Community 114 - "thirst.rs"
Cohesion: 0.10
Nodes (20): bar_text(), begin(), clear(), CONFIG, Fight, FIGHTS, in_shade(), Settings (+12 more)

### Community 115 - "gate.rs"
Cohesion: 0.16
Nodes (16): sample(), DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy() (+8 more)

### Community 116 - "ravager/hit.rs"
Cohesion: 0.10
Nodes (22): AIM, around(), bulk(), cross_tiles(), danger(), disc_hit(), disc_points(), guarded() (+14 more)

### Community 117 - "mobs.rs"
Cohesion: 0.11
Nodes (19): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+11 more)

### Community 118 - "speech.rs"
Cohesion: 0.27
Nodes (14): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+6 more)

### Community 119 - ".tick"
Cohesion: 0.19
Nodes (9): AxeThrow, Phase, Fly, Return, Wind, Seg, seg_point(), Settings (+1 more)

### Community 120 - ".tick"
Cohesion: 0.18
Nodes (10): plan(), Seg, seg_point(), Settings, Step, Leave, Run, Stumble (+2 more)

### Community 121 - "wrath.rs"
Cohesion: 0.26
Nodes (11): begin(), clear(), CONFIG, is_full(), Meter, METERS, rage(), reset() (+3 more)

### Community 122 - "PhaseSpec"
Cohesion: 0.03
Nodes (81): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+73 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.08
Nodes (23): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+15 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "config.rs"
Cohesion: 0.18
Nodes (16): an_older_file_reports_the_settings_it_lacks(), counts_and_ranges_clamp(), CURRENT, file_names_round_trip(), file_of(), missing(), missing_and_bad_values_take_defaults(), name_of() (+8 more)

### Community 126 - "husk/hit.rs"
Cohesion: 0.24
Nodes (15): AIM, arc_hit(), arc_points(), bulk(), danger(), disc_hit(), GLOW, guarded() (+7 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.14
Nodes (12): AFTER, Beam, CONFIG, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT, LANCE_ITEM (+4 more)

### Community 128 - "ServerHost"
Cohesion: 0.22
Nodes (11): armored(), consume_altar(), face(), flesh_start(), flesh_target(), start_spawning(), tick_deaths(), tick_rites() (+3 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "parched/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP (+7 more)

### Community 131 - "zombie/hit.rs"
Cohesion: 0.24
Nodes (15): AIM, around(), bulk(), danger(), disc_hit(), disc_points(), echo_danger(), GLOW (+7 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "DryCleave"
Cohesion: 0.16
Nodes (8): CutKind, Arc, Overhead, DryCleave, Settings, Step, Leave, Wind

### Community 134 - "passive/effects.rs"
Cohesion: 0.20
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "piglin/hit.rs"
Cohesion: 0.24
Nodes (15): AIM, around(), bulk(), danger(), disc_hit(), disc_points(), GLOW, guarded() (+7 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.14
Nodes (13): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), One name per boss (0.2.4, branch `session-c-one-name`), Only remaining item (+5 more)

### Community 138 - "forget"
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "Fury"
Cohesion: 0.20
Nodes (3): Fury, KIT, WrathKit

### Community 140 - "Voices"
Cohesion: 0.12
Nodes (10): Bloom, SporeBloom, Cyclone, CycloneLanes, Downburst, EyeOfTheStorm, Mark, tick_marks() (+2 more)

### Community 141 - "zoglin/hit.rs"
Cohesion: 0.23
Nodes (15): AIM, arc_hit(), arc_points(), around(), body_height(), bulk(), danger(), disc_points() (+7 more)

### Community 142 - "yielding.rs"
Cohesion: 0.15
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 143 - "common/boss.rs"
Cohesion: 0.15
Nodes (9): a_guard_holds_toward_the_blow_or_up(), block(), BREAK_INSET, break_path(), faces(), guarding(), keeps_items(), NEAR_WEIGHT_BLOCKS (+1 more)

### Community 144 - "piglin_brute/hit.rs"
Cohesion: 0.14
Nodes (22): AIM, around(), bulk(), danger(), disc_hit(), disc_points(), GLOW, guarded() (+14 more)

### Community 145 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 146 - "hashmap"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "knock.rs"
Cohesion: 0.16
Nodes (7): trace_len(), KnockbackShot, Settings, Step, Fly, Leave, Wind

### Community 148 - "shot.rs"
Cohesion: 0.16
Nodes (6): BoneShot, Settings, Step, Fly, Leave, Wind

### Community 149 - "Blow"
Cohesion: 0.29
Nodes (14): around(), bulk(), danger(), disc_hit(), disc_points(), GLOW, guarded(), Hit (+6 more)

### Community 150 - ".load"
Cohesion: 0.33
Nodes (3): Settings, Tuning, .BOSS_TEXT

### Community 151 - "StuckVolley"
Cohesion: 0.18
Nodes (7): layout(), Settings, Step, Fly, Leave, Wind, StuckVolley

### Community 152 - "Wheel"
Cohesion: 0.16
Nodes (7): Settings, spoke_dir(), Step, Leave, SecondWind, Wind, Wheel

### Community 153 - "slam.rs"
Cohesion: 0.17
Nodes (9): CONFIG, CUE, GateSlam, Settings, SETTLE, SLAM, Step, Settle (+1 more)

### Community 154 - "tag"
Cohesion: 0.21
Nodes (6): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER

### Community 155 - "HollowScepter"
Cohesion: 0.16
Nodes (7): HollowScepter, Settings, Step, Ring, SecondWind, Settle, Wind

### Community 156 - ".tick"
Cohesion: 0.19
Nodes (6): Lurch, Settings, Step, Lunge, Settle, Wind

### Community 158 - "EmeraldToss"
Cohesion: 0.18
Nodes (6): EmeraldToss, Settings, Step, Fly, Leave, Wind

### Community 159 - "Boss redesign — S2 (melee / brute / undead)"
Cohesion: 0.11
Nodes (17): Boss redesign — S2 (melee / brute / undead), Creaking — Pale Creaking (done) — final tranche, Hoglin — The Crimson Hoglin (done) — tranche 2, Husk — Dune Husk (done), Iron Golem — The Iron Warden (done) — final tranche, Master plan (first tranche: Vindicator, Husk, Zombie), Piglin Brute — The Gilded Warden (done) — tranche 3, Piglin — The Hoardkeeper (done) — tranche 3 (+9 more)

### Community 161 - "skeleton/hit.rs"
Cohesion: 0.24
Nodes (14): AIM, bulk(), danger(), disc_hit(), GLOW, guarded(), Hit, hit_sparks() (+6 more)

### Community 162 - "zombified_piglin/hit.rs"
Cohesion: 0.25
Nodes (14): AIM, arc_hit(), arc_points(), bulk(), danger(), disc_hit(), disc_points(), GLOW (+6 more)

### Community 163 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 164 - "magma_cube/mod.rs"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL (+5 more)

### Community 165 - "State"
Cohesion: 0.40
Nodes (5): State, Attacking, Dead, Idle, Recovering

### Community 166 - "coin_toll.rs"
Cohesion: 0.20
Nodes (8): BURST, CoinToll, CONFIG, CUE, Settings, Step, Leave, Wind

### Community 167 - "spider/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME (+5 more)

### Community 170 - ".tick"
Cohesion: 0.14
Nodes (4): BoggedKit, FenGivesBack, KIT, Shroud

### Community 171 - "StampedeRun"
Cohesion: 0.15
Nodes (9): Settings, StampedeRun, Step, Daze, Leave, Run, Skid, Wind (+1 more)

### Community 172 - "Shroud"
Cohesion: 0.21
Nodes (3): HuskKit, KIT, Shroud

### Community 173 - ".tick"
Cohesion: 0.19
Nodes (6): BlackFlame, Settings, Step, Erupt, Leave, Wind

### Community 174 - "FearlessCharge"
Cohesion: 0.16
Nodes (8): FearlessCharge, Settings, Step, Daze, Leave, Run, Skid, Wind

### Community 177 - "GoldenRush"
Cohesion: 0.20
Nodes (6): GoldenRush, Settings, Step, Lunge, Settle, Wind

### Community 180 - "ZoglinTusks"
Cohesion: 0.19
Nodes (5): Settings, Step, Leave, Wind, ZoglinTusks

### Community 181 - "Audience"
Cohesion: 0.18
Nodes (5): Audience, Settings, Step, Channel, Leave

### Community 183 - "Boss redesign — live progress (resume state)"
Cohesion: 0.17
Nodes (11): After all 42 are done (release checklist), Boss redesign — live progress (resume state), How the team worked, Known notes carried forward, Next tranches once current WIP lands, Progress table (42 bosses; Wither & Warden excluded), S1 — `D:\Code\jab-s1`, branch `redesign/s1` (notes: `docs/REDESIGN_S1.md`), S2 — `D:\Code\jab-s2`, branch `redesign/s2` (notes: `docs/REDESIGN_S2.md`) (+3 more)

### Community 184 - "mark.rs"
Cohesion: 0.20
Nodes (7): List, BRAND, brand_ring(), brand_style(), CONFIG, CUE, NamedMark

### Community 186 - "GildedCage"
Cohesion: 0.18
Nodes (5): GildedCage, Settings, Step, Hold, Wind

### Community 187 - "toll.rs"
Cohesion: 0.29
Nodes (7): clear(), CONFIG, drop_coins(), DROPS, lock(), Settings, take_drops()

### Community 188 - "compound"
Cohesion: 0.23
Nodes (11): block_nbt(), compound(), compound(), float(), floats(), helper_mob(), item_display_of(), marker() (+3 more)

### Community 189 - "enderman/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER (+5 more)

### Community 190 - "FrenzyLeap"
Cohesion: 0.16
Nodes (11): CONFIG, CUE, FrenzyLeap, LAND, Settings, SETTLE, SPRING, Step (+3 more)

### Community 191 - "FuseIsLit"
Cohesion: 0.16
Nodes (3): CreeperKit, FuseIsLit, KIT

### Community 192 - "TusksShove"
Cohesion: 0.19
Nodes (5): Settings, Step, Leave, Wind, TusksShove

### Community 193 - "GoldenLanes"
Cohesion: 0.18
Nodes (9): CONFIG, CUE, FLOOD, GoldenLanes, lane_from(), Settings, Step, Leave (+1 more)

### Community 194 - "Executioner"
Cohesion: 0.15
Nodes (8): Executioner, Settings, Step, CounterWind, Guard, RebukeWind, Recover, Stagger

### Community 195 - "Trample"
Cohesion: 0.19
Nodes (5): Settings, Step, Settle, Wind, Trample

### Community 196 - ".tick"
Cohesion: 0.18
Nodes (6): Settings, SovereignsFall, Step, Fall, Rise, Settle

### Community 197 - "ReapingArc"
Cohesion: 0.19
Nodes (5): ReapingArc, Settings, Step, Leave, Wind

### Community 198 - "GraveMiasma"
Cohesion: 0.17
Nodes (10): BLOOM, CONFIG, CUE, GraveMiasma, MIASMA, MIASMA_SOUL, Settings, Step (+2 more)

### Community 199 - "guardian/mod.rs"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL (+5 more)

### Community 200 - "AxeCyclone"
Cohesion: 0.19
Nodes (5): AxeCyclone, Settings, Step, Settle, Wind

### Community 201 - "CrownGuard"
Cohesion: 0.15
Nodes (7): ring_points(), CrownGuard, Settings, Step, Guard, Leave, Wind

### Community 203 - "ironhide.rs"
Cohesion: 0.23
Nodes (12): clear(), CONFIG, exposed(), lower_shield(), plates(), raise_shield(), set_plates(), Settings (+4 more)

### Community 204 - "iron_golem/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CAGE_CUE, CHARGE_CUE, FIST_CUE, KIND, MARKER (+5 more)

### Community 205 - "vanish.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 206 - "trade.rs"
Cohesion: 0.52
Nodes (4): lock(), new_pending(), Pending, Trade

### Community 207 - "ShieldWall"
Cohesion: 0.16
Nodes (6): Settings, ShieldWall, Step, Hold, Leave, Wind

### Community 208 - "chain.rs"
Cohesion: 0.18
Nodes (9): CONFIG, CUE, DebtChain, HOOK, Settings, Step, Fly, Leave (+1 more)

### Community 209 - "Step"
Cohesion: 0.50
Nodes (4): Step, FollowWind, Leave, Wind

### Community 210 - "Step"
Cohesion: 0.50
Nodes (4): Step, Settle, Wave, Wind

### Community 211 - "ravager/gore.rs"
Cohesion: 0.18
Nodes (9): CONFIG, CUE, Gore, Settings, SETTLE, Step, Settle, Wind (+1 more)

### Community 212 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 213 - "Step"
Cohesion: 0.67
Nodes (3): Step, Hidden, Out

### Community 214 - "wolf/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME (+5 more)

### Community 215 - "sound.rs"
Cohesion: 0.27
Nodes (5): a_score_lasts_to_its_last_roll(), length(), play(), Playing, S

### Community 216 - ".tick"
Cohesion: 0.26
Nodes (5): clear_dash_path(), LineAttack, LineSpec, normalize(), segment_distance()

### Community 217 - "PlateBreak"
Cohesion: 0.22
Nodes (5): PlateBreak, Settings, Step, Settle, Wind

### Community 218 - "Roar"
Cohesion: 0.16
Nodes (6): Roar, Settings, Step, Leave, Ring, Wind

### Community 219 - "WrathUnbound"
Cohesion: 0.18
Nodes (5): Settings, Step, Leave, Wind, WrathUnbound

### Community 221 - "FistSlam"
Cohesion: 0.19
Nodes (5): FistSlam, Settings, Step, Leave, Wind

### Community 222 - "RavagerLeap"
Cohesion: 0.19
Nodes (6): RavagerLeap, Settings, Step, Jump, Settle, Wind

### Community 224 - "strike_one"
Cohesion: 0.35
Nodes (9): around(), danger(), disc_hit(), disc_points(), guarded(), Hit, hit_sparks(), lane_hit() (+1 more)

### Community 226 - "FenRain"
Cohesion: 0.27
Nodes (5): DrowningShot, Falling, FenRain, Lane, Rootsnare

### Community 227 - "BladesAttack"
Cohesion: 0.22
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 229 - ".tick"
Cohesion: 0.42
Nodes (3): dir_at(), in_lane(), SweepAttack

### Community 230 - "PodSpec"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 231 - "burrow.rs"
Cohesion: 0.36
Nodes (3): Burrow, CUE, Settings

### Community 232 - "watcher.rs"
Cohesion: 0.43
Nodes (5): cos_half(), STALL_FRAME, stared(), unobserved_soak(), value()

### Community 237 - "Step"
Cohesion: 0.50
Nodes (4): Step, Erupt, Well, Wind

### Community 240 - "SlamStep"
Cohesion: 0.67
Nodes (3): SlamStep, Settle, Wind

## Knowledge Gaps
- **321 isolated node(s):** `Wind`, `Settle`, `Wind`, `Leave`, `Wind` (+316 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1807 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **27 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `Kind`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `bogged/moves.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `Quiver`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `neutral/rite.rs`, `hoglin/hit.rs`, `souls.rs`, `lib.rs`, `P`, `skeleton/mod.rs`, `zombie/mod.rs`, `discard_helper`, `shape.rs`, `health.rs`, `silverfish/mod.rs`, `variant.rs`, `slime/mod.rs`, `blaze/kit.rs`, `variant.rs`, `guarding_against`, `Gyre`, `summoned/specials.rs`, `Look`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `oath_line.rs`, `mob/boss.rs`, `VerdictCleave`, `hurt`, `Score`, `Herd`, `passive/boss.rs`, `Progress`, `fly`, `transition.rs`, `pillager/mod.rs`, `Gore`, `Cue`, `Rotting`, `warden/mod.rs`, `SandTomb`, `Heartwood`, `burst`, `starless.rs`, `skyhammer.rs`, `.tick`, `CourtCharge`, `.enrage`, `smoke.rs`, `Boss`, `EnderDragon`, `armor.rs`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `within`, `wing_gale.rs`, `look.rs`, `vex/mod.rs`, `SoulWhirl`, `.tick`, `court.rs`, `Attack`, `art.rs`, `ground`, `thirst.rs`, `ravager/hit.rs`, `.tick`, `.tick`, `soul_rift.rs`, `husk/hit.rs`, `crystal_lance.rs`, `ServerHost`, `skyfall.rs`, `zombie/hit.rs`, `DryCleave`, `passive/effects.rs`, `piglin/hit.rs`, `Fury`, `Voices`, `zoglin/hit.rs`, `yielding.rs`, `common/boss.rs`, `piglin_brute/hit.rs`, `knock.rs`, `shot.rs`, `Blow`, `StuckVolley`, `Wheel`, `slam.rs`, `tag`, `HollowScepter`, `.tick`, `Warden`, `EmeraldToss`, `Warden`, `skeleton/hit.rs`, `zombified_piglin/hit.rs`, `ender_storm.rs`, `coin_toll.rs`, `Vindicator`, `.tick`, `StampedeRun`, `Shroud`, `.tick`, `FearlessCharge`, `GoldenRush`, `ZoglinTusks`, `Audience`, `mark.rs`, `DuneWalk`, `GildedCage`, `FrenzyLeap`, `TusksShove`, `GoldenLanes`, `Executioner`, `Trample`, `.tick`, `ReapingArc`, `GraveMiasma`, `AxeCyclone`, `CrownGuard`, `RiteShow`, `vanish.rs`, `ShieldWall`, `chain.rs`, `ravager/gore.rs`, `sonic_wave.rs`, `.tick`, `PlateBreak`, `Roar`, `WrathUnbound`, `WitheringGrip`, `FistSlam`, `RavagerLeap`, `distance`, `strike_one`, `BladesAttack`, `.tick`, `PodSpec`, `burrow.rs`, `watcher.rs`, `.start`, `VolleyAttack`, `NovaAttack`, `FissureSpec`?**
  _High betweenness centrality (0.323) - this node is a cross-community bridge._
- **What connects `Wind`, `Settle`, `Wind` to the rest of the system?**
  _321 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Kind` be split into smaller, more focused modules?**
  _Cohesion score 0.03134822167080232 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Ctx` to `Kind`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `bogged/moves.rs`, `soul_tether.rs`, `wither/mod.rs`, `Quiver`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `up`, `skeleton/mod.rs`, `zombie/mod.rs`, `discard_helper`, `shape.rs`, `silverfish/mod.rs`, `variant.rs`, `slime/mod.rs`, `blaze/kit.rs`, `variant.rs`, `Gyre`, `summoned/specials.rs`, `Look`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `oath_line.rs`, `mob/boss.rs`, `mob/rite.rs`, `VerdictCleave`, `hurt`, `ServerHost`, `Score`, `Herd`, `passive/boss.rs`, `Progress`, `fly`, `transition.rs`, `pillager/mod.rs`, `Gore`, `Cue`, `Rotting`, `warden/mod.rs`, `SandTomb`, `Heartwood`, `burst`, `starless.rs`, `skyhammer.rs`, `.tick`, `CourtCharge`, `.enrage`, `smoke.rs`, `EnderDragon`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `wing_gale.rs`, `vex/mod.rs`, `SoulWhirl`, `.tick`, `court.rs`, `Attack`, `art.rs`, `ground`, `thirst.rs`, `ravager/hit.rs`, `mobs.rs`, `.tick`, `.tick`, `soul_rift.rs`, `crystal_lance.rs`, `skyfall.rs`, `DryCleave`, `Fury`, `Voices`, `yielding.rs`, `common/boss.rs`, `knock.rs`, `shot.rs`, `StuckVolley`, `Wheel`, `slam.rs`, `HollowScepter`, `.tick`, `Warden`, `EmeraldToss`, `Warden`, `ender_storm.rs`, `coin_toll.rs`, `Vindicator`, `.tick`, `StampedeRun`, `Shroud`, `.tick`, `FearlessCharge`, `GoldenRush`, `ZoglinTusks`, `Audience`, `mark.rs`, `DuneWalk`, `GildedCage`, `FrenzyLeap`, `FuseIsLit`, `TusksShove`, `GoldenLanes`, `Executioner`, `Trample`, `.tick`, `ReapingArc`, `GraveMiasma`, `AxeCyclone`, `CrownGuard`, `RiteShow`, `vanish.rs`, `ShieldWall`, `chain.rs`, `ravager/gore.rs`, `sonic_wave.rs`, `.tick`, `PlateBreak`, `Roar`, `WrathUnbound`, `WitheringGrip`, `FistSlam`, `RavagerLeap`, `distance`, `damage.rs`, `BladesAttack`, `.tick`, `PodSpec`, `burrow.rs`, `.start`, `VolleyAttack`, `NovaAttack`, `FissureSpec`?**
  _High betweenness centrality (0.134) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06349206349206349 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `Kind`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `bogged/moves.rs`, `soul_tether.rs`, `wither/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `Ctx`, `soul_rend.rs`, `P`, `skeleton/mod.rs`, `zombie/mod.rs`, `discard_helper`, `shape.rs`, `silverfish/mod.rs`, `variant.rs`, `slime/mod.rs`, `blaze/kit.rs`, `variant.rs`, `summoned/specials.rs`, `Look`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `oath_line.rs`, `mob/boss.rs`, `VerdictCleave`, `Score`, `passive/boss.rs`, `Progress`, `fly`, `pillager/mod.rs`, `Gore`, `Cue`, `Rotting`, `warden/mod.rs`, `SandTomb`, `starless.rs`, `skyhammer.rs`, `.tick`, `CourtCharge`, `smoke.rs`, `EnderDragon`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `wing_gale.rs`, `vex/mod.rs`, `SoulWhirl`, `art.rs`, `ground`, `thirst.rs`, `ravager/hit.rs`, `.tick`, `.tick`, `crystal_lance.rs`, `skyfall.rs`, `DryCleave`, `Voices`, `yielding.rs`, `common/boss.rs`, `knock.rs`, `shot.rs`, `StuckVolley`, `Wheel`, `slam.rs`, `HollowScepter`, `.tick`, `EmeraldToss`, `ender_storm.rs`, `State`, `coin_toll.rs`, `Vindicator`, `StampedeRun`, `.tick`, `FearlessCharge`, `GoldenRush`, `ZoglinTusks`, `Audience`, `mark.rs`, `DuneWalk`, `GildedCage`, `FrenzyLeap`, `TusksShove`, `GoldenLanes`, `Executioner`, `Trample`, `.tick`, `ReapingArc`, `GraveMiasma`, `AxeCyclone`, `CrownGuard`, `RiteShow`, `vanish.rs`, `ShieldWall`, `chain.rs`, `ravager/gore.rs`, `sonic_wave.rs`, `.tick`, `PlateBreak`, `Roar`, `WrathUnbound`, `WitheringGrip`, `FistSlam`, `RavagerLeap`, `FenRain`, `BladesAttack`, `.tick`, `PodSpec`, `burrow.rs`, `.start`, `VolleyAttack`, `NovaAttack`, `FissureSpec`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._
- **Should `mob/attacks.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.037821333595981485 - nodes in this community are weakly interconnected._