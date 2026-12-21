# Graph Report - jab-s3  (2026-12-21)

## Corpus Check
- 242 files · ~335,465 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 6285 nodes · 19719 edges · 193 communities (172 shown, 21 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 539 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7d979062`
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
- neutral/rite.rs
- arrow_rain.rs
- souls.rs
- lib.rs
- budget.rs
- P
- ahead
- skeleton/mod.rs
- zombie/mod.rs
- tier
- warden/rebirth.rs
- sound.rs
- health.rs
- common/fx.rs
- reset_config.sh
- zoglin/mod.rs
- passive/fx.rs
- Variant
- variant.rs
- Attack
- wither_skeleton/mod.rs
- hurt
- mob/profile.rs
- .tick
- summoned/specials.rs
- Ctx
- summoned/moves.rs
- turning_eye.rs
- passive/attacks.rs
- neutral/boss.rs
- Progress
- mob/boss.rs
- mob/rite.rs
- passive/rite.rs
- Cadence
- BossAdvancement
- neutrals.rs
- drowned/mod.rs
- Look
- creaking/moves.rs
- shape.rs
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
- look.rs
- common/rite.rs
- up
- sound
- Shape
- starless.rs
- slime/mod.rs
- Mob bosses
- discard
- web_snare.rs
- hurt
- .tick
- quat
- Prop
- on_item
- EnderDragon
- armor.rs
- prop.rs
- void_cascade.rs
- rods.rs
- shows.rs
- toxic_veil.rs
- crystal_lance.rs
- bogged/moves.rs
- vex/mod.rs
- .tick
- stray/aim.rs
- AGENT_COMMS — shared coordination log
- discard_helper
- Pattern
- neutral/attacks.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- guarding_against
- Bosses: every ability
- tick_keystones
- storm.rs
- gate.rs
- points
- mobs.rs
- speech.rs
- barrage.rs
- silverfish/mod.rs
- sonic_wave.rs
- PhaseSpec
- soul_rift.rs
- Mini-bosses
- .tick
- ender_storm.rs
- stone_hide.rs
- ServerHost
- S3 redesign notes — first tranche (stray, spider, pillager)
- current
- ItemStack
- Session B progress — hostile-mob bosses
- Rng
- passive/effects.rs
- Design
- SoulWhirl
- Session C progress — mob bosses
- minis.rs
- altar_flesh
- Score
- pack_circle.rs
- zombie/dash.rs
- distance
- .tick
- Step
- kills.rs
- state.rs
- yielding.rs
- MarkState
- .load
- wolf/pounce.rs
- pillager/aim.rs
- Step
- mob/effects.rs
- Nest
- body_slam.rs
- compound
- roll.rs
- iron_golem/mod.rs
- silverfish/aim.rs
- spider/pounce.rs
- keg.rs
- SoulBlade
- SoulRift
- State
- silverfish/dash.rs
- sustain.rs
- absorb_pull.rs
- Boss redesign plan
- HornCall
- pillager/volley.rs
- snow_golem/aim.rs
- WebLine
- Boss redesign — live progress (resume state)
- EyesInThePale
- mire.rs
- FuseIsLit
- Snowman
- P
- WellOfCinders
- FenGivesBack
- GaleGathers
- meteor.rs
- Whiteout
- RiteShow
- PillarState
- Phase
- Phase

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 1122 edges
2. `Rng` - 625 edges
3. `Attack` - 346 edges
4. `Score` - 303 edges
5. `Progress` - 272 edges
6. `up()` - 237 edges
7. `Cue` - 208 edges
8. `sound()` - 195 edges
9. `lift()` - 192 edges
10. `burst()` - 164 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `ARRIVE` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/sound.rs
- `TURN` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/sound.rs
- `DEATH` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/sound.rs
- `RITE_OPEN` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/sound.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/lattice.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/rods.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/step.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/blaze/kit.rs -> src/bosses/blaze/sunfall.rs -> src/bosses/blaze/kit.rs`
- 2-file cycle: `src/bosses/bogged/kit.rs -> src/bosses/bogged/moves.rs -> src/bosses/bogged/kit.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (193 total, 21 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.05
Nodes (45): blast_damage(), blast_radius(), cfg(), ensure(), Event, Detonated, None, Reset (+37 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.05
Nodes (36): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+28 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.08
Nodes (15): DebuffAttack, helper_nbt(), lane_source(), MarkAttack, MarkState, Aim, Done, Fall (+7 more)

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
Nodes (25): CALL, CONFIG, ground(), GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (38): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+30 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (46): bosses_keep_their_own_values(), load(), lock(), unload(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines(), Bar, BAR_MAX (+38 more)

### Community 15 - "mob/specials.rs"
Cohesion: 0.07
Nodes (15): points(), segment_distance(), spawn_display(), PillarSpec, PoolSpec, CageAttack, discard_all(), ground_center() (+7 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (25): SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW, DRIFT (+17 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "husk/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, ALTAR, ARMOR, BOW, GEAR, KIND, NAME, PHASE (+17 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (23): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+15 more)

### Community 22 - "advancements.rs"
Cohesion: 0.07
Nodes (41): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+33 more)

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
Cohesion: 0.14
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.05
Nodes (12): forget_rites(), forget(), is_helper(), shrugs_off(), no_loot(), power(), BossKey, is_player() (+4 more)

### Community 28 - "budget.rs"
Cohesion: 0.16
Nodes (18): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+10 more)

### Community 29 - "P"
Cohesion: 0.06
Nodes (53): BurrowAttack, RollAttack, SpokesAttack, Ability, Aura, BladesSpec, BurrowSpec, CageSpec (+45 more)

### Community 30 - "ahead"
Cohesion: 0.07
Nodes (35): danger(), windup(), cone_points(), square_points(), lane_points(), reticle(), landing(), lane_points() (+27 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (33): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+25 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (45): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+37 more)

### Community 33 - "tier"
Cohesion: 0.02
Nodes (82): DROP_BLAST, ABILITIES, ADVANCEMENT, ALTAR, ARRIVE, BITE_CUE, DEATH, DEATH_BLAST (+74 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "sound.rs"
Cohesion: 0.05
Nodes (29): new_queue(), Queue, CONFIG, DRAW, Flying, FrostShot, LOOSE, REFIT (+21 more)

### Community 36 - "health.rs"
Cohesion: 0.13
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+10 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.11
Nodes (23): DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), float(), floats(), helpers() (+15 more)

### Community 39 - "zoglin/mod.rs"
Cohesion: 0.03
Nodes (78): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+70 more)

### Community 40 - "passive/fx.rs"
Cohesion: 0.23
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 41 - "Variant"
Cohesion: 0.11
Nodes (12): apply_name(), apply_size(), Brain, Settings, State, Attacking, Dead, Idle (+4 more)

### Community 42 - "variant.rs"
Cohesion: 0.06
Nodes (41): ADVANCEMENTS, configs(), create(), END_ONLY, every_altar_is_valid_its_own_and_reachable_before_the_end(), configs(), config_text(), configs() (+33 more)

### Community 43 - "Attack"
Cohesion: 0.03
Nodes (71): CeilingDrop, CLIMB, CONFIG, DROP, HANG, hang_point(), LAND, Phase (+63 more)

### Community 44 - "wither_skeleton/mod.rs"
Cohesion: 0.03
Nodes (74): SPEC, WAR_CRY, SPEC, ADVANCEMENT, ALTAR, BELLOW, BELLOW_CUE, CHARGE_CUE (+66 more)

### Community 45 - "hurt"
Cohesion: 0.21
Nodes (13): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), ring() (+5 more)

### Community 46 - "mob/profile.rs"
Cohesion: 0.06
Nodes (59): Values, Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display (+51 more)

### Community 47 - ".tick"
Cohesion: 0.22
Nodes (3): Gyre, gyre_point(), helix()

### Community 48 - "summoned/specials.rs"
Cohesion: 0.07
Nodes (30): LINE, BLADES, VERDICT, FLASKS, OVERBOIL, CINDER, PLAGUE, Drop (+22 more)

### Community 49 - "Ctx"
Cohesion: 0.03
Nodes (30): FlareStep, ground(), near(), value(), Pillager, circle_points(), ground(), near() (+22 more)

### Community 50 - "summoned/moves.rs"
Cohesion: 0.06
Nodes (24): LEAPGORE, add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, Leap (+16 more)

### Community 51 - "turning_eye.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 52 - "passive/attacks.rs"
Cohesion: 0.07
Nodes (32): CageAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, DebuffAttack, FissureAttack, helper_nbt() (+24 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.11
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 54 - "Progress"
Cohesion: 0.10
Nodes (25): draw_tornado(), in_cone(), bite(), charge(), charge_ticks(), lookup_pool(), scatter(), chill() (+17 more)

### Community 55 - "mob/boss.rs"
Cohesion: 0.09
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 56 - "mob/rite.rs"
Cohesion: 0.14
Nodes (21): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+13 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.16
Nodes (19): Keystone, check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item() (+11 more)

### Community 58 - "Cadence"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 59 - "BossAdvancement"
Cohesion: 0.16
Nodes (20): ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), BossAdvancement, announce(), apply_toughness() (+12 more)

### Community 60 - "neutrals.rs"
Cohesion: 0.11
Nodes (15): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick(), Burst (+7 more)

### Community 61 - "drowned/mod.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME (+6 more)

### Community 62 - "Look"
Cohesion: 0.03
Nodes (76): AIM, ARRIVE, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, EMBER, FIRE_BLAST (+68 more)

### Community 63 - "creaking/moves.rs"
Cohesion: 0.05
Nodes (42): ARRIVE, BARK, BEAT, HEART, HEART_BLOCK, HEART_BREAK, KNOT, LAST_DEATH (+34 more)

### Community 64 - "shape.rs"
Cohesion: 0.04
Nodes (36): AIM, LOCKED, PALETTE, Bounce, CALL, CONFIG, LAND, LEAP (+28 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "passive/boss.rs"
Cohesion: 0.09
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+5 more)

### Community 67 - "lift"
Cohesion: 0.19
Nodes (20): lift(), dust_points(), line(), ring(), discard(), glide(), ground(), hurt_annulus() (+12 more)

### Community 68 - "Presence"
Cohesion: 0.05
Nodes (15): KIT, Stalker, StalkerKit, lay_weak(), remove_effect(), tick(), in_water(), Magma (+7 more)

### Community 69 - "transition.rs"
Cohesion: 0.05
Nodes (27): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+19 more)

### Community 70 - "stray/mod.rs"
Cohesion: 0.06
Nodes (31): ADVANCEMENT, ALTAR, ARRIVE, ARROW, CROSSBOW, DEATH, FIGHT_SCALE, is_marked() (+23 more)

### Community 71 - "stomp.rs"
Cohesion: 0.20
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "Cue"
Cohesion: 0.02
Nodes (121): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CALL, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL (+113 more)

### Community 74 - "snow_golem/mod.rs"
Cohesion: 0.02
Nodes (98): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+90 more)

### Community 75 - "Altar"
Cohesion: 0.14
Nodes (15): Altar, block_id(), cells_turns_and_board(), check(), KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE (+7 more)

### Community 76 - "config_text"
Cohesion: 0.20
Nodes (21): config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text() (+13 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (37): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+29 more)

### Community 78 - "look.rs"
Cohesion: 0.06
Nodes (22): CALL, CONFIG, CRACK, Crumble, CRUMBLE_BLAST, GIVE, SECOND, Stage1 (+14 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.16
Nodes (19): body_at(), Drop, DROPS, drops(), forget(), MAX_DROPS, MAX_RITUALS, on_item() (+11 more)

### Community 80 - "up"
Cohesion: 0.04
Nodes (26): Sunfall, ceiling_above(), circle_points(), ground(), sac_spot(), AIM, circle_points(), ground() (+18 more)

### Community 81 - "sound"
Cohesion: 0.04
Nodes (42): display(), shard(), Brute, Settings, Ravager, Summons, Hex, exhausted() (+34 more)

### Community 82 - "Shape"
Cohesion: 0.05
Nodes (36): config_text(), config_text(), config_text(), config_text(), config(), Ability, Profile, Shape (+28 more)

### Community 83 - "starless.rs"
Cohesion: 0.13
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 84 - "slime/mod.rs"
Cohesion: 0.06
Nodes (24): Devour, spawn_morsel(), State, ADVANCEMENT, ALTAR, ARRIVE, DEATH, DEATH_BLAST (+16 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "discard"
Cohesion: 0.05
Nodes (6): quiver(), Settings, Verdict, Oath, Rot, discard()

### Community 87 - "web_snare.rs"
Cohesion: 0.06
Nodes (24): AIM, LOCKED, PALETTE, BURST_BLAST, CALL, CONFIG, SNAP, WebBurst (+16 more)

### Community 88 - "hurt"
Cohesion: 0.13
Nodes (17): burst(), horizontal(), hurt(), hurt_blockable(), launch_source(), LineAttack, LineSpec, normalize() (+9 more)

### Community 89 - ".tick"
Cohesion: 0.07
Nodes (26): KIT, Widow, WidowKit, Anchor, break_anchor(), ensure(), exists(), Perch (+18 more)

### Community 90 - "quat"
Cohesion: 0.09
Nodes (7): Crown, shape_axis(), Shroud, arrow_pose(), arrow_pose(), ease(), quat()

### Community 91 - "Prop"
Cohesion: 0.03
Nodes (64): CONFIG, DROP_BLAST, EggSacs, HANG, HATCH, HITBOX, POP, Sac (+56 more)

### Community 92 - "on_item"
Cohesion: 0.33
Nodes (4): forget(), on_item(), tick(), reset_points()

### Community 93 - "EnderDragon"
Cohesion: 0.08
Nodes (22): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+14 more)

### Community 94 - "armor.rs"
Cohesion: 0.18
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 95 - "prop.rs"
Cohesion: 0.11
Nodes (10): a_pose_writes_valid_snbt(), block_nbt(), block_states_split_into_name_and_properties(), compound(), floats(), NO_TURN, remove_all(), split_state() (+2 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "rods.rs"
Cohesion: 0.11
Nodes (17): ARM, ARM_HALF, BURST, CinderRods, CONFIG, Flight, FLIGHT, Aim (+9 more)

### Community 98 - "shows.rs"
Cohesion: 0.06
Nodes (42): aim(), discard_on(), mark(), Anchor, Blink, Bloom, Boxed, Bug (+34 more)

### Community 99 - "toxic_veil.rs"
Cohesion: 0.10
Nodes (18): BITE_EVERY, BURST, CONFIG, SPIT, ToxicVeil, VEIL_BLAST, BURST_DAMAGE, clean() (+10 more)

### Community 100 - "crystal_lance.rs"
Cohesion: 0.04
Nodes (47): ground(), under(), Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM (+39 more)

### Community 101 - "bogged/moves.rs"
Cohesion: 0.07
Nodes (33): ARRIVE, BILE, DEATH, FEN_BLAST, MOSS, MUSHROOMS, PALETTE, RITE_FINALE (+25 more)

### Community 102 - "vex/mod.rs"
Cohesion: 0.04
Nodes (39): ADVANCEMENT, ALTAR, BLADES_CUE, BROOD_CUE, FIGHT_SCALE, Flicker, FLICKER_CUE, FlickerSettings (+31 more)

### Community 104 - "stray/aim.rs"
Cohesion: 0.11
Nodes (16): AddList, AIM, ground(), lane_cover(), LOCKED, near_heat(), PALETTE, path_points() (+8 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "discard_helper"
Cohesion: 0.08
Nodes (6): discard_helper(), BladesAttack, BladeState, Aim, Fall, Wait

### Community 107 - "Pattern"
Cohesion: 0.13
Nodes (27): kind(), kind_name(), num(), Pattern, Blades, Burrow, Cage, Clock (+19 more)

### Community 108 - "neutral/attacks.rs"
Cohesion: 0.21
Nodes (14): Cleave, Dart, Dash, glow(), Hex, Howl, Leap, Nova (+6 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "guarding_against"
Cohesion: 0.08
Nodes (36): annulus(), disc(), GROUND_DOWN, GROUND_UP, impact(), line(), mark_disc(), mark_lane() (+28 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "tick_keystones"
Cohesion: 0.33
Nodes (5): tick_keystones(), is_keystone(), is_keystone(), is_keystone(), is_keystone()

### Community 114 - "storm.rs"
Cohesion: 0.17
Nodes (20): beat_damage(), beat_radius(), beat_ticks(), ensure(), hasten(), HITBOX, Mark, plant_rod() (+12 more)

### Community 115 - "gate.rs"
Cohesion: 0.20
Nodes (14): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+6 more)

### Community 116 - "points"
Cohesion: 0.25
Nodes (4): dir_at(), in_lane(), points(), SweepAttack

### Community 117 - "mobs.rs"
Cohesion: 0.11
Nodes (19): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+11 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "barrage.rs"
Cohesion: 0.13
Nodes (14): AIM, LOCKED, near(), PALETTE, Barrage, BOLT, CONFIG, DRAW (+6 more)

### Community 120 - "silverfish/mod.rs"
Cohesion: 0.10
Nodes (18): ADVANCEMENT, ALTAR, ARRIVE, DEATH, DEATH_BLAST, FIGHT_SCALE, INFESTED, is_marked() (+10 more)

### Community 121 - "sonic_wave.rs"
Cohesion: 0.21
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 122 - "PhaseSpec"
Cohesion: 0.03
Nodes (57): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+49 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.07
Nodes (25): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+17 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - ".tick"
Cohesion: 0.17
Nodes (7): Cyclone, CycloneLanes, Downburst, EyeOfTheStorm, GaleCrescents, ground(), value()

### Community 126 - "ender_storm.rs"
Cohesion: 0.16
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "stone_hide.rs"
Cohesion: 0.13
Nodes (14): CALL, CONFIG, CRACK, CUBE, FLUSH, HITBOX, MERGE, Phase (+6 more)

### Community 128 - "ServerHost"
Cohesion: 0.33
Nodes (8): armored(), consume_altar(), face(), flesh_start(), start_spawning(), tick_rites(), weapon(), worn_down()

### Community 129 - "S3 redesign notes — first tranche (stray, spider, pillager)"
Cohesion: 0.11
Nodes (18): Cave Spider — The Deep Stalker (`bosses/cave_spider/`, commit `ce88f30`), Creeper — The Fuse Creeper (mob brain, commit `0b3f1c3`), Magma Cube — The Molten Cube (mob brain, commit `f8fdbf1`), Pillager — The Raid Captain (`bosses/pillager/`, commit `535b32b`), Resume state (for after context compaction), S3 redesign notes — first tranche (stray, spider, pillager), S3 tranche 2 (after main 0fc0697: neutral kit hook merged), S3 tranche 3 (+10 more)

### Community 130 - "current"
Cohesion: 0.10
Nodes (13): value(), value(), Settings, value(), value(), value(), Settings, Settings (+5 more)

### Community 131 - "ItemStack"
Cohesion: 0.54
Nodes (6): blank(), board_blank(), glint(), hide_equipment_tooltip(), render(), stack()

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 133 - "Rng"
Cohesion: 0.05
Nodes (19): windup(), ground(), value(), ground(), ShrapnelBloom, value(), windup(), windup() (+11 more)

### Community 134 - "passive/effects.rs"
Cohesion: 0.11
Nodes (12): Smoke, Voices, Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS (+4 more)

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

### Community 140 - "Score"
Cohesion: 0.04
Nodes (60): ARRIVE, DEATH, PALETTE, PER_RING, RITE_FINALE, RITE_OPEN, RITE_TICKS, SKY (+52 more)

### Community 141 - "pack_circle.rs"
Cohesion: 0.15
Nodes (13): BITE_BLAST, CALL, CONFIG, DENY, LUNGE, LUNGE_TELL, PackCircle, Phase (+5 more)

### Community 142 - "zombie/dash.rs"
Cohesion: 0.18
Nodes (9): Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp, blocked_by_unbreakable() (+1 more)

### Community 143 - "distance"
Cohesion: 0.15
Nodes (8): a_guard_holds_toward_the_blow_or_up(), block(), BREAK_INSET, distance(), faces(), guarding(), NEAR_WEIGHT_BLOCKS, REPEAT_TARGET_WEIGHT

### Community 144 - ".tick"
Cohesion: 0.29
Nodes (4): LineAttack, LineSpec, normalize(), segment_distance()

### Community 145 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 146 - "kills.rs"
Cohesion: 0.40
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "state.rs"
Cohesion: 0.21
Nodes (11): age(), crust_left(), ensure(), Fight, FIGHTS, fights(), is_hot(), push_add() (+3 more)

### Community 148 - "yielding.rs"
Cohesion: 0.12
Nodes (24): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+16 more)

### Community 149 - "MarkState"
Cohesion: 0.18
Nodes (10): MarkState, Aim, Done, Fall, Wait, PodState, Aim, Grow (+2 more)

### Community 150 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 151 - "wolf/pounce.rs"
Cohesion: 0.15
Nodes (12): CALL, CONFIG, LAND, LAND_BLAST, LANE_HALF, LEAP, Phase, Aim (+4 more)

### Community 152 - "pillager/aim.rs"
Cohesion: 0.19
Nodes (12): AddList, AIM, ground(), lane_cover(), LOCKED, near(), open_at(), PALETTE (+4 more)

### Community 153 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 154 - "mob/effects.rs"
Cohesion: 0.24
Nodes (6): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER

### Community 156 - "body_slam.rs"
Cohesion: 0.16
Nodes (11): BodySlam, CALL, CONFIG, LAND, LEAP, Phase, Aim, Leap (+3 more)

### Community 157 - "compound"
Cohesion: 0.18
Nodes (5): size_one(), size_one(), shield_stack(), SoulTether, compound()

### Community 158 - "roll.rs"
Cohesion: 0.16
Nodes (11): CALL, CONFIG, CRASH, CRASH_BLAST, Phase, Aim, Roll, Tail (+3 more)

### Community 159 - "iron_golem/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CAGE_CUE, CHARGE_CUE, KIND, MARKER, NAME (+5 more)

### Community 160 - "silverfish/aim.rs"
Cohesion: 0.19
Nodes (11): AIM, circle_points(), disguise_for(), DISGUISES, ground(), lane_cover(), LOCKED, near() (+3 more)

### Community 161 - "spider/pounce.rs"
Cohesion: 0.17
Nodes (10): CALL, CONFIG, LAND, LAND_BLAST, Phase, Aim, Leap, Tail (+2 more)

### Community 162 - "keg.rs"
Cohesion: 0.20
Nodes (8): Bomb, BOOM, BURN, CONFIG, FLIGHT, KEG_BLAST, PowderKeg, THROW

### Community 165 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 166 - "silverfish/dash.rs"
Cohesion: 0.19
Nodes (9): CALL, CONFIG, MandibleDash, Phase, Aim, Rush, Tail, RUSH (+1 more)

### Community 167 - "sustain.rs"
Cohesion: 0.36
Nodes (6): Add, adds(), ADDS, forget(), MAX_ADDS, tick()

### Community 168 - "absorb_pull.rs"
Cohesion: 0.19
Nodes (9): AbsorbPull, CALL, CONFIG, INHALE, Phase, Pull, Swell, Tail (+1 more)

### Community 171 - "pillager/volley.rs"
Cohesion: 0.23
Nodes (7): CONFIG, DRAW, DROP, FALL, Falling, LOOSE, Volley

### Community 172 - "snow_golem/aim.rs"
Cohesion: 0.24
Nodes (10): AIM, circle_points(), ground(), lane_cover(), lay(), LOCKED, near(), open_at() (+2 more)

### Community 173 - "WebLine"
Cohesion: 0.17
Nodes (8): Phase, Climb, Leap, Perch, Stagger, Tail, WebLine, set_perch()

### Community 174 - "Boss redesign — live progress (resume state)"
Cohesion: 0.17
Nodes (11): After all 42 are done (release checklist), Boss redesign — live progress (resume state), How the team worked, Known notes carried forward, Next tranches once current WIP lands, Progress table (42 bosses; Wither & Warden excluded), S1 — `D:\Code\jab-s1`, branch `redesign/s1` (notes: `docs/REDESIGN_S1.md`), S2 — `D:\Code\jab-s2`, branch `redesign/s2` (notes: `docs/REDESIGN_S2.md`) (+3 more)

### Community 177 - "EyesInThePale"
Cohesion: 0.20
Nodes (4): CreakingKit, Eyes, EyesInThePale, KIT

### Community 180 - "mire.rs"
Cohesion: 0.24
Nodes (6): BURST, CALL, CONFIG, Mire, MIRE_BLAST, Patch

### Community 181 - "FuseIsLit"
Cohesion: 0.22
Nodes (3): CreeperKit, FuseIsLit, KIT

### Community 184 - "WellOfCinders"
Cohesion: 0.24
Nodes (3): BlazeKit, KIT, WellOfCinders

### Community 185 - "FenGivesBack"
Cohesion: 0.24
Nodes (3): BoggedKit, FenGivesBack, KIT

### Community 186 - "GaleGathers"
Cohesion: 0.24
Nodes (3): BreezeKit, GaleGathers, KIT

### Community 187 - "meteor.rs"
Cohesion: 0.22
Nodes (3): METEOR_GLOW, keeps_items(), clear_dash_path()

### Community 190 - "PillarState"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

### Community 191 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, After, Blow, Channel

### Community 192 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, Storm, Tail, Windup

## Knowledge Gaps
- **236 isolated node(s):** `mod-just-another-bosses`, `Aim`, `Air`, `Stuck`, `Hidden` (+231 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1746 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `config.rs`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `P`, `ahead`, `skeleton/mod.rs`, `zombie/mod.rs`, `tier`, `sound.rs`, `health.rs`, `zoglin/mod.rs`, `Variant`, `variant.rs`, `Attack`, `wither_skeleton/mod.rs`, `hurt`, `.tick`, `summoned/specials.rs`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `Progress`, `mob/boss.rs`, `neutrals.rs`, `Look`, `creaking/moves.rs`, `shape.rs`, `passive/boss.rs`, `lift`, `Presence`, `transition.rs`, `stray/mod.rs`, `stomp.rs`, `Cue`, `snow_golem/mod.rs`, `warden/mod.rs`, `look.rs`, `up`, `sound`, `starless.rs`, `slime/mod.rs`, `discard`, `web_snare.rs`, `hurt`, `.tick`, `quat`, `Prop`, `EnderDragon`, `armor.rs`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `toxic_veil.rs`, `crystal_lance.rs`, `bogged/moves.rs`, `vex/mod.rs`, `.tick`, `stray/aim.rs`, `discard_helper`, `neutral/attacks.rs`, `guarding_against`, `storm.rs`, `points`, `barrage.rs`, `silverfish/mod.rs`, `sonic_wave.rs`, `PhaseSpec`, `soul_rift.rs`, `.tick`, `ender_storm.rs`, `stone_hide.rs`, `ServerHost`, `Rng`, `passive/effects.rs`, `SoulWhirl`, `Score`, `pack_circle.rs`, `zombie/dash.rs`, `distance`, `.tick`, `state.rs`, `yielding.rs`, `wolf/pounce.rs`, `pillager/aim.rs`, `mob/effects.rs`, `Nest`, `body_slam.rs`, `compound`, `roll.rs`, `silverfish/aim.rs`, `spider/pounce.rs`, `keg.rs`, `SoulBlade`, `SoulRift`, `silverfish/dash.rs`, `absorb_pull.rs`, `HornCall`, `pillager/volley.rs`, `snow_golem/aim.rs`, `mire.rs`, `Snowman`, `meteor.rs`, `Whiteout`?**
  _High betweenness centrality (0.311) - this node is a cross-community bridge._
- **What connects `mod-just-another-bosses`, `Aim`, `Air` to the rest of the system?**
  _236 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05254237288135593 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Rng` to `config.rs`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `P`, `ahead`, `skeleton/mod.rs`, `zombie/mod.rs`, `tier`, `sound.rs`, `zoglin/mod.rs`, `Variant`, `variant.rs`, `Attack`, `wither_skeleton/mod.rs`, `hurt`, `.tick`, `summoned/specials.rs`, `Ctx`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `Progress`, `mob/boss.rs`, `mob/rite.rs`, `Cadence`, `Look`, `creaking/moves.rs`, `shape.rs`, `passive/boss.rs`, `lift`, `Presence`, `transition.rs`, `stray/mod.rs`, `stomp.rs`, `Cue`, `snow_golem/mod.rs`, `warden/mod.rs`, `look.rs`, `up`, `sound`, `starless.rs`, `slime/mod.rs`, `discard`, `web_snare.rs`, `hurt`, `.tick`, `quat`, `Prop`, `EnderDragon`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `toxic_veil.rs`, `crystal_lance.rs`, `bogged/moves.rs`, `vex/mod.rs`, `.tick`, `stray/aim.rs`, `discard_helper`, `neutral/attacks.rs`, `guarding_against`, `points`, `mobs.rs`, `barrage.rs`, `silverfish/mod.rs`, `sonic_wave.rs`, `PhaseSpec`, `soul_rift.rs`, `.tick`, `ender_storm.rs`, `stone_hide.rs`, `passive/effects.rs`, `SoulWhirl`, `Score`, `pack_circle.rs`, `zombie/dash.rs`, `distance`, `.tick`, `yielding.rs`, `wolf/pounce.rs`, `pillager/aim.rs`, `Nest`, `body_slam.rs`, `compound`, `roll.rs`, `silverfish/aim.rs`, `spider/pounce.rs`, `keg.rs`, `SoulBlade`, `SoulRift`, `silverfish/dash.rs`, `absorb_pull.rs`, `HornCall`, `pillager/volley.rs`, `snow_golem/aim.rs`, `mire.rs`, `Snowman`, `meteor.rs`, `Whiteout`, `RiteShow`?**
  _High betweenness centrality (0.118) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05454545454545454 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `config.rs`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `mob/specials.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `arrow_rain.rs`, `P`, `ahead`, `skeleton/mod.rs`, `zombie/mod.rs`, `tier`, `sound.rs`, `zoglin/mod.rs`, `Variant`, `variant.rs`, `wither_skeleton/mod.rs`, `hurt`, `summoned/specials.rs`, `Ctx`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `mob/boss.rs`, `Look`, `creaking/moves.rs`, `shape.rs`, `passive/boss.rs`, `Presence`, `transition.rs`, `stray/mod.rs`, `stomp.rs`, `Cue`, `snow_golem/mod.rs`, `warden/mod.rs`, `look.rs`, `up`, `sound`, `starless.rs`, `slime/mod.rs`, `discard`, `web_snare.rs`, `hurt`, `.tick`, `Prop`, `EnderDragon`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `toxic_veil.rs`, `crystal_lance.rs`, `bogged/moves.rs`, `vex/mod.rs`, `.tick`, `discard_helper`, `neutral/attacks.rs`, `guarding_against`, `points`, `barrage.rs`, `silverfish/mod.rs`, `sonic_wave.rs`, `PhaseSpec`, `.tick`, `ender_storm.rs`, `stone_hide.rs`, `Rng`, `passive/effects.rs`, `SoulWhirl`, `Score`, `pack_circle.rs`, `zombie/dash.rs`, `distance`, `.tick`, `yielding.rs`, `wolf/pounce.rs`, `Nest`, `body_slam.rs`, `compound`, `roll.rs`, `spider/pounce.rs`, `keg.rs`, `SoulBlade`, `State`, `silverfish/dash.rs`, `absorb_pull.rs`, `HornCall`, `pillager/volley.rs`, `WebLine`, `mire.rs`, `meteor.rs`, `Whiteout`?**
  _High betweenness centrality (0.104) - this node is a cross-community bridge._
- **Should `mob/attacks.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08156028368794327 - nodes in this community are weakly interconnected._