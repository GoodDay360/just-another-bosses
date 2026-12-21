# Graph Report - jab-s3  (2026-12-21)

## Corpus Check
- 251 files · ~341,016 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 6393 nodes · 19643 edges · 222 communities (191 shown, 31 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 516 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e2f00835`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- fuse.rs
- soul_meteor_barrage.rs
- discard_helper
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
- Shockwave
- guarding_against
- advancements.rs
- Major bosses
- neutral/rite.rs
- arrow_rain.rs
- souls.rs
- lib.rs
- budget.rs
- P
- shape.rs
- skeleton/mod.rs
- zombie/mod.rs
- tier
- warden/rebirth.rs
- sound.rs
- health.rs
- common/fx.rs
- reset_config.sh
- zoglin/mod.rs
- cave_spider/mod.rs
- shows.rs
- variant.rs
- sound.rs
- wither_skeleton/mod.rs
- hurt
- mob/profile.rs
- .tick
- summoned/specials.rs
- draw
- summoned/moves.rs
- zombie_villager/mod.rs
- passive/attacks.rs
- neutral/boss.rs
- Ctx
- mob/boss.rs
- mob/rite.rs
- passive/rite.rs
- discard_on
- ender_dragon/mod.rs
- neutrals.rs
- drowned/mod.rs
- Look
- PaleGrove
- magma_cube/split.rs
- The Corrupted
- passive/boss.rs
- lift
- Presence
- transition.rs
- stray/mod.rs
- stomp.rs
- Session A — Hostile Mob Bosses: progress
- Cue
- snow_golem/mod.rs
- Altar
- config_text
- warden/mod.rs
- crumble.rs
- common/rite.rs
- copper_golem/aim.rs
- sound
- Shape
- config.rs
- slime/mod.rs
- Mob bosses
- Brain
- alpha_howl.rs
- piglin_brute/mod.rs
- .tick
- up
- Prop
- on_item
- EnderDragon
- armor.rs
- witch/mod.rs
- seed_pods.rs
- Flight
- aim
- venom.rs
- skyfall.rs
- windup
- vex/mod.rs
- crystal_guard.rs
- stray/aim.rs
- AGENT_COMMS — shared coordination log
- BladesAttack
- Pattern
- neutral/attacks.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- ender_dragon/effects.rs
- Bosses: every ability
- tick_keystones
- storm.rs
- gate.rs
- points
- promote.rs
- speech.rs
- cave_spider/aim.rs
- silverfish/mod.rs
- sonic_wave.rs
- PhaseSpec
- soul_rift.rs
- Mini-bosses
- .tick
- spider/mod.rs
- Phase
- Pattern
- S3 redesign notes — first tranche (stray, spider, pillager)
- current
- piglin/mod.rs
- Session B progress — hostile-mob bosses
- Rng
- passive/effects.rs
- Design
- SoulWhirl
- Session C progress — mob bosses
- minis.rs
- Watch
- Score
- pack_circle.rs
- Devour
- .tick
- Step
- kills.rs
- Magma
- yielding.rs
- MarkState
- Sludge
- Pounce
- pillager/aim.rs
- Step
- mob/effects.rs
- Nest
- body_slam.rs
- compound
- roll.rs
- enderman/mod.rs
- silverfish/aim.rs
- spider/pounce.rs
- PowderKeg
- SoulBlade
- ceiling_drop.rs
- ground
- silverfish/dash.rs
- bounce.rs
- absorb_pull.rs
- Boss redesign plan
- HornCall
- pillager/volley.rs
- snow_golem/aim.rs
- WebLine
- Boss redesign — live progress (resume state)
- Widow
- mire.rs
- ice_lance.rs
- Snowman
- arc_discharge.rs
- RiteShow
- bell_toll.rs
- hour_hand.rs
- burrow_dig.rs
- whiteout.rs
- Pillager
- PillarState
- web_snare.rs
- common/mod.rs
- death.rs
- .tick
- toxic_veil.rs
- lava_pool.rs
- Smoke
- Rootkeeper
- sentinels.rs
- Values
- Brute
- eruption.rs
- slime_wave.rs
- web_burst.rs
- .tick
- vanish.rs
- Move
- stray/second_wind.rs
- StoneHide
- Tier
- State
- MoltenCore
- LeapAttack
- VolleyAttack
- Sunfall
- BroodSac
- RimeField
- OrbitAttack
- quiver
- EggSacs
- blade_rotation

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 1159 edges
2. `Rng` - 660 edges
3. `Attack` - 362 edges
4. `Score` - 342 edges
5. `Progress` - 284 edges
6. `Cue` - 205 edges
7. `sound()` - 183 edges
8. `lift()` - 181 edges
9. `burst()` - 164 edges
10. `Kind` - 159 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `CALL` --references--> `Score`  [EXTRACTED]
  src/bosses/copper_golem/arc_discharge.rs → src/common/cine/sound.rs
- `ZAP` --references--> `Score`  [EXTRACTED]
  src/bosses/copper_golem/arc_discharge.rs → src/common/cine/sound.rs
- `ARC_BLAST` --references--> `Blast`  [EXTRACTED]
  src/bosses/copper_golem/arc_discharge.rs → src/common/cine/impact.rs
- `CALL` --references--> `Score`  [EXTRACTED]
  src/bosses/copper_golem/bell_toll.rs → src/common/cine/sound.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`
- 2-file cycle: `src/bosses/bogged/kit.rs -> src/bosses/bogged/moves.rs -> src/bosses/bogged/kit.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 3-file cycle: `src/bosses/pillager/mark.rs -> src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/bosses/pillager/mark.rs`

## Communities (222 total, 31 thin omitted)

### Community 0 - "fuse.rs"
Cohesion: 0.09
Nodes (23): blast_damage(), blast_radius(), cfg(), charge(), charge_ticks(), ensure(), Event, Detonated (+15 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (40): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+32 more)

### Community 2 - "discard_helper"
Cohesion: 0.06
Nodes (37): discard_helper(), points(), burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable() (+29 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (72): a_defeated_boss_shines_and_its_tooltip_shows_its_bonus(), arrow_fill(), BACK_ICON, BACK_SLOT, blank(), block_name(), board_blank(), Book (+64 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.08
Nodes (20): ADVANCEMENT, ALTAR, ARMOR, BOW, GEAR, KIND, NAME, PHASE (+12 more)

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
Nodes (25): CALL, CONFIG, ground(), GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (39): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+31 more)

### Community 14 - "phases.rs"
Cohesion: 0.05
Nodes (53): CreakingKit, KIT, a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX (+45 more)

### Community 15 - "mob/specials.rs"
Cohesion: 0.09
Nodes (11): ChainSpec, PillarSpec, PoolSpec, CageAttack, ChainAttack, ground_center(), ground_of(), offset() (+3 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.12
Nodes (10): set_immune(), Settings, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+2 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "Shockwave"
Cohesion: 0.06
Nodes (36): BURST, CALL, CONFIG, CORE_BLAST, BURST, CALL, CONFIG, ROOT_BLAST (+28 more)

### Community 21 - "guarding_against"
Cohesion: 0.04
Nodes (44): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+36 more)

### Community 22 - "advancements.rs"
Cohesion: 0.09
Nodes (35): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+27 more)

### Community 23 - "Major bosses"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "neutral/rite.rs"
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
Nodes (8): is_boss(), power(), BossKey, is_player(), Mod, MOD_ID, SWEEP_EVERY, Tracker

### Community 28 - "budget.rs"
Cohesion: 0.06
Nodes (38): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+30 more)

### Community 29 - "P"
Cohesion: 0.06
Nodes (57): Kind, Physical, Soul, Ability, Aura, BladesSpec, BurrowSpec, CageSpec (+49 more)

### Community 30 - "shape.rs"
Cohesion: 0.10
Nodes (33): CinderRods, Rod, square_points(), lane_points(), lane_points(), a_crack_keeps_its_ends(), add(), ahead() (+25 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (34): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+26 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (57): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+49 more)

### Community 33 - "tier"
Cohesion: 0.03
Nodes (64): ADVANCEMENT, ALTAR, KIND, NAME, PROFILE, TITLE, ARRIVE, DEATH (+56 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "sound.rs"
Cohesion: 0.09
Nodes (17): Queue, CONFIG, DRAW, Flying, FrostShot, LOOSE, REFIT, BURST (+9 more)

### Community 36 - "health.rs"
Cohesion: 0.13
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count() (+10 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.14
Nodes (20): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), helpers(), HELPERS, is_fx() (+12 more)

### Community 39 - "zoglin/mod.rs"
Cohesion: 0.03
Nodes (75): RITE, TRIBUTE, RITE, ADVANCEMENT, ALTAR, BELLOW_CUE, CHARGE_CUE, EARTHBREAK (+67 more)

### Community 40 - "cave_spider/mod.rs"
Cohesion: 0.05
Nodes (37): ABILITIES, ADVANCEMENT, ALTAR, ARRIVE, BITE_CUE, DEATH, DEATH_BLAST, DROP_CUE (+29 more)

### Community 41 - "shows.rs"
Cohesion: 0.08
Nodes (24): Boxed, Bug, BUG_FUSE, BUG_LIFE, BUG_SPEED, CONE_HALF_ANGLE, CORE_TICKS, CROSS_HALF_WIDTH (+16 more)

### Community 42 - "variant.rs"
Cohesion: 0.06
Nodes (47): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+39 more)

### Community 43 - "sound.rs"
Cohesion: 0.03
Nodes (48): CALL, CONFIG, SNAP, SWEEP, VenomBite, CONFIG, LOOSE, SPIT (+40 more)

### Community 44 - "wither_skeleton/mod.rs"
Cohesion: 0.07
Nodes (24): WAR_CRY, BELLOW, WAIL, QUAKE, ADVANCEMENT, ALTAR, CINDER_CUE, CLEAVE_CUE (+16 more)

### Community 45 - "hurt"
Cohesion: 0.21
Nodes (13): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), ring() (+5 more)

### Community 46 - "mob/profile.rs"
Cohesion: 0.11
Nodes (31): Ability, Aura, CageSpec, DeathFx, DebuffSpec, Display, display_id(), GearPiece (+23 more)

### Community 47 - ".tick"
Cohesion: 0.13
Nodes (6): BreezeKit, GaleGathers, Gyre, gyre_point(), KIT, helix()

### Community 48 - "summoned/specials.rs"
Cohesion: 0.08
Nodes (25): BLADES, FLASKS, OVERBOIL, PLAGUE, Drop, flat_distance(), hit(), HIT_HEIGHT (+17 more)

### Community 49 - "draw"
Cohesion: 0.06
Nodes (28): AIM, circle_points(), ground(), LOCKED, near(), PALETTE, value(), FAST (+20 more)

### Community 50 - "summoned/moves.rs"
Cohesion: 0.06
Nodes (26): LEAPGORE, add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, discard() (+18 more)

### Community 51 - "zombie_villager/mod.rs"
Cohesion: 0.07
Nodes (22): CHARGE, CHARGE, GORE, ADVANCEMENT, ALTAR, CALL_CUE, DIRT, EMERALD (+14 more)

### Community 52 - "passive/attacks.rs"
Cohesion: 0.06
Nodes (24): BurrowAttack, CageAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, DebuffAttack, FissureAttack (+16 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.09
Nodes (17): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), AGGRO_EVERY, glow(), is_player() (+9 more)

### Community 54 - "Ctx"
Cohesion: 0.07
Nodes (13): hang_point(), bite(), ground(), value(), lay_slow(), size_one(), circle_points(), lay() (+5 more)

### Community 55 - "mob/boss.rs"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 56 - "mob/rite.rs"
Cohesion: 0.14
Nodes (21): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+13 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.16
Nodes (19): Keystone, check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item() (+11 more)

### Community 59 - "ender_dragon/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, BOSS_CONFIG, BREATH_CUE, CRYSTAL_GUARD_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_RADIUS, FIRST_COOLDOWN (+12 more)

### Community 60 - "neutrals.rs"
Cohesion: 0.13
Nodes (13): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick(), Add (+5 more)

### Community 61 - "drowned/mod.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME (+6 more)

### Community 62 - "Look"
Cohesion: 0.04
Nodes (60): AIM, ARRIVE, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, EMBER, FIRE_BLAST (+52 more)

### Community 63 - "PaleGrove"
Cohesion: 0.27
Nodes (5): Heartbeat, PaleGrove, Rootsquares, Square, Stillbreak

### Community 64 - "magma_cube/split.rs"
Cohesion: 0.07
Nodes (16): BURST, CALL, CONFIG, Split, AddList, ANSWER, Call, CALL (+8 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "passive/boss.rs"
Cohesion: 0.10
Nodes (12): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+4 more)

### Community 67 - "lift"
Cohesion: 0.18
Nodes (22): lift(), Progress, Done, Running, dust_points(), line(), ring(), discard() (+14 more)

### Community 68 - "Presence"
Cohesion: 0.07
Nodes (8): KIT, Stalker, StalkerKit, Alpha, KIT, WolfKit, Mood, Presence

### Community 69 - "transition.rs"
Cohesion: 0.07
Nodes (25): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+17 more)

### Community 70 - "stray/mod.rs"
Cohesion: 0.06
Nodes (30): ADVANCEMENT, ALTAR, ARRIVE, ARROW, CROSSBOW, DEATH, FIGHT_SCALE, is_marked() (+22 more)

### Community 71 - "stomp.rs"
Cohesion: 0.20
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "Cue"
Cohesion: 0.02
Nodes (129): PHASE, ABILITIES, CUE_CAGE, CUE_CALL, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL (+121 more)

### Community 74 - "snow_golem/mod.rs"
Cohesion: 0.02
Nodes (75): ABILITIES, ADVANCEMENT, ALTAR, CopperKit, CUE_ARC, CUE_BELL, CUE_HAND, CUE_PULL (+67 more)

### Community 75 - "Altar"
Cohesion: 0.14
Nodes (15): every_altar_is_valid_its_own_and_reachable_before_the_end(), Altar, block_id(), cells_turns_and_board(), check(), KEYSTONE_NOTE, MAX_PLACED, offering_at() (+7 more)

### Community 76 - "config_text"
Cohesion: 0.22
Nodes (20): config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text() (+12 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (37): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+29 more)

### Community 78 - "crumble.rs"
Cohesion: 0.20
Nodes (8): CALL, CONFIG, CRACK, Crumble, CRUMBLE_BLAST, GIVE, SECOND, Stage1

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (19): body_at(), Drop, DROPS, drops(), forget(), is_keystone(), MAX_DROPS, MAX_RITUALS (+11 more)

### Community 80 - "copper_golem/aim.rs"
Cohesion: 0.29
Nodes (7): AIM, ground(), LOCKED, near(), PALETTE, sector_points(), windup()

### Community 81 - "sound"
Cohesion: 0.05
Nodes (40): exhausted(), rise(), land(), spend_souls(), summon_meteor(), SoulRift, star_nbt(), shield_stack() (+32 more)

### Community 82 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "config.rs"
Cohesion: 0.13
Nodes (24): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), CURRENT, file_names_round_trip(), file_of(), load(), lock() (+16 more)

### Community 84 - "slime/mod.rs"
Cohesion: 0.10
Nodes (18): ADVANCEMENT, ALTAR, ARRIVE, DEATH, DEATH_BLAST, FIGHT_SCALE, GROWTH_ID, is_marked() (+10 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "Brain"
Cohesion: 0.04
Nodes (10): Ravager, Summons, Verdict, Hex, Oath, Frenzied, Rot, summon_adds() (+2 more)

### Community 87 - "alpha_howl.rs"
Cohesion: 0.19
Nodes (9): AlphaHowl, CALL, CONFIG, Phase, Rush, Swell, Tail, RELEASE (+1 more)

### Community 88 - "piglin_brute/mod.rs"
Cohesion: 0.08
Nodes (22): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE (+14 more)

### Community 89 - ".tick"
Cohesion: 0.10
Nodes (28): Anchor, ANCHORS, break_anchor(), exists(), HITBOX, Perch, perch_cut(), push_add() (+20 more)

### Community 90 - "up"
Cohesion: 0.08
Nodes (18): Crown, shape_axis(), Shroud, circle_points(), Heartwood, circle_points(), circle_points(), circle_points() (+10 more)

### Community 91 - "Prop"
Cohesion: 0.03
Nodes (73): ARRIVE, BILE, DEATH, FEN_BLAST, MOSS, MUSHROOMS, PALETTE, RITE_FINALE (+65 more)

### Community 92 - "on_item"
Cohesion: 0.20
Nodes (6): forget(), on_item(), tick(), forget_rites(), forget(), reset_points()

### Community 93 - "EnderDragon"
Cohesion: 0.19
Nodes (3): Anchor, EnderDragon, Settings

### Community 94 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 95 - "witch/mod.rs"
Cohesion: 0.08
Nodes (21): IRE, ADVANCEMENT, ALTAR, COVEN_CUE, FIGHT_SCALE, FLASKS_CUE, HEX, HEX_CUE (+13 more)

### Community 96 - "seed_pods.rs"
Cohesion: 0.11
Nodes (14): CALL, CONFIG, MagnetPull, Phase, Charge, Pull, Tail, PULL (+6 more)

### Community 97 - "Flight"
Cohesion: 0.50
Nodes (4): Flight, Aim, Air, Stuck

### Community 98 - "aim"
Cohesion: 0.18
Nodes (17): aim(), mark(), Anchor, Blink, Bloom, Cage, Collapse, Cone (+9 more)

### Community 99 - "venom.rs"
Cohesion: 0.06
Nodes (36): BURST_DAMAGE, clean(), DECAY_TICKS, give_back(), halo_point(), lay_weak(), MAX_CHARGES, QUEUE (+28 more)

### Community 100 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 101 - "windup"
Cohesion: 0.11
Nodes (17): arrow_pose(), DrowningShot, Falling, FenRain, ground(), Lane, near(), Rootsnare (+9 more)

### Community 102 - "vex/mod.rs"
Cohesion: 0.05
Nodes (41): SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, ADVANCEMENT, ALTAR (+33 more)

### Community 103 - "crystal_guard.rs"
Cohesion: 0.10
Nodes (14): AFTER, CONFIG, CrystalGuard, KIND, LOCK, Settings, SHARD_GLOW, SHARD_HEIGHT (+6 more)

### Community 104 - "stray/aim.rs"
Cohesion: 0.09
Nodes (22): AddList, AIM, ground(), lane_cover(), lane_points(), LOCKED, near_heat(), PALETTE (+14 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "BladesAttack"
Cohesion: 0.22
Nodes (5): BladesAttack, BladeState, Aim, Fall, Wait

### Community 107 - "Pattern"
Cohesion: 0.12
Nodes (28): kind(), kind_name(), num(), Pattern, Blades, Burrow, Cage, Clock (+20 more)

### Community 108 - "neutral/attacks.rs"
Cohesion: 0.21
Nodes (16): Attack, Cleave, Dart, Dash, glow(), ground(), Hex, Howl (+8 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "ender_dragon/effects.rs"
Cohesion: 0.03
Nodes (59): disc(), display(), ground(), impact(), mark_disc(), place(), push(), under() (+51 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "tick_keystones"
Cohesion: 0.33
Nodes (5): tick_keystones(), is_keystone(), is_keystone(), is_keystone(), is_keystone()

### Community 114 - "storm.rs"
Cohesion: 0.11
Nodes (19): Clock, beat_damage(), beat_radius(), beat_ticks(), ensure(), hasten(), HITBOX, Mark (+11 more)

### Community 115 - "gate.rs"
Cohesion: 0.16
Nodes (14): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+6 more)

### Community 116 - "points"
Cohesion: 0.25
Nodes (4): dir_at(), in_lane(), points(), SweepAttack

### Community 117 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "cave_spider/aim.rs"
Cohesion: 0.25
Nodes (11): AIM, ceiling_above(), circle_points(), cone_points(), ground(), in_cone(), LOCKED, near() (+3 more)

### Community 120 - "silverfish/mod.rs"
Cohesion: 0.09
Nodes (18): ADVANCEMENT, ALTAR, ARRIVE, DEATH, DEATH_BLAST, FIGHT_SCALE, INFESTED, is_marked() (+10 more)

### Community 121 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 122 - "PhaseSpec"
Cohesion: 0.05
Nodes (54): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+46 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.07
Nodes (25): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+17 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - ".tick"
Cohesion: 0.13
Nodes (18): Cyclone, CycloneLanes, Downburst, draw_tornado(), EyeOfTheStorm, GaleCrescents, ground(), value() (+10 more)

### Community 126 - "spider/mod.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, ALTAR, ARRIVE, BROOD_CUE, BURST_CUE, DEATH, DEATH_BLAST (+10 more)

### Community 127 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Hidden, Merge, Stagger, Tail

### Community 128 - "Pattern"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 129 - "S3 redesign notes — first tranche (stray, spider, pillager)"
Cohesion: 0.08
Nodes (23): Cave Spider — The Deep Stalker (`bosses/cave_spider/`, commit `ce88f30`), Copper Golem — The Copper Timekeeper (passive kit, commit `b6726dd`), Creeper — The Fuse Creeper (mob brain, commit `0b3f1c3`), Ender Dragon — The Vigil (custom brain, commit `e2f0083`), Final tranche assumptions / playtesting, Magma Cube — The Molten Cube (mob brain, commit `f8fdbf1`), Pillager — The Raid Captain (`bosses/pillager/`, commit `535b32b`), Resume state (final — S3 work complete) (+15 more)

### Community 130 - "current"
Cohesion: 0.11
Nodes (11): Settings, value(), Settings, Settings, Settings, Settings, Settings, Settings (+3 more)

### Community 131 - "piglin/mod.rs"
Cohesion: 0.12
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, CUE_CAGE, CUE_CHAIN, CUE_CLEAVE, CUE_RAIN, CUE_TOLL (+6 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "Rng"
Cohesion: 0.05
Nodes (11): size_one(), AIM, ground(), lane_cover(), lane_points(), LOCKED, PALETTE, value() (+3 more)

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

### Community 139 - "Watch"
Cohesion: 0.15
Nodes (3): new_queue(), Settings, Watch

### Community 140 - "Score"
Cohesion: 0.02
Nodes (109): ARRIVE, DEATH, PALETTE, PER_RING, RITE_FINALE, RITE_OPEN, RITE_TICKS, SKY (+101 more)

### Community 141 - "pack_circle.rs"
Cohesion: 0.24
Nodes (6): PackCircle, Phase, Circle, Tail, Tell, Shadow

### Community 142 - "Devour"
Cohesion: 0.21
Nodes (6): Devour, MAX_STACKS, scatter(), spawn_morsel(), State, tick_morsels()

### Community 144 - ".tick"
Cohesion: 0.23
Nodes (5): clear_dash_path(), LineAttack, LineSpec, normalize(), segment_distance()

### Community 145 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 146 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 148 - "yielding.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 149 - "MarkState"
Cohesion: 0.18
Nodes (10): MarkState, Aim, Done, Fall, Wait, PodState, Aim, Grow (+2 more)

### Community 150 - "Sludge"
Cohesion: 0.18
Nodes (3): Settings, size_one(), Sludge

### Community 151 - "Pounce"
Cohesion: 0.20
Nodes (6): landing(), Phase, Aim, Leap, Tail, Pounce

### Community 152 - "pillager/aim.rs"
Cohesion: 0.10
Nodes (20): AddList, AIM, ground(), lane_cover(), lane_points(), LOCKED, near(), open_at() (+12 more)

### Community 153 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 154 - "mob/effects.rs"
Cohesion: 0.21
Nodes (6): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER

### Community 156 - "body_slam.rs"
Cohesion: 0.22
Nodes (5): BodySlam, Phase, Aim, Leap, Tail

### Community 158 - "roll.rs"
Cohesion: 0.16
Nodes (11): CALL, CONFIG, CRASH, CRASH_BLAST, Phase, Aim, Roll, Tail (+3 more)

### Community 159 - "enderman/mod.rs"
Cohesion: 0.07
Nodes (26): ABILITIES, ADVANCEMENT, ALTAR, BLOOM_CUE, CLEAVE_CUE, GAZE_CUE, KIND, MARKER (+18 more)

### Community 160 - "silverfish/aim.rs"
Cohesion: 0.22
Nodes (10): AIM, disguise_for(), DISGUISES, ground(), lane_cover(), LOCKED, near(), PALETTE (+2 more)

### Community 161 - "spider/pounce.rs"
Cohesion: 0.17
Nodes (10): CALL, CONFIG, LAND, LAND_BLAST, Phase, Aim, Leap, Tail (+2 more)

### Community 164 - "ceiling_drop.rs"
Cohesion: 0.16
Nodes (11): CeilingDrop, CLIMB, CONFIG, DROP, DROP_BLAST, HANG, LAND, Phase (+3 more)

### Community 165 - "ground"
Cohesion: 0.21
Nodes (5): FuseBlast, ground(), LastFuse, ShrapnelBloom, value()

### Community 166 - "silverfish/dash.rs"
Cohesion: 0.19
Nodes (9): CALL, CONFIG, MandibleDash, Phase, Aim, Rush, Tail, RUSH (+1 more)

### Community 167 - "bounce.rs"
Cohesion: 0.16
Nodes (11): Bounce, CALL, CONFIG, LAND, LEAP, Phase, Aim, Leap (+3 more)

### Community 168 - "absorb_pull.rs"
Cohesion: 0.19
Nodes (9): AbsorbPull, CALL, CONFIG, INHALE, Phase, Pull, Swell, Tail (+1 more)

### Community 170 - "HornCall"
Cohesion: 0.18
Nodes (6): factor(), HornCall, Phase, After, Blow, Channel

### Community 171 - "pillager/volley.rs"
Cohesion: 0.23
Nodes (7): CONFIG, DRAW, DROP, FALL, Falling, LOOSE, Volley

### Community 172 - "snow_golem/aim.rs"
Cohesion: 0.23
Nodes (10): AIM, ground(), lane_cover(), lay(), LOCKED, near(), open_at(), PALETTE (+2 more)

### Community 173 - "WebLine"
Cohesion: 0.12
Nodes (15): CLIMB, CONFIG, DROP, DROP_BLAST, FALL, MARK, PERCH, Phase (+7 more)

### Community 174 - "Boss redesign — live progress (resume state)"
Cohesion: 0.17
Nodes (11): After all 42 are done (release checklist), Boss redesign — live progress (resume state), How the team worked, Known notes carried forward, Next tranches once current WIP lands, Progress table (42 bosses; Wither & Warden excluded), S1 — `D:\Code\jab-s1`, branch `redesign/s1` (notes: `docs/REDESIGN_S1.md`), S2 — `D:\Code\jab-s2`, branch `redesign/s2` (notes: `docs/REDESIGN_S2.md`) (+3 more)

### Community 177 - "Widow"
Cohesion: 0.18
Nodes (4): KIT, Widow, WidowKit, ensure()

### Community 180 - "mire.rs"
Cohesion: 0.24
Nodes (6): BURST, CALL, CONFIG, Mire, MIRE_BLAST, Patch

### Community 181 - "ice_lance.rs"
Cohesion: 0.22
Nodes (7): CALL, CONFIG, ERUPT, IceLance, Lane, STEP, trace()

### Community 183 - "arc_discharge.rs"
Cohesion: 0.17
Nodes (10): ARC_BLAST, ArcDischarge, CALL, CONFIG, Phase, Between, Tail, Windup (+2 more)

### Community 184 - "RiteShow"
Cohesion: 0.06
Nodes (11): BlazeKit, danger(), KIT, WellOfCinders, BoggedKit, FenGivesBack, KIT, Eyes (+3 more)

### Community 185 - "bell_toll.rs"
Cohesion: 0.19
Nodes (9): BellToll, CALL, CONFIG, Phase, Ring, Tail, Windup, RING_TICKS (+1 more)

### Community 186 - "hour_hand.rs"
Cohesion: 0.19
Nodes (8): CALL, CONFIG, HourHand, Phase, Aim, Sweep, Tail, SWING

### Community 187 - "burrow_dig.rs"
Cohesion: 0.22
Nodes (9): BurrowDig, CALL, CONFIG, DIG, Pod, POD, POD_BLAST, Relic (+1 more)

### Community 188 - "whiteout.rs"
Cohesion: 0.14
Nodes (12): CALL, CONFIG, DECOY, FALL, HOWL, Phase, Storm, Tail (+4 more)

### Community 190 - "PillarState"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

### Community 191 - "web_snare.rs"
Cohesion: 0.22
Nodes (7): BURST, CONFIG, SNAP, Snare, SNARE_BLAST, SPIT, WebSnare

### Community 192 - "common/mod.rs"
Cohesion: 0.21
Nodes (8): same_seed_same_sequence(), unit_stays_in_range(), config_text(), NAME, Row, row(), ROWS, the_default_text_parses_cleanly()

### Community 193 - "death.rs"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 194 - ".tick"
Cohesion: 0.20
Nodes (5): windup(), FlareStep, Step, Hidden, Out

### Community 195 - "toxic_veil.rs"
Cohesion: 0.23
Nodes (6): BITE_EVERY, BURST, CONFIG, SPIT, ToxicVeil, VEIL_BLAST

### Community 196 - "lava_pool.rs"
Cohesion: 0.24
Nodes (6): BURST, CALL, CONFIG, LavaPool, lookup_pool(), POOL_BLAST

### Community 197 - "Smoke"
Cohesion: 0.27
Nodes (3): landing(), Smoke, Voices

### Community 199 - "sentinels.rs"
Cohesion: 0.24
Nodes (6): BURST, CALL, CONFIG, Sentinel, SENTINEL_BLAST, Sentinels

### Community 200 - "Values"
Cohesion: 0.21
Nodes (7): Values, effect(), flag(), num(), ticks(), effect(), flag()

### Community 202 - "eruption.rs"
Cohesion: 0.27
Nodes (5): BURST, CALL, CONFIG, Eruption, GEYSER_BLAST

### Community 203 - "slime_wave.rs"
Cohesion: 0.27
Nodes (5): CALL, CONFIG, SlimeWave, SNAP, WAVE_BLAST

### Community 204 - "web_burst.rs"
Cohesion: 0.27
Nodes (5): BURST_BLAST, CALL, CONFIG, SNAP, WebBurst

### Community 205 - ".tick"
Cohesion: 0.22
Nodes (6): FrenzyRun, offset_ground(), Phase, Aim, Rush, Tail

### Community 206 - "vanish.rs"
Cohesion: 0.28
Nodes (4): CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 207 - "Move"
Cohesion: 0.25
Nodes (6): Move, Breath, CrystalGuard, Skyfall, TurningEye, WingGale

### Community 208 - "stray/second_wind.rs"
Cohesion: 0.28
Nodes (4): CRACK, CRACK_BLAST, SecondWind, TURN

### Community 210 - "Tier"
Cohesion: 0.29
Nodes (6): bonus_line(), Tier, FinalBoss, MajorBoss, MiniBoss, MobBoss

### Community 211 - "State"
Cohesion: 0.29
Nodes (6): State, Attacking, Dead, Idle, Recovering, Transition

### Community 213 - "LeapAttack"
Cohesion: 0.33
Nodes (5): LeapAttack, LeapState, Aim, Flight, LeapSpec

### Community 221 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

## Knowledge Gaps
- **244 isolated node(s):** `Windup`, `Between`, `Tail`, `Windup`, `Ring` (+239 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1735 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **31 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `fuse.rs`, `soul_meteor_barrage.rs`, `discard_helper`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `Shockwave`, `guarding_against`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `tier`, `sound.rs`, `health.rs`, `zoglin/mod.rs`, `cave_spider/mod.rs`, `shows.rs`, `variant.rs`, `sound.rs`, `wither_skeleton/mod.rs`, `hurt`, `.tick`, `summoned/specials.rs`, `draw`, `summoned/moves.rs`, `zombie_villager/mod.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `mob/boss.rs`, `ender_dragon/mod.rs`, `Look`, `magma_cube/split.rs`, `passive/boss.rs`, `lift`, `Presence`, `transition.rs`, `stray/mod.rs`, `stomp.rs`, `snow_golem/mod.rs`, `warden/mod.rs`, `crumble.rs`, `copper_golem/aim.rs`, `sound`, `slime/mod.rs`, `Brain`, `alpha_howl.rs`, `piglin_brute/mod.rs`, `.tick`, `up`, `Prop`, `EnderDragon`, `armor.rs`, `witch/mod.rs`, `seed_pods.rs`, `aim`, `venom.rs`, `skyfall.rs`, `windup`, `vex/mod.rs`, `crystal_guard.rs`, `stray/aim.rs`, `BladesAttack`, `neutral/attacks.rs`, `ender_dragon/effects.rs`, `storm.rs`, `points`, `cave_spider/aim.rs`, `silverfish/mod.rs`, `sonic_wave.rs`, `PhaseSpec`, `soul_rift.rs`, `.tick`, `spider/mod.rs`, `Rng`, `passive/effects.rs`, `SoulWhirl`, `Watch`, `Score`, `pack_circle.rs`, `Devour`, `EntityRef`, `.tick`, `Magma`, `Sludge`, `Pounce`, `pillager/aim.rs`, `mob/effects.rs`, `Nest`, `compound`, `roll.rs`, `silverfish/aim.rs`, `spider/pounce.rs`, `SoulBlade`, `ceiling_drop.rs`, `ground`, `silverfish/dash.rs`, `bounce.rs`, `absorb_pull.rs`, `HornCall`, `pillager/volley.rs`, `snow_golem/aim.rs`, `WebLine`, `Widow`, `mire.rs`, `ice_lance.rs`, `Snowman`, `arc_discharge.rs`, `RiteShow`, `bell_toll.rs`, `hour_hand.rs`, `burrow_dig.rs`, `whiteout.rs`, `Pillager`, `web_snare.rs`, `death.rs`, `.tick`, `toxic_veil.rs`, `lava_pool.rs`, `Smoke`, `Rootkeeper`, `sentinels.rs`, `Brute`, `eruption.rs`, `slime_wave.rs`, `web_burst.rs`, `.tick`, `vanish.rs`, `Move`, `stray/second_wind.rs`, `StoneHide`, `MoltenCore`, `LeapAttack`, `VolleyAttack`, `BroodSac`, `RimeField`, `OrbitAttack`?**
  _High betweenness centrality (0.337) - this node is a cross-community bridge._
- **What connects `Windup`, `Between`, `Tail` to the rest of the system?**
  _244 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `fuse.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09146341463414634 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Rng` to `fuse.rs`, `soul_meteor_barrage.rs`, `discard_helper`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `Shockwave`, `guarding_against`, `arrow_rain.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `tier`, `sound.rs`, `zoglin/mod.rs`, `cave_spider/mod.rs`, `shows.rs`, `sound.rs`, `wither_skeleton/mod.rs`, `hurt`, `.tick`, `summoned/specials.rs`, `draw`, `summoned/moves.rs`, `zombie_villager/mod.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `Ctx`, `mob/boss.rs`, `mob/rite.rs`, `ender_dragon/mod.rs`, `Look`, `magma_cube/split.rs`, `passive/boss.rs`, `lift`, `Presence`, `transition.rs`, `stray/mod.rs`, `stomp.rs`, `snow_golem/mod.rs`, `warden/mod.rs`, `crumble.rs`, `copper_golem/aim.rs`, `sound`, `slime/mod.rs`, `Brain`, `alpha_howl.rs`, `piglin_brute/mod.rs`, `up`, `Prop`, `EnderDragon`, `witch/mod.rs`, `seed_pods.rs`, `aim`, `venom.rs`, `skyfall.rs`, `windup`, `vex/mod.rs`, `crystal_guard.rs`, `stray/aim.rs`, `BladesAttack`, `neutral/attacks.rs`, `ender_dragon/effects.rs`, `storm.rs`, `points`, `promote.rs`, `cave_spider/aim.rs`, `silverfish/mod.rs`, `sonic_wave.rs`, `PhaseSpec`, `soul_rift.rs`, `.tick`, `spider/mod.rs`, `SoulWhirl`, `Watch`, `Score`, `pack_circle.rs`, `Devour`, `EntityRef`, `.tick`, `Magma`, `Sludge`, `Pounce`, `pillager/aim.rs`, `Nest`, `compound`, `roll.rs`, `silverfish/aim.rs`, `spider/pounce.rs`, `SoulBlade`, `ceiling_drop.rs`, `ground`, `silverfish/dash.rs`, `bounce.rs`, `absorb_pull.rs`, `HornCall`, `pillager/volley.rs`, `snow_golem/aim.rs`, `WebLine`, `Widow`, `mire.rs`, `ice_lance.rs`, `Snowman`, `arc_discharge.rs`, `RiteShow`, `bell_toll.rs`, `hour_hand.rs`, `burrow_dig.rs`, `whiteout.rs`, `Pillager`, `web_snare.rs`, `common/mod.rs`, `.tick`, `toxic_veil.rs`, `lava_pool.rs`, `Smoke`, `Rootkeeper`, `sentinels.rs`, `Brute`, `eruption.rs`, `slime_wave.rs`, `web_burst.rs`, `.tick`, `vanish.rs`, `stray/second_wind.rs`, `StoneHide`, `MoltenCore`, `LeapAttack`, `VolleyAttack`, `BroodSac`, `RimeField`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05568627450980392 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `neutral/attacks.rs` to `soul_meteor_barrage.rs`, `discard_helper`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `Shockwave`, `guarding_against`, `arrow_rain.rs`, `shape.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `tier`, `sound.rs`, `zoglin/mod.rs`, `cave_spider/mod.rs`, `shows.rs`, `sound.rs`, `wither_skeleton/mod.rs`, `summoned/specials.rs`, `summoned/moves.rs`, `zombie_villager/mod.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `mob/boss.rs`, `ender_dragon/mod.rs`, `Look`, `PaleGrove`, `magma_cube/split.rs`, `passive/boss.rs`, `Presence`, `transition.rs`, `stray/mod.rs`, `stomp.rs`, `snow_golem/mod.rs`, `warden/mod.rs`, `crumble.rs`, `slime/mod.rs`, `Brain`, `alpha_howl.rs`, `piglin_brute/mod.rs`, `Prop`, `witch/mod.rs`, `seed_pods.rs`, `aim`, `skyfall.rs`, `windup`, `vex/mod.rs`, `crystal_guard.rs`, `BladesAttack`, `ender_dragon/effects.rs`, `points`, `silverfish/mod.rs`, `sonic_wave.rs`, `PhaseSpec`, `.tick`, `spider/mod.rs`, `Rng`, `SoulWhirl`, `Watch`, `Score`, `pack_circle.rs`, `.tick`, `Sludge`, `Pounce`, `Nest`, `body_slam.rs`, `compound`, `roll.rs`, `spider/pounce.rs`, `PowderKeg`, `SoulBlade`, `ceiling_drop.rs`, `ground`, `silverfish/dash.rs`, `bounce.rs`, `absorb_pull.rs`, `HornCall`, `pillager/volley.rs`, `WebLine`, `Widow`, `mire.rs`, `ice_lance.rs`, `arc_discharge.rs`, `bell_toll.rs`, `hour_hand.rs`, `burrow_dig.rs`, `whiteout.rs`, `Pillager`, `web_snare.rs`, `.tick`, `toxic_veil.rs`, `lava_pool.rs`, `Smoke`, `sentinels.rs`, `Brute`, `eruption.rs`, `slime_wave.rs`, `web_burst.rs`, `.tick`, `vanish.rs`, `Move`, `stray/second_wind.rs`, `StoneHide`, `State`, `MoltenCore`, `LeapAttack`, `VolleyAttack`, `Sunfall`, `BroodSac`, `RimeField`, `OrbitAttack`, `EggSacs`?**
  _High betweenness centrality (0.080) - this node is a cross-community bridge._
- **Should `discard_helper` be split into smaller, more focused modules?**
  _Cohesion score 0.05768132495716733 - nodes in this community are weakly interconnected._