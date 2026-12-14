# Graph Report - just-another-bosses-session-d  (2026-12-15)

## Corpus Check
- 143 files · ~206,660 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 4094 nodes · 10671 edges · 163 communities (149 shown, 14 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 294 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5f777b5f`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- SoulRift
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
- pillager/mod.rs
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Bosses: every ability
- MobBoss
- arrow_rain.rs
- souls.rs
- lib.rs
- session_d/boss.rs
- damage.rs
- dash.rs
- skeleton/mod.rs
- zombie/mod.rs
- ravager/mod.rs
- warden/rebirth.rs
- Ctx
- Wither
- common/fx.rs
- reset_config.sh
- lift
- smoke.rs
- variant.rs
- Playing
- Warden
- lift
- .living_damage_pre
- Kind
- burrow.rs
- sonic_wave.rs
- Step
- witch/mod.rs
- lift
- session_a/attacks.rs
- ravager/mod.rs
- stomp.rs
- compound
- shulker/mod.rs
- session_d/rite.rs
- burst
- Rot
- parched.rs
- session_a/profile.rs
- ring
- block
- P
- The Corrupted
- health.rs
- Tier
- BossAdvancement
- stray/mod.rs
- bogged.rs
- breeze.rs
- Session A — Hostile Mob Bosses: progress
- minis.rs
- sniffer.rs
- guardian.rs
- forget
- husk.rs
- distance
- moves.rs
- zombified_piglin.rs
- Cue
- evoker.rs
- profile
- Session A: hostile mob bosses
- vex/mod.rs
- ravager/mod.rs
- creaking.rs
- sound
- zombified_piglin.rs
- blaze.rs
- creeper.rs
- EnderDragon
- ghast.rs
- ender_dragon/effects.rs
- State
- session_a/rite.rs
- Pattern
- Skeleton
- burst
- art.rs
- session_d/effects.rs
- field.rs
- settings
- AGENT_COMMS — shared coordination log
- soul_rift.rs
- Settings
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- session_d/mod.rs
- Wither
- distance
- Encounter
- distance
- piglin_brute/mod.rs
- Boss
- helper_nbt
- .clean_up
- Tier
- starless.rs
- Encounter
- silverfish/mod.rs
- Session B: hostile mob bosses
- .tick
- ender_storm.rs
- crystal_lance.rs
- creaking.rs
- damage.rs
- creeper.rs
- skyhammer.rs
- Session B progress — hostile-mob bosses
- gate.rs
- wing_gale.rs
- Design
- blaze.rs
- Session C progress — mob bosses
- phantom.rs
- art.rs
- turning_eye.rs
- zoglin/mod.rs
- copper_golem.rs
- dash.rs
- summon_helper
- sonic_wave.rs
- yielding.rs
- Move
- .tick
- ServerHost
- promote.rs
- Bar
- PodSpec
- BladesAttack
- altar_flesh
- .tick
- recorded
- LeapAttack
- .load
- tick_spawning
- grant
- common/mod.rs
- ConstructSpec

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 619 edges
2. `Cue` - 280 edges
3. `Rng` - 242 edges
4. `Attack` - 178 edges
5. `lift()` - 159 edges
6. `BossAdvancement` - 131 edges
7. `sound()` - 123 edges
8. `Progress` - 122 edges
9. `Playing` - 107 edges
10. `PhaseSpec` - 103 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `start_with()` --references--> `Values`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/config.rs
- `hurt()` --calls--> `lift()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs
- `hurt_blockable()` --calls--> `block()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs
- `hurt_blockable()` --calls--> `guarding_against()`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/boss.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (163 total, 14 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.11
Nodes (26): Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of() (+18 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (41): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+33 more)

### Community 2 - "SoulRift"
Cohesion: 0.15
Nodes (11): Outcome, Open, Sated, Sealed, SoulRift, forget(), on_attack(), take() (+3 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "SwordThrow"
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
Nodes (26): CALL, CONFIG, ground(), GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH (+18 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+17 more)

### Community 14 - "phases.rs"
Cohesion: 0.09
Nodes (36): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), BAR_MAX, BAR_PREFIX, BAR_RANGE, DIED, FAIR (+28 more)

### Community 15 - "pillager/mod.rs"
Cohesion: 0.05
Nodes (31): RainDefaults, GOLD_TOSS, ADVANCEMENT, ARROW, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK (+23 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.06
Nodes (32): HILT_OFFSET, SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG (+24 more)

### Community 17 - "Zombie"
Cohesion: 0.16
Nodes (7): set_immune(), State, Attacking, Dead, Idle, Zombie, clear_size()

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (28): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+20 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.07
Nodes (27): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+19 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (20): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+12 more)

### Community 22 - "advancements.rs"
Cohesion: 0.10
Nodes (27): BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+19 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, the Last Archer, The arrival, The dash, The fight (+6 more)

### Community 24 - "MobBoss"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.12
Nodes (21): spend_souls(), ARC, BIG_HEAL, chest(), Event, Heal, Hit, FLIGHT (+13 more)

### Community 28 - "session_d/boss.rs"
Cohesion: 0.06
Nodes (25): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+17 more)

### Community 29 - "damage.rs"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 30 - "dash.rs"
Cohesion: 0.06
Nodes (28): SweepDefaults, SWEEP, FRENZY, SHARDS, GNAW, ADVANCEMENT, AXE, CLEAVE (+20 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.10
Nodes (22): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+14 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (43): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+35 more)

### Community 33 - "ravager/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, ESCORT_CUE, FIGHT_SCALE, FRENZY_CUE, HAY (+11 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "Ctx"
Cohesion: 0.04
Nodes (13): ground(), under(), lunge_spot(), Brute, Watch, Flicker, FlickerSettings, Summons (+5 more)

### Community 36 - "Wither"
Cohesion: 0.16
Nodes (9): rise(), Settings, State, Attacking, Dead, Idle, Recovering, Rising (+1 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.10
Nodes (32): block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust() (+24 more)

### Community 39 - "lift"
Cohesion: 0.14
Nodes (18): impact(), line(), mark_lane(), burst(), dense(), dust(), dust_dense(), LIGHT (+10 more)

### Community 40 - "smoke.rs"
Cohesion: 0.09
Nodes (10): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Warp, CUE, DISTANCE_DEFAULT (+2 more)

### Community 41 - "variant.rs"
Cohesion: 0.06
Nodes (36): SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC (+28 more)

### Community 42 - "Playing"
Cohesion: 0.07
Nodes (28): BurrowAttack, ClockAttack, ClockZone, ConeAttack, cue_of(), DebuffAttack, FissureAttack, flat_dir() (+20 more)

### Community 43 - "Warden"
Cohesion: 0.18
Nodes (3): helper_nbt(), Settings, Warden

### Community 44 - "lift"
Cohesion: 0.13
Nodes (19): burst(), dir_at(), discard(), hit_circle(), horizontal(), hurt(), in_lane(), play_cue() (+11 more)

### Community 45 - ".living_damage_pre"
Cohesion: 0.15
Nodes (24): altar_at(), consume_altar(), EMPTY_GRID, forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 46 - "Kind"
Cohesion: 0.11
Nodes (28): CageAttack, spawn_display(), SpokesAttack, TetherAttack, Ability, Aura, CageSpec, DeathFx (+20 more)

### Community 47 - "burrow.rs"
Cohesion: 0.13
Nodes (10): AGGRO_EVERY, glow(), is_player(), REFRESH_EVERY, Settings, State, Attacking, Dead (+2 more)

### Community 48 - "sonic_wave.rs"
Cohesion: 0.12
Nodes (3): BossKey, SWEEP_EVERY, Tracker

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "witch/mod.rs"
Cohesion: 0.05
Nodes (31): RingDefaults, SLAM, MARK, QUAKE, MIRE, MARK, IRE, HURL (+23 more)

### Community 51 - "lift"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_ABYSS, CUE_CALL, CUE_LANCE, CUE_PULL, CUE_SWEEP, CUE_WHIRL (+9 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.06
Nodes (33): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+25 more)

### Community 53 - "ravager/mod.rs"
Cohesion: 0.06
Nodes (30): ABILITIES, ADVANCEMENT, CUE_LOCK, CUE_PULL, CUE_SHOT, CUE_SPIKES, CUE_SWEEP, KIND (+22 more)

### Community 54 - "stomp.rs"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 55 - "compound"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 56 - "shulker/mod.rs"
Cohesion: 0.05
Nodes (33): RITES, RITE, RITE, RITE, ADVANCEMENT, AMETHYST, BLOOM_CUE, Choir (+25 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.06
Nodes (39): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+31 more)

### Community 59 - "Rot"
Cohesion: 0.07
Nodes (20): ADVANCEMENT, CALL_CUE, DIRT, EMERALD, FIGHT_SCALE, GRAVE_CUE, GRAVEL, is_marked() (+12 more)

### Community 60 - "parched.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+10 more)

### Community 61 - "session_a/profile.rs"
Cohesion: 0.07
Nodes (50): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), effect(), flag() (+42 more)

### Community 62 - "ring"
Cohesion: 0.12
Nodes (9): SoulBlade, lunge_ticks(), Settings, SoulRend, Meteor, Stomp, line(), points() (+1 more)

### Community 63 - "block"
Cohesion: 0.13
Nodes (11): segment_distance(), a_guard_holds_toward_the_blow_or_up(), block(), BREAK_INSET, break_path(), faces(), guarding(), guarding_against() (+3 more)

### Community 64 - "P"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "The Corrupted"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (20): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), clear(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss() (+12 more)

### Community 67 - "Tier"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 68 - "BossAdvancement"
Cohesion: 0.19
Nodes (17): ADVANCEMENT, BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted() (+9 more)

### Community 69 - "stray/mod.rs"
Cohesion: 0.06
Nodes (32): BurstDefaults, WAR_CRY, BELLOW, BLOOM, SHATTER, NOVA, ADVANCEMENT, ARROW (+24 more)

### Community 70 - "bogged.rs"
Cohesion: 0.11
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 71 - "breeze.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_BURST, CUE_LEAP, CUE_TEMPEST, CUE_VORTEX, KIND (+8 more)

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (19): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+11 more)

### Community 73 - "minis.rs"
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 74 - "sniffer.rs"
Cohesion: 0.06
Nodes (28): ABILITIES, ADVANCEMENT, COD, CUE_AVALANCHE, CUE_BREATH, CUE_CHARGE, CUE_MAUL, CUE_ROAR (+20 more)

### Community 75 - "guardian.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHAIN, CUE_CLEAVE, CUE_RAIN, CUE_TOLL, GEAR (+7 more)

### Community 76 - "forget"
Cohesion: 0.08
Nodes (32): aim(), Cleave, Dart, Dash, discard(), discard_on(), glide(), glow() (+24 more)

### Community 78 - "husk.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+10 more)

### Community 79 - "distance"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "moves.rs"
Cohesion: 0.07
Nodes (16): add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, Leap, LeapSettings (+8 more)

### Community 81 - "zombified_piglin.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 82 - "Cue"
Cohesion: 0.05
Nodes (50): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+42 more)

### Community 83 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+10 more)

### Community 84 - "profile"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, BROOD_CUE, DROP_CUE, FRENZY_CUE, KIND, MARKER, NAME (+5 more)

### Community 85 - "Session A: hostile mob bosses"
Cohesion: 0.06
Nodes (33): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Cave Spider: Deep Brood, what the mine buried, Copper Golem: The Hourkeeper, Creeper: The Last Fuse, Drowned: Drowned Admiral, captain of the last crew, Enderman: Long Look, Unblinking Enderman (+25 more)

### Community 86 - "vex/mod.rs"
Cohesion: 0.06
Nodes (29): ChargeDefaults, CHARGE, CHARGE, CRAWL, ADVANCEMENT, BROOD_CUE, CRYING, EMERALD (+21 more)

### Community 87 - "ravager/mod.rs"
Cohesion: 0.07
Nodes (22): ADVANCEMENT, BROOD_CUE, DOWNPOUR_CUE, FIGHT_SCALE, is_marked(), KIND, MARKER_TAG, MAX_HEALTH (+14 more)

### Community 88 - "creaking.rs"
Cohesion: 0.27
Nodes (15): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+7 more)

### Community 89 - "sound"
Cohesion: 0.07
Nodes (18): Style, summon_adds(), Settings, Ravager, Settings, Settings, Swarm, Settings (+10 more)

### Community 90 - "zombified_piglin.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_HAUNT, CUE_LEAP, CUE_REAP, CUE_ROAR, CUE_ROT, GEAR (+7 more)

### Community 91 - "blaze.rs"
Cohesion: 0.08
Nodes (21): ADVANCEMENT, BLACKSTONE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked(), KIND (+13 more)

### Community 92 - "creeper.rs"
Cohesion: 0.06
Nodes (31): PHASES, ABILITIES, ADVANCEMENT, CLEAVE_CUE, KIND, MARKER, NAME, NOVA_CUE (+23 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - "ghast.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+8 more)

### Community 95 - "ender_dragon/effects.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 96 - "State"
Cohesion: 0.10
Nodes (16): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+8 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.14
Nodes (20): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+12 more)

### Community 98 - "Pattern"
Cohesion: 0.13
Nodes (25): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+17 more)

### Community 99 - "Skeleton"
Cohesion: 0.13
Nodes (10): Settings, Skeleton, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+2 more)

### Community 101 - "art.rs"
Cohesion: 0.20
Nodes (6): Breath, CONFIG, INTERVAL, KIND, LOCK, Settings

### Community 103 - "field.rs"
Cohesion: 0.11
Nodes (7): CUE, Field, Settings, Burrow, CUE, Settings, METEOR_GLOW

### Community 104 - "settings"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "soul_rift.rs"
Cohesion: 0.08
Nodes (21): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+13 more)

### Community 108 - "Settings"
Cohesion: 0.31
Nodes (20): burst_config(), charge_config(), leap_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text() (+12 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.15
Nodes (12): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), Checks, Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Not changed (+4 more)

### Community 111 - "session_d/mod.rs"
Cohesion: 0.21
Nodes (8): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick()

### Community 112 - "Wither"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "distance"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 114 - "Encounter"
Cohesion: 0.04
Nodes (48): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_BURROW, CUE_MOLT, CUE_RUSH, KIND (+40 more)

### Community 115 - "distance"
Cohesion: 0.20
Nodes (3): segment_distance(), SoulTether, distance()

### Community 116 - "piglin_brute/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+11 more)

### Community 117 - "Boss"
Cohesion: 0.06
Nodes (34): advancement_for_kind(), ADVANCEMENTS, configs(), create(), advancement_for_kind(), configs(), create(), forget_rites() (+26 more)

### Community 118 - "helper_nbt"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - ".clean_up"
Cohesion: 0.14
Nodes (15): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget() (+7 more)

### Community 120 - "Tier"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME, NOVA_CUE (+10 more)

### Community 121 - "starless.rs"
Cohesion: 0.15
Nodes (11): AFTER, CONFIG, FALL, KIND, RADIUS, Settings, Spot, SPREAD_MAX (+3 more)

### Community 122 - "Encounter"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, BITE_CUE, BROOD_CUE, KIND, MARKER, NAME, PHASES (+8 more)

### Community 123 - "silverfish/mod.rs"
Cohesion: 0.11
Nodes (17): ADVANCEMENT, CRAWL_CUE, FIGHT_SCALE, GNAW_CUE, INFESTED, is_marked(), KIND, MARKER_TAG (+9 more)

### Community 124 - "Session B: hostile mob bosses"
Cohesion: 0.22
Nodes (9): Creaking: The Heartless Wood (mini-boss), Elder Guardian: Tyrant of the Deep (mini-boss), Evoker: The Rite Unspoken (mini-boss), Iron Golem: Iron Oath, Warden of the Hearth (mini-boss), Mini-bosses, Piglin Brute: The Gilded Brute (mini-boss), Polar Bear: The Long Cold (mini-boss), Ravager: The Unyoked (mini-boss) (+1 more)

### Community 125 - ".tick"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 126 - "ender_storm.rs"
Cohesion: 0.16
Nodes (10): AFTER, COLUMNS, CONFIG, EnderStorm, HALF_WIDTH, KIND, Lane, LENGTH (+2 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.18
Nodes (9): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LOCK, MAX_BEAMS (+1 more)

### Community 128 - "creaking.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+8 more)

### Community 129 - "damage.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "creeper.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLUSTER, CUE_CORE, CUE_LINE, CUE_RING, KIND (+8 more)

### Community 131 - "skyhammer.rs"
Cohesion: 0.12
Nodes (7): AFTER, CONFIG, DIVE, KIND, LOCK, Settings, Skyhammer

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.17
Nodes (11): Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final), Session B progress — hostile-mob bosses (+3 more)

### Community 133 - "gate.rs"
Cohesion: 0.19
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+5 more)

### Community 134 - "wing_gale.rs"
Cohesion: 0.14
Nodes (9): LAST_MOMENT, LENGTH, PIVOT, AFTER, CONFIG, KIND, LOCK, Settings (+1 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "blaze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.18
Nodes (10): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal), Stats (defaults; see each boss's config for the same numbers) (+2 more)

### Community 138 - "phantom.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_FADE, CUE_HUNT, CUE_SCREECH, CUE_SWOOP, CUE_TALONS (+9 more)

### Community 139 - "art.rs"
Cohesion: 0.17
Nodes (12): disc(), GROUND_DOWN, GROUND_UP, mark_disc(), move_shard(), push(), segment_distance(), shard() (+4 more)

### Community 140 - "turning_eye.rs"
Cohesion: 0.17
Nodes (8): AFTER, CONFIG, HALF_WIDTH, KIND, PIVOT, RADIUS, Settings, TurningEye

### Community 141 - "zoglin/mod.rs"
Cohesion: 0.07
Nodes (24): LeapDefaults, LEAP, QUAKE, ADVANCEMENT, BELLOW_CUE, CRIMSON, FIGHT_SCALE, FLESH (+16 more)

### Community 142 - "copper_golem.rs"
Cohesion: 0.12
Nodes (14): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES, CUT_COPPER (+6 more)

### Community 143 - "dash.rs"
Cohesion: 0.19
Nodes (8): Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp, blocked_by_unbreakable()

### Community 144 - "summon_helper"
Cohesion: 0.20
Nodes (7): Settings, summon_meteor(), star_nbt(), start_death(), item_display(), set_transformation(), summon_helper()

### Community 145 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 146 - "yielding.rs"
Cohesion: 0.17
Nodes (7): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, PERCH, Settings

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 148 - ".tick"
Cohesion: 0.28
Nodes (4): clear_dash_path(), LineAttack, LineSpec, normalize()

### Community 149 - "ServerHost"
Cohesion: 0.33
Nodes (8): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_rites(), weapon(), worn_down()

### Community 150 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 151 - "Bar"
Cohesion: 0.33
Nodes (4): Bar, color(), display_name(), Phase

### Community 152 - "PodSpec"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 153 - "BladesAttack"
Cohesion: 0.29
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 154 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 156 - "recorded"
Cohesion: 0.36
Nodes (7): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), record(), recorded(), sample(), wins(), reads_saved_wins_only(), the_dragons_own_advancement_is_not_required()

### Community 157 - "LeapAttack"
Cohesion: 0.33
Nodes (5): LeapAttack, LeapState, Aim, Flight, LeapSpec

### Community 158 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 159 - "tick_spawning"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 160 - "grant"
Cohesion: 0.60
Nodes (3): grant(), has_earned(), mark()

## Knowledge Gaps
- **151 isolated node(s):** `mod-just-another-bosses`, `Aim`, `Fall`, `Wait`, `Done` (+146 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1342 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `SoulRift`, `SwordThrow`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `pillager/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `MobBoss`, `arrow_rain.rs`, `souls.rs`, `session_d/boss.rs`, `dash.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `ravager/mod.rs`, `Wither`, `lift`, `smoke.rs`, `variant.rs`, `Playing`, `Warden`, `lift`, `Kind`, `burrow.rs`, `sonic_wave.rs`, `witch/mod.rs`, `session_a/attacks.rs`, `compound`, `shulker/mod.rs`, `session_d/rite.rs`, `burst`, `Rot`, `ring`, `block`, `health.rs`, `Tier`, `stray/mod.rs`, `forget`, `moves.rs`, `Cue`, `vex/mod.rs`, `ravager/mod.rs`, `sound`, `blaze.rs`, `EnderDragon`, `State`, `Skeleton`, `art.rs`, `field.rs`, `settings`, `soul_rift.rs`, `distance`, `piglin_brute/mod.rs`, `Boss`, `starless.rs`, `silverfish/mod.rs`, `ender_storm.rs`, `crystal_lance.rs`, `damage.rs`, `skyhammer.rs`, `wing_gale.rs`, `art.rs`, `turning_eye.rs`, `zoglin/mod.rs`, `dash.rs`, `summon_helper`, `sonic_wave.rs`, `yielding.rs`, `.tick`, `ServerHost`, `Bar`, `PodSpec`, `BladesAttack`, `.tick`, `LeapAttack`, `ConstructSpec`?**
  _High betweenness centrality (0.256) - this node is a cross-community bridge._
- **Are the 125 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 125 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `Aim`, `Fall` to the rest of the system?**
  _151 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10685483870967742 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `creaking.rs`, `creeper.rs`, `SwordThrow`, `blaze.rs`, `phantom.rs`, `zoglin/mod.rs`, `copper_golem.rs`, `pillager/mod.rs`, `wither/mod.rs`, `arrow_rain.rs`, `dash.rs`, `ravager/mod.rs`, `Ctx`, `smoke.rs`, `Playing`, `Kind`, `witch/mod.rs`, `lift`, `ravager/mod.rs`, `shulker/mod.rs`, `Rot`, `parched.rs`, `session_a/profile.rs`, `stray/mod.rs`, `bogged.rs`, `breeze.rs`, `sniffer.rs`, `guardian.rs`, `husk.rs`, `moves.rs`, `evoker.rs`, `profile`, `vex/mod.rs`, `ravager/mod.rs`, `sound`, `zombified_piglin.rs`, `blaze.rs`, `creeper.rs`, `EnderDragon`, `ghast.rs`, `field.rs`, `Encounter`, `piglin_brute/mod.rs`, `Tier`, `Encounter`, `silverfish/mod.rs`?**
  _High betweenness centrality (0.118) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05587808417997097 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `BossAdvancement` to `creaking.rs`, `creeper.rs`, `compendium.rs`, `blaze.rs`, `phantom.rs`, `zoglin/mod.rs`, `copper_golem.rs`, `pillager/mod.rs`, `wither/mod.rs`, `warden/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `dash.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `ravager/mod.rs`, `grant`, `variant.rs`, `Kind`, `witch/mod.rs`, `lift`, `ravager/mod.rs`, `shulker/mod.rs`, `Rot`, `parched.rs`, `session_a/profile.rs`, `stray/mod.rs`, `bogged.rs`, `breeze.rs`, `sniffer.rs`, `guardian.rs`, `husk.rs`, `Cue`, `evoker.rs`, `profile`, `vex/mod.rs`, `ravager/mod.rs`, `zombified_piglin.rs`, `blaze.rs`, `creeper.rs`, `ghast.rs`, `session_d/mod.rs`, `Encounter`, `piglin_brute/mod.rs`, `Boss`, `.clean_up`, `Tier`, `Encounter`, `silverfish/mod.rs`?**
  _High betweenness centrality (0.077) - this node is a cross-community bridge._