# Graph Report - jab-s1  (2026-12-21)

## Corpus Check
- 250 files · ~379,748 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 6935 nodes · 22533 edges · 215 communities (199 shown, 16 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 1075 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2dba58b1`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- mob/attacks.rs
- compendium.rs
- tag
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
- guardian/kit.rs
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- husk/mod.rs
- stage.rs
- advancements.rs
- Major bosses
- neutral/rite.rs
- arrow_rain.rs
- souls.rs
- lib.rs
- budget.rs
- P
- flat_dir
- skeleton/mod.rs
- zombie/mod.rs
- phantom/kit.rs
- warden/rebirth.rs
- evoker/kit.rs
- health.rs
- common/fx.rs
- reset_config.sh
- zoglin/mod.rs
- .tick
- Variant
- slime/mod.rs
- EmberLattice
- mob/specials.rs
- compound
- mob/profile.rs
- score
- summoned/specials.rs
- .tick
- summoned/moves.rs
- turning_eye.rs
- passive/attacks.rs
- neutral/boss.rs
- soul_rend.rs
- mob/boss.rs
- mob/rite.rs
- passive/rite.rs
- score
- souls_power.rs
- .tick
- drowned/mod.rs
- Rng
- Score
- RiteShow
- The Corrupted
- passive/boss.rs
- Progress
- Settings
- transition.rs
- Rootsnare
- stomp.rs
- Session A — Hostile Mob Bosses: progress
- cave_spider/mod.rs
- Cue
- Altar
- ground
- warden/mod.rs
- set_solid
- common/rite.rs
- play
- Ctx
- Shape
- starless.rs
- skyhammer.rs
- Mob bosses
- wither_skeleton/mod.rs
- Pattern
- score
- up
- up
- smoke.rs
- Boss
- EnderDragon
- tier
- pylons.rs
- void_cascade.rs
- roll
- shows.rs
- .tick
- wing_gale.rs
- Pattern
- vex/mod.rs
- SoulWhirl
- Glare
- AGENT_COMMS — shared coordination log
- DebtMark
- stray/mod.rs
- Look
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- discard_helper
- Bosses: every ability
- .tick
- .enrage
- common/gate.rs
- Winter
- Boss
- Values
- .tick
- BoneShards
- .tick
- BossAdvancement
- soul_rift.rs
- Mini-bosses
- push.rs
- grudge.rs
- crystal_lance.rs
- circle.rs
- skyfall.rs
- current
- .tick
- Session B progress — hostile-mob bosses
- iron_golem/mod.rs
- passive/effects.rs
- Design
- Prop
- Session C progress — mob bosses
- Voices
- Phase
- EyeOfTheStorm
- ender_storm.rs
- Attack
- guarding_against
- rain.rs
- Step
- common/mod.rs
- Kind
- Hibernate
- PodSpec
- GrudgeBlades
- take.rs
- discard_helper
- Step
- mob/effects.rs
- SorrowBloom
- PhaseSlash
- FlareStep
- S1 redesign notes — caster / spectral batch
- configs
- SunSweep
- Outcome
- CinderRods
- Phase
- sound
- OrbitSpin
- Perch
- SnowQuake
- .tick
- Boss redesign plan
- BlinkBite
- WingGale
- SwoopPass
- BottleToss
- Phase
- Whirlpool
- lerp
- RiteUnbound
- Phase
- Phase
- TotemLeap
- ArrowHail
- Phase
- Mirage
- WitheringVolley
- Phase
- Phase
- GroundedWail
- Phase
- Settings
- .tick
- Phase
- BlizzardAura
- Phase
- P
- State
- activeeffect
- IceArmor
- Sunfall
- forget
- SoulBlade
- ParchedKit
- WinterKit
- tick_keystones
- score
- MarkState
- Phase
- Phase
- Phase
- on_item

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 1256 edges
2. `Rng` - 682 edges
3. `Attack` - 379 edges
4. `Score` - 332 edges
5. `Progress` - 299 edges
6. `up()` - 261 edges
7. `sound()` - 199 edges
8. `lift()` - 192 edges
9. `Cue` - 182 edges
10. `burst()` - 170 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `CALL` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/lattice.rs → src/common/cine/sound.rs
- `ERUPT` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/lattice.rs → src/common/cine/sound.rs
- `SMASH` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/lattice.rs → src/common/cine/sound.rs
- `OPEN` --references--> `Score`  [EXTRACTED]
  src/bosses/parched/debt.rs → src/common/cine/sound.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/bogged/kit.rs -> src/bosses/bogged/moves.rs -> src/bosses/bogged/kit.rs`
- 2-file cycle: `src/bosses/guardian/beam.rs -> src/bosses/guardian/kit.rs -> src/bosses/guardian/beam.rs`
- 2-file cycle: `src/bosses/parched/debt.rs -> src/bosses/parched/kit.rs -> src/bosses/parched/debt.rs`
- 2-file cycle: `src/bosses/parched/kit.rs -> src/bosses/parched/mirage.rs -> src/bosses/parched/kit.rs`
- 2-file cycle: `src/bosses/parched/kit.rs -> src/bosses/parched/shards.rs -> src/bosses/parched/kit.rs`
- 2-file cycle: `src/bosses/parched/kit.rs -> src/bosses/parched/sunsweep.rs -> src/bosses/parched/kit.rs`
- 2-file cycle: `src/bosses/parched/kit.rs -> src/bosses/parched/volley.rs -> src/bosses/parched/kit.rs`
- 2-file cycle: `src/bosses/parched/hail.rs -> src/bosses/parched/kit.rs -> src/bosses/parched/hail.rs`
- 2-file cycle: `src/bosses/polar_bear/frost.rs -> src/bosses/polar_bear/kit.rs -> src/bosses/polar_bear/frost.rs`
- 2-file cycle: `src/bosses/polar_bear/hibernate.rs -> src/bosses/polar_bear/kit.rs -> src/bosses/polar_bear/hibernate.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/bosses/guardian/flash.rs -> src/bosses/guardian/kit.rs -> src/bosses/guardian/flash.rs`
- 2-file cycle: `src/bosses/drowned/anchor.rs -> src/bosses/drowned/kit.rs -> src/bosses/drowned/anchor.rs`

## Communities (215 total, 16 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.11
Nodes (21): BLIZZARD, COLD, CONFIG, Entry, ICE_ARMOR, set_blizzard(), an_older_file_reports_the_settings_it_lacks(), counts_and_ranges_clamp() (+13 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.06
Nodes (30): lift(), points(), burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable() (+22 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (73): a_defeated_boss_shines_and_its_tooltip_shows_its_bonus(), arrow_fill(), BACK_ICON, BACK_SLOT, blank(), block_name(), board_blank(), Book (+65 more)

### Community 4 - "tag"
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
Cohesion: 0.05
Nodes (44): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+36 more)

### Community 14 - "phases.rs"
Cohesion: 0.06
Nodes (53): warden_dig_cooldown(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, color(), DIED (+45 more)

### Community 15 - "guardian/kit.rs"
Cohesion: 0.07
Nodes (26): AIM, apply_effect(), eye_flag(), GLINT, LOCK, LOCKED, PALETTE, RITE_TICKS (+18 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (27): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+19 more)

### Community 17 - "Zombie"
Cohesion: 0.12
Nodes (11): set_immune(), Settings, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+3 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.07
Nodes (25): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+17 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "husk/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL (+7 more)

### Community 21 - "stage.rs"
Cohesion: 0.05
Nodes (52): CONFIG, DROP, OPEN, PETALS, BURST, CONFIG, ECHO, GHOST_BLAST (+44 more)

### Community 22 - "advancements.rs"
Cohesion: 0.07
Nodes (39): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+31 more)

### Community 23 - "Major bosses"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "neutral/rite.rs"
Cohesion: 0.15
Nodes (24): tick(), altar_at(), consume_altar(), forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (8): is_helper(), no_loot(), power(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "budget.rs"
Cohesion: 0.07
Nodes (38): eye(), EYES, is_open(), lock(), refresh_scale(), seal(), ShellGate, Slot (+30 more)

### Community 29 - "P"
Cohesion: 0.06
Nodes (54): Ability, Aura, BladesSpec, BurrowSpec, CageSpec, ClockSpec, ConstructSpec, DeathFx (+46 more)

### Community 30 - "flat_dir"
Cohesion: 0.04
Nodes (39): shape_axis(), UndertowPull, Settings, SweepingBeam, Settings, WatchfulBeam, BlindingFlash, Settings (+31 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (34): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+26 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.04
Nodes (62): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+54 more)

### Community 33 - "phantom/kit.rs"
Cohesion: 0.05
Nodes (48): CONFIG, DOWN_TICKS, IMPACT, KNOCK, OPEN, CONFIG, DOWN_TICKS, IMPACT (+40 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "evoker/kit.rs"
Cohesion: 0.05
Nodes (32): CONFIG, ERUPT, Fang, FangChase, FUSE, OPEN, Settings, TURN (+24 more)

### Community 36 - "health.rs"
Cohesion: 0.12
Nodes (20): refresh_scale(), an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.10
Nodes (25): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), float(), floats(), helper_mob() (+17 more)

### Community 39 - "zoglin/mod.rs"
Cohesion: 0.02
Nodes (128): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+120 more)

### Community 40 - ".tick"
Cohesion: 0.05
Nodes (27): BeamCross, Settings, PhantomCharge, Settings, apply_effect(), ARRIVE, danger(), DEATH (+19 more)

### Community 41 - "Variant"
Cohesion: 0.13
Nodes (11): apply_name(), apply_size(), Settings, State, Attacking, Dead, Idle, Recovering (+3 more)

### Community 42 - "slime/mod.rs"
Cohesion: 0.06
Nodes (47): config_text(), config_text(), config_text(), config_text(), ADVANCEMENT, ALTAR, BROOD_CUE, config_text() (+39 more)

### Community 43 - "EmberLattice"
Cohesion: 0.14
Nodes (10): EmberLattice, Phase, Between, Charge, Done, Settle, plant(), Rod (+2 more)

### Community 44 - "mob/specials.rs"
Cohesion: 0.07
Nodes (16): ChainSpec, OrbitSpec, CageAttack, ChainAttack, ground_center(), ground_of(), offset(), OrbitAttack (+8 more)

### Community 45 - "compound"
Cohesion: 0.11
Nodes (11): helper_nbt(), a_pose_writes_valid_snbt(), block_nbt(), block_states_split_into_name_and_properties(), compound(), floats(), NO_TURN, remove_all() (+3 more)

### Community 46 - "mob/profile.rs"
Cohesion: 0.10
Nodes (35): spawn_display(), Ability, Aura, CageSpec, DeathFx, DebuffSpec, Display, display_id() (+27 more)

### Community 47 - "score"
Cohesion: 0.07
Nodes (24): Aim, Echo, Flight, Settings, WailEcho, ARRIVE, clear_line(), cover_above() (+16 more)

### Community 48 - "summoned/specials.rs"
Cohesion: 0.10
Nodes (20): Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch, launch_source() (+12 more)

### Community 49 - ".tick"
Cohesion: 0.12
Nodes (6): KIT, membrane(), Moonless, PhantomKit, scaled(), Wings

### Community 50 - "summoned/moves.rs"
Cohesion: 0.06
Nodes (22): add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, Leap, LeapSettings (+14 more)

### Community 51 - "turning_eye.rs"
Cohesion: 0.08
Nodes (18): CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK, AFTER (+10 more)

### Community 52 - "passive/attacks.rs"
Cohesion: 0.04
Nodes (61): BladesAttack, BladeState, Aim, Fall, Wait, BurrowAttack, burst(), CageAttack (+53 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.13
Nodes (8): MobBoss, Settings, State, Attacking, Dead, Idle, Transition, clear_size()

### Community 54 - "soul_rend.rs"
Cohesion: 0.07
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 55 - "mob/boss.rs"
Cohesion: 0.09
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 56 - "mob/rite.rs"
Cohesion: 0.14
Nodes (21): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+13 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.16
Nodes (19): Keystone, check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item() (+11 more)

### Community 58 - "score"
Cohesion: 0.04
Nodes (32): ARRIVE, clear_line(), danger(), DEATH, EvokerKit, Halo, hex(), KIT (+24 more)

### Community 59 - "souls_power.rs"
Cohesion: 0.08
Nodes (24): ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER, AGGRO_EVERY, glow() (+16 more)

### Community 60 - ".tick"
Cohesion: 0.16
Nodes (4): Loom, orb(), PearlDoor, clear_boss()

### Community 61 - "drowned/mod.rs"
Cohesion: 0.12
Nodes (15): DEPTH, ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, BILGE_CUE, KIND, MARKER (+7 more)

### Community 62 - "Rng"
Cohesion: 0.05
Nodes (19): windup(), CreakingKit, KIT, KIT, scaled(), Seer, SeerKit, KIT (+11 more)

### Community 63 - "Score"
Cohesion: 0.02
Nodes (140): ARRIVE, BILE, DEATH, FEN_BLAST, MOSS, MUSHROOMS, PALETTE, RITE_FINALE (+132 more)

### Community 64 - "RiteShow"
Cohesion: 0.06
Nodes (11): BlazeKit, Crown, danger(), KIT, WellOfCinders, BoggedKit, FenGivesBack, KIT (+3 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "passive/boss.rs"
Cohesion: 0.09
Nodes (12): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+4 more)

### Community 67 - "Progress"
Cohesion: 0.13
Nodes (27): SonicWave, rise(), ritual_lightning(), tick_spawning(), Progress, Done, Running, dust() (+19 more)

### Community 68 - "Settings"
Cohesion: 0.28
Nodes (3): hit(), Settings, strike_in_air()

### Community 69 - "transition.rs"
Cohesion: 0.10
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 70 - "Rootsnare"
Cohesion: 0.19
Nodes (9): arrow_pose(), Coil, DrowningShot, ground(), near(), Patch, Rootsnare, value() (+1 more)

### Community 71 - "stomp.rs"
Cohesion: 0.20
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "cave_spider/mod.rs"
Cohesion: 0.10
Nodes (17): ABILITIES, ADVANCEMENT, ALTAR, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME (+9 more)

### Community 74 - "Cue"
Cohesion: 0.02
Nodes (136): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+128 more)

### Community 75 - "Altar"
Cohesion: 0.15
Nodes (14): Altar, block_id(), cells_turns_and_board(), check(), KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE (+6 more)

### Community 76 - "ground"
Cohesion: 0.15
Nodes (8): FuseLine, ground(), LastFuse, Mine, Minefield, ShrapnelBloom, Stretch, value()

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (37): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, config_text(), EMERGE_AT, FADE_AT (+29 more)

### Community 78 - "set_solid"
Cohesion: 0.10
Nodes (13): CrossStep, Settings, danger(), ground_at(), hit_disc(), landing(), mark_points(), score() (+5 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.15
Nodes (20): body_at(), Drop, DROPS, drops(), forget(), is_keystone(), MAX_DROPS, MAX_RITUALS (+12 more)

### Community 80 - "play"
Cohesion: 0.05
Nodes (13): EyesInThePale, Heartwood, Knot, CreeperKit, FuseIsLit, KIT, UnlitFuse, shell() (+5 more)

### Community 81 - "Ctx"
Cohesion: 0.03
Nodes (21): draw_tornado(), ground(), square_points(), value(), Brute, Pillager, Ravager, Swarm (+13 more)

### Community 82 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 84 - "skyhammer.rs"
Cohesion: 0.09
Nodes (18): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+10 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "wither_skeleton/mod.rs"
Cohesion: 0.03
Nodes (72): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+64 more)

### Community 87 - "Pattern"
Cohesion: 0.13
Nodes (26): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+18 more)

### Community 88 - "score"
Cohesion: 0.21
Nodes (13): apply_effect(), ARRIVE, danger(), DEATH, hit_disc(), landing(), mark_points(), RITE_FINALE (+5 more)

### Community 89 - "up"
Cohesion: 0.07
Nodes (40): apply_effect(), ARRIVE, danger(), DEATH, ground_at(), hit_disc(), landing(), look_puff() (+32 more)

### Community 90 - "up"
Cohesion: 0.06
Nodes (37): plant(), glint(), ShadowDive, ARRIVE, danger(), daze(), DEATH, descend() (+29 more)

### Community 91 - "smoke.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 92 - "Boss"
Cohesion: 0.19
Nodes (9): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick() (+1 more)

### Community 93 - "EnderDragon"
Cohesion: 0.07
Nodes (35): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+27 more)

### Community 94 - "tier"
Cohesion: 0.05
Nodes (46): BITE, CONFIG, FIZZLE, FIZZLE_TICKS, OPEN, BurrowBite, CONFIG, EMERGE (+38 more)

### Community 95 - "pylons.rs"
Cohesion: 0.08
Nodes (25): HallCurse, Phase, Broken, Channel, Done, Fade, Plant, Settings (+17 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.09
Nodes (18): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+10 more)

### Community 97 - "roll"
Cohesion: 0.04
Nodes (54): AIM, ARRIVE, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, EMBER, FIRE_BLAST (+46 more)

### Community 98 - "shows.rs"
Cohesion: 0.05
Nodes (57): aim(), Cleave, Dart, Dash, discard_on(), glow(), ground(), Hex (+49 more)

### Community 99 - ".tick"
Cohesion: 0.09
Nodes (19): ARRIVE, danger(), DEATH, ground_at(), hit_disc(), landing(), mark_points(), score() (+11 more)

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "Pattern"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 102 - "vex/mod.rs"
Cohesion: 0.03
Nodes (56): RITE, RITE, RITE, RITE, RITE, RITE, RITE, RITES (+48 more)

### Community 104 - "Glare"
Cohesion: 0.18
Nodes (3): bone(), Glare, SunsDue

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "DebtMark"
Cohesion: 0.16
Nodes (10): Arrow, DebtMark, finish(), Phase, Channel, Collect, Done, Settle (+2 more)

### Community 107 - "stray/mod.rs"
Cohesion: 0.05
Nodes (24): LINE, ADVANCEMENT, ALTAR, ARROW, BOW, FIGHT_SCALE, GLACIAL, GLACIAL_CUE (+16 more)

### Community 108 - "Look"
Cohesion: 0.04
Nodes (52): AIM, CURSE, DEEP_BLAST, GLINT, LOCK, LOCKED, PALETTE, PRELUDE_TICKS (+44 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "discard_helper"
Cohesion: 0.05
Nodes (46): annulus(), disc(), display(), ground(), GROUND_DOWN, GROUND_UP, impact(), line() (+38 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - ".tick"
Cohesion: 0.12
Nodes (7): keep_alive(), crystal(), GuardianKit, KIT, scaled(), Shell, TideWard

### Community 114 - ".enrage"
Cohesion: 0.14
Nodes (5): Crier, GhastKit, KIT, scaled(), WellOfTears

### Community 115 - "common/gate.rs"
Cohesion: 0.18
Nodes (16): sample(), DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy() (+8 more)

### Community 116 - "Winter"
Cohesion: 0.18
Nodes (5): ice_armor(), k(), tick(), shard(), Winter

### Community 117 - "Boss"
Cohesion: 0.05
Nodes (38): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+30 more)

### Community 118 - "Values"
Cohesion: 0.15
Nodes (12): Value, Number, Text, Values, effect(), flag(), num(), ticks() (+4 more)

### Community 119 - ".tick"
Cohesion: 0.12
Nodes (7): BreezeKit, GaleGathers, Gyre, gyre_point(), KIT, helix(), later()

### Community 120 - "BoneShards"
Cohesion: 0.17
Nodes (7): ground_at(), BoneShards, Phase, Aim, Done, Settle, Settings

### Community 121 - ".tick"
Cohesion: 0.16
Nodes (8): IceCharge, Phase, Aim, Dash, Done, Settle, Settings, landing()

### Community 122 - "BossAdvancement"
Cohesion: 0.02
Nodes (112): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+104 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.08
Nodes (21): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+13 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "push.rs"
Cohesion: 0.18
Nodes (9): CONFIG, OPEN, Phase, Charge, Done, Settle, PUSH, Settings (+1 more)

### Community 126 - "grudge.rs"
Cohesion: 0.14
Nodes (12): COLLECT, CONFIG, LatchedGrudge, OPEN, Phase, Done, Latch, Settle (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.14
Nodes (12): AFTER, Beam, CONFIG, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT, LANCE_ITEM (+4 more)

### Community 128 - "circle.rs"
Cohesion: 0.18
Nodes (10): CONFIG, CovenCircle, inside_triangle(), OPEN, Phase, Charge, Done, Pulses (+2 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+4 more)

### Community 130 - "current"
Cohesion: 0.05
Nodes (31): CaptainKit, KIT, scaled(), AncientKit, KIT, scaled(), Settings, Settings (+23 more)

### Community 131 - ".tick"
Cohesion: 0.19
Nodes (7): Phase, Between, Done, Exit, Settle, RiftStep, Settings

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "iron_golem/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CAGE_CUE, CHARGE_CUE, KIND, MARKER, NAME (+5 more)

### Community 134 - "passive/effects.rs"
Cohesion: 0.20
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "Prop"
Cohesion: 0.03
Nodes (69): anchor_prop(), AnchorToss, CONFIG, HOOK, OPEN, Phase, Aim, Done (+61 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.14
Nodes (13): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), One name per boss (0.2.4, branch `session-c-one-name`), Only remaining item (+5 more)

### Community 138 - "Voices"
Cohesion: 0.22
Nodes (6): Heartbeat, PaleGrove, Rootsquares, Square, Stillbreak, Voices

### Community 139 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Dash, Done, Settle, Step

### Community 140 - "EyeOfTheStorm"
Cohesion: 0.16
Nodes (7): Cyclone, CycloneLanes, Downburst, EyeOfTheStorm, GaleCrescents, ground(), value()

### Community 141 - "ender_storm.rs"
Cohesion: 0.16
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 142 - "Attack"
Cohesion: 0.09
Nodes (20): BilgeBurst, BURST, CONFIG, OPEN, Phase, Aim, Done, Settle (+12 more)

### Community 143 - "guarding_against"
Cohesion: 0.05
Nodes (28): CONFIG, horizontal(), LOCK, WALL, Settings, SoulRend, Dash, KIND (+20 more)

### Community 144 - "rain.rs"
Cohesion: 0.22
Nodes (7): CONFIG, Drop, IMPACT, OPEN, Settings, SorrowRain, SPLASH

### Community 145 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 146 - "common/mod.rs"
Cohesion: 0.13
Nodes (16): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take(), DAMAGE_SHARE (+8 more)

### Community 147 - "Kind"
Cohesion: 0.04
Nodes (113): BRASS, CONFIG, OPEN, SURGE, CONFIG, FIRE, OPEN, CONFIG (+105 more)

### Community 148 - "Hibernate"
Cohesion: 0.18
Nodes (8): finish(), Hibernate, Phase, Done, Settle, Sleep, Wake, Settings

### Community 149 - "PodSpec"
Cohesion: 0.40
Nodes (5): PodState, Aim, Grow, Travel, Wait

### Community 150 - "GrudgeBlades"
Cohesion: 0.16
Nodes (8): Flight, GrudgeBlades, Phase, Cast, Done, Gap, Settle, Settings

### Community 151 - "take.rs"
Cohesion: 0.18
Nodes (10): CONFIG, ERUPT, Mark, OPEN, Phase, Aim, Done, Settle (+2 more)

### Community 152 - "discard_helper"
Cohesion: 0.05
Nodes (22): forget(), SoulTether, tick_deaths(), discard_helper(), tick(), Burst, BURSTS, bursts() (+14 more)

### Community 153 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 154 - "mob/effects.rs"
Cohesion: 0.21
Nodes (6): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER

### Community 155 - "SorrowBloom"
Cohesion: 0.19
Nodes (7): Bloom, BloomPhase, Beat, Petals, Drop, Settings, SorrowBloom

### Community 156 - "PhaseSlash"
Cohesion: 0.18
Nodes (7): Phase, Done, Prep, Settle, Window, PhaseSlash, Settings

### Community 157 - "FlareStep"
Cohesion: 0.21
Nodes (4): FlareStep, Step, Hidden, Out

### Community 158 - "S1 redesign notes — caster / spectral batch"
Cohesion: 0.12
Nodes (16): Blaze — Cinder Blaze (1 phase, size 1.67 → 3.0 blocks; mob brain, already on a bespoke `kit`), Bogged — Bogged Archer (1 phase, size 1.51 → 3.0 blocks; mob brain, already on a bespoke `kit`), Drowned — The Drowned Captain (1 phase, size 1.54 → 3.0 blocks; neutral brain with `kit: Some(&KIT)`), Elder Guardian — Ancient Guardian (mini-boss, 2 phases 25/75 kept, size 5.6 → 4.8 blocks; mob brain with `kit` + Prelude), Enderman — The Rift Seer (1 phase, size 1.21 → 3.5 blocks; neutral brain with `kit: Some(&KIT)`), Endermite — Pearl Endermite (1 phase, size 4.5 → 1.35 blocks; mob brain with `kit`), Evoker — Rift Evoker (2 phases, size 1.74 → 3.4 blocks), Ghast — Wailing Ghast (1 phase, size 1.75 → 7.0 blocks) (+8 more)

### Community 159 - "configs"
Cohesion: 0.16
Nodes (7): configs(), configs(), configs(), file_names_round_trip(), file_of(), name_of(), load_config()

### Community 160 - "SunSweep"
Cohesion: 0.18
Nodes (7): Phase, Done, Settle, Sweep, Settings, SunMark, SunSweep

### Community 161 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 162 - "CinderRods"
Cohesion: 0.17
Nodes (7): CinderRods, Flight, Aim, Air, Stuck, Rod, Settings

### Community 163 - "Phase"
Cohesion: 0.33
Nodes (6): Phase, Done, Fizzle, Fuse, Rush, Settle

### Community 164 - "sound"
Cohesion: 0.09
Nodes (20): shard(), exhausted(), fly(), height(), land(), SoulMeteorBarrage, Spot, summon_meteor() (+12 more)

### Community 165 - "OrbitSpin"
Cohesion: 0.18
Nodes (7): OrbitSpin, Phase, Done, Settle, Spin, Wind, Settings

### Community 166 - "Perch"
Cohesion: 0.17
Nodes (8): Perch, Phase, Dive, Done, Down, Hover, Settle, Settings

### Community 167 - "SnowQuake"
Cohesion: 0.17
Nodes (7): ground_at(), Phase, Aim, Done, Settle, Settings, SnowQuake

### Community 168 - ".tick"
Cohesion: 0.21
Nodes (5): add(), lerp(), orbit(), Rebirth, smooth()

### Community 170 - "BlinkBite"
Cohesion: 0.18
Nodes (7): BlinkBite, Phase, Aim, Done, Fizzle, Settle, Settings

### Community 171 - "WingGale"
Cohesion: 0.18
Nodes (7): Phase, Done, Down, Gather, Settle, Settings, WingGale

### Community 172 - "SwoopPass"
Cohesion: 0.18
Nodes (7): Phase, Aim, Dash, Done, Settle, Settings, SwoopPass

### Community 173 - "BottleToss"
Cohesion: 0.24
Nodes (5): Aim, BottleToss, Flight, Pool, Settings

### Community 174 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, Aim, Done, Settle

### Community 177 - "Whirlpool"
Cohesion: 0.18
Nodes (7): Phase, Done, Mark, Settle, Whirl, Settings, Whirlpool

### Community 180 - "lerp"
Cohesion: 0.09
Nodes (23): BlinkStrike, Phase, Aim, Beat, Done, Settle, Settings, apply_effect() (+15 more)

### Community 181 - "RiteUnbound"
Cohesion: 0.27
Nodes (3): Fang, RiteUnbound, Settings

### Community 182 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Aim, Back, BackAim, Done, Out, Settle

### Community 183 - "Phase"
Cohesion: 0.29
Nodes (6): Phase, Channel, Done, Flight, Settle, Spoil

### Community 184 - "TotemLeap"
Cohesion: 0.20
Nodes (6): Phase, Aim, Beat, Done, Settings, TotemLeap

### Community 185 - "ArrowHail"
Cohesion: 0.20
Nodes (6): ArrowHail, Phase, Aim, Done, Settle, Settings

### Community 186 - "Phase"
Cohesion: 0.33
Nodes (6): Phase, Done, Down, Hover, Settle, Sky

### Community 187 - "Mirage"
Cohesion: 0.20
Nodes (6): Mirage, Phase, Done, Flash, Settle, Settings

### Community 188 - "WitheringVolley"
Cohesion: 0.23
Nodes (4): Aim, Flight, Settings, WitheringVolley

### Community 189 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Aim, Dash, Done, Settle

### Community 190 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Charge, Done, Settle, Sweep

### Community 191 - "GroundedWail"
Cohesion: 0.17
Nodes (7): GroundedWail, Phase, Done, Grounded, Settle, Wail, Settings

### Community 192 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Burst, Done, Settle, Wind

### Community 193 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 194 - ".tick"
Cohesion: 0.33
Nodes (6): add(), is_player(), danger(), hit_disc(), mark_points(), warn_sound()

### Community 195 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, Charge, Done, Settle

### Community 196 - "BlizzardAura"
Cohesion: 0.20
Nodes (7): BlizzardAura, BlizzardPhase, Done, Settle, Storm, Wind, BlizzardSettings

### Community 197 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, Aim, Done, Roll

### Community 199 - "State"
Cohesion: 0.67
Nodes (3): State, Armed, Arming

### Community 200 - "activeeffect"
Cohesion: 0.29
Nodes (3): Burrow, CUE, Settings

### Community 201 - "IceArmor"
Cohesion: 0.24
Nodes (6): ArmorPhase, Coat, Done, Up, ArmorSettings, IceArmor

### Community 203 - "forget"
Cohesion: 0.25
Nodes (3): clear_blizzard(), forget(), set_ice_armor()

### Community 205 - "ParchedKit"
Cohesion: 0.25
Nodes (3): KIT, ParchedKit, scaled()

### Community 206 - "WinterKit"
Cohesion: 0.29
Nodes (3): KIT, scaled(), WinterKit

### Community 207 - "tick_keystones"
Cohesion: 0.33
Nodes (5): tick_keystones(), is_keystone(), is_keystone(), is_keystone(), is_keystone()

### Community 209 - "score"
Cohesion: 0.40
Nodes (5): ARRIVE, DEATH, RISE, score(), TURN

### Community 210 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 211 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, Done, Pull, Settle

### Community 212 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, Charge, Done, Recoil

### Community 213 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, After, Charge, Done

## Knowledge Gaps
- **384 isolated node(s):** `Charge`, `Between`, `Settle`, `Done`, `Sigil` (+379 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1881 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `config.rs`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `tag`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `guardian/kit.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `stage.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `budget.rs`, `flat_dir`, `skeleton/mod.rs`, `zombie/mod.rs`, `phantom/kit.rs`, `evoker/kit.rs`, `health.rs`, `zoglin/mod.rs`, `.tick`, `Variant`, `slime/mod.rs`, `EmberLattice`, `mob/specials.rs`, `mob/profile.rs`, `score`, `summoned/specials.rs`, `.tick`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `soul_rend.rs`, `mob/boss.rs`, `score`, `souls_power.rs`, `.tick`, `Rng`, `Score`, `RiteShow`, `passive/boss.rs`, `Progress`, `Settings`, `transition.rs`, `Rootsnare`, `stomp.rs`, `Cue`, `ground`, `warden/mod.rs`, `set_solid`, `play`, `starless.rs`, `skyhammer.rs`, `wither_skeleton/mod.rs`, `score`, `up`, `up`, `smoke.rs`, `EnderDragon`, `tier`, `pylons.rs`, `void_cascade.rs`, `roll`, `shows.rs`, `.tick`, `wing_gale.rs`, `vex/mod.rs`, `SoulWhirl`, `Glare`, `DebtMark`, `stray/mod.rs`, `Look`, `discard_helper`, `.tick`, `.enrage`, `Winter`, `Boss`, `.tick`, `BoneShards`, `.tick`, `soul_rift.rs`, `push.rs`, `grudge.rs`, `crystal_lance.rs`, `circle.rs`, `skyfall.rs`, `current`, `.tick`, `passive/effects.rs`, `Prop`, `EyeOfTheStorm`, `ender_storm.rs`, `Attack`, `guarding_against`, `rain.rs`, `Kind`, `Hibernate`, `take.rs`, `discard_helper`, `mob/effects.rs`, `SorrowBloom`, `PhaseSlash`, `FlareStep`, `SunSweep`, `CinderRods`, `sound`, `SnowQuake`, `BottleToss`, `lerp`, `RiteUnbound`, `TotemLeap`, `ArrowHail`, `Mirage`, `WitheringVolley`, `.tick`, `BlizzardAura`, `P`, `activeeffect`, `IceArmor`, `Sunfall`, `forget`, `SoulBlade`, `ParchedKit`, `WinterKit`?**
  _High betweenness centrality (0.277) - this node is a cross-community bridge._
- **What connects `Charge`, `Between`, `Settle` to the rest of the system?**
  _384 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11330049261083744 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Rng` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `tag`, `soul_tether.rs`, `wither/mod.rs`, `guardian/kit.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `stage.rs`, `arrow_rain.rs`, `budget.rs`, `flat_dir`, `skeleton/mod.rs`, `zombie/mod.rs`, `phantom/kit.rs`, `evoker/kit.rs`, `zoglin/mod.rs`, `.tick`, `Variant`, `slime/mod.rs`, `EmberLattice`, `mob/specials.rs`, `mob/profile.rs`, `score`, `summoned/specials.rs`, `.tick`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `soul_rend.rs`, `mob/boss.rs`, `mob/rite.rs`, `score`, `souls_power.rs`, `.tick`, `Score`, `RiteShow`, `passive/boss.rs`, `Progress`, `transition.rs`, `Rootsnare`, `stomp.rs`, `Cue`, `ground`, `warden/mod.rs`, `set_solid`, `play`, `Ctx`, `starless.rs`, `skyhammer.rs`, `wither_skeleton/mod.rs`, `score`, `up`, `up`, `smoke.rs`, `EnderDragon`, `tier`, `void_cascade.rs`, `roll`, `shows.rs`, `.tick`, `wing_gale.rs`, `vex/mod.rs`, `SoulWhirl`, `Glare`, `DebtMark`, `stray/mod.rs`, `Look`, `discard_helper`, `.tick`, `.enrage`, `Winter`, `Boss`, `.tick`, `BoneShards`, `.tick`, `soul_rift.rs`, `push.rs`, `grudge.rs`, `crystal_lance.rs`, `circle.rs`, `skyfall.rs`, `current`, `.tick`, `Prop`, `EyeOfTheStorm`, `ender_storm.rs`, `Attack`, `guarding_against`, `rain.rs`, `common/mod.rs`, `Kind`, `Hibernate`, `take.rs`, `discard_helper`, `SorrowBloom`, `PhaseSlash`, `FlareStep`, `SunSweep`, `CinderRods`, `sound`, `SnowQuake`, `BottleToss`, `lerp`, `TotemLeap`, `ArrowHail`, `Mirage`, `WitheringVolley`, `.tick`, `BlizzardAura`, `activeeffect`, `IceArmor`, `Sunfall`, `forget`, `SoulBlade`, `ParchedKit`, `WinterKit`?**
  _High betweenness centrality (0.125) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06554621848739496 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `tag`, `soul_tether.rs`, `wither/mod.rs`, `guardian/kit.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `stage.rs`, `arrow_rain.rs`, `flat_dir`, `skeleton/mod.rs`, `zombie/mod.rs`, `phantom/kit.rs`, `evoker/kit.rs`, `zoglin/mod.rs`, `.tick`, `Variant`, `slime/mod.rs`, `EmberLattice`, `mob/specials.rs`, `mob/profile.rs`, `score`, `summoned/specials.rs`, `.tick`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `soul_rend.rs`, `mob/boss.rs`, `score`, `souls_power.rs`, `Rng`, `Score`, `RiteShow`, `passive/boss.rs`, `Progress`, `Rootsnare`, `stomp.rs`, `Cue`, `ground`, `warden/mod.rs`, `set_solid`, `play`, `Ctx`, `starless.rs`, `skyhammer.rs`, `wither_skeleton/mod.rs`, `up`, `up`, `smoke.rs`, `EnderDragon`, `tier`, `pylons.rs`, `void_cascade.rs`, `roll`, `shows.rs`, `.tick`, `wing_gale.rs`, `vex/mod.rs`, `SoulWhirl`, `DebtMark`, `stray/mod.rs`, `Look`, `discard_helper`, `.tick`, `.enrage`, `.tick`, `BoneShards`, `.tick`, `push.rs`, `grudge.rs`, `crystal_lance.rs`, `circle.rs`, `skyfall.rs`, `current`, `.tick`, `Prop`, `Voices`, `EyeOfTheStorm`, `ender_storm.rs`, `guarding_against`, `rain.rs`, `Kind`, `Hibernate`, `GrudgeBlades`, `take.rs`, `discard_helper`, `SorrowBloom`, `PhaseSlash`, `FlareStep`, `SunSweep`, `CinderRods`, `sound`, `OrbitSpin`, `Perch`, `SnowQuake`, `BlinkBite`, `WingGale`, `SwoopPass`, `BottleToss`, `Whirlpool`, `lerp`, `RiteUnbound`, `TotemLeap`, `ArrowHail`, `Mirage`, `WitheringVolley`, `GroundedWail`, `BlizzardAura`, `activeeffect`, `IceArmor`, `Sunfall`, `SoulBlade`, `ParchedKit`, `WinterKit`?**
  _High betweenness centrality (0.099) - this node is a cross-community bridge._
- **Should `mob/attacks.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06143063285920429 - nodes in this community are weakly interconnected._