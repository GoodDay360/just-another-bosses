# Graph Report - jab-s2  (2026-12-21)

## Corpus Check
- 246 files · ~343,763 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 6450 nodes · 20596 edges · 217 communities (194 shown, 23 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 531 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7909d3a4`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- mob/attacks.rs
- compendium.rs
- stage.rs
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
- puff
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- Rng
- soul_rend.rs
- advancements.rs
- Major bosses
- neutral/rite.rs
- Kind
- souls.rs
- lib.rs
- budget.rs
- P
- ahead
- skeleton/mod.rs
- zombie/mod.rs
- clicked
- warden/rebirth.rs
- sound.rs
- health.rs
- common/fx.rs
- reset_config.sh
- silverfish/mod.rs
- passive/fx.rs
- variant.rs
- slime/mod.rs
- lattice.rs
- stray/mod.rs
- Prop
- mob/profile.rs
- GaleGathers
- summoned/specials.rs
- Look
- summoned/moves.rs
- turning_eye.rs
- discard_helper
- neutral/boss.rs
- oath_line.rs
- mob/boss.rs
- mob/rite.rs
- passive/rite.rs
- Cadence
- BossAdvancement
- shared.rs
- drowned/mod.rs
- ServerHost
- Score
- Presence
- The Corrupted
- passive/boss.rs
- Progress
- fly
- transition.rs
- pillager/mod.rs
- look.rs
- Session A — Hostile Mob Bosses: progress
- Cue
- piglin/mod.rs
- Altar
- Unyoked
- warden/mod.rs
- WitheringGrip
- RiteSpec
- play
- Ctx
- Shape
- starless.rs
- skyhammer.rs
- Mob bosses
- wither_skeleton/mod.rs
- GoldenRush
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
- .server_tick
- wing_gale.rs
- FenGivesBack
- vex/mod.rs
- SoulWhirl
- current
- AGENT_COMMS — shared coordination log
- .tick
- Pattern
- Attack
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- art.rs
- Bosses: every ability
- tick_keystones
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
- Values
- evoker/mod.rs
- crystal_lance.rs
- ServerHost
- skyfall.rs
- .tick
- ItemStack
- Session B progress — hostile-mob bosses
- DryCleave
- passive/effects.rs
- Design
- piglin/hit.rs
- Session C progress — mob bosses
- forget
- altar_flesh
- Voices
- zoglin/hit.rs
- Tier
- distance
- piglin_brute/hit.rs
- Step
- hashmap
- knock.rs
- shot.rs
- plague.rs
- .load
- StuckVolley
- Wheel
- slam.rs
- tag
- HollowScepter
- .tick
- Settings
- EmeraldToss
- Boss redesign — S2 (melee / brute / undead)
- promote.rs
- endermite/mod.rs
- ghast/mod.rs
- SoulBlade
- magma_cube/mod.rs
- State
- coin_toll.rs
- spider/mod.rs
- Vindicator
- Boss redesign plan
- .tick
- StampedeRun
- Reforge
- .tick
- FearlessCharge
- list
- ZoglinTusks
- Audience
- load_config
- Boss redesign — live progress (resume state)
- EyesInThePale
- DuneWalk
- GildedCage
- toll.rs
- CinderWave
- SoulPull
- FrenzyLeap
- FuseIsLit
- TusksShove
- GoldenLanes
- Executioner
- Trample
- .tick
- ReapingArc
- GraveMiasma
- .tick
- AxeCyclone
- CrownGuard
- RiteShow
- Rampager
- CutKind
- vanish.rs
- trade.rs
- Step
- Step
- Step
- Step
- Step
- Step
- Step
- Step
- Step
- Step

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 1196 edges
2. `Rng` - 585 edges
3. `Attack` - 330 edges
4. `up()` - 316 edges
5. `Score` - 303 edges
6. `Progress` - 262 edges
7. `Cue` - 194 edges
8. `lift()` - 189 edges
9. `sound()` - 185 edges
10. `Kind` - 176 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `AIM` --references--> `Look`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/look.rs
- `LOCKED` --references--> `Look`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/look.rs
- `ARRIVE` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/sound.rs
- `TURN` --references--> `Score`  [EXTRACTED]
  src/bosses/blaze/kit.rs → src/common/cine/sound.rs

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
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`
- 2-file cycle: `src/bosses/ravager/brain.rs -> src/bosses/ravager/stomp.rs -> src/bosses/ravager/brain.rs`
- 2-file cycle: `src/bosses/vindicator/brain.rs -> src/bosses/vindicator/cleave.rs -> src/bosses/vindicator/brain.rs`
- 2-file cycle: `src/bosses/vindicator/brain.rs -> src/bosses/vindicator/mark.rs -> src/bosses/vindicator/brain.rs`
- 2-file cycle: `src/common/neutral/attacks.rs -> src/common/neutral/shows.rs -> src/common/neutral/attacks.rs`

## Communities (217 total, 23 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.04
Nodes (76): CONFIG, CRASH, CUE, LAUNCH, CONFIG, CUE, SWEEP, CONFIG (+68 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.03
Nodes (50): points(), burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source() (+42 more)

### Community 3 - "compendium.rs"
Cohesion: 0.07
Nodes (42): BACK_ICON, BACK_SLOT, Book, BOOK, book(), cache(), CACHE, CacheKey (+34 more)

### Community 4 - "stage.rs"
Cohesion: 0.03
Nodes (89): AIM, ARRIVE, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, EMBER, FIRE_BLAST (+81 more)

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
Nodes (38): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+30 more)

### Community 14 - "phases.rs"
Cohesion: 0.08
Nodes (37): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, color(), DIED, display_name() (+29 more)

### Community 15 - "puff"
Cohesion: 0.04
Nodes (33): danger(), draw_tornado(), CrownSettings, Warden, lock(), new_pending(), Pending, Phase (+25 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.06
Nodes (32): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+24 more)

### Community 17 - "Zombie"
Cohesion: 0.17
Nodes (5): active(), clear(), lock(), set_immune(), Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.07
Nodes (25): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+17 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "Rng"
Cohesion: 0.06
Nodes (17): windup(), ground(), value(), ground(), value(), ground(), value(), ground() (+9 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 22 - "advancements.rs"
Cohesion: 0.09
Nodes (35): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+27 more)

### Community 23 - "Major bosses"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "neutral/rite.rs"
Cohesion: 0.06
Nodes (44): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick(), Burst (+36 more)

### Community 25 - "Kind"
Cohesion: 0.07
Nodes (58): AIM, arc_hit(), around(), body_height(), bulk(), danger(), GLOW, guarded() (+50 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (9): is_helper(), shrugs_off(), no_loot(), power(), BossKey, is_player(), Mod, SWEEP_EVERY (+1 more)

### Community 28 - "budget.rs"
Cohesion: 0.17
Nodes (19): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+11 more)

### Community 29 - "P"
Cohesion: 0.06
Nodes (54): Ability, Aura, BladesSpec, BurrowSpec, CageSpec, ClockSpec, ConstructSpec, DeathFx (+46 more)

### Community 30 - "ahead"
Cohesion: 0.08
Nodes (45): shape_axis(), near(), square_points(), ShrapnelBloom, arc_points(), lane_points(), turn_toward(), arc_points() (+37 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (33): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+25 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (45): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+37 more)

### Community 33 - "clicked"
Cohesion: 0.17
Nodes (14): a_defeated_boss_shines_and_its_tooltip_shows_its_bonus(), clicked(), defeated(), enqueue(), entry_slots(), every_boss_gets_a_page(), every_list_page_plans_distinct_slots_inside_the_menu(), page_bounds() (+6 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "sound.rs"
Cohesion: 0.04
Nodes (70): CONFIG, CUE, FOLLOW, GRAB, SLASH, ARRIVE, CONFIG, DEATH (+62 more)

### Community 36 - "health.rs"
Cohesion: 0.12
Nodes (19): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+11 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.14
Nodes (21): block_display(), compound(), DIMENSIONS, float(), floats(), helper_mob(), HELPERS, item_display_of() (+13 more)

### Community 39 - "silverfish/mod.rs"
Cohesion: 0.08
Nodes (18): ADVANCEMENT, ALTAR, CRAWL_CUE, FIGHT_SCALE, GNAW_CUE, INFESTED, is_marked(), KIND (+10 more)

### Community 40 - "passive/fx.rs"
Cohesion: 0.23
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 41 - "variant.rs"
Cohesion: 0.08
Nodes (22): apply_name(), apply_size(), Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget() (+14 more)

### Community 42 - "slime/mod.rs"
Cohesion: 0.04
Nodes (47): FIREBOMB, ADVANCEMENT, ALTAR, BROOD_CUE, FIGHT_SCALE, GLOBS, GLOBS_CUE, is_marked() (+39 more)

### Community 43 - "lattice.rs"
Cohesion: 0.15
Nodes (12): CALL, CONFIG, EmberLattice, ERUPT, FireWall, HALF, LENGTH, SECOND_AFTER (+4 more)

### Community 44 - "stray/mod.rs"
Cohesion: 0.04
Nodes (51): BARRAGE, SPEC, ADVANCEMENT, ALTAR, BELLOW, BELLOW_CUE, CHARGE_CUE, EARTHBREAK (+43 more)

### Community 45 - "Prop"
Cohesion: 0.05
Nodes (45): GOLD, ARMOR_ATTR, ARMOR_ID, ARRIVE, Coin, DEATH, GOLD_BLAST, Stack (+37 more)

### Community 46 - "mob/profile.rs"
Cohesion: 0.10
Nodes (35): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, display_id() (+27 more)

### Community 47 - "GaleGathers"
Cohesion: 0.22
Nodes (3): BreezeKit, GaleGathers, KIT

### Community 48 - "summoned/specials.rs"
Cohesion: 0.08
Nodes (24): GLACIAL, Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch (+16 more)

### Community 49 - "Look"
Cohesion: 0.06
Nodes (47): AIM, LOCKED, SAND, FORGE, CALL, CONFIG, CUE, SHATTER (+39 more)

### Community 50 - "summoned/moves.rs"
Cohesion: 0.04
Nodes (58): config_text(), config_text(), config_text(), MARK, CHARGE, config_text(), FRENZY, config_text() (+50 more)

### Community 51 - "turning_eye.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 52 - "discard_helper"
Cohesion: 0.04
Nodes (66): discard_helper(), BladesAttack, BladeState, Aim, Fall, Wait, BurrowAttack, burst() (+58 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.10
Nodes (12): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+4 more)

### Community 54 - "oath_line.rs"
Cohesion: 0.06
Nodes (35): ARRIVE, DEATH, Knight, TURN, AIM, around(), BLIGHT, bulk() (+27 more)

### Community 55 - "mob/boss.rs"
Cohesion: 0.09
Nodes (14): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+6 more)

### Community 56 - "mob/rite.rs"
Cohesion: 0.14
Nodes (21): active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME, OFFERINGS (+13 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.17
Nodes (18): check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item(), on_keystone() (+10 more)

### Community 58 - "Cadence"
Cohesion: 0.13
Nodes (13): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), same_seed_same_sequence(), unit_stays_in_range(), config_text() (+5 more)

### Community 59 - "BossAdvancement"
Cohesion: 0.16
Nodes (20): ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), BossAdvancement, announce(), apply_toughness() (+12 more)

### Community 60 - "shared.rs"
Cohesion: 0.08
Nodes (20): List, cross_off(), Settings, VerdictCleave, brand_ring(), NamedMark, AIM, arc_hit() (+12 more)

### Community 61 - "drowned/mod.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, GEYSER_CUE, KIND, MARKER, NAME (+6 more)

### Community 62 - "ServerHost"
Cohesion: 0.13
Nodes (8): points(), ease_out(), in_disc(), clear(), Delayed, len(), stage(), tick()

### Community 63 - "Score"
Cohesion: 0.02
Nodes (139): ARRIVE, BILE, DEATH, FEN_BLAST, MOSS, MUSHROOMS, PALETTE, RITE_FINALE (+131 more)

### Community 64 - "Presence"
Cohesion: 0.07
Nodes (8): Herd, HoglinKit, KIT, HuskKit, KIT, Fury, Mood, Presence

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "passive/boss.rs"
Cohesion: 0.09
Nodes (12): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+4 more)

### Community 67 - "Progress"
Cohesion: 0.06
Nodes (52): shard(), CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, exhausted() (+44 more)

### Community 68 - "fly"
Cohesion: 0.18
Nodes (8): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, Spot, strike_in_air()

### Community 69 - "transition.rs"
Cohesion: 0.11
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 70 - "pillager/mod.rs"
Cohesion: 0.07
Nodes (21): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+13 more)

### Community 71 - "look.rs"
Cohesion: 0.07
Nodes (22): CONFIG, CUE, Gore, Settings, SETTLE, Step, Settle, Wind (+14 more)

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "Cue"
Cohesion: 0.02
Nodes (147): ABILITIES, ADVANCEMENT, ALTAR, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME (+139 more)

### Community 74 - "piglin/mod.rs"
Cohesion: 0.03
Nodes (70): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+62 more)

### Community 75 - "Altar"
Cohesion: 0.15
Nodes (14): Altar, block_id(), cells_turns_and_board(), check(), KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE (+6 more)

### Community 76 - "Unyoked"
Cohesion: 0.09
Nodes (8): lock(), new_pending(), Pending, PitSettings, Unyoked, square_points(), RampageStomp, Settings

### Community 77 - "warden/mod.rs"
Cohesion: 0.06
Nodes (36): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+28 more)

### Community 78 - "WitheringGrip"
Cohesion: 0.11
Nodes (9): Settings, WitheringGrip, drain(), SandTomb, Settings, Step, Erupt, Well (+1 more)

### Community 79 - "RiteSpec"
Cohesion: 0.04
Nodes (60): ADVANCEMENT, ALTAR, FIGHT_SCALE, GOLDEN_AXE, is_marked(), KIND, MARKER_TAG, NAME (+52 more)

### Community 80 - "play"
Cohesion: 0.05
Nodes (16): Sunfall, arrow_pose(), Gyre, gyre_point(), Heartwood, Knot, UnlitFuse, Shroud (+8 more)

### Community 81 - "Ctx"
Cohesion: 0.05
Nodes (17): Ravager, Burrow, Settings, Watch, Summons, Hex, spend_souls(), Settings (+9 more)

### Community 82 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 84 - "skyhammer.rs"
Cohesion: 0.12
Nodes (11): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+3 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "wither_skeleton/mod.rs"
Cohesion: 0.13
Nodes (14): ADVANCEMENT, ALTAR, FIGHT_SCALE, is_marked(), KIND, MARKER_TAG, NAME, OWN_NAME (+6 more)

### Community 87 - "GoldenRush"
Cohesion: 0.09
Nodes (13): GoldenRush, Settings, Step, Lunge, Settle, Wind, CourtCharge, Settings (+5 more)

### Community 88 - "Pattern"
Cohesion: 0.13
Nodes (26): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+18 more)

### Community 89 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 90 - ".enrage"
Cohesion: 0.13
Nodes (4): BlazeKit, Crown, KIT, WellOfCinders

### Community 91 - "smoke.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 92 - "Boss"
Cohesion: 0.04
Nodes (51): ADVANCEMENTS, configs(), create(), END_ONLY, every_altar_is_valid_its_own_and_reachable_before_the_end(), configs(), config_text(), configs() (+43 more)

### Community 93 - "EnderDragon"
Cohesion: 0.07
Nodes (36): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+28 more)

### Community 94 - "armor.rs"
Cohesion: 0.21
Nodes (6): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), TOUGHNESS_MODIFIER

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
Cohesion: 0.05
Nodes (57): aim(), Cleave, Dart, Dash, discard_on(), glow(), ground(), Hex (+49 more)

### Community 99 - ".server_tick"
Cohesion: 0.13
Nodes (15): forget(), on_item(), tick(), forget_rites(), forget(), discard_all(), discard_if_unused(), discard_unused() (+7 more)

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "FenGivesBack"
Cohesion: 0.20
Nodes (3): BoggedKit, FenGivesBack, KIT

### Community 102 - "vex/mod.rs"
Cohesion: 0.08
Nodes (19): ADVANCEMENT, ALTAR, BLADES_CUE, BROOD_CUE, FIGHT_SCALE, Flicker, FLICKER_CUE, FlickerSettings (+11 more)

### Community 104 - "current"
Cohesion: 0.13
Nodes (15): Settings, Settings, Settings, Settings, bosses_keep_their_own_values(), current(), load(), lock() (+7 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - ".tick"
Cohesion: 0.16
Nodes (3): Hoard, KIT, PiglinKit

### Community 107 - "Pattern"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 108 - "Attack"
Cohesion: 0.06
Nodes (27): CONFIG, CUE, FLING, Settings, SETTLE, Step, Settle, Wind (+19 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "art.rs"
Cohesion: 0.03
Nodes (71): annulus(), disc(), display(), ground(), GROUND_DOWN, GROUND_UP, impact(), line() (+63 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "tick_keystones"
Cohesion: 0.33
Nodes (5): tick_keystones(), is_keystone(), is_keystone(), is_keystone(), is_keystone()

### Community 114 - "thirst.rs"
Cohesion: 0.19
Nodes (12): bar_text(), begin(), clear(), CONFIG, Fight, FIGHTS, in_shade(), Settings (+4 more)

### Community 115 - "gate.rs"
Cohesion: 0.20
Nodes (14): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+6 more)

### Community 116 - "ravager/hit.rs"
Cohesion: 0.22
Nodes (16): AIM, around(), body_height(), bulk(), cross_tiles(), danger(), disc_hit(), disc_points() (+8 more)

### Community 117 - "mobs.rs"
Cohesion: 0.16
Nodes (16): ability_count(), advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities() (+8 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - ".tick"
Cohesion: 0.19
Nodes (9): AxeThrow, Phase, Fly, Return, Wind, Seg, seg_point(), Settings (+1 more)

### Community 120 - ".tick"
Cohesion: 0.19
Nodes (10): plan(), Seg, seg_point(), Settings, Step, Leave, Run, Stumble (+2 more)

### Community 121 - "wrath.rs"
Cohesion: 0.18
Nodes (13): KIT, WrathKit, begin(), clear(), CONFIG, is_full(), Meter, METERS (+5 more)

### Community 122 - "PhaseSpec"
Cohesion: 0.03
Nodes (63): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+55 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.07
Nodes (25): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+17 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "Values"
Cohesion: 0.13
Nodes (13): Settings, Value, Number, Text, Values, effect(), flag(), num() (+5 more)

### Community 126 - "evoker/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_BOLT, CUE_CHAIN, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP (+7 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "ServerHost"
Cohesion: 0.33
Nodes (8): armored(), consume_altar(), face(), flesh_start(), start_spawning(), tick_rites(), weapon(), worn_down()

### Community 129 - "skyfall.rs"
Cohesion: 0.11
Nodes (12): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+4 more)

### Community 130 - ".tick"
Cohesion: 0.21
Nodes (5): add(), lerp(), orbit(), Rebirth, smooth()

### Community 131 - "ItemStack"
Cohesion: 0.54
Nodes (6): blank(), board_blank(), glint(), hide_equipment_tooltip(), render(), stack()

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
Cohesion: 0.47
Nodes (5): forget(), is_mini(), minis(), minis_are_remembered_and_forgotten(), note()

### Community 139 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 140 - "Voices"
Cohesion: 0.05
Nodes (21): Bloom, FenRain, Rootsnare, SporeBloom, Cyclone, CycloneLanes, Downburst, EyeOfTheStorm (+13 more)

### Community 141 - "zoglin/hit.rs"
Cohesion: 0.23
Nodes (15): AIM, arc_hit(), arc_points(), around(), body_height(), bulk(), danger(), disc_points() (+7 more)

### Community 142 - "Tier"
Cohesion: 0.29
Nodes (6): bonus_line(), Tier, FinalBoss, MajorBoss, MiniBoss, MobBoss

### Community 143 - "distance"
Cohesion: 0.09
Nodes (13): SoulTether, a_guard_holds_toward_the_blow_or_up(), block(), BREAK_INSET, break_path(), distance(), faces(), guarding() (+5 more)

### Community 144 - "piglin_brute/hit.rs"
Cohesion: 0.24
Nodes (14): AIM, around(), bulk(), danger(), disc_hit(), disc_points(), GLOW, guarded() (+6 more)

### Community 145 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 146 - "hashmap"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 147 - "knock.rs"
Cohesion: 0.16
Nodes (9): CONFIG, CUE, FIRE, KnockbackShot, Settings, Step, Fly, Leave (+1 more)

### Community 148 - "shot.rs"
Cohesion: 0.16
Nodes (9): BoneShot, CONFIG, CUE, FIRE, Settings, Step, Fly, Leave (+1 more)

### Community 149 - "plague.rs"
Cohesion: 0.16
Nodes (10): BREATH, CLOUD, CONFIG, CUE, PlagueCloud, PUFF, Settings, Step (+2 more)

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
Cohesion: 0.19
Nodes (4): mimic(), Settings, HollowScepter, Settings

### Community 156 - ".tick"
Cohesion: 0.17
Nodes (7): Lurch, Settings, Step, Lunge, Settle, Wind, particles()

### Community 157 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 158 - "EmeraldToss"
Cohesion: 0.18
Nodes (6): EmeraldToss, Settings, Step, Fly, Leave, Wind

### Community 159 - "Boss redesign — S2 (melee / brute / undead)"
Cohesion: 0.13
Nodes (14): Boss redesign — S2 (melee / brute / undead), Hoglin — The Crimson Hoglin (done) — tranche 2, Husk — Dune Husk (done), Master plan (first tranche: Vindicator, Husk, Zombie), Piglin Brute — The Gilded Warden (done) — tranche 3, Piglin — The Hoardkeeper (done) — tranche 3, S2 boss redesign — resume state, Skeleton — The Bonewright (done) — tranche 2 (+6 more)

### Community 160 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 161 - "endermite/mod.rs"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT (+5 more)

### Community 162 - "ghast/mod.rs"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CUE_BARRAGE, CUE_CAGE, CUE_ORBIT, CUE_TEARS, CUE_WALL (+5 more)

### Community 164 - "magma_cube/mod.rs"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL (+5 more)

### Community 165 - "State"
Cohesion: 0.40
Nodes (5): State, Attacking, Dead, Idle, Recovering

### Community 166 - "coin_toll.rs"
Cohesion: 0.19
Nodes (8): BURST, CoinToll, CONFIG, CUE, Settings, Step, Leave, Wind

### Community 167 - "spider/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME (+5 more)

### Community 171 - "StampedeRun"
Cohesion: 0.15
Nodes (8): Settings, StampedeRun, Step, Daze, Leave, Run, Skid, Wind

### Community 172 - "Reforge"
Cohesion: 0.18
Nodes (5): Reforge, Settings, Step, Channel, Leave

### Community 173 - ".tick"
Cohesion: 0.19
Nodes (6): BlackFlame, Settings, Step, Erupt, Leave, Wind

### Community 174 - "FearlessCharge"
Cohesion: 0.15
Nodes (8): FearlessCharge, Settings, Step, Daze, Leave, Run, Skid, Wind

### Community 177 - "list"
Cohesion: 0.32
Nodes (11): arrow_fill(), block_name(), Fill, Job, list(), Page, plain(), plan() (+3 more)

### Community 180 - "ZoglinTusks"
Cohesion: 0.19
Nodes (5): Settings, Step, Leave, Wind, ZoglinTusks

### Community 181 - "Audience"
Cohesion: 0.18
Nodes (5): Audience, Settings, Step, Channel, Leave

### Community 182 - "load_config"
Cohesion: 0.20
Nodes (4): file_names_round_trip(), file_of(), name_of(), load_config()

### Community 183 - "Boss redesign — live progress (resume state)"
Cohesion: 0.17
Nodes (11): After all 42 are done (release checklist), Boss redesign — live progress (resume state), How the team worked, Known notes carried forward, Next tranches once current WIP lands, Progress table (42 bosses; Wither & Warden excluded), S1 — `D:\Code\jab-s1`, branch `redesign/s1` (notes: `docs/REDESIGN_S1.md`), S2 — `D:\Code\jab-s2`, branch `redesign/s2` (notes: `docs/REDESIGN_S2.md`) (+3 more)

### Community 184 - "EyesInThePale"
Cohesion: 0.20
Nodes (3): CreakingKit, EyesInThePale, KIT

### Community 186 - "GildedCage"
Cohesion: 0.17
Nodes (5): GildedCage, Settings, Step, Hold, Wind

### Community 187 - "toll.rs"
Cohesion: 0.29
Nodes (7): clear(), CONFIG, drop_coins(), DROPS, lock(), Settings, take_drops()

### Community 188 - "CinderWave"
Cohesion: 0.17
Nodes (6): CinderWave, Settings, Step, Leave, Travel, Wind

### Community 189 - "SoulPull"
Cohesion: 0.17
Nodes (6): Settings, SoulPull, Step, BurstWind, Leave, Wind

### Community 190 - "FrenzyLeap"
Cohesion: 0.18
Nodes (6): FrenzyLeap, Settings, Step, Jump, Settle, Wind

### Community 191 - "FuseIsLit"
Cohesion: 0.22
Nodes (3): CreeperKit, FuseIsLit, KIT

### Community 192 - "TusksShove"
Cohesion: 0.18
Nodes (5): Settings, Step, Leave, Wind, TusksShove

### Community 193 - "GoldenLanes"
Cohesion: 0.18
Nodes (5): GoldenLanes, Settings, Step, Leave, Wind

### Community 197 - "ReapingArc"
Cohesion: 0.18
Nodes (5): ReapingArc, Settings, Step, Leave, Wind

### Community 198 - "GraveMiasma"
Cohesion: 0.20
Nodes (5): GraveMiasma, Settings, Step, Cloud, Wind

### Community 204 - "CutKind"
Cohesion: 0.25
Nodes (8): CutKind, Arc, Overhead, Verdict, Step, Leave, Stagger, Wind

### Community 205 - "vanish.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish

### Community 206 - "trade.rs"
Cohesion: 0.52
Nodes (4): lock(), new_pending(), Pending, Trade

### Community 207 - "Step"
Cohesion: 0.33
Nodes (6): Step, CounterWind, Guard, RebukeWind, Recover, Stagger

### Community 208 - "Step"
Cohesion: 0.40
Nodes (5): Step, Ring, SecondWind, Settle, Wind

### Community 209 - "Step"
Cohesion: 0.50
Nodes (4): Step, FollowWind, Leave, Wind

### Community 210 - "Step"
Cohesion: 0.50
Nodes (4): Step, Settle, Wave, Wind

### Community 211 - "Step"
Cohesion: 0.50
Nodes (4): Step, Guard, Leave, Wind

### Community 212 - "Step"
Cohesion: 0.50
Nodes (4): Step, Fall, Rise, Settle

### Community 213 - "Step"
Cohesion: 0.67
Nodes (3): Step, Hidden, Out

### Community 214 - "Step"
Cohesion: 0.67
Nodes (3): Step, Settle, Wind

### Community 215 - "Step"
Cohesion: 0.67
Nodes (3): Step, Settle, Wind

### Community 216 - "Step"
Cohesion: 0.67
Nodes (3): Step, Settle, Wind

## Knowledge Gaps
- **302 isolated node(s):** `mod-just-another-bosses`, `Aim`, `Air`, `Stuck`, `Hidden` (+297 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1765 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `config.rs`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `stage.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `puff`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `Rng`, `soul_rend.rs`, `neutral/rite.rs`, `Kind`, `souls.rs`, `lib.rs`, `ahead`, `skeleton/mod.rs`, `zombie/mod.rs`, `sound.rs`, `health.rs`, `common/fx.rs`, `silverfish/mod.rs`, `variant.rs`, `slime/mod.rs`, `lattice.rs`, `stray/mod.rs`, `Prop`, `GaleGathers`, `summoned/specials.rs`, `Look`, `summoned/moves.rs`, `turning_eye.rs`, `discard_helper`, `neutral/boss.rs`, `oath_line.rs`, `mob/boss.rs`, `shared.rs`, `Score`, `Presence`, `passive/boss.rs`, `Progress`, `fly`, `transition.rs`, `pillager/mod.rs`, `look.rs`, `Cue`, `Unyoked`, `warden/mod.rs`, `WitheringGrip`, `play`, `starless.rs`, `skyhammer.rs`, `GoldenRush`, `.enrage`, `smoke.rs`, `Boss`, `EnderDragon`, `armor.rs`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `wing_gale.rs`, `FenGivesBack`, `vex/mod.rs`, `SoulWhirl`, `.tick`, `Attack`, `art.rs`, `thirst.rs`, `ravager/hit.rs`, `.tick`, `.tick`, `wrath.rs`, `soul_rift.rs`, `crystal_lance.rs`, `ServerHost`, `skyfall.rs`, `DryCleave`, `passive/effects.rs`, `piglin/hit.rs`, `Voices`, `zoglin/hit.rs`, `distance`, `piglin_brute/hit.rs`, `knock.rs`, `shot.rs`, `plague.rs`, `StuckVolley`, `Wheel`, `slam.rs`, `tag`, `HollowScepter`, `.tick`, `EmeraldToss`, `SoulBlade`, `coin_toll.rs`, `Vindicator`, `.tick`, `StampedeRun`, `Reforge`, `.tick`, `FearlessCharge`, `ZoglinTusks`, `Audience`, `EyesInThePale`, `DuneWalk`, `GildedCage`, `CinderWave`, `SoulPull`, `FrenzyLeap`, `FuseIsLit`, `TusksShove`, `GoldenLanes`, `Executioner`, `Trample`, `.tick`, `ReapingArc`, `GraveMiasma`, `.tick`, `AxeCyclone`, `CrownGuard`, `RiteShow`, `Rampager`, `vanish.rs`?**
  _High betweenness centrality (0.288) - this node is a cross-community bridge._
- **What connects `mod-just-another-bosses`, `Aim`, `Air` to the rest of the system?**
  _302 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03737646001796945 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `config.rs`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `stage.rs`, `soul_tether.rs`, `wither/mod.rs`, `puff`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `ahead`, `skeleton/mod.rs`, `zombie/mod.rs`, `sound.rs`, `silverfish/mod.rs`, `variant.rs`, `slime/mod.rs`, `lattice.rs`, `stray/mod.rs`, `Prop`, `GaleGathers`, `summoned/specials.rs`, `Look`, `summoned/moves.rs`, `turning_eye.rs`, `discard_helper`, `neutral/boss.rs`, `oath_line.rs`, `mob/boss.rs`, `shared.rs`, `Score`, `Presence`, `passive/boss.rs`, `Progress`, `fly`, `pillager/mod.rs`, `look.rs`, `Cue`, `Unyoked`, `warden/mod.rs`, `WitheringGrip`, `play`, `Ctx`, `starless.rs`, `skyhammer.rs`, `GoldenRush`, `.enrage`, `smoke.rs`, `EnderDragon`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `wing_gale.rs`, `FenGivesBack`, `vex/mod.rs`, `SoulWhirl`, `.tick`, `art.rs`, `.tick`, `.tick`, `wrath.rs`, `crystal_lance.rs`, `skyfall.rs`, `DryCleave`, `Voices`, `distance`, `knock.rs`, `shot.rs`, `plague.rs`, `StuckVolley`, `Wheel`, `slam.rs`, `HollowScepter`, `.tick`, `EmeraldToss`, `SoulBlade`, `State`, `coin_toll.rs`, `Vindicator`, `StampedeRun`, `Reforge`, `.tick`, `FearlessCharge`, `ZoglinTusks`, `Audience`, `EyesInThePale`, `DuneWalk`, `GildedCage`, `CinderWave`, `SoulPull`, `FrenzyLeap`, `FuseIsLit`, `TusksShove`, `GoldenLanes`, `Executioner`, `Trample`, `.tick`, `ReapingArc`, `GraveMiasma`, `.tick`, `AxeCyclone`, `CrownGuard`, `RiteShow`, `Rampager`, `vanish.rs`?**
  _High betweenness centrality (0.116) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06554621848739496 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Rng` to `config.rs`, `soul_meteor_barrage.rs`, `mob/attacks.rs`, `stage.rs`, `soul_tether.rs`, `wither/mod.rs`, `puff`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `soul_rend.rs`, `ahead`, `skeleton/mod.rs`, `zombie/mod.rs`, `sound.rs`, `silverfish/mod.rs`, `variant.rs`, `slime/mod.rs`, `lattice.rs`, `stray/mod.rs`, `Prop`, `GaleGathers`, `summoned/specials.rs`, `Look`, `summoned/moves.rs`, `turning_eye.rs`, `discard_helper`, `neutral/boss.rs`, `oath_line.rs`, `mob/boss.rs`, `mob/rite.rs`, `Cadence`, `shared.rs`, `ServerHost`, `Score`, `Presence`, `passive/boss.rs`, `Progress`, `fly`, `transition.rs`, `pillager/mod.rs`, `look.rs`, `Cue`, `Unyoked`, `warden/mod.rs`, `WitheringGrip`, `play`, `Ctx`, `starless.rs`, `skyhammer.rs`, `.enrage`, `smoke.rs`, `EnderDragon`, `void_cascade.rs`, `rods.rs`, `shows.rs`, `wing_gale.rs`, `FenGivesBack`, `vex/mod.rs`, `SoulWhirl`, `.tick`, `Attack`, `art.rs`, `.tick`, `.tick`, `wrath.rs`, `soul_rift.rs`, `crystal_lance.rs`, `skyfall.rs`, `DryCleave`, `Voices`, `distance`, `knock.rs`, `shot.rs`, `plague.rs`, `StuckVolley`, `Wheel`, `slam.rs`, `HollowScepter`, `.tick`, `EmeraldToss`, `promote.rs`, `SoulBlade`, `coin_toll.rs`, `Vindicator`, `.tick`, `Reforge`, `.tick`, `ZoglinTusks`, `Audience`, `EyesInThePale`, `DuneWalk`, `FuseIsLit`, `Trample`, `.tick`, `.tick`, `AxeCyclone`, `CrownGuard`, `RiteShow`, `Rampager`, `vanish.rs`?**
  _High betweenness centrality (0.093) - this node is a cross-community bridge._
- **Should `mob/attacks.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.033766233766233764 - nodes in this community are weakly interconnected._