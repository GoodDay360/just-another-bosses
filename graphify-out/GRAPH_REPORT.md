# Graph Report - just-another-bosses  (2026-12-15)

## Corpus Check
- 146 files · ~234,373 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .bat 2, (none) 1, .toml 1)

## Summary
- 4408 nodes · 11296 edges · 156 communities (142 shown, 14 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 524 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `aa75f537`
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
- slime/mod.rs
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
- moves.rs
- stray/mod.rs
- skeleton/mod.rs
- zombie/mod.rs
- hurt
- warden/rebirth.rs
- block
- session_d/attacks.rs
- common/fx.rs
- reset_config.sh
- Playing
- cue.rs
- Variant
- Playing
- SoulTether
- Boss
- session_c/rite.rs
- Kind
- distance
- Style
- Step
- turning_eye.rs
- starless.rs
- session_a/attacks.rs
- guardian.rs
- evoker.rs
- pillager/mod.rs
- common/mod.rs
- session_d/rite.rs
- MobBoss
- Tier
- Move
- tick_spawning
- gate.rs
- armor.rs
- ghast.rs
- The Corrupted
- health.rs
- Rng
- souls_power.rs
- Choir
- files
- armor.rs
- Phase
- armor.rs
- Encounter
- .die
- Attack
- wing_gale.rs
- Tuning
- common/rite.rs
- Summons
- Tier
- Cue
- points
- spider.rs
- Mob bosses
- creaking.rs
- Mire
- guard.rs
- sound
- endermite.rs
- wither_skeleton/mod.rs
- Shape
- EnderDragon
- .tick
- sustain.rs
- void_cascade.rs
- session_a/rite.rs
- Pattern
- Values
- death.rs
- breath.rs
- stray/mod.rs
- death.rs
- variant.rs
- AGENT_COMMS — shared coordination log
- Hex
- ServerHost
- ravager/mod.rs
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- transition.rs
- Bosses: every ability
- files
- hoglin.rs
- .tick
- Brute
- Pillager
- speech.rs
- session_a/mod.rs
- session_d/mod.rs
- phantom.rs
- bosses/mod.rs
- sound
- Mini-bosses
- recorded
- ender_storm.rs
- crystal_lance.rs
- Charge
- skyfall.rs
- Oath
- yielding.rs
- Session B progress — hostile-mob bosses
- Brain
- fx
- Design
- session_c/mod.rs
- Session C progress — mob bosses
- minis.rs
- Choir
- Frenzied
- tick_spawning
- promote.rs
- session_b/mod.rs
- strikes.rs
- State
- MarkState
- Step
- .start
- Tuning
- PodState
- MarkAttack
- PillarState
- State
- .drop_sword

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 711 edges
2. `Rng` - 291 edges
3. `Cue` - 278 edges
4. `Attack` - 207 edges
5. `lift()` - 194 edges
6. `Progress` - 151 edges
7. `Playing` - 143 edges
8. `BossAdvancement` - 131 edges
9. `Kind` - 113 edges
10. `PhaseSpec` - 103 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `EnderDragon` --references--> `Finale`  [INFERRED]
  src/bosses/ender_dragon/mod.rs → src/bosses/ender_dragon/finale.rs
- `EnderDragon` --references--> `Playing`  [INFERRED]
  src/bosses/ender_dragon/mod.rs → src/common/cue.rs
- `EnderDragon` --references--> `Scaling`  [INFERRED]
  src/bosses/ender_dragon/mod.rs → src/common/health.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/session_a/blaze.rs → src/common/advancements.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`
- 2-file cycle: `src/bosses/session_c/attacks.rs -> src/bosses/session_c/shows.rs -> src/bosses/session_c/attacks.rs`

## Communities (156 total, 14 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.13
Nodes (23): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+15 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (41): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+33 more)

### Community 2 - "Attack"
Cohesion: 0.06
Nodes (43): aim(), discard_on(), mark(), Anchor, Blink, Bloom, Boxed, Bug (+35 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.10
Nodes (12): CUE, display_nbt(), lerp(), Phase, Aim, Done, Fall, Return (+4 more)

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
Nodes (27): CALL, CONFIG, ground(), GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH (+19 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (38): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+30 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (44): is_boss(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+36 more)

### Community 15 - "slime/mod.rs"
Cohesion: 0.03
Nodes (59): SPEC, SPEC, SPEC, CHOIR, SPEC, SPEC, ADVANCEMENT, BROOD_CUE (+51 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.08
Nodes (25): SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW, DRIFT (+17 more)

### Community 17 - "Zombie"
Cohesion: 0.20
Nodes (3): set_immune(), start_death(), Zombie

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (30): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+22 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.05
Nodes (38): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+30 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (23): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+15 more)

### Community 22 - "advancements.rs"
Cohesion: 0.11
Nodes (21): BACKGROUND, COMPENDIUM_LINE, forget(), grant(), has_earned(), hurt(), HURT, hurt_players_are_kept_per_boss_and_spent_once() (+13 more)

### Community 23 - "Major bosses"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash, The fight (+6 more)

### Community 24 - "Skeleton"
Cohesion: 0.10
Nodes (14): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, showpiece_prop() (+6 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.10
Nodes (21): CONFIG, horizontal(), LOCK, WALL, ARC, BIG_HEAL, Event, Heal (+13 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (6): BossKey, is_player(), load_config(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.09
Nodes (13): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+5 more)

### Community 29 - "moves.rs"
Cohesion: 0.03
Nodes (57): LAST_MOMENT, LENGTH, PIVOT, add_nbt(), burst_config(), BURST_LOCK, BurstDefaults, BurstSettings (+49 more)

### Community 30 - "stray/mod.rs"
Cohesion: 0.03
Nodes (54): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+46 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (31): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+23 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (43): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+35 more)

### Community 33 - "hurt"
Cohesion: 0.25
Nodes (11): burst(), discard(), hit_circle(), horizontal(), hurt(), play_cue(), ring(), sound() (+3 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "block"
Cohesion: 0.08
Nodes (19): Charge, ChargeSettings, lunge_spot(), KIND, REAR_BACK, REAR_UP, CUE, KIND (+11 more)

### Community 36 - "session_d/attacks.rs"
Cohesion: 0.09
Nodes (13): ClockAttack, ClockZone, cue_of(), DebuffAttack, in_fan(), LeapAttack, LeapState, Aim (+5 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.07
Nodes (36): helper_nbt(), star_nbt(), shield_stack(), block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused() (+28 more)

### Community 39 - "Playing"
Cohesion: 0.07
Nodes (7): CageAttack, ground_center(), ground_of(), offset(), OrbitAttack, SweepAttack, WallAttack

### Community 40 - "cue.rs"
Cohesion: 0.09
Nodes (10): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Warp, CUE, DISTANCE_DEFAULT (+2 more)

### Community 42 - "Playing"
Cohesion: 0.08
Nodes (16): BurrowAttack, CageAttack, ConeAttack, ConstructAttack, FissureAttack, flat_dir(), NovaAttack, PodAttack (+8 more)

### Community 43 - "SoulTether"
Cohesion: 0.19
Nodes (4): Settings, Warden, persistent(), clear()

### Community 44 - "Boss"
Cohesion: 0.09
Nodes (15): create(), new(), new(), new(), new(), new(), new(), new() (+7 more)

### Community 45 - "session_c/rite.rs"
Cohesion: 0.06
Nodes (43): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, start_death(), tick() (+35 more)

### Community 46 - "Kind"
Cohesion: 0.07
Nodes (57): Ability, Aura, BladesSpec, BurrowSpec, CageSpec, ClockSpec, ConstructSpec, DeathFx (+49 more)

### Community 47 - "distance"
Cohesion: 0.13
Nodes (6): Dash, Step, Lunge, WindUp, METEOR_GLOW, distance()

### Community 48 - "Style"
Cohesion: 0.07
Nodes (23): discard(), paint(), Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source() (+15 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "turning_eye.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 51 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.06
Nodes (32): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+24 more)

### Community 53 - "guardian.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_WALL, KIND (+8 more)

### Community 54 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CHAIN, CUE_ORBIT, CUE_PILLARS, CUE_SWEEP, CUE_VEXES (+10 more)

### Community 55 - "pillager/mod.rs"
Cohesion: 0.04
Nodes (48): ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE (+40 more)

### Community 57 - "session_d/rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "MobBoss"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 59 - "Tier"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BITE_CUE, HOWL_CUE, KIND, MARKER, NAME, NOVA_CUE (+10 more)

### Community 60 - "Move"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.10
Nodes (37): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, display_id() (+29 more)

### Community 62 - "gate.rs"
Cohesion: 0.19
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+5 more)

### Community 63 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 64 - "ghast.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_CAGE, CUE_ORBIT, CUE_TEARS, CUE_WALL, KIND (+8 more)

### Community 65 - "The Corrupted"
Cohesion: 0.04
Nodes (45): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count() (+10 more)

### Community 67 - "Rng"
Cohesion: 0.18
Nodes (20): discard(), glide(), ground(), hurt_annulus(), hurt_zone(), hurt_zone_from(), hurt_zone_fx(), impact() (+12 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.19
Nodes (15): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power(), POWER (+7 more)

### Community 69 - "Choir"
Cohesion: 0.11
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 70 - "files"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_FAN, CUE_PILLARS, CUE_POOL, CUE_VOLLEY (+11 more)

### Community 71 - "armor.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_CAGE, CUE_ORBIT, CUE_SHEAR, CUE_WALL, KIND (+8 more)

### Community 72 - "Phase"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "armor.rs"
Cohesion: 0.11
Nodes (21): ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), advancement_for_kind(), ABILITIES, ADVANCEMENT, BLOOM_CUE, CLEAVE_CUE (+13 more)

### Community 74 - "Encounter"
Cohesion: 0.02
Nodes (89): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES, CUT_COPPER (+81 more)

### Community 75 - ".die"
Cohesion: 0.18
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 76 - "Attack"
Cohesion: 0.13
Nodes (14): Cleave, Dart, Dash, glow(), Hex, Howl, Leap, Nova (+6 more)

### Community 77 - "wing_gale.rs"
Cohesion: 0.12
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 78 - "Tuning"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_CAGE, CUE_ORBIT, CUE_PILLARS, CUE_POOL, GEAR (+10 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.14
Nodes (21): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), MAX_DROPS (+13 more)

### Community 80 - "Summons"
Cohesion: 0.16
Nodes (3): Flicker, FlickerSettings, Summons

### Community 81 - "Tier"
Cohesion: 0.05
Nodes (43): PHASES, ABILITIES, ADVANCEMENT, CUE_ORBIT, CUE_PILLARS, CUE_POOL, CUE_SPLIT, CUE_WALL (+35 more)

### Community 82 - "Cue"
Cohesion: 0.03
Nodes (83): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+75 more)

### Community 83 - "points"
Cohesion: 0.27
Nodes (4): dir_at(), in_lane(), points(), SweepAttack

### Community 84 - "spider.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (33): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+25 more)

### Community 86 - "creaking.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_PILLARS, CUE_STARE, KIND (+8 more)

### Community 87 - "Mire"
Cohesion: 0.21
Nodes (3): Mire, Settings, size_one()

### Community 88 - "guard.rs"
Cohesion: 0.15
Nodes (22): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+14 more)

### Community 89 - "sound"
Cohesion: 0.08
Nodes (24): Settings, SonicWave, exhausted(), rise(), Settings, SoulBlade, spend_souls(), summon_meteor() (+16 more)

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, KIND (+8 more)

### Community 91 - "wither_skeleton/mod.rs"
Cohesion: 0.02
Nodes (85): charge_config(), ChargeDefaults, Sweep, sweep_config(), SweepDefaults, SweepSettings, CHARGE, RITE (+77 more)

### Community 92 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 93 - "EnderDragon"
Cohesion: 0.09
Nodes (19): Anchor, EnderDragon, Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer (+11 more)

### Community 94 - ".tick"
Cohesion: 0.26
Nodes (5): clear_dash_path(), LineAttack, LineSpec, normalize(), segment_distance()

### Community 95 - "sustain.rs"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "session_a/rite.rs"
Cohesion: 0.14
Nodes (20): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+12 more)

### Community 98 - "Pattern"
Cohesion: 0.13
Nodes (26): kind(), kind_name(), Pattern, Blades, Burrow, Cage, Clock, Cone (+18 more)

### Community 99 - "Values"
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 100 - "death.rs"
Cohesion: 0.27
Nodes (9): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, start() (+1 more)

### Community 101 - "breath.rs"
Cohesion: 0.14
Nodes (9): Breath, CONFIG, INTERVAL, KIND, LENS_GLOW, LENS_ITEM, LENS_SCALE, LOCK (+1 more)

### Community 102 - "stray/mod.rs"
Cohesion: 0.08
Nodes (20): ADVANCEMENT, ARROW, BOW, FIGHT_SCALE, GLACIAL_CUE, GUARD_CUE, ICICLE_CUE, is_marked() (+12 more)

### Community 103 - "death.rs"
Cohesion: 0.17
Nodes (19): kind(), kind_name(), Pattern, Cage, Chain, Debuff, Line, Mark (+11 more)

### Community 104 - "variant.rs"
Cohesion: 0.21
Nodes (10): config_text(), Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, no_drop(), RISE, RISE_SHOCKWAVE (+2 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "Hex"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_ORBIT, CUE_PILLAR, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 107 - "ServerHost"
Cohesion: 0.21
Nodes (4): forget(), gear(), tick(), Transition

### Community 108 - "ravager/mod.rs"
Cohesion: 0.08
Nodes (19): ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, EARTHBREAK_CUE, ESCORT_CUE, FIGHT_SCALE, FRENZY_CUE (+11 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (17): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), Checks, Checks, Commits, Design decisions, Files updated, Inventory at start (historical) (+9 more)

### Community 111 - "transition.rs"
Cohesion: 0.14
Nodes (15): burst(), dense(), dust(), dust_dense(), LIGHT, points(), register(), set_health() (+7 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "files"
Cohesion: 0.25
Nodes (10): bonus_line(), defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files(), path(), root() (+2 more)

### Community 114 - "hoglin.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_CAGE, CUE_CHARGE, CUE_ORBIT, CUE_STAMPEDE, CUE_WALL, KIND (+8 more)

### Community 115 - ".tick"
Cohesion: 0.27
Nodes (5): BladesAttack, BladeState, Aim, Fall, Wait

### Community 116 - "Brute"
Cohesion: 0.03
Nodes (35): annulus(), disc(), display(), ground(), GROUND_DOWN, GROUND_UP, impact(), line() (+27 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - "session_a/mod.rs"
Cohesion: 0.15
Nodes (14): config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget(), is_marked() (+6 more)

### Community 120 - "session_d/mod.rs"
Cohesion: 0.21
Nodes (8): config_text(), configs(), create(), forget(), on_item(), PROFILES, register(), tick()

### Community 121 - "phantom.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_CAGE, CUE_CHAIN, CUE_ORBIT, CUE_SWOOP, KIND (+8 more)

### Community 122 - "bosses/mod.rs"
Cohesion: 0.29
Nodes (5): ADVANCEMENTS, configs(), create(), configs(), configs()

### Community 123 - "sound"
Cohesion: 0.06
Nodes (34): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+26 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.22
Nodes (9): Creaking: Pale Creaking (mini-boss), Elder Guardian: Ancient Guardian (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss) (+1 more)

### Community 125 - "recorded"
Cohesion: 0.36
Nodes (7): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), record(), recorded(), sample(), wins(), reads_saved_wins_only(), the_dragons_own_advancement_is_not_required()

### Community 126 - "ender_storm.rs"
Cohesion: 0.14
Nodes (12): AFTER, CONFIG, EnderStorm, KIND, LOCK, MAX_BOLTS, Ring, Settings (+4 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "Charge"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_deaths(), tick_rites(), weapon() (+1 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "Oath"
Cohesion: 0.08
Nodes (20): ADVANCEMENT, BLACKSTONE, CINDER_CUE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked() (+12 more)

### Community 131 - "yielding.rs"
Cohesion: 0.14
Nodes (11): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, MOTE_ITEM, MOTE_SCALE, MOTES (+3 more)

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 134 - "fx"
Cohesion: 0.13
Nodes (6): CUE, Field, Settings, Burrow, CUE, Settings

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "session_c/mod.rs"
Cohesion: 0.18
Nodes (7): create(), forget(), is_marked(), on_item(), PROFILES, REACH, tick()

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.15
Nodes (12): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), Only remaining item, Session C progress — mob bosses (+4 more)

### Community 138 - "minis.rs"
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 141 - "tick_spawning"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 142 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 143 - "session_b/mod.rs"
Cohesion: 0.53
Nodes (4): forget_rites(), on_item(), RITES, tick_rites()

### Community 144 - "strikes.rs"
Cohesion: 0.25
Nodes (6): altar_at(), altar_flesh(), is_marked(), on_item(), ritual_lightning(), tick_offerings()

### Community 146 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 147 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 148 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 150 - "Tuning"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 151 - "PodState"
Cohesion: 0.40
Nodes (5): PodState, Aim, Grow, Travel, Wait

### Community 152 - "MarkAttack"
Cohesion: 0.15
Nodes (8): MarkAttack, MarkState, Aim, Done, Fall, Wait, Shot, VolleyAttack

### Community 153 - "PillarState"
Cohesion: 0.40
Nodes (5): PillarState, Aim, Done, Rise, Wait

### Community 154 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

## Knowledge Gaps
- **170 isolated node(s):** `mod-just-another-bosses`, `VoidCascade`, `WingGale`, `EnderStorm`, `Breath` (+165 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1475 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Brute` to `soul_meteor_barrage.rs`, `Attack`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `slime/mod.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Skeleton`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `session_d/boss.rs`, `moves.rs`, `stray/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `hurt`, `block`, `session_d/attacks.rs`, `common/fx.rs`, `Playing`, `cue.rs`, `Variant`, `Playing`, `SoulTether`, `Boss`, `session_c/rite.rs`, `distance`, `Style`, `turning_eye.rs`, `starless.rs`, `session_a/attacks.rs`, `pillager/mod.rs`, `MobBoss`, `armor.rs`, `health.rs`, `Rng`, `Choir`, `Attack`, `wing_gale.rs`, `Summons`, `Cue`, `points`, `spider.rs`, `Mire`, `sound`, `wither_skeleton/mod.rs`, `EnderDragon`, `.tick`, `void_cascade.rs`, `death.rs`, `breath.rs`, `stray/mod.rs`, `variant.rs`, `ravager/mod.rs`, `transition.rs`, `.tick`, `Pillager`, `sound`, `ender_storm.rs`, `crystal_lance.rs`, `Charge`, `skyfall.rs`, `Oath`, `yielding.rs`, `Brain`, `fx`, `Choir`, `Frenzied`, `.start`, `MarkAttack`, `.drop_sword`?**
  _High betweenness centrality (0.223) - this node is a cross-community bridge._
- **Are the 158 inferred relationships involving `lift()` (e.g. with `impact()` and `mark_disc()`) actually correct?**
  _`lift()` has 158 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `VoidCascade`, `WingGale` to the rest of the system?**
  _170 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12698412698412698 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `skyfall.rs`, `Oath`, `yielding.rs`, `soul_meteor_barrage.rs`, `sword_throw.rs`, `fx`, `soul_tether.rs`, `wither/mod.rs`, `slime/mod.rs`, `soul_whirl.rs`, `Zombie`, `State`, `soul_blade.rs`, `warden/mod.rs`, `.start`, `soul_rend.rs`, `Skeleton`, `MarkAttack`, `arrow_rain.rs`, `souls.rs`, `session_d/boss.rs`, `moves.rs`, `stray/mod.rs`, `skeleton/mod.rs`, `.drop_sword`, `zombie/mod.rs`, `State`, `block`, `session_d/attacks.rs`, `Playing`, `cue.rs`, `Playing`, `distance`, `Style`, `turning_eye.rs`, `starless.rs`, `session_a/attacks.rs`, `pillager/mod.rs`, `MobBoss`, `Attack`, `wing_gale.rs`, `Summons`, `Cue`, `points`, `spider.rs`, `Mire`, `sound`, `wither_skeleton/mod.rs`, `EnderDragon`, `.tick`, `void_cascade.rs`, `breath.rs`, `stray/mod.rs`, `variant.rs`, `ravager/mod.rs`, `.tick`, `Brute`, `ender_storm.rs`, `crystal_lance.rs`?**
  _High betweenness centrality (0.083) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05587808417997097 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `armor.rs` to `Oath`, `compendium.rs`, `session_c/mod.rs`, `wither/mod.rs`, `session_b/mod.rs`, `slime/mod.rs`, `warden/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `moves.rs`, `stray/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `Kind`, `guardian.rs`, `evoker.rs`, `pillager/mod.rs`, `Tier`, `Move`, `tick_spawning`, `ghast.rs`, `souls_power.rs`, `files`, `armor.rs`, `Encounter`, `Tuning`, `Tier`, `Cue`, `creaking.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `Shape`, `stray/mod.rs`, `variant.rs`, `Hex`, `ravager/mod.rs`, `files`, `hoglin.rs`, `session_a/mod.rs`, `session_d/mod.rs`, `phantom.rs`, `bosses/mod.rs`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._