# Graph Report - just-another-bosses-b  (2026-12-15)

## Corpus Check
- 144 files · ~200,607 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 4038 nodes · 10675 edges · 154 communities (139 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 280 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5f777b5f`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- soul_rift.rs
- compendium.rs
- distance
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
- points
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Bosses: every ability
- Ctx
- arrow_rain.rs
- souls.rs
- lib.rs
- MobBoss
- speech.rs
- vex/mod.rs
- skeleton/mod.rs
- zombie/mod.rs
- ravager/mod.rs
- warden/rebirth.rs
- .load
- current
- common/fx.rs
- reset_config.sh
- art.rs
- field.rs
- Variant
- ServerHost
- specials.rs
- Rng
- .living_damage_post
- .tick
- zoglin/mod.rs
- session_d/mod.rs
- Step
- Step
- discard_helper
- SwordThrow
- silverfish/mod.rs
- stomp.rs
- Cue
- slime/mod.rs
- variant.rs
- Kind
- Settings
- session_a/boss.rs
- tick_spawning
- sound
- block
- fly
- witch/mod.rs
- health.rs
- common/mod.rs
- souls_power.rs
- stray/mod.rs
- shulker/mod.rs
- breeze.rs
- The Corrupted
- minis.rs
- guardian.rs
- piglin.rs
- Attack
- ServerHost
- rite.rs
- Mod
- discard_helper
- moves.rs
- Cue
- discard
- Tier
- Ability
- bogged.rs
- session_d/boss.rs
- wither_skeleton/mod.rs
- blaze.rs
- endermite.rs
- wither_skeleton/mod.rs
- zombie_villager/mod.rs
- silverfish/mod.rs
- Session A — Hostile Mob Bosses: progress
- Style
- Session A: hostile mob bosses
- BurstDefaults
- Session B: hostile mob bosses
- session_a/mod.rs
- VariantSpec
- phantom.rs
- endermite.rs
- evoker.rs
- husk.rs
- magma_cube.rs
- parched.rs
- hoglin.rs
- field.rs
- AGENT_COMMS — shared coordination log
- Session B progress — hostile-mob bosses
- session_d/fx.rs
- compound
- session_d/effects.rs
- magma_cube.rs
- Kind
- variant.rs
- Boss
- .living_damage_pre
- promote.rs
- yielding.rs
- cadence.rs
- Encounter
- ServerHost
- The Hollow (zombie), Undead Lord
- tag
- session_c/mod.rs
- ServerHost
- strikes.rs
- skyfall.rs
- promote.rs
- skyhammer.rs
- Session B progress — hostile-mob bosses
- session_b/mod.rs
- altar_flesh
- Design
- ServerHost
- Session C progress — mob bosses
- State
- VoidCascade
- turning_eye.rs
- moves.rs
- .start
- .load
- State
- State
- State
- Move
- MarkState
- Rebirth
- State
- blade_rotation
- .tick

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 600 edges
2. `Cue` - 279 edges
3. `Rng` - 225 edges
4. `sound()` - 188 edges
5. `Attack` - 169 edges
6. `burst()` - 167 edges
7. `lift()` - 141 edges
8. `BossAdvancement` - 131 edges
9. `Progress` - 113 edges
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

## Communities (154 total, 15 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.10
Nodes (26): Settings, Settings, Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT (+18 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (40): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+32 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.07
Nodes (26): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+18 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

### Community 4 - "distance"
Cohesion: 0.05
Nodes (27): AFTER, COLUMNS, CONFIG, EnderStorm, HALF_WIDTH, KIND, Lane, LENGTH (+19 more)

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
Cohesion: 0.08
Nodes (22): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+14 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.07
Nodes (28): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, NAME (+20 more)

### Community 14 - "phases.rs"
Cohesion: 0.07
Nodes (40): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, clear_size() (+32 more)

### Community 15 - "points"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, ARROW, BARRAGE_CUE, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE (+17 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.19
Nodes (4): set_immune(), Zombie, forget(), mark_phase()

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.06
Nodes (36): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+28 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.08
Nodes (20): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+12 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+42 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Arrow Rain, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, the Last Archer, The arrival, The dash, The fight (+6 more)

### Community 24 - "Ctx"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.12
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.14
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (6): is_helper(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 29 - "speech.rs"
Cohesion: 0.17
Nodes (7): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings(), same_seed_same_sequence(), unit_stays_in_range()

### Community 30 - "vex/mod.rs"
Cohesion: 0.04
Nodes (44): CHOIR, GLOBS, OrbitDefaults, ADVANCEMENT, BLADES, BLADES_CUE, BROOD_CUE, CRYING (+36 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (33): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+25 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (46): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+38 more)

### Community 33 - "ravager/mod.rs"
Cohesion: 0.06
Nodes (30): LAST_MOMENT, LENGTH, PIVOT, SweepDefaults, SweepSettings, ADVANCEMENT, BELLOW_CUE, CHARGE_CUE (+22 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - ".load"
Cohesion: 0.04
Nodes (19): Leap, Rain, Ring, Style, summon_adds(), Sweep, Brute, Settings (+11 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.10
Nodes (22): helper_nbt(), block_display(), compound(), DIMENSIONS, dust(), float(), floats(), helper_mob() (+14 more)

### Community 39 - "art.rs"
Cohesion: 0.04
Nodes (53): disc(), ground(), GROUND_DOWN, GROUND_UP, impact(), line(), mark_disc(), mark_lane() (+45 more)

### Community 40 - "field.rs"
Cohesion: 0.13
Nodes (6): CUE, Field, Settings, Burrow, CUE, Settings

### Community 41 - "Variant"
Cohesion: 0.21
Nodes (3): Brain, Settings, Variant

### Community 42 - "ServerHost"
Cohesion: 0.08
Nodes (26): burst(), clear_dash_path(), cue_of(), horizontal(), hurt(), LineAttack, LineSpec, MarkAttack (+18 more)

### Community 43 - "specials.rs"
Cohesion: 0.10
Nodes (21): Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch, launch_source() (+13 more)

### Community 44 - "Rng"
Cohesion: 0.10
Nodes (20): Choir, CUE, DISTANCE_DEFAULT, TICKS_DEFAULT, Vanish, discard(), glide(), hurt_zone() (+12 more)

### Community 45 - ".living_damage_post"
Cohesion: 0.15
Nodes (24): altar_at(), consume_altar(), EMPTY_GRID, forget(), glow(), MAX_WATCHED, Offering, OFFERINGS (+16 more)

### Community 46 - ".tick"
Cohesion: 0.26
Nodes (13): Ability, Aura, DeathFx, Display, display_id(), GearPiece, is_block(), LineSpec (+5 more)

### Community 47 - "zoglin/mod.rs"
Cohesion: 0.06
Nodes (29): TRIBUTE, BARRAGE, EARTHBREAK, STONEFALL, StepsDefaults, ICICLE, SENTENCE, ADVANCEMENT (+21 more)

### Community 48 - "session_d/mod.rs"
Cohesion: 0.15
Nodes (9): reset_points(), config_text(), configs(), forget(), is_marked(), on_item(), PROFILES, register() (+1 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - "discard_helper"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_ABYSS, CUE_CALL, CUE_LANCE, CUE_PULL, CUE_SWEEP, CUE_WHIRL (+9 more)

### Community 52 - "SwordThrow"
Cohesion: 0.08
Nodes (28): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+20 more)

### Community 53 - "silverfish/mod.rs"
Cohesion: 0.07
Nodes (24): ChargeDefaults, ChargeSettings, CHARGE, ADVANCEMENT, CRAWL, CRAWL_CUE, FIGHT_SCALE, GNAW_CUE (+16 more)

### Community 54 - "stomp.rs"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 55 - "Cue"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 56 - "slime/mod.rs"
Cohesion: 0.04
Nodes (46): BurstDefaults, WAR_CRY, BELLOW, ADVANCEMENT, AMETHYST, BLOOM, BLOOM_CUE, CHOIR_CUE (+38 more)

### Community 57 - "variant.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "Kind"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 59 - "Settings"
Cohesion: 0.06
Nodes (32): RingDefaults, RingSettings, FIREBOMB, MARK, MIRE, ZoneDefaults, RIME, IRE (+24 more)

### Community 60 - "session_a/boss.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+10 more)

### Community 61 - "tick_spawning"
Cohesion: 0.12
Nodes (28): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+20 more)

### Community 62 - "sound"
Cohesion: 0.05
Nodes (41): start_death(), tick(), start(), Burst, start(), tick(), exhausted(), rise() (+33 more)

### Community 63 - "block"
Cohesion: 0.06
Nodes (23): Charge, lunge_spot(), Flicker, FlickerSettings, hurt_zone_from(), CONFIG, horizontal(), LOCK (+15 more)

### Community 64 - "fly"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "witch/mod.rs"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (19): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), is_boss(), MAX_SCALED_PLAYERS (+11 more)

### Community 67 - "common/mod.rs"
Cohesion: 0.21
Nodes (10): Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS, PIECES, tick() (+2 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.19
Nodes (17): ADVANCEMENT, BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted() (+9 more)

### Community 69 - "stray/mod.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, ARROW, BOW, FIGHT_SCALE, GLACIAL_CUE, GUARD_CUE, ICICLE_CUE, is_marked() (+12 more)

### Community 70 - "shulker/mod.rs"
Cohesion: 0.11
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 71 - "breeze.rs"
Cohesion: 0.06
Nodes (32): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_BURST, CUE_LEAP, CUE_TEMPEST, CUE_VORTEX, KIND (+24 more)

### Community 72 - "The Corrupted"
Cohesion: 0.10
Nodes (19): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+11 more)

### Community 73 - "minis.rs"
Cohesion: 0.36
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 74 - "guardian.rs"
Cohesion: 0.03
Nodes (58): ABILITIES, ADVANCEMENT, CUE_LOCK, CUE_PULL, CUE_SHOT, CUE_SPIKES, CUE_SWEEP, KIND (+50 more)

### Community 75 - "piglin.rs"
Cohesion: 0.04
Nodes (44): ABILITIES, ADVANCEMENT, CUE_ARC, CUE_CHARGE, CUE_LANCE, CUE_PULL, CUE_SPIN, CUT_COPPER (+36 more)

### Community 76 - "Attack"
Cohesion: 0.07
Nodes (32): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, CUE, Warp, aim(), Cleave (+24 more)

### Community 77 - "ServerHost"
Cohesion: 0.25
Nodes (9): discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), helpers(), is_fx(), sweep(), sweep_dimensions() (+1 more)

### Community 78 - "rite.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+10 more)

### Community 79 - "Mod"
Cohesion: 0.09
Nodes (35): RITE, RITE, RITE, RITE, RITE, RITE, RITE, RITE (+27 more)

### Community 81 - "moves.rs"
Cohesion: 0.40
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 82 - "Cue"
Cohesion: 0.05
Nodes (49): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+41 more)

### Community 83 - "discard"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+10 more)

### Community 84 - "Tier"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BITE_CUE, BROOD_CUE, KIND, MARKER, NAME, PHASES (+10 more)

### Community 85 - "Ability"
Cohesion: 0.06
Nodes (33): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Cave Spider: Deep Brood, what the mine buried, Copper Golem: The Hourkeeper, Creeper: The Last Fuse, Drowned: Drowned Admiral, captain of the last crew, Enderman: Long Look, Unblinking Enderman (+25 more)

### Community 86 - "bogged.rs"
Cohesion: 0.18
Nodes (10): Move, Breath, CrystalLance, EnderStorm, Skyfall, Skyhammer, Starless, TurningEye (+2 more)

### Community 87 - "session_d/boss.rs"
Cohesion: 0.18
Nodes (6): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, Settings

### Community 88 - "wither_skeleton/mod.rs"
Cohesion: 0.28
Nodes (14): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, hold(), holds_death(), KEEP_ALIVE, note_damage(), observe() (+6 more)

### Community 89 - "blaze.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+8 more)

### Community 90 - "endermite.rs"
Cohesion: 0.06
Nodes (32): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+24 more)

### Community 91 - "wither_skeleton/mod.rs"
Cohesion: 0.03
Nodes (77): ADVANCEMENT, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE (+69 more)

### Community 92 - "zombie_villager/mod.rs"
Cohesion: 0.06
Nodes (32): PHASES, ABILITIES, ADVANCEMENT, ANCHOR_CUE, CREW_CUE, GEYSER_CUE, KIND, MARKER (+24 more)

### Community 93 - "silverfish/mod.rs"
Cohesion: 0.22
Nodes (4): forget(), Anchor, EnderDragon, Settings

### Community 94 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+8 more)

### Community 95 - "Style"
Cohesion: 0.35
Nodes (7): Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 96 - "Session A: hostile mob bosses"
Cohesion: 0.13
Nodes (14): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+6 more)

### Community 97 - "BurstDefaults"
Cohesion: 0.14
Nodes (19): active_rituals(), altar_at(), CHECK_EVERY, consume_altar(), forget(), MAX_OFFERING_SCAN, MAX_OFFERINGS, MAX_RITUALS (+11 more)

### Community 98 - "Session B: hostile mob bosses"
Cohesion: 0.23
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 99 - "session_a/mod.rs"
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 100 - "VariantSpec"
Cohesion: 0.20
Nodes (4): configs(), configs(), configs(), load_config()

### Community 101 - "phantom.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_FADE, CUE_HUNT, CUE_SCREECH, CUE_SWOOP, CUE_TALONS (+9 more)

### Community 103 - "evoker.rs"
Cohesion: 0.24
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 104 - "husk.rs"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 105 - "magma_cube.rs"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "parched.rs"
Cohesion: 0.26
Nodes (3): Mire, Settings, size_one()

### Community 107 - "hoglin.rs"
Cohesion: 0.12
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+8 more)

### Community 108 - "field.rs"
Cohesion: 0.26
Nodes (22): burst_config(), charge_config(), ring_config(), sweep_config(), config_text(), config_text(), config_text(), config_text() (+14 more)

### Community 109 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session B progress — hostile-mob bosses"
Cohesion: 0.22
Nodes (8): Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Session D — Wither upgrade + neutral/passive mob bosses, Shared files touched (append/bottom only), Status

### Community 111 - "session_d/fx.rs"
Cohesion: 0.23
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 112 - "compound"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Guardian (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - "session_d/effects.rs"
Cohesion: 0.20
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 114 - "magma_cube.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_ERUPT, CUE_LEAP, CUE_MELT, CUE_SPLIT, CUE_WAVE, KIND (+8 more)

### Community 115 - "Kind"
Cohesion: 0.18
Nodes (7): PullSpec, DebuffSpec, PullSpec, WaveSpec, Kind, Physical, Soul

### Community 116 - "variant.rs"
Cohesion: 0.21
Nodes (9): Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, no_drop(), RISE, RISE_SHOCKWAVE, vanilla_armor() (+1 more)

### Community 117 - "Boss"
Cohesion: 0.08
Nodes (18): ADVANCEMENTS, create(), create(), new(), new(), new(), new(), new() (+10 more)

### Community 118 - ".living_damage_pre"
Cohesion: 0.27
Nodes (16): tick_pending(), a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near() (+8 more)

### Community 119 - "promote.rs"
Cohesion: 0.14
Nodes (15): advancement_for_kind(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget() (+7 more)

### Community 120 - "yielding.rs"
Cohesion: 0.17
Nodes (7): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, PERCH, Settings

### Community 121 - "cadence.rs"
Cohesion: 0.15
Nodes (11): AFTER, CONFIG, FALL, KIND, RADIUS, Settings, Spot, SPREAD_MAX (+3 more)

### Community 122 - "Encounter"
Cohesion: 0.06
Nodes (29): ABILITIES, ADVANCEMENT, CLEAVE_CUE, KIND, MARKER, NAME, NOVA_CUE, PHASES (+21 more)

### Community 124 - "The Hollow (zombie), Undead Lord"
Cohesion: 0.22
Nodes (9): Creaking: The Heartless Wood (mini-boss), Elder Guardian: Tyrant of the Deep (mini-boss), Evoker: The Rite Unspoken (mini-boss), Iron Golem: Iron Oath, Warden of the Hearth (mini-boss), Mini-bosses, Piglin Brute: The Gilded Brute (mini-boss), Polar Bear: The Long Cold (mini-boss), Ravager: The Unyoked (mini-boss) (+1 more)

### Community 125 - "tag"
Cohesion: 0.21
Nodes (6): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER

### Community 126 - "session_c/mod.rs"
Cohesion: 0.24
Nodes (5): create(), is_marked(), on_item(), PROFILES, REACH

### Community 127 - "ServerHost"
Cohesion: 0.29
Nodes (9): armored(), consume_altar(), face(), flesh_start(), forget_rites(), start_spawning(), tick_rites(), weapon() (+1 more)

### Community 128 - "strikes.rs"
Cohesion: 0.27
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 129 - "skyfall.rs"
Cohesion: 0.20
Nodes (8): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings

### Community 130 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 131 - "skyhammer.rs"
Cohesion: 0.18
Nodes (7): AFTER, CONFIG, DIVE, KIND, LOCK, Settings, Skyhammer

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.15
Nodes (12): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final) (+4 more)

### Community 133 - "session_b/mod.rs"
Cohesion: 0.27
Nodes (8): advancement_for_kind(), advancement_for_kind(), forget_rites(), on_item(), RITES, tick_rites(), advancement_for_kind(), advancement_for_kind()

### Community 134 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.18
Nodes (10): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal), Stats (defaults; see each boss's config for the same numbers) (+2 more)

### Community 138 - "State"
Cohesion: 0.29
Nodes (6): State, Attacking, Dead, Idle, Recovering, Transition

### Community 140 - "turning_eye.rs"
Cohesion: 0.15
Nodes (8): AFTER, CONFIG, HALF_WIDTH, KIND, PIVOT, RADIUS, Settings, TurningEye

### Community 141 - "moves.rs"
Cohesion: 0.11
Nodes (15): add_nbt(), BURST_LOCK, BurstSettings, leap_config(), LeapDefaults, LeapSettings, paint(), rain_config() (+7 more)

### Community 142 - ".start"
Cohesion: 0.38
Nodes (4): ground(), more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 143 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 144 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 145 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 146 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 148 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 150 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

### Community 153 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

## Knowledge Gaps
- **142 isolated node(s):** `mod-just-another-bosses`, `VoidCascade`, `WingGale`, `EnderStorm`, `Breath` (+137 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1335 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `.load` to `skyfall.rs`, `soul_meteor_barrage.rs`, `skyhammer.rs`, `distance`, `soul_rift.rs`, `VoidCascade`, `turning_eye.rs`, `moves.rs`, `wither/mod.rs`, `points`, `soul_tether.rs`, `.start`, `soul_whirl.rs`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `Zombie`, `phases.rs`, `Ctx`, `arrow_rain.rs`, `souls.rs`, `.tick`, `MobBoss`, `lib.rs`, `vex/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `ravager/mod.rs`, `current`, `art.rs`, `field.rs`, `Variant`, `ServerHost`, `specials.rs`, `Rng`, `zoglin/mod.rs`, `SwordThrow`, `silverfish/mod.rs`, `Cue`, `slime/mod.rs`, `Kind`, `Settings`, `sound`, `block`, `health.rs`, `common/mod.rs`, `stray/mod.rs`, `Attack`, `discard_helper`, `Cue`, `session_d/boss.rs`, `wither_skeleton/mod.rs`, `silverfish/mod.rs`, `Session A: hostile mob bosses`, `husk.rs`, `parched.rs`, `session_d/effects.rs`, `variant.rs`, `Boss`, `yielding.rs`, `cadence.rs`, `tag`, `ServerHost`?**
  _High betweenness centrality (0.243) - this node is a cross-community bridge._
- **What connects `mod-just-another-bosses`, `VoidCascade`, `WingGale` to the rest of the system?**
  _142 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09848484848484848 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `distance`, `moves.rs`, `wither/mod.rs`, `points`, `arrow_rain.rs`, `vex/mod.rs`, `ravager/mod.rs`, `.load`, `field.rs`, `ServerHost`, `Rng`, `.tick`, `zoglin/mod.rs`, `discard_helper`, `silverfish/mod.rs`, `slime/mod.rs`, `Settings`, `session_a/boss.rs`, `tick_spawning`, `block`, `stray/mod.rs`, `shulker/mod.rs`, `breeze.rs`, `guardian.rs`, `piglin.rs`, `Attack`, `rite.rs`, `discard`, `Tier`, `bogged.rs`, `blaze.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `zombie_villager/mod.rs`, `Session A — Hostile Mob Bosses: progress`, `phantom.rs`, `hoglin.rs`, `magma_cube.rs`, `Encounter`?**
  _High betweenness centrality (0.107) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05568627450980392 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `souls_power.rs` to `compendium.rs`, `session_b/mod.rs`, `wither/mod.rs`, `points`, `warden/mod.rs`, `advancements.rs`, `vex/mod.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `ravager/mod.rs`, `.tick`, `zoglin/mod.rs`, `session_d/mod.rs`, `discard_helper`, `silverfish/mod.rs`, `slime/mod.rs`, `Settings`, `session_a/boss.rs`, `tick_spawning`, `stray/mod.rs`, `shulker/mod.rs`, `breeze.rs`, `guardian.rs`, `piglin.rs`, `rite.rs`, `Cue`, `discard`, `Tier`, `session_d/boss.rs`, `blaze.rs`, `endermite.rs`, `wither_skeleton/mod.rs`, `zombie_villager/mod.rs`, `Session A — Hostile Mob Bosses: progress`, `phantom.rs`, `hoglin.rs`, `magma_cube.rs`, `variant.rs`, `Boss`, `promote.rs`, `Encounter`, `session_c/mod.rs`?**
  _High betweenness centrality (0.086) - this node is a cross-community bridge._
- **Should `soul_rift.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06896551724137931 - nodes in this community are weakly interconnected._