# Graph Report - just-another-bosses  (2026-12-17)

## Corpus Check
- 172 files · ~266,699 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 5057 nodes · 14750 edges · 188 communities (163 shown, 25 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 529 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9d273455`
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
- Kind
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
- session_d/boss.rs
- P
- Rng
- skeleton/mod.rs
- zombie/mod.rs
- blaze/kit.rs
- warden/rebirth.rs
- Score
- health.rs
- common/fx.rs
- reset_config.sh
- moves.rs
- session_a/specials.rs
- Variant
- config_text
- Verdict
- Boss
- hurt
- Kind
- bogged/kit.rs
- Style
- Step
- turning_eye.rs
- starless.rs
- session_a/attacks.rs
- guardian.rs
- evoker.rs
- Rot
- Cadence
- session_d/rite.rs
- MobBoss
- Tier
- Swarm
- .tick
- ServerHost
- Skeleton
- ghast.rs
- The Corrupted
- health.rs
- Rng
- stray/mod.rs
- Choir
- files
- armor.rs
- Phase
- PhaseSpec
- Encounter
- Altar
- Rot
- warden/mod.rs
- Tuning
- common/rite.rs
- play
- Tier
- Cue
- starless.rs
- spider.rs
- Mob bosses
- creaking.rs
- Mire
- guard.rs
- piglin/mod.rs
- endermite.rs
- Swarm
- Shape
- EnderDragon
- .tick
- prop.rs
- void_cascade.rs
- session_a/rite.rs
- discard_on
- Values
- wing_gale.rs
- fly
- stray/mod.rs
- points
- lattice.rs
- AGENT_COMMS — shared coordination log
- evoker/mod.rs
- variant.rs
- zoglin/mod.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Bosses: every ability
- altar.rs
- enderman/mod.rs
- Watch
- burrow.rs
- Pillager
- speech.rs
- session_a/mod.rs
- art.rs
- Hex
- sonic_wave.rs
- sound
- Mini-bosses
- Style
- ender_storm.rs
- crystal_lance.rs
- Charge
- skyfall.rs
- passive/effects.rs
- yielding.rs
- Session B progress — hostile-mob bosses
- .tick
- discard_helper
- Design
- session_c/mod.rs
- Session C progress — mob bosses
- minis.rs
- finale.rs
- Frenzied
- tick_spawning
- variant.rs
- Ctx
- strikes.rs
- discard
- State
- Style
- .start
- NovaAttack
- Tuning
- Settings
- ServerHost
- Phase
- mob/effects.rs
- compound
- configs
- Verdict
- .tick
- Hex
- tag
- Pillager
- .tick
- stomp.rs
- summon_helper
- Pose
- sustain.rs
- .server_stopping
- Charge
- power_map
- tick_keystones
- Tuning
- Frenzied
- LineDefaults
- settings
- death.rs
- State
- Move
- Step
- Style
- MarkState
- PillarState
- .start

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
10. `BossAdvancement` - 127 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `CALL` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/lattice.rs → src/common/cine/sound.rs
- `ERUPT` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/lattice.rs → src/common/cine/sound.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/blaze/mod.rs → src/common/advancements.rs
- `THROW` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/rods.rs → src/common/cine/sound.rs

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

## Communities (188 total, 25 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.16
Nodes (20): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+12 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (27): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, DROP_HEIGHT, FALL, FALL_DELAYED, GROUND_DOWN (+19 more)

### Community 2 - "Attack"
Cohesion: 0.05
Nodes (40): Ctx, burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source() (+32 more)

### Community 3 - "compendium.rs"
Cohesion: 0.07
Nodes (42): BACK_ICON, BACK_SLOT, blank(), board_blank(), Book, BOOK, book(), cache() (+34 more)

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
Nodes (25): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+17 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (47): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+39 more)

### Community 15 - "Kind"
Cohesion: 0.14
Nodes (25): Kind, Physical, Soul, WaveSpec, Ability, Aura, CageSpec, ConstructSpec (+17 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (27): HILT_OFFSET, SCALE, SWORD, a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+19 more)

### Community 17 - "Zombie"
Cohesion: 0.16
Nodes (7): set_immune(), State, Attacking, Dead, Idle, Zombie, clear_size()

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, ALTAR, ARMOR, BOW, GEAR, KIND, NAME, PHASE (+17 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 22 - "advancements.rs"
Cohesion: 0.10
Nodes (27): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, COMPENDIUM_LINE, grant(), has_earned(), hurt(), HURT, hurt_players_are_kept_per_boss_and_spent_once() (+19 more)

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
Nodes (7): is_fx(), is_helper(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.11
Nodes (17): ARM, ARM_HALF, BURST, CinderRods, CONFIG, Flight, FLIGHT, Aim (+9 more)

### Community 29 - "P"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 30 - "Rng"
Cohesion: 0.07
Nodes (47): danger(), windup(), arrow_pose(), ground(), Rootsnare, value(), GaleCrescents, ground() (+39 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.09
Nodes (24): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+16 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (45): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+37 more)

### Community 33 - "blaze/kit.rs"
Cohesion: 0.04
Nodes (52): AIM, CROWN, CROWN_BLOCK, CROWN_HOT, EMBER, FIRE_BLAST, FLAME, LOCK (+44 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Score"
Cohesion: 0.03
Nodes (84): ARRIVE, DEATH, RITE_DRUMS, RITE_FINALE, RITE_OPEN, TURN, BURST, KINDLE (+76 more)

### Community 36 - "health.rs"
Cohesion: 0.12
Nodes (21): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, config(), default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void() (+13 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.12
Nodes (24): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), float(), floats(), helper_mob() (+16 more)

### Community 39 - "moves.rs"
Cohesion: 0.08
Nodes (24): Bloom, BLOOM_BURST, BLOOM_CALL, CONFIG, DRAW, DROP, DrowningShot, FALL (+16 more)

### Community 40 - "session_a/specials.rs"
Cohesion: 0.03
Nodes (74): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+66 more)

### Community 41 - "Variant"
Cohesion: 0.13
Nodes (5): Brain, forget(), Settings, Transition, Variant

### Community 42 - "config_text"
Cohesion: 0.25
Nodes (22): config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text() (+14 more)

### Community 43 - "Verdict"
Cohesion: 0.14
Nodes (25): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+17 more)

### Community 44 - "Boss"
Cohesion: 0.06
Nodes (35): ADVANCEMENTS, configs(), create(), END_ONLY, every_altar_is_valid_its_own_and_reachable_before_the_end(), configs(), create(), is_marked() (+27 more)

### Community 45 - "hurt"
Cohesion: 0.12
Nodes (17): burst(), dir_at(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), in_lane() (+9 more)

### Community 46 - "Kind"
Cohesion: 0.11
Nodes (34): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, display_id() (+26 more)

### Community 47 - "bogged/kit.rs"
Cohesion: 0.04
Nodes (23): ARRIVE, BILE, BoggedKit, DEATH, FEN_BLAST, FenGivesBack, KIT, MOSS (+15 more)

### Community 48 - "Style"
Cohesion: 0.09
Nodes (20): Drop, drop_prop(), flat_distance(), HIT_HEIGHT, lane_source(), Launch, launch_source(), Line (+12 more)

### Community 49 - "Step"
Cohesion: 0.16
Nodes (8): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Wither

### Community 50 - "turning_eye.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 51 - "starless.rs"
Cohesion: 0.09
Nodes (17): annulus(), GROUND_DOWN, GROUND_UP, line(), move_shard(), segment_distance(), shard(), SHARD (+9 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.04
Nodes (51): BladesAttack, BladeState, Aim, Fall, Wait, BurrowAttack, CageAttack, ClockAttack (+43 more)

### Community 53 - "guardian.rs"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 54 - "evoker.rs"
Cohesion: 0.15
Nodes (17): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+9 more)

### Community 55 - "Rot"
Cohesion: 0.14
Nodes (3): MiniRise, MobBoss, Settings

### Community 56 - "Cadence"
Cohesion: 0.14
Nodes (20): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+12 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.17
Nodes (18): check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item(), on_keystone() (+10 more)

### Community 58 - "MobBoss"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 59 - "Tier"
Cohesion: 0.20
Nodes (17): ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), BossAdvancement, announce(), apply_toughness() (+9 more)

### Community 61 - ".tick"
Cohesion: 0.15
Nodes (4): BlazeKit, KIT, shape_axis(), WellOfCinders

### Community 62 - "ServerHost"
Cohesion: 0.14
Nodes (9): spend(), spend_calls(), quat(), quat_then(), quaternions_compose(), clear(), Delayed, Spikes (+1 more)

### Community 63 - "Skeleton"
Cohesion: 0.20
Nodes (6): Skeleton, State, Attacking, Dead, Idle, forget()

### Community 64 - "ghast.rs"
Cohesion: 0.09
Nodes (12): add_nbt(), Burst, BURST_LOCK, BurstSettings, paint(), Ring, RingSettings, segment_distance() (+4 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "health.rs"
Cohesion: 0.09
Nodes (12): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+4 more)

### Community 67 - "Rng"
Cohesion: 0.08
Nodes (37): exhausted(), rise(), summon_meteor(), ritual_lightning(), tick_spawning(), Stomp, show(), lift() (+29 more)

### Community 68 - "stray/mod.rs"
Cohesion: 0.07
Nodes (27): WAR_CRY, BELLOW, NOVA, ADVANCEMENT, ALTAR, ARROW, BOW, FIGHT_SCALE (+19 more)

### Community 69 - "Choir"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 70 - "files"
Cohesion: 0.09
Nodes (18): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+10 more)

### Community 71 - "armor.rs"
Cohesion: 0.15
Nodes (8): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Warden

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "PhaseSpec"
Cohesion: 0.02
Nodes (120): ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME (+112 more)

### Community 74 - "Encounter"
Cohesion: 0.03
Nodes (66): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+58 more)

### Community 75 - "Altar"
Cohesion: 0.04
Nodes (47): ABILITIES, ADVANCEMENT, ALTAR, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME (+39 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (28): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+20 more)

### Community 78 - "Tuning"
Cohesion: 0.11
Nodes (19): aim(), Anchor, Blink, Bloom, Boxed, Bug, Cage, Collapse (+11 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.09
Nodes (32): RITE, RITE, RITE, RITE, RITE, RITE, RITE, RITE (+24 more)

### Community 80 - "play"
Cohesion: 0.06
Nodes (13): Crown, Shroud, Heartwood, Knot, FuseIsLit, UnlitFuse, blast(), flash() (+5 more)

### Community 81 - "Tier"
Cohesion: 0.13
Nodes (4): Flicker, FlickerSettings, Summons, gear()

### Community 82 - "Cue"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 84 - "spider.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "creaking.rs"
Cohesion: 0.05
Nodes (41): FIREBOMB, ADVANCEMENT, ALTAR, BROOD_CUE, FIGHT_SCALE, GLOBS_CUE, is_marked(), KIND (+33 more)

### Community 87 - "Mire"
Cohesion: 0.08
Nodes (19): BUG_FUSE, BUG_LIFE, BUG_SPEED, CONE_HALF_ANGLE, CORE_TICKS, CROSS_HALF_WIDTH, Geysers, GeyserSpot (+11 more)

### Community 88 - "guard.rs"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 89 - "piglin/mod.rs"
Cohesion: 0.12
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, CUE_CAGE, CUE_CHAIN, CUE_CLEAVE, CUE_RAIN, CUE_TOLL (+6 more)

### Community 90 - "endermite.rs"
Cohesion: 0.10
Nodes (18): ADVANCEMENT, ALTAR, BELLOW_CUE, FIGHT_SCALE, FLESH, FRENZY_CUE, FUNGUS, GORE_CUE (+10 more)

### Community 91 - "Swarm"
Cohesion: 0.21
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+5 more)

### Community 92 - "Shape"
Cohesion: 0.23
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 93 - "EnderDragon"
Cohesion: 0.07
Nodes (34): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+26 more)

### Community 94 - ".tick"
Cohesion: 0.19
Nodes (9): Values, effect(), flag(), num(), ticks(), effect(), flag(), num() (+1 more)

### Community 95 - "prop.rs"
Cohesion: 0.16
Nodes (7): block_nbt(), block_states_split_into_name_and_properties(), compound(), NO_TURN, remove_all(), split_state(), FX_TAG

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.09
Nodes (17): ARRIVE, BreezeKit, DEATH, GaleGathers, Gyre, gyre_point(), KIT, PALETTE (+9 more)

### Community 99 - "Values"
Cohesion: 0.38
Nodes (9): a_lane_holds_exactly_its_strip(), band(), Blow, disc(), land(), lane(), near(), on_lane() (+1 more)

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "fly"
Cohesion: 0.17
Nodes (8): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, Spot, strike_in_air()

### Community 102 - "stray/mod.rs"
Cohesion: 0.03
Nodes (60): MARK, GLOBS, ADVANCEMENT, ALTAR, BLADES, BLADES_CUE, BROOD_CUE, FIGHT_SCALE (+52 more)

### Community 103 - "points"
Cohesion: 0.10
Nodes (6): SoulBlade, SoulWhirl, Meteor, METEOR_GLOW, Particles, points()

### Community 104 - "lattice.rs"
Cohesion: 0.09
Nodes (20): CALL, CONFIG, EmberLattice, ERUPT, FireWall, HALF, LENGTH, SECOND_AFTER (+12 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "evoker/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_BOLT, CUE_CHAIN, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP (+7 more)

### Community 107 - "variant.rs"
Cohesion: 0.14
Nodes (15): Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, no_drop(), RISE, RISE_SHOCKWAVE, State (+7 more)

### Community 108 - "zoglin/mod.rs"
Cohesion: 0.19
Nodes (17): Attack, Cleave, Dart, Dash, glow(), ground(), Hex, Howl (+9 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.16
Nodes (20): disc(), impact(), mark_disc(), mark_lane(), place(), push(), burst(), dense() (+12 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "altar.rs"
Cohesion: 0.18
Nodes (11): Keystone, KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE, on_place(), Placed, PLACED (+3 more)

### Community 114 - "enderman/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER (+5 more)

### Community 115 - "Watch"
Cohesion: 0.02
Nodes (99): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+91 more)

### Community 116 - "burrow.rs"
Cohesion: 0.13
Nodes (8): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 117 - "Pillager"
Cohesion: 0.16
Nodes (15): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+7 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "session_a/mod.rs"
Cohesion: 0.38
Nodes (9): arrow_fill(), block_name(), Fill, Job, list(), plain(), plan(), rite() (+1 more)

### Community 120 - "art.rs"
Cohesion: 0.13
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 121 - "Hex"
Cohesion: 0.22
Nodes (3): Burrow, CUE, Settings

### Community 122 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 123 - "sound"
Cohesion: 0.06
Nodes (33): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+25 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "Style"
Cohesion: 0.33
Nodes (9): defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files(), path(), root(), souls_power() (+1 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.12
Nodes (15): ground(), under(), AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND (+7 more)

### Community 128 - "Charge"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), flesh_start(), forget_rites(), start_spawning(), tick_rites(), weapon() (+1 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "passive/effects.rs"
Cohesion: 0.20
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - ".tick"
Cohesion: 0.24
Nodes (3): display(), Breath, Settings

### Community 134 - "discard_helper"
Cohesion: 0.09
Nodes (7): ground(), shield_stack(), SoulTether, tick_deaths(), discard_helper(), tick(), tick()

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "session_c/mod.rs"
Cohesion: 0.21
Nodes (12): clicked(), enqueue(), entry_slots(), every_boss_gets_a_page(), every_list_page_plans_distinct_slots_inside_the_menu(), Page, page_bounds(), page_count() (+4 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.14
Nodes (13): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), One name per boss (0.2.4, branch `session-c-one-name`), Only remaining item (+5 more)

### Community 138 - "minis.rs"
Cohesion: 0.21
Nodes (9): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note(), same_seed_same_sequence() (+1 more)

### Community 139 - "finale.rs"
Cohesion: 0.33
Nodes (4): Finale, LAST_MOMENT, LENGTH, PIVOT

### Community 140 - "Frenzied"
Cohesion: 0.06
Nodes (31): BURST_CALL, BURST_HIT, CONFIG, CRESCENT_CALL, CRESCENT_GO, CRESCENT_TICKS, Cyclone, CYCLONE_CALL (+23 more)

### Community 141 - "tick_spawning"
Cohesion: 0.21
Nodes (3): Mire, Settings, size_one()

### Community 143 - "Ctx"
Cohesion: 0.06
Nodes (26): spend_souls(), Settings, SoulRend, Dash, KIND, REAR_BACK, REAR_UP, Step (+18 more)

### Community 144 - "strikes.rs"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 146 - "State"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "Style"
Cohesion: 0.27
Nodes (6): VOLLEY, Rain, rain_config(), RainDefaults, RainSettings, Style

### Community 148 - ".start"
Cohesion: 0.17
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 149 - "NovaAttack"
Cohesion: 0.40
Nodes (5): PodState, Aim, Grow, Travel, Wait

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 153 - "Phase"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 154 - "mob/effects.rs"
Cohesion: 0.21
Nodes (8): block_display(), Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death()

### Community 155 - "compound"
Cohesion: 0.29
Nodes (7): compound(), set_transformation(), defuse_nbt(), gear_piece(), item_stack(), no_gear_drops(), showpiece_prop()

### Community 158 - ".tick"
Cohesion: 0.29
Nodes (6): bonus_line(), Tier, FinalBoss, MajorBoss, MiniBoss, MobBoss

### Community 160 - "tag"
Cohesion: 0.31
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 162 - ".tick"
Cohesion: 0.25
Nodes (5): QUAKE, LEAPGORE, Leap, LeapDefaults, LeapSettings

### Community 163 - "stomp.rs"
Cohesion: 0.20
Nodes (7): CUE, KIND, Step, Crouch, Done, Fall, Jump

### Community 164 - "summon_helper"
Cohesion: 0.36
Nodes (5): start_death(), item_display(), summon_helper(), tick(), death_burst()

### Community 165 - "Pose"
Cohesion: 0.20
Nodes (3): a_pose_writes_valid_snbt(), floats(), Pose

### Community 167 - "sustain.rs"
Cohesion: 0.36
Nodes (6): Add, adds(), ADDS, forget(), MAX_ADDS, tick()

### Community 168 - ".server_stopping"
Cohesion: 0.22
Nodes (5): forget(), on_item(), tick(), forget(), reset_points()

### Community 169 - "Charge"
Cohesion: 0.43
Nodes (3): Charge, ChargeSettings, lunge_spot()

### Community 170 - "power_map"
Cohesion: 0.29
Nodes (4): forget(), power(), power_map(), set()

### Community 171 - "tick_keystones"
Cohesion: 0.33
Nodes (5): tick_keystones(), is_keystone(), is_keystone(), is_keystone(), is_keystone()

### Community 172 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 174 - "LineDefaults"
Cohesion: 0.33
Nodes (5): LINE, GLACIAL, VERDICT, CINDER, LineDefaults

### Community 177 - "settings"
Cohesion: 0.33
Nodes (6): damage_falls_off_to_the_edge(), full_rate_gives_every_player_a_full_set(), half_rate_shares_out_the_extra(), settings(), the_cap_holds_in_a_crowd(), zero_rate_keeps_the_total_but_never_below_the_minimum()

### Community 180 - "death.rs"
Cohesion: 0.18
Nodes (11): forget(), on_item(), tick(), Burst, BURSTS, bursts(), forget(), glow() (+3 more)

### Community 181 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 182 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 183 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 185 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 186 - "PillarState"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

## Knowledge Gaps
- **183 isolated node(s):** `mod-just-another-bosses`, `Aim`, `Air`, `Stuck`, `Hidden` (+178 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1515 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Attack` to `soul_meteor_barrage.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `session_d/boss.rs`, `Rng`, `skeleton/mod.rs`, `zombie/mod.rs`, `blaze/kit.rs`, `Score`, `health.rs`, `moves.rs`, `Variant`, `Boss`, `hurt`, `bogged/kit.rs`, `Style`, `Step`, `turning_eye.rs`, `starless.rs`, `session_a/attacks.rs`, `guardian.rs`, `Rot`, `Swarm`, `.tick`, `Skeleton`, `ghast.rs`, `health.rs`, `Rng`, `stray/mod.rs`, `Choir`, `files`, `armor.rs`, `PhaseSpec`, `Rot`, `warden/mod.rs`, `Tuning`, `play`, `Tier`, `starless.rs`, `spider.rs`, `creaking.rs`, `Mire`, `endermite.rs`, `EnderDragon`, `void_cascade.rs`, `session_a/rite.rs`, `Values`, `wing_gale.rs`, `fly`, `stray/mod.rs`, `points`, `lattice.rs`, `variant.rs`, `zoglin/mod.rs`, `ender_dragon/effects.rs`, `Watch`, `burrow.rs`, `art.rs`, `Hex`, `sonic_wave.rs`, `sound`, `ender_storm.rs`, `crystal_lance.rs`, `Charge`, `skyfall.rs`, `passive/effects.rs`, `yielding.rs`, `.tick`, `discard_helper`, `finale.rs`, `Frenzied`, `tick_spawning`, `variant.rs`, `Ctx`, `Style`, `.start`, `Settings`, `ServerHost`, `mob/effects.rs`, `compound`, `Verdict`, `Hex`, `Pillager`, `.tick`, `stomp.rs`, `summon_helper`, `Charge`, `Frenzied`, `death.rs`, `.start`?**
  _High betweenness centrality (0.232) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Aim`, `Air` to the rest of the system?**
  _183 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07142857142857142 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Rng` to `soul_meteor_barrage.rs`, `Attack`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `session_d/boss.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `blaze/kit.rs`, `Score`, `moves.rs`, `Variant`, `hurt`, `bogged/kit.rs`, `Style`, `Step`, `turning_eye.rs`, `starless.rs`, `session_a/attacks.rs`, `guardian.rs`, `Rot`, `Cadence`, `MobBoss`, `Swarm`, `.tick`, `ServerHost`, `Skeleton`, `ghast.rs`, `health.rs`, `Rng`, `stray/mod.rs`, `Choir`, `files`, `armor.rs`, `PhaseSpec`, `Rot`, `warden/mod.rs`, `Tuning`, `play`, `Tier`, `starless.rs`, `spider.rs`, `creaking.rs`, `Mire`, `endermite.rs`, `EnderDragon`, `void_cascade.rs`, `session_a/rite.rs`, `Values`, `wing_gale.rs`, `fly`, `stray/mod.rs`, `points`, `lattice.rs`, `variant.rs`, `zoglin/mod.rs`, `ender_dragon/effects.rs`, `Watch`, `burrow.rs`, `art.rs`, `Hex`, `sonic_wave.rs`, `sound`, `ender_storm.rs`, `crystal_lance.rs`, `skyfall.rs`, `yielding.rs`, `.tick`, `discard_helper`, `minis.rs`, `Frenzied`, `tick_spawning`, `variant.rs`, `Ctx`, `Style`, `Settings`, `ServerHost`, `compound`, `Verdict`, `Hex`, `tag`, `Pillager`, `.tick`, `stomp.rs`, `summon_helper`, `Charge`, `Frenzied`, `.start`?**
  _High betweenness centrality (0.122) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `sound()` (e.g. with `.tick()` and `.detonate()`) actually correct?**
  _`sound()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **Should `Attack` be split into smaller, more focused modules?**
  _Cohesion score 0.05142716535433071 - nodes in this community are weakly interconnected._