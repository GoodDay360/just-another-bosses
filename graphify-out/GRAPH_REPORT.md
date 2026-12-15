# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 172 files · ~266,575 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 5066 nodes · 14120 edges · 184 communities (156 shown, 28 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 523 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a615583b`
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
- passive/attacks.rs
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
- BladesAttack
- common/fx.rs
- reset_config.sh
- bogged/moves.rs
- mob/specials.rs
- variant.rs
- creeper/kit.rs
- Pattern
- Boss
- hurt
- Kind
- bogged/kit.rs
- summoned/specials.rs
- Wither
- Step
- ServerHost
- Attack
- neutral/boss.rs
- Prop
- MobBoss
- mob/rite.rs
- passive/rite.rs
- Cadence
- BossAdvancement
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
- Warden
- Session A — Hostile Mob Bosses: progress
- Cue
- piglin/mod.rs
- altar.rs
- variant.rs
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
- windup
- Pattern
- points
- evoker/mod.rs
- rods.rs
- Watch
- EnderDragon
- guard.rs
- Prop
- void_cascade.rs
- breeze/kit.rs
- drowned/mod.rs
- breeze/moves.rs
- wing_gale.rs
- .tick
- slime/mod.rs
- art.rs
- zombie_villager/mod.rs
- AGENT_COMMS — shared coordination log
- Skeleton
- blaze/kit.rs
- Attack
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Bosses: every ability
- sonic_wave.rs
- cave_spider/mod.rs
- Verdict
- smoke.rs
- mobs.rs
- speech.rs
- Text
- summon_helper
- burrow.rs
- enderman/mod.rs
- soul_rift.rs
- Mini-bosses
- iron_golem/mod.rs
- ender_storm.rs
- crystal_lance.rs
- armored
- skyfall.rs
- spider/mod.rs
- yielding.rs
- Session B progress — hostile-mob bosses
- .tick
- Rebirth
- Design
- Move
- Session C progress — mob bosses
- minis.rs
- ender_dragon/effects.rs
- Score
- Mire
- Oath
- guarding_against
- ritual_lightning
- strikes.rs
- kills.rs
- Rot
- Values
- PodSpec
- Tuning
- Brute
- Ravager
- Swarm
- death.rs
- Pillager
- configs
- LeapAttack
- PillarAttack
- render
- stomp.rs
- sustain.rs
- damage.rs
- Step
- tag
- .tick
- remove
- Tuning
- tick_spawning
- Frenzied
- tick_keystones
- MarkAttack
- ServerHost
- State
- MarkState
- on_item
- State
- BurrowSpec
- ConstructSpec

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 816 edges
2. `Rng` - 408 edges
3. `Attack` - 241 edges
4. `Cue` - 241 edges
5. `lift()` - 192 edges
6. `Progress` - 176 edges
7. `sound()` - 162 edges
8. `discard_helper()` - 137 edges
9. `BossAdvancement` - 129 edges
10. `burst()` - 127 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/bogged/mod.rs → src/common/advancements.rs
- `PHASE` --references--> `PhaseSpec`  [EXTRACTED]
  src/bosses/bogged/mod.rs → src/common/phases.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/cave_spider/mod.rs → src/common/advancements.rs
- `PHASES` --references--> `PhaseSpec`  [EXTRACTED]
  src/bosses/cave_spider/mod.rs → src/common/phases.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/bogged/kit.rs -> src/bosses/bogged/moves.rs -> src/bosses/bogged/kit.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (184 total, 28 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.16
Nodes (20): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (39): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+31 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.06
Nodes (29): discard_helper(), burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source() (+21 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (48): BACK_ICON, BACK_SLOT, Book, BOOK, book(), cache(), CACHE, clicked() (+40 more)

### Community 4 - "SwordThrow"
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
Nodes (25): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.06
Nodes (30): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+22 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (38): an_old_config_file_takes_the_current_name_and_lines(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, color() (+30 more)

### Community 15 - "passive/attacks.rs"
Cohesion: 0.10
Nodes (15): CageAttack, ClockAttack, ClockZone, cue_of(), helper_nbt(), in_fan(), NovaAttack, spawn_display() (+7 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.06
Nodes (33): HILT_OFFSET, SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG (+25 more)

### Community 17 - "Zombie"
Cohesion: 0.16
Nodes (7): set_immune(), State, Attacking, Dead, Idle, Zombie, clear_size()

### Community 18 - "rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.06
Nodes (35): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+27 more)

### Community 20 - "husk/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, ALTAR, ARMOR, BOW, GEAR, KIND, NAME, PHASE (+17 more)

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
Nodes (24): tick(), altar_at(), consume_altar(), forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 25 - "Warden"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (6): power(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "passive/boss.rs"
Cohesion: 0.09
Nodes (13): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 29 - "P"
Cohesion: 0.06
Nodes (49): Kind, Physical, Soul, Ability, Aura, CageSpec, DeathFx, DebuffSpec (+41 more)

### Community 30 - "Ctx"
Cohesion: 0.04
Nodes (13): danger(), UnlitFuse, display(), Summons, Hex, SoulMeteorBarrage, spend_souls(), ground() (+5 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BOW_ENCHANTMENTS, BREAK_LINES (+12 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (42): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+34 more)

### Community 33 - "stage.rs"
Cohesion: 0.08
Nodes (27): points(), Beam, clear(), Column, Debris, DEBRIS_COUNT, Delayed, Effect (+19 more)

### Community 34 - "speech.rs"
Cohesion: 0.06
Nodes (29): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+21 more)

### Community 35 - "Score"
Cohesion: 0.06
Nodes (45): ARRIVE, BARK, BEAT, HEART, HEART_BLOCK, HEART_BREAK, KNOT, LAST_DEATH (+37 more)

### Community 36 - "BladesAttack"
Cohesion: 0.29
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 37 - "common/fx.rs"
Cohesion: 0.10
Nodes (30): block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), float() (+22 more)

### Community 39 - "bogged/moves.rs"
Cohesion: 0.08
Nodes (27): arrow_pose(), Bloom, BLOOM_BURST, BLOOM_CALL, CONFIG, DRAW, DROP, DrowningShot (+19 more)

### Community 40 - "mob/specials.rs"
Cohesion: 0.08
Nodes (13): spawn_display(), ChainSpec, OrbitSpec, PoolSpec, CageAttack, ChainAttack, ground_center(), ground_of() (+5 more)

### Community 41 - "variant.rs"
Cohesion: 0.18
Nodes (3): Brain, Settings, Variant

### Community 42 - "creeper/kit.rs"
Cohesion: 0.10
Nodes (15): SPLINTER, ARRIVE, BIG_BOOM, BOOM, CHARGE, CreeperKit, DEATH, FuseIsLit (+7 more)

### Community 43 - "Pattern"
Cohesion: 0.12
Nodes (27): kind(), kind_name(), num(), Pattern, Blades, Burrow, Cage, Clock (+19 more)

### Community 44 - "Boss"
Cohesion: 0.06
Nodes (38): ADVANCEMENTS, configs(), create(), END_ONLY, every_altar_is_valid_its_own_and_reachable_before_the_end(), configs(), create(), is_marked() (+30 more)

### Community 45 - "hurt"
Cohesion: 0.15
Nodes (15): lift(), burst(), dir_at(), discard(), hit_circle(), horizontal(), hurt(), in_lane() (+7 more)

### Community 46 - "Kind"
Cohesion: 0.11
Nodes (31): Ability, Aura, CageSpec, DeathFx, DebuffSpec, Display, display_id(), GearPiece (+23 more)

### Community 47 - "bogged/kit.rs"
Cohesion: 0.06
Nodes (19): ARRIVE, BILE, BoggedKit, DEATH, FEN_BLAST, FenGivesBack, KIT, MOSS (+11 more)

### Community 48 - "summoned/specials.rs"
Cohesion: 0.09
Nodes (21): Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch, launch_source() (+13 more)

### Community 49 - "Wither"
Cohesion: 0.16
Nodes (8): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Wither

### Community 50 - "Step"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 51 - "ServerHost"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "Attack"
Cohesion: 0.10
Nodes (13): Attack, ConeAttack, DebuffAttack, FissureAttack, PullAttack, RollAttack, SpokesAttack, WallAttack (+5 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 54 - "Prop"
Cohesion: 0.09
Nodes (31): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+23 more)

### Community 55 - "MobBoss"
Cohesion: 0.09
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 56 - "mob/rite.rs"
Cohesion: 0.14
Nodes (20): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+12 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.17
Nodes (18): check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item(), on_keystone() (+10 more)

### Community 58 - "Cadence"
Cohesion: 0.43
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 59 - "BossAdvancement"
Cohesion: 0.03
Nodes (80): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+72 more)

### Community 60 - "wither_skeleton/mod.rs"
Cohesion: 0.02
Nodes (132): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+124 more)

### Community 61 - "blaze/kit.rs"
Cohesion: 0.09
Nodes (16): ARRIVE, BlazeKit, Crown, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, KIT (+8 more)

### Community 62 - "shape.rs"
Cohesion: 0.13
Nodes (31): a_crack_keeps_its_ends(), add(), ahead(), arc(), crack(), easing_runs_zero_to_one(), flat_dir(), flat_distance() (+23 more)

### Community 63 - "armor.rs"
Cohesion: 0.21
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 64 - "summoned/moves.rs"
Cohesion: 0.06
Nodes (24): VOLLEY, add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, discard() (+16 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "health.rs"
Cohesion: 0.12
Nodes (21): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, config(), default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void() (+13 more)

### Community 67 - "lift"
Cohesion: 0.11
Nodes (34): SonicWave, exhausted(), rise(), tick_deaths(), show(), Progress, Done, Running (+26 more)

### Community 68 - "BossAdvancement"
Cohesion: 0.16
Nodes (14): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), POWER, power_map() (+6 more)

### Community 69 - "transition.rs"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 70 - "pillager/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+12 more)

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "Cue"
Cohesion: 0.02
Nodes (106): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CALL, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL (+98 more)

### Community 74 - "piglin/mod.rs"
Cohesion: 0.02
Nodes (86): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+78 more)

### Community 75 - "altar.rs"
Cohesion: 0.15
Nodes (14): block_id(), forget(), Keystone, KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE, on_place() (+6 more)

### Community 76 - "variant.rs"
Cohesion: 0.10
Nodes (18): Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), gear(), no_drop(), RISE (+10 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (28): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+20 more)

### Community 78 - "shows.rs"
Cohesion: 0.06
Nodes (42): aim(), discard_on(), mark(), Anchor, Blink, Bloom, Boxed, Bug (+34 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.16
Nodes (19): body_at(), Drop, DROPS, drops(), forget(), MAX_DROPS, MAX_RITUALS, on_item() (+11 more)

### Community 80 - "Heartwood"
Cohesion: 0.12
Nodes (7): CreakingKit, Eyes, EyesInThePale, Heartwood, KIT, Knot, play()

### Community 81 - "vex/mod.rs"
Cohesion: 0.04
Nodes (46): GLOBS, ADVANCEMENT, ALTAR, BLADES, BLADES_CUE, BROOD_CUE, FIGHT_SCALE, Flicker (+38 more)

### Community 82 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "Look"
Cohesion: 0.10
Nodes (13): AIM, FLAME, LOCKED, blast(), flash(), draw(), key(), KEYS (+5 more)

### Community 84 - "skyhammer.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "stray/mod.rs"
Cohesion: 0.05
Nodes (41): config_text(), config_text(), FIREBOMB, config_text(), config_text(), config_text(), MIRE, ADVANCEMENT (+33 more)

### Community 87 - "windup"
Cohesion: 0.17
Nodes (9): ground(), Heartbeat, PaleGrove, Rootsquares, Square, square_points(), Stillbreak, value() (+1 more)

### Community 88 - "Pattern"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 89 - "points"
Cohesion: 0.09
Nodes (7): SoulBlade, land(), summon_meteor(), SoulWhirl, Meteor, METEOR_GLOW, points()

### Community 90 - "evoker/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_BOLT, CUE_CHAIN, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP (+7 more)

### Community 91 - "rods.rs"
Cohesion: 0.10
Nodes (17): ARM, ARM_HALF, BURST, CinderRods, CONFIG, Flight, FLIGHT, Aim (+9 more)

### Community 93 - "EnderDragon"
Cohesion: 0.13
Nodes (10): Anchor, EnderDragon, Settings, State, Attacking, Dead, Idle, Recovering (+2 more)

### Community 94 - "guard.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 95 - "Prop"
Cohesion: 0.08
Nodes (15): a_pose_writes_valid_snbt(), block_nbt(), block_states_split_into_name_and_properties(), Body, Block, Item, compound(), floats() (+7 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "breeze/kit.rs"
Cohesion: 0.09
Nodes (16): ARRIVE, BreezeKit, DEATH, GaleGathers, Gyre, gyre_point(), KIT, PALETTE (+8 more)

### Community 98 - "drowned/mod.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME (+6 more)

### Community 99 - "breeze/moves.rs"
Cohesion: 0.08
Nodes (34): BURST_CALL, BURST_HIT, CONFIG, CRESCENT_CALL, CRESCENT_GO, CRESCENT_TICKS, Cyclone, CYCLONE_CALL (+26 more)

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - ".tick"
Cohesion: 0.14
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 102 - "slime/mod.rs"
Cohesion: 0.04
Nodes (52): WAR_CRY, BELLOW, ADVANCEMENT, ALTAR, BROOD_CUE, FIGHT_SCALE, GLOBS_CUE, is_marked() (+44 more)

### Community 103 - "art.rs"
Cohesion: 0.15
Nodes (13): ground(), GROUND_DOWN, GROUND_UP, line(), move_shard(), segment_distance(), SHARD, SHARD_GLOW (+5 more)

### Community 104 - "zombie_villager/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, ALTAR, CALL_CUE, DIRT, EMERALD, FIGHT_SCALE, GRAVE_CUE, is_marked() (+11 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 107 - "blaze/kit.rs"
Cohesion: 0.05
Nodes (34): EMBER, FIRE_BLAST, WHITE_HOT, windup(), CALL, CONFIG, EmberLattice, ERUPT (+26 more)

### Community 108 - "Attack"
Cohesion: 0.18
Nodes (14): Cleave, Dart, Dash, glow(), Hex, Howl, Leap, Nova (+6 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.23
Nodes (13): disc(), impact(), mark_disc(), mark_lane(), place(), push(), burst(), dense() (+5 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "sonic_wave.rs"
Cohesion: 0.22
Nodes (5): CONFIG, horizontal(), LOCK, Settings, WALL

### Community 114 - "cave_spider/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME (+5 more)

### Community 116 - "smoke.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 117 - "mobs.rs"
Cohesion: 0.10
Nodes (18): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+10 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "Text"
Cohesion: 0.57
Nodes (7): arrow_fill(), Fill, Job, list(), plan(), rite(), styled()

### Community 120 - "summon_helper"
Cohesion: 0.11
Nodes (9): shard(), SoulRift, star_nbt(), start_death(), item_display(), summon_helper(), start_death(), tick() (+1 more)

### Community 121 - "burrow.rs"
Cohesion: 0.14
Nodes (7): Burrow, CUE, Settings, CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 122 - "enderman/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER (+5 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.07
Nodes (25): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+17 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "iron_golem/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CAGE_CUE, CHARGE_CUE, KIND, MARKER, NAME (+5 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "armored"
Cohesion: 0.33
Nodes (8): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_rites(), weapon(), worn_down()

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "spider/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME (+5 more)

### Community 131 - "yielding.rs"
Cohesion: 0.15
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - ".tick"
Cohesion: 0.23
Nodes (6): clear_dash_path(), flat_dir(), LineAttack, LineSpec, normalize(), segment_distance()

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
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 139 - "ender_dragon/effects.rs"
Cohesion: 0.22
Nodes (8): LIGHT, points(), register(), set_health(), Sparks, SPARKS, tagged(), VOID

### Community 140 - "Score"
Cohesion: 0.06
Nodes (28): FLASH, GREEN, ASCEND, BLOOM, CLIMB, CONFIG, CRATER, FUSE_DELAY (+20 more)

### Community 141 - "Mire"
Cohesion: 0.18
Nodes (3): Mire, Settings, size_one()

### Community 143 - "guarding_against"
Cohesion: 0.08
Nodes (22): annulus(), SoulRend, Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge (+14 more)

### Community 144 - "ritual_lightning"
Cohesion: 0.25
Nodes (6): altar_at(), altar_flesh(), is_marked(), on_item(), ritual_lightning(), tick_offerings()

### Community 145 - "strikes.rs"
Cohesion: 0.27
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 146 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 148 - "Values"
Cohesion: 0.21
Nodes (7): Values, effect(), flag(), num(), ticks(), effect(), flag()

### Community 149 - "PodSpec"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 154 - "death.rs"
Cohesion: 0.27
Nodes (8): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, tick()

### Community 157 - "LeapAttack"
Cohesion: 0.33
Nodes (5): LeapAttack, LeapState, Aim, Flight, LeapSpec

### Community 158 - "PillarAttack"
Cohesion: 0.25
Nodes (7): PillarSpec, PillarAttack, PillarState, Aim, Done, Rise, Wait

### Community 159 - "render"
Cohesion: 0.57
Nodes (6): blank(), board_blank(), hide_equipment_tooltip(), render(), stack(), tick()

### Community 160 - "stomp.rs"
Cohesion: 0.27
Nodes (3): CUE, KIND, Stomp

### Community 161 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 163 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 164 - "tag"
Cohesion: 0.21
Nodes (6): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER

### Community 167 - "remove"
Cohesion: 0.33
Nodes (9): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), forget(), guard(), insert(), no_loot(), on_death(), remove(), take_died() (+1 more)

### Community 168 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 169 - "tick_spawning"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 171 - "tick_keystones"
Cohesion: 0.33
Nodes (5): tick_keystones(), is_keystone(), is_keystone(), is_keystone(), is_keystone()

### Community 172 - "MarkAttack"
Cohesion: 0.16
Nodes (8): MarkAttack, MarkState, Aim, Done, Fall, Wait, Shot, VolleyAttack

### Community 173 - "ServerHost"
Cohesion: 0.60
Nodes (3): armored(), bow(), worn_down()

### Community 174 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 177 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 181 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

## Knowledge Gaps
- **183 isolated node(s):** `Idle`, `Dead`, `MobBoss`, `MiniBoss`, `MajorBoss` (+178 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1524 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **28 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `passive/attacks.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `Warden`, `souls.rs`, `lib.rs`, `passive/boss.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `speech.rs`, `Score`, `BladesAttack`, `common/fx.rs`, `bogged/moves.rs`, `mob/specials.rs`, `variant.rs`, `creeper/kit.rs`, `Boss`, `hurt`, `bogged/kit.rs`, `summoned/specials.rs`, `Wither`, `Step`, `ServerHost`, `Attack`, `neutral/boss.rs`, `MobBoss`, `wither_skeleton/mod.rs`, `blaze/kit.rs`, `armor.rs`, `summoned/moves.rs`, `health.rs`, `lift`, `transition.rs`, `pillager/mod.rs`, `Warden`, `Cue`, `variant.rs`, `warden/mod.rs`, `shows.rs`, `Heartwood`, `vex/mod.rs`, `skyhammer.rs`, `stray/mod.rs`, `windup`, `points`, `rods.rs`, `Watch`, `EnderDragon`, `void_cascade.rs`, `breeze/kit.rs`, `breeze/moves.rs`, `wing_gale.rs`, `.tick`, `slime/mod.rs`, `art.rs`, `zombie_villager/mod.rs`, `Skeleton`, `blaze/kit.rs`, `Attack`, `ender_dragon/effects.rs`, `sonic_wave.rs`, `Verdict`, `smoke.rs`, `summon_helper`, `burrow.rs`, `soul_rift.rs`, `ender_storm.rs`, `crystal_lance.rs`, `armored`, `skyfall.rs`, `yielding.rs`, `.tick`, `Move`, `Score`, `Mire`, `Oath`, `guarding_against`, `Rot`, `PodSpec`, `Brute`, `Ravager`, `Swarm`, `death.rs`, `Pillager`, `LeapAttack`, `PillarAttack`, `stomp.rs`, `tag`, `.tick`, `Frenzied`, `MarkAttack`, `ServerHost`, `BurrowSpec`, `ConstructSpec`?**
  _High betweenness centrality (0.263) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Idle`, `Dead`, `MobBoss` to the rest of the system?**
  _183 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05585106382978723 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `passive/attacks.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `Warden`, `passive/boss.rs`, `Ctx`, `skeleton/mod.rs`, `zombie/mod.rs`, `Score`, `BladesAttack`, `bogged/moves.rs`, `mob/specials.rs`, `variant.rs`, `creeper/kit.rs`, `hurt`, `bogged/kit.rs`, `summoned/specials.rs`, `Wither`, `Step`, `ServerHost`, `neutral/boss.rs`, `MobBoss`, `wither_skeleton/mod.rs`, `blaze/kit.rs`, `summoned/moves.rs`, `lift`, `pillager/mod.rs`, `Cue`, `variant.rs`, `warden/mod.rs`, `shows.rs`, `vex/mod.rs`, `skyhammer.rs`, `stray/mod.rs`, `windup`, `points`, `rods.rs`, `Watch`, `EnderDragon`, `void_cascade.rs`, `breeze/kit.rs`, `breeze/moves.rs`, `wing_gale.rs`, `.tick`, `slime/mod.rs`, `zombie_villager/mod.rs`, `Skeleton`, `blaze/kit.rs`, `Attack`, `sonic_wave.rs`, `Verdict`, `smoke.rs`, `burrow.rs`, `ender_storm.rs`, `crystal_lance.rs`, `skyfall.rs`, `yielding.rs`, `.tick`, `Move`, `Score`, `Mire`, `Oath`, `guarding_against`, `Rot`, `PodSpec`, `Brute`, `Ravager`, `Swarm`, `Pillager`, `LeapAttack`, `PillarAttack`, `stomp.rs`, `.tick`, `MarkAttack`, `State`, `State`, `BurrowSpec`, `ConstructSpec`?**
  _High betweenness centrality (0.104) - this node is a cross-community bridge._
- **Are the 157 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 157 INFERRED edges - model-reasoned connections that need verification._
- **Should `mob/attacks.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05916305916305916 - nodes in this community are weakly interconnected._