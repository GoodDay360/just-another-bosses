# Graph Report - just-another-bosses  (2026-12-14)

## Corpus Check
- 143 files · ~191,124 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 3913 nodes · 10374 edges · 152 communities (138 shown, 14 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 290 edges (avg confidence: 0.81)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3cc8f57b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- soul_rift.rs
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
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Bosses: every ability
- Skeleton
- arrow_rain.rs
- souls.rs
- lib.rs
- gate.rs
- Cadence
- block
- skeleton/mod.rs
- zombie/mod.rs
- zombie_villager/mod.rs
- warden/rebirth.rs
- Ctx
- Wither
- fx.rs
- reset_config.sh
- art.rs
- Attack
- Variant
- lift
- SoulTether
- session_d/attacks.rs
- session_c/rite.rs
- .tick
- cue.rs
- Progress
- Step
- Step
- ring
- Ctx
- State
- Step
- Scaling
- piglin_brute/mod.rs
- session_d/rite.rs
- session_c/boss.rs
- Settings
- Move
- tick_spawning
- sound
- Step
- .tick
- ServerHost
- health.rs
- souls_power.rs
- pillager/mod.rs
- files
- vex/mod.rs
- Phase
- dash.rs
- guardian.rs
- breeze.rs
- session_c/attacks.rs
- slime/mod.rs
- Tuning
- common/rite.rs
- Rng
- discard_helper
- PhaseSpec
- evoker.rs
- Tier
- Session A: hostile mob bosses
- moves.rs
- zoglin/mod.rs
- creaking.rs
- ravager/mod.rs
- endermite.rs
- wither_skeleton/mod.rs
- Shape
- EnderDragon
- ghast.rs
- Cue
- void_cascade.rs
- session_a/rite.rs
- Pattern
- Values
- vindicator/mod.rs
- Kind
- discard
- session_d/profile.rs
- transition.rs
- AGENT_COMMS — shared coordination log
- configs
- Session D: the summoned
- config_text
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- session_d/fx.rs
- Wither
- MarkState
- magma_cube.rs
- blade_rotation
- phantom.rs
- Boss
- speech.rs
- session_a/mod.rs
- guard.rs
- starless.rs
- session_b/mod.rs
- variant.rs
- Session B: hostile mob bosses
- session_d/mod.rs
- ender_storm.rs
- crystal_lance.rs
- Move
- skyfall.rs
- .tick
- skyhammer.rs
- Session B progress — hostile-mob bosses
- LineAttack
- hashset
- Design
- strikes.rs
- Session C progress — mob bosses
- Mob bosses (Session C)
- promote.rs
- turning_eye.rs
- yielding.rs
- .register
- LeapDefaults
- State
- State
- State
- Move
- Rebirth
- Outcome
- Settings
- Settings

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 573 edges
2. `Cue` - 279 edges
3. `Rng` - 215 edges
4. `sound()` - 179 edges
5. `Attack` - 164 edges
6. `burst()` - 159 edges
7. `lift()` - 142 edges
8. `BossAdvancement` - 131 edges
9. `Progress` - 108 edges
10. `PhaseSpec` - 103 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `disc()` --calls--> `block()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs
- `disc()` --calls--> `guarding_against()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs
- `disc()` --references--> `Kind`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/damage.rs
- `line()` --calls--> `block()`  [INFERRED]
  src/bosses/ender_dragon/art.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (152 total, 14 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.13
Nodes (23): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+15 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.08
Nodes (21): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+13 more)

### Community 3 - "compendium.rs"
Cohesion: 0.08
Nodes (43): arrow(), BACK_ICON, BACK_SLOT, blank(), build(), clicked(), closed(), COMMAND (+35 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.13
Nodes (10): CUE, display_nbt(), lerp(), Phase, Aim, Done, Fall, Return (+2 more)

### Community 5 - "steps"
Cohesion: 0.05
Nodes (43): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+35 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.22
Nodes (6): The Dragon's Vigil, The Last Flight, The Lore of the Rift, The Rift, The Seal, The Undying

### Community 12 - "soul_tether.rs"
Cohesion: 0.07
Nodes (25): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+17 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (26): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+18 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (41): is_boss(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+33 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.12
Nodes (11): set_immune(), Settings, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+3 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.05
Nodes (34): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+26 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+42 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Advancements, Arrow Rain, Bosses: every ability, Coming later, Souls Power, The arrival, The Bonewright (skeleton), the Last Archer, The dash (+6 more)

### Community 24 - "Skeleton"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (6): is_helper(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "gate.rs"
Cohesion: 0.09
Nodes (13): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 29 - "Cadence"
Cohesion: 0.23
Nodes (7): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), same_seed_same_sequence(), unit_stays_in_range()

### Community 30 - "block"
Cohesion: 0.06
Nodes (25): segment_distance(), Charge, ChargeSettings, lunge_spot(), hurt_zone(), Dash, KIND, REAR_BACK (+17 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (37): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+29 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (61): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+53 more)

### Community 33 - "zombie_villager/mod.rs"
Cohesion: 0.02
Nodes (115): BurstDefaults, RITE, SPEC, WAR_CRY, RITE, SPEC, BELLOW, RITE (+107 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Ctx"
Cohesion: 0.04
Nodes (15): Leap, Style, summon_adds(), Brute, Pillager, Ravager, Swarm, Watch (+7 more)

### Community 37 - "fx.rs"
Cohesion: 0.08
Nodes (29): helper_nbt(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+21 more)

### Community 39 - "art.rs"
Cohesion: 0.05
Nodes (40): disc(), ground(), GROUND_DOWN, GROUND_UP, impact(), line(), mark_disc(), mark_lane() (+32 more)

### Community 40 - "Attack"
Cohesion: 0.11
Nodes (15): DebuffAttack, PullAttack, WaveAttack, Ring, Sweep, CUE, DISTANCE_DEFAULT, Smoke (+7 more)

### Community 41 - "Variant"
Cohesion: 0.17
Nodes (4): Armor, Brain, Settings, Variant

### Community 42 - "lift"
Cohesion: 0.18
Nodes (11): burst(), horizontal(), hurt(), play_cue(), points(), ring(), sound(), teleport() (+3 more)

### Community 43 - "SoulTether"
Cohesion: 0.31
Nodes (3): ground(), Settings, SoulTether

### Community 44 - "session_d/attacks.rs"
Cohesion: 0.08
Nodes (18): cue_of(), DebuffAttack, discard(), MarkAttack, MarkState, Aim, Done, Fall (+10 more)

### Community 45 - "session_c/rite.rs"
Cohesion: 0.06
Nodes (41): Burst, BURSTS, bursts(), forget(), glow(), PIECES, tick(), create() (+33 more)

### Community 46 - ".tick"
Cohesion: 0.27
Nodes (5): spend_souls(), lunge_ticks(), SoulRend, Refund, spend()

### Community 47 - "cue.rs"
Cohesion: 0.10
Nodes (10): CUE, Burrow, CUE, Settings, CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish (+2 more)

### Community 48 - "Progress"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - "ring"
Cohesion: 0.10
Nodes (7): rise(), SoulBlade, Meteor, ritual_lightning(), line(), points(), ring()

### Community 52 - "Ctx"
Cohesion: 0.10
Nodes (21): burst(), helper_nbt(), horizontal(), hurt(), LineAttack, LineSpec, MarkAttack, normalize() (+13 more)

### Community 53 - "State"
Cohesion: 0.15
Nodes (9): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Warden (+1 more)

### Community 54 - "Step"
Cohesion: 0.21
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 55 - "Scaling"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+8 more)

### Community 56 - "piglin_brute/mod.rs"
Cohesion: 0.04
Nodes (56): ChargeDefaults, SweepDefaults, ADVANCEMENT, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE (+48 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.07
Nodes (32): Burst, BURSTS, forget(), IMPLODE, SCATTER, tick(), Burst, BURSTS (+24 more)

### Community 58 - "session_c/boss.rs"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 59 - "Settings"
Cohesion: 0.18
Nodes (7): fly(), height(), hit(), Settings, SoulMeteorBarrage, Spot, strike_in_air()

### Community 60 - "Move"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.11
Nodes (30): every_ritual_is_the_same_ring_and_matches_its_advancement(), Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece (+22 more)

### Community 62 - "sound"
Cohesion: 0.07
Nodes (22): start_death(), start(), Choir, Frenzied, start(), spawn_display(), start_look(), exhausted() (+14 more)

### Community 63 - "Step"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 64 - ".tick"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "ServerHost"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count() (+10 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.19
Nodes (17): ADVANCEMENT, BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted() (+9 more)

### Community 69 - "pillager/mod.rs"
Cohesion: 0.07
Nodes (30): RainDefaults, GOLD_TOSS, ADVANCEMENT, ARROW, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK (+22 more)

### Community 70 - "files"
Cohesion: 0.11
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 71 - "vex/mod.rs"
Cohesion: 0.06
Nodes (32): RingDefaults, SLAM, MARK, QUAKE, MIRE, MARK, ADVANCEMENT, BROOD_CUE (+24 more)

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (19): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural boss variants (no Session A rites), Everything configurable, Follow-up: deterministic rites (integrator request), Gear (server-side only), Implementation order (one commit per mob) (+11 more)

### Community 73 - "dash.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 74 - "guardian.rs"
Cohesion: 0.03
Nodes (74): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLUSTER, CUE_CORE, CUE_LINE, CUE_RING, KIND (+66 more)

### Community 75 - "breeze.rs"
Cohesion: 0.03
Nodes (76): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+68 more)

### Community 76 - "session_c/attacks.rs"
Cohesion: 0.19
Nodes (17): aim(), Cleave, Dart, Dash, glow(), ground(), Hex, Howl (+9 more)

### Community 77 - "slime/mod.rs"
Cohesion: 0.08
Nodes (22): ADVANCEMENT, BROOD_CUE, DOWNPOUR_CUE, FIGHT_SCALE, is_marked(), KIND, MARKER_TAG, MAX_HEALTH (+14 more)

### Community 78 - "Tuning"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+10 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.16
Nodes (19): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), offering_at() (+11 more)

### Community 80 - "Rng"
Cohesion: 0.09
Nodes (18): Field, Settings, discard(), glide(), impact(), lay_effect(), line_tell(), push() (+10 more)

### Community 81 - "discard_helper"
Cohesion: 0.12
Nodes (3): discard_on(), Sigil, discard_helper()

### Community 82 - "PhaseSpec"
Cohesion: 0.04
Nodes (45): PHASES, ABILITIES, ADVANCEMENT, CHARGE_CUE, KIND, MARKER, NAME, PHASES (+37 more)

### Community 83 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+10 more)

### Community 84 - "Tier"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, ANCHOR_CUE, CREW_CUE, GEYSER_CUE, KIND, MARKER, NAME (+11 more)

### Community 85 - "Session A: hostile mob bosses"
Cohesion: 0.12
Nodes (16): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Creaking: The Heartless Wood (mini-boss), Creeper: The Last Fuse, Elder Guardian: Tyrant of the Deep (mini-boss), Endermite: The Pearl's Debt, Evoker: The Rite Unspoken (mini-boss) (+8 more)

### Community 86 - "moves.rs"
Cohesion: 0.10
Nodes (10): add_nbt(), Burst, BURST_LOCK, BurstSettings, Rain, RainSettings, RingSettings, segment_distance() (+2 more)

### Community 87 - "zoglin/mod.rs"
Cohesion: 0.09
Nodes (19): ADVANCEMENT, BELLOW_CUE, CRIMSON, FIGHT_SCALE, FLESH, FRENZY_CUE, FUNGUS, GORE_CUE (+11 more)

### Community 88 - "creaking.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+8 more)

### Community 89 - "ravager/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, ESCORT_CUE, FIGHT_SCALE, FRENZY_CUE, HAY (+12 more)

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_BURROW, CUE_MOLT, CUE_RUSH, KIND (+8 more)

### Community 91 - "wither_skeleton/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, BLACKSTONE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked(), KIND (+12 more)

### Community 92 - "Shape"
Cohesion: 0.10
Nodes (16): Ability, Profile, Shape, Ambush, Cleave, Dash, Hex, Howl (+8 more)

### Community 93 - "EnderDragon"
Cohesion: 0.20
Nodes (4): forget(), Anchor, EnderDragon, Settings

### Community 94 - "ghast.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+8 more)

### Community 95 - "Cue"
Cohesion: 0.04
Nodes (65): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+57 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (16): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+8 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.18
Nodes (14): altar_at(), consume_altar(), forget(), Offering, OFFERING_LIFETIME, OFFERINGS, offerings_at(), on_item() (+6 more)

### Community 98 - "Pattern"
Cohesion: 0.23
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 99 - "Values"
Cohesion: 0.12
Nodes (21): effect(), flag(), kind(), kind_name(), num(), Pattern, Debuff, Line (+13 more)

### Community 100 - "vindicator/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, AXE, CLEAVE_CUE, COBBLE, FIGHT_SCALE, GUARD_CUE, HURL_CUE, is_marked() (+11 more)

### Community 101 - "Kind"
Cohesion: 0.18
Nodes (7): WaveSpec, DebuffSpec, PullSpec, WaveSpec, Kind, Physical, Soul

### Community 103 - "session_d/profile.rs"
Cohesion: 0.26
Nodes (13): Ability, Aura, DeathFx, Display, display_id(), GearPiece, is_block(), LineSpec (+5 more)

### Community 104 - "transition.rs"
Cohesion: 0.10
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "configs"
Cohesion: 0.20
Nodes (4): configs(), configs(), configs(), load_config()

### Community 107 - "Session D: the summoned"
Cohesion: 0.22
Nodes (9): Session D: the summoned, Stats, The First Root (sniffer, optional), The Gilded (piglin), The Hourkeeper (copper golem), The Long Cold (polar bear, mini-boss), The Snowbound Sentinel (snow golem), The Unquiet (zombified piglin) (+1 more)

### Community 108 - "config_text"
Cohesion: 0.32
Nodes (20): burst_config(), charge_config(), leap_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text() (+12 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.22
Nodes (8): Commits, Design decisions, Inventory at start, Known issues / follow-ups, Merge with `main`, Session D — Wither upgrade + neutral/passive mob bosses, Shared files touched (append/bottom only), Status

### Community 111 - "session_d/fx.rs"
Cohesion: 0.43
Nodes (4): Particles, particles(), PARTICLES, register()

### Community 112 - "Wither"
Cohesion: 0.33
Nodes (6): Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, The fight, The rebirth, Wither

### Community 113 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 114 - "magma_cube.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ERUPT, CUE_LEAP, CUE_MELT, CUE_SPLIT, CUE_WAVE, KIND (+8 more)

### Community 115 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

### Community 116 - "phantom.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_FADE, CUE_HUNT, CUE_SCREECH, CUE_SWOOP, CUE_TALONS (+9 more)

### Community 117 - "Boss"
Cohesion: 0.09
Nodes (15): create(), new(), new(), new(), new(), new(), new(), new() (+7 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "session_a/mod.rs"
Cohesion: 0.21
Nodes (10): config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), forget(), is_marked(), on_item(), on_spawned() (+2 more)

### Community 120 - "guard.rs"
Cohesion: 0.28
Nodes (14): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, hold(), holds_death(), KEEP_ALIVE, note_damage(), observe() (+6 more)

### Community 121 - "starless.rs"
Cohesion: 0.15
Nodes (11): AFTER, CONFIG, FALL, KIND, RADIUS, Settings, Spot, SPREAD_MAX (+3 more)

### Community 122 - "session_b/mod.rs"
Cohesion: 0.16
Nodes (11): advancement_for_kind(), ADVANCEMENTS, create(), advancement_for_kind(), advancement_for_kind(), forget_rites(), on_item(), RITES (+3 more)

### Community 123 - "variant.rs"
Cohesion: 0.17
Nodes (11): Prelude, Rise, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, no_drop(), RISE (+3 more)

### Community 124 - "Session B: hostile mob bosses"
Cohesion: 0.13
Nodes (15): Piglin Brute: The Gilded Brute (mini-boss), Pillager: The Red Hand, Ravager: The Unyoked (mini-boss), Rites and stats at a glance, Session B: hostile mob bosses, Shulker: The Sealed Choir, Silverfish: The Quiet Swarm, Slime: The Swallowing Mire (+7 more)

### Community 125 - "session_d/mod.rs"
Cohesion: 0.23
Nodes (9): config_text(), configs(), create(), forget(), is_marked(), on_item(), PROFILES, register() (+1 more)

### Community 126 - "ender_storm.rs"
Cohesion: 0.16
Nodes (10): AFTER, COLUMNS, CONFIG, EnderStorm, HALF_WIDTH, KIND, Lane, LENGTH (+2 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.18
Nodes (9): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LOCK, MAX_BEAMS (+1 more)

### Community 128 - "Move"
Cohesion: 0.17
Nodes (10): Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer, Starless, TurningEye (+2 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.17
Nodes (9): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+1 more)

### Community 130 - ".tick"
Cohesion: 0.27
Nodes (3): forget(), tick(), Transition

### Community 131 - "skyhammer.rs"
Cohesion: 0.18
Nodes (7): AFTER, CONFIG, DIVE, KIND, LOCK, Settings, Skyhammer

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.17
Nodes (11): Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory (inspected 2026-12-14, `main` @ 02bb974), Per-boss plan (abilities: 4–6 each, unique cue each), SDK pin (final), Session B progress — hostile-mob bosses (+3 more)

### Community 133 - "LineAttack"
Cohesion: 0.32
Nodes (3): LineAttack, LineSpec, normalize()

### Community 134 - "hashset"
Cohesion: 0.20
Nodes (6): AFTER, CONFIG, KIND, LOCK, Settings, WingGale

### Community 135 - "Design"
Cohesion: 0.18
Nodes (10): Abilities (9), Crystals, Design, Flight, Inventory (start of Session E, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+2 more)

### Community 136 - "strikes.rs"
Cohesion: 0.27
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.20
Nodes (9): Code layout, Commits (in order), Decisions, Known limitations / follow-ups, Session C progress — mob bosses, Shared-file edits (kept minimal), Stats (defaults; see each boss's config for the same numbers), Status (+1 more)

### Community 138 - "Mob bosses (Session C)"
Cohesion: 0.22
Nodes (9): Advancements, Deep Brood, what the mine buried (Cave Spider, normal), Drowned Admiral, captain of the last crew (Drowned, normal), Grey Hunt, the pack that does not tire (Wolf, normal), Iron Oath, Warden of the Hearth (Iron Golem, mini-boss), Long Look, Unblinking Enderman (normal), Mob bosses (Session C), Stats (+1 more)

### Community 140 - "turning_eye.rs"
Cohesion: 0.22
Nodes (7): AFTER, CONFIG, HALF_WIDTH, KIND, PIVOT, RADIUS, Settings

### Community 141 - "yielding.rs"
Cohesion: 0.22
Nodes (6): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, PERCH

### Community 143 - "LeapDefaults"
Cohesion: 0.29
Nodes (5): LeapDefaults, LeapSettings, LEAP, QUAKE, LEAPGORE

### Community 144 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Transition

### Community 145 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 146 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 149 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

## Knowledge Gaps
- **141 isolated node(s):** `mod-just-another-bosses`, `VoidCascade`, `WingGale`, `EnderStorm`, `Breath` (+136 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1306 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `Move`, `skyfall.rs`, `soul_meteor_barrage.rs`, `skyhammer.rs`, `soul_rift.rs`, `LineAttack`, `hashset`, `sword_throw.rs`, `.tick`, `turning_eye.rs`, `yielding.rs`, `wither/mod.rs`, `soul_tether.rs`, `soul_whirl.rs`, `Zombie`, `phases.rs`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Skeleton`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `gate.rs`, `block`, `skeleton/mod.rs`, `zombie/mod.rs`, `zombie_villager/mod.rs`, `Wither`, `art.rs`, `Attack`, `Variant`, `lift`, `SoulTether`, `session_d/attacks.rs`, `session_c/rite.rs`, `.tick`, `cue.rs`, `Progress`, `ring`, `Ctx`, `State`, `Step`, `piglin_brute/mod.rs`, `session_d/rite.rs`, `session_c/boss.rs`, `Settings`, `sound`, `health.rs`, `pillager/mod.rs`, `vex/mod.rs`, `session_c/attacks.rs`, `slime/mod.rs`, `Rng`, `moves.rs`, `zoglin/mod.rs`, `ravager/mod.rs`, `wither_skeleton/mod.rs`, `EnderDragon`, `Cue`, `void_cascade.rs`, `vindicator/mod.rs`, `transition.rs`, `Boss`, `starless.rs`, `variant.rs`, `ender_storm.rs`, `crystal_lance.rs`?**
  _High betweenness centrality (0.246) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `VoidCascade`, `WingGale` to the rest of the system?**
  _141 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1339031339031339 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `souls_power.rs` to `compendium.rs`, `wither/mod.rs`, `warden/mod.rs`, `advancements.rs`, `gate.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `zombie_villager/mod.rs`, `session_c/rite.rs`, `Scaling`, `piglin_brute/mod.rs`, `Move`, `tick_spawning`, `pillager/mod.rs`, `files`, `vex/mod.rs`, `guardian.rs`, `breeze.rs`, `slime/mod.rs`, `Tuning`, `PhaseSpec`, `evoker.rs`, `Tier`, `zoglin/mod.rs`, `creaking.rs`, `ravager/mod.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `ghast.rs`, `Cue`, `vindicator/mod.rs`, `session_d/profile.rs`, `magma_cube.rs`, `phantom.rs`, `session_a/mod.rs`, `session_b/mod.rs`, `variant.rs`, `session_d/mod.rs`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0677361853832442 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `Move`, `sword_throw.rs`, `wither/mod.rs`, `arrow_rain.rs`, `zombie_villager/mod.rs`, `Ctx`, `Attack`, `session_d/attacks.rs`, `cue.rs`, `Step`, `Scaling`, `piglin_brute/mod.rs`, `Move`, `tick_spawning`, `pillager/mod.rs`, `files`, `vex/mod.rs`, `guardian.rs`, `breeze.rs`, `slime/mod.rs`, `Tuning`, `PhaseSpec`, `evoker.rs`, `Tier`, `moves.rs`, `zoglin/mod.rs`, `creaking.rs`, `ravager/mod.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `ghast.rs`, `vindicator/mod.rs`, `session_d/profile.rs`, `magma_cube.rs`, `phantom.rs`?**
  _High betweenness centrality (0.072) - this node is a cross-community bridge._