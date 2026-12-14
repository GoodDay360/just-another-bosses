# Graph Report - just-another-bosses-session-d  (2026-12-15)

## Corpus Check
- 143 files · ~193,639 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 3954 nodes · 10461 edges · 152 communities (136 shown, 16 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 301 edges (avg confidence: 0.81)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `db761c03`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- soul_rift.rs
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
- cadence.rs
- block
- skeleton/mod.rs
- zombie/mod.rs
- vindicator/mod.rs
- warden/rebirth.rs
- .load
- Wither
- common/fx.rs
- reset_config.sh
- ender_dragon/effects.rs
- Summons
- variant.rs
- session_d/attacks.rs
- discard_helper
- session_d/attacks.rs
- .living_damage_pre
- stray/mod.rs
- Rng
- sonic_wave.rs
- Step
- Step
- lift
- session_a/attacks.rs
- Warden
- Step
- witch/mod.rs
- vex/mod.rs
- rite.rs
- burst
- zombie_villager/mod.rs
- parched.rs
- session_a/profile.rs
- sound
- kills.rs
- P
- The Corrupted
- health.rs
- Tier
- BossAdvancement
- common/boss.rs
- bogged.rs
- RingDefaults
- Session A — Hostile Mob Bosses: progress
- minis.rs
- polar_bear.rs
- PhaseSpec
- forget
- Mire
- husk.rs
- distance
- Progress
- zombified_piglin.rs
- copper_golem.rs
- evoker.rs
- PhaseSpec
- Session A: hostile mob bosses
- moves.rs
- ravager/mod.rs
- creaking.rs
- gate.rs
- endermite.rs
- blaze.rs
- creeper.rs
- EnderDragon
- ghast.rs
- elder_guardian.rs
- State
- State
- Pattern
- Values
- SoulRift
- art.rs
- session_d/effects.rs
- session_d/profile.rs
- settings
- AGENT_COMMS — shared coordination log
- load_config
- Session D: the summoned
- Settings
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- session_d/fx.rs
- Wither
- breath.rs
- Encounter
- Pattern
- State
- ServerHost
- helper_nbt
- .clean_up
- RainDefaults
- starless.rs
- session_b/mod.rs
- session_a/boss.rs
- Session B: hostile mob bosses
- .tick
- ender_storm.rs
- crystal_lance.rs
- helpers
- damage.rs
- .blast
- skyhammer.rs
- Session B progress — hostile-mob bosses
- .tick
- wing_gale.rs
- Design
- strikes.rs
- Session C progress — mob bosses
- Mob bosses (Session C)
- promote.rs
- turning_eye.rs
- yielding.rs
- .register
- recorded
- common/mod.rs
- State
- MiniRise
- Move
- Rebirth
- State
- grant
- Phase

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 574 edges
2. `Cue` - 279 edges
3. `Rng` - 215 edges
4. `sound()` - 178 edges
5. `Attack` - 164 edges
6. `burst()` - 158 edges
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

## Communities (152 total, 16 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.13
Nodes (23): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, file_names_round_trip(), file_of(), load() (+15 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.05
Nodes (36): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+28 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.07
Nodes (25): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+17 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (60): arrow_fill(), BACK_ICON, BACK_SLOT, blank(), Book, BOOK, book(), cache() (+52 more)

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
Nodes (44): is_boss(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE (+36 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.06
Nodes (27): HILT_OFFSET, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+19 more)

### Community 17 - "Zombie"
Cohesion: 0.13
Nodes (11): set_immune(), Settings, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+3 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.05
Nodes (35): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+27 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (22): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+14 more)

### Community 22 - "advancements.rs"
Cohesion: 0.10
Nodes (27): BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files() (+19 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.14
Nodes (14): Advancements, Arrow Rain, Bosses: every ability, Coming later, Souls Power, The arrival, The Bonewright (skeleton), the Last Archer, The dash (+6 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.12
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.07
Nodes (6): is_helper(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.07
Nodes (23): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State (+15 more)

### Community 29 - "cadence.rs"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 30 - "block"
Cohesion: 0.06
Nodes (24): Burrow, CUE, Settings, SoulRend, Dash, KIND, REAR_BACK, REAR_UP (+16 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (36): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+28 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.04
Nodes (61): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+53 more)

### Community 33 - "vindicator/mod.rs"
Cohesion: 0.03
Nodes (79): Sweep, SweepDefaults, SweepSettings, SPEC, SWEEP, SPEC, FRENZY, SPEC (+71 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - ".load"
Cohesion: 0.05
Nodes (11): summon_adds(), Brute, Ravager, Swarm, Watch, Verdict, Hex, Oath (+3 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.10
Nodes (23): helper_nbt(), size_one(), helper_nbt(), display_nbt(), block_display(), compound(), DIMENSIONS, float() (+15 more)

### Community 39 - "ender_dragon/effects.rs"
Cohesion: 0.15
Nodes (20): disc(), impact(), line(), mark_disc(), mark_lane(), push(), burst(), dense() (+12 more)

### Community 40 - "Summons"
Cohesion: 0.21
Nodes (3): Flicker, FlickerSettings, Summons

### Community 41 - "variant.rs"
Cohesion: 0.09
Nodes (21): Brain, Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, forget(), no_drop(), RISE (+13 more)

### Community 42 - "session_d/attacks.rs"
Cohesion: 0.29
Nodes (8): burst(), horizontal(), hurt(), play_cue(), points(), ring(), sound(), victims_near()

### Community 43 - "discard_helper"
Cohesion: 0.09
Nodes (3): discard(), SummonAttack, discard_helper()

### Community 44 - "session_d/attacks.rs"
Cohesion: 0.16
Nodes (9): clear_dash_path(), cue_of(), DebuffAttack, PullAttack, segment_distance(), Shot, start_with(), VolleyAttack (+1 more)

### Community 45 - ".living_damage_pre"
Cohesion: 0.06
Nodes (41): Burst, BURSTS, bursts(), forget(), glow(), PIECES, tick(), create() (+33 more)

### Community 46 - "stray/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, ARROW, BOW, FIGHT_SCALE, GUARD_CUE, HAIL_CUE, is_marked(), KIND (+11 more)

### Community 47 - "Rng"
Cohesion: 0.06
Nodes (12): CUE, Field, Settings, Choir, CUE, Warp, CUE, DISTANCE_DEFAULT (+4 more)

### Community 48 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - "lift"
Cohesion: 0.09
Nodes (20): discard(), hurt_zone(), impact(), lay_effect(), line_tell(), push(), ring_tell(), victims_near() (+12 more)

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.06
Nodes (29): burst(), DebuffAttack, horizontal(), hurt(), LineAttack, LineSpec, MarkAttack, MarkState (+21 more)

### Community 53 - "Warden"
Cohesion: 0.16
Nodes (8): Settings, State, Attacking, Dead, Idle, Recovering, Rising, Warden

### Community 54 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

### Community 55 - "witch/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, BREW_CUE, COVEN_CUE, FIGHT_SCALE, HEX_CUE, is_marked(), KIND, MARKER_TAG (+11 more)

### Community 56 - "vex/mod.rs"
Cohesion: 0.03
Nodes (63): ChargeDefaults, ADVANCEMENT, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+55 more)

### Community 57 - "rite.rs"
Cohesion: 0.16
Nodes (20): altar_at(), check_offerings(), consume_altar(), forget(), Offering, offering_count(), OFFERINGS, offerings() (+12 more)

### Community 58 - "burst"
Cohesion: 0.10
Nodes (11): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+3 more)

### Community 59 - "zombie_villager/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, CALL_CUE, DIRT, EMERALD, FIGHT_SCALE, GRAVE_CUE, GRAVEL, is_marked() (+11 more)

### Community 60 - "parched.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+10 more)

### Community 61 - "session_a/profile.rs"
Cohesion: 0.12
Nodes (28): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+20 more)

### Community 62 - "sound"
Cohesion: 0.06
Nodes (28): shard(), start_death(), Pillager, start(), summon(), tick(), exhausted(), fly() (+20 more)

### Community 63 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 64 - "P"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "The Corrupted"
Cohesion: 0.04
Nodes (45): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Deep Brood, what the mine buried, The Drowned Admiral, captain of the last crew, The Drowned Watch (Guardian) (+37 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count() (+10 more)

### Community 67 - "Tier"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, BROOD_CUE, DROP_CUE, FRENZY_CUE, KIND, MARKER, NAME (+10 more)

### Community 68 - "BossAdvancement"
Cohesion: 0.19
Nodes (15): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), power(), POWER (+7 more)

### Community 69 - "common/boss.rs"
Cohesion: 0.08
Nodes (21): ADVANCEMENT, ARROW, CALL_CUE, COBBLESTONE, CROSSBOW, DARK_OAK, FIGHT_SCALE, FIRE_CUE (+13 more)

### Community 70 - "bogged.rs"
Cohesion: 0.11
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 71 - "RingDefaults"
Cohesion: 0.13
Nodes (13): RingDefaults, RingSettings, SLAM, MARK, QUAKE, MIRE, MARK, IRE (+5 more)

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (19): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+11 more)

### Community 73 - "minis.rs"
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 74 - "polar_bear.rs"
Cohesion: 0.03
Nodes (74): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+66 more)

### Community 75 - "PhaseSpec"
Cohesion: 0.03
Nodes (60): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_BURST, CUE_LEAP, CUE_TEMPEST, CUE_VORTEX, KIND (+52 more)

### Community 76 - "forget"
Cohesion: 0.09
Nodes (30): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT, aim(), Cleave, Dart, Dash (+22 more)

### Community 78 - "husk.rs"
Cohesion: 0.07
Nodes (23): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+15 more)

### Community 79 - "distance"
Cohesion: 0.16
Nodes (19): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), offering_at() (+11 more)

### Community 80 - "Progress"
Cohesion: 0.10
Nodes (11): Burst, Charge, ChargeSettings, Leap, lunge_spot(), Rain, Ring, Style (+3 more)

### Community 82 - "copper_golem.rs"
Cohesion: 0.04
Nodes (61): BOSS_CONFIG, BREATH_CUE, CRYSTAL_HEAL_EVERY, CRYSTAL_HEIGHT, CRYSTAL_LANCE_CUE, CRYSTAL_RADIUS, ENDER_STORM_CUE, FIRST_COOLDOWN (+53 more)

### Community 83 - "evoker.rs"
Cohesion: 0.10
Nodes (18): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+10 more)

### Community 84 - "PhaseSpec"
Cohesion: 0.07
Nodes (28): PHASES, ABILITIES, ANCHOR_CUE, CREW_CUE, GEYSER_CUE, KIND, MARKER, NAME (+20 more)

### Community 85 - "Session A: hostile mob bosses"
Cohesion: 0.12
Nodes (16): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Creaking: The Heartless Wood (mini-boss), Creeper: The Last Fuse, Elder Guardian: Tyrant of the Deep (mini-boss), Endermite: The Pearl's Debt, Evoker: The Rite Unspoken (mini-boss) (+8 more)

### Community 86 - "moves.rs"
Cohesion: 0.20
Nodes (6): add_nbt(), BURST_LOCK, BurstSettings, LeapSettings, segment_distance(), Shot

### Community 87 - "ravager/mod.rs"
Cohesion: 0.03
Nodes (75): BurstDefaults, LeapDefaults, WAR_CRY, ADVANCEMENT, BELLOW, BELLOW_CUE, CHARGE_CUE, DARK_OAK (+67 more)

### Community 88 - "creaking.rs"
Cohesion: 0.06
Nodes (32): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+24 more)

### Community 89 - "gate.rs"
Cohesion: 0.19
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+5 more)

### Community 90 - "endermite.rs"
Cohesion: 0.11
Nodes (16): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_BURROW, CUE_MOLT, CUE_RUSH, KIND (+8 more)

### Community 91 - "blaze.rs"
Cohesion: 0.09
Nodes (20): ADVANCEMENT, BLACKSTONE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked(), KIND (+12 more)

### Community 92 - "creeper.rs"
Cohesion: 0.10
Nodes (16): Ability, Profile, Shape, Ambush, Cleave, Dash, Hex, Howl (+8 more)

### Community 93 - "EnderDragon"
Cohesion: 0.07
Nodes (34): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+26 more)

### Community 94 - "ghast.rs"
Cohesion: 0.09
Nodes (25): ADVANCEMENT, advancement_for_kind(), ADVANCEMENTS, ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM (+17 more)

### Community 95 - "elder_guardian.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_ABYSS, CUE_CALL, CUE_LANCE, CUE_PULL, CUE_SWEEP, CUE_WHIRL (+9 more)

### Community 96 - "State"
Cohesion: 0.09
Nodes (17): move_shard(), ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height() (+9 more)

### Community 97 - "State"
Cohesion: 0.10
Nodes (21): Burst, BURSTS, forget(), IMPLODE, SCATTER, tick(), altar_at(), consume_altar() (+13 more)

### Community 98 - "Pattern"
Cohesion: 0.23
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 99 - "Values"
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 100 - "SoulRift"
Cohesion: 0.24
Nodes (3): orbit(), SoulRift, star_nbt()

### Community 101 - "art.rs"
Cohesion: 0.14
Nodes (9): GROUND_DOWN, GROUND_UP, segment_distance(), SHARD, SHARD_GLOW, SHARD_SCALE, LAST_MOMENT, LENGTH (+1 more)

### Community 103 - "session_d/profile.rs"
Cohesion: 0.17
Nodes (20): WaveSpec, Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece (+12 more)

### Community 104 - "settings"
Cohesion: 0.09
Nodes (17): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+9 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "load_config"
Cohesion: 0.20
Nodes (4): configs(), configs(), configs(), load_config()

### Community 107 - "Session D: the summoned"
Cohesion: 0.22
Nodes (9): Session D: the summoned, Stats, The First Root (sniffer, optional), The Gilded (piglin), The Hourkeeper (copper golem), The Long Cold (polar bear, mini-boss), The Snowbound Sentinel (snow golem), The Unquiet (zombified piglin) (+1 more)

### Community 108 - "Settings"
Cohesion: 0.32
Nodes (20): burst_config(), charge_config(), leap_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text() (+12 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.22
Nodes (8): Commits, Design decisions, Inventory at start (historical), Known issues / follow-ups, Merge with `main`, Session D — Wither upgrade + neutral/passive mob bosses, Shared files touched (append/bottom only), Status

### Community 111 - "session_d/fx.rs"
Cohesion: 0.20
Nodes (12): AURA_LEFT, aura_points(), AURA_POINTS_PER_TICK, Particles, particles(), PARTICLES, points(), POINTS_LEFT (+4 more)

### Community 112 - "Wither"
Cohesion: 0.33
Nodes (6): Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, The fight, The rebirth, Wither

### Community 113 - "breath.rs"
Cohesion: 0.22
Nodes (6): Breath, CONFIG, INTERVAL, KIND, LOCK, Settings

### Community 114 - "Encounter"
Cohesion: 0.05
Nodes (35): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+27 more)

### Community 115 - "Pattern"
Cohesion: 0.24
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 116 - "State"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_FADE, CUE_HUNT, CUE_SCREECH, CUE_SWOOP, CUE_TALONS (+9 more)

### Community 117 - "ServerHost"
Cohesion: 0.07
Nodes (22): create(), create(), new(), new(), new(), new(), new(), new() (+14 more)

### Community 118 - "helper_nbt"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - ".clean_up"
Cohesion: 0.18
Nodes (12): config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_ritual_is_the_same_ring_and_matches_its_advancement(), forget(), is_marked(), on_item() (+4 more)

### Community 120 - "RainDefaults"
Cohesion: 0.17
Nodes (10): RainDefaults, RainSettings, GOLD_TOSS, FIREBOLT, STORM, VOLLEY, HOMING, DOWNPOUR (+2 more)

### Community 121 - "starless.rs"
Cohesion: 0.18
Nodes (11): AFTER, CONFIG, FALL, KIND, RADIUS, Settings, Spot, SPREAD_MAX (+3 more)

### Community 122 - "session_b/mod.rs"
Cohesion: 0.16
Nodes (9): forget_rites(), on_item(), RITES, tick_rites(), reset_points(), forget(), on_item(), tick() (+1 more)

### Community 123 - "session_a/boss.rs"
Cohesion: 0.33
Nodes (4): defuse_nbt(), gear_piece(), item_stack(), no_gear_drops()

### Community 124 - "Session B: hostile mob bosses"
Cohesion: 0.13
Nodes (15): Piglin Brute: The Gilded Brute (mini-boss), Pillager: The Red Hand, Ravager: The Unyoked (mini-boss), Rites and stats at a glance, Session B: hostile mob bosses, Shulker: The Sealed Choir, Silverfish: The Quiet Swarm, Slime: The Swallowing Mire (+7 more)

### Community 125 - ".tick"
Cohesion: 0.24
Nodes (7): MarkAttack, MarkState, Aim, Done, Fall, Wait, target_ground()

### Community 126 - "ender_storm.rs"
Cohesion: 0.16
Nodes (10): AFTER, COLUMNS, CONFIG, EnderStorm, HALF_WIDTH, KIND, Lane, LENGTH (+2 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.16
Nodes (11): ground(), under(), AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND (+3 more)

### Community 128 - "helpers"
Cohesion: 0.31
Nodes (7): discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), helpers(), sweep_dimensions(), sweep_near_players()

### Community 129 - "damage.rs"
Cohesion: 0.12
Nodes (9): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+1 more)

### Community 130 - ".blast"
Cohesion: 0.39
Nodes (3): NovaAttack, spawn_display(), teleport()

### Community 131 - "skyhammer.rs"
Cohesion: 0.18
Nodes (7): AFTER, CONFIG, DIVE, KIND, LOCK, Settings, Skyhammer

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.17
Nodes (11): Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`), SDK pin (final), Session B progress — hostile-mob bosses (+3 more)

### Community 133 - ".tick"
Cohesion: 0.32
Nodes (3): LineAttack, LineSpec, normalize()

### Community 134 - "wing_gale.rs"
Cohesion: 0.22
Nodes (6): AFTER, CONFIG, KIND, LOCK, Settings, WingGale

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.18
Nodes (10): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Only remaining item, Session C progress — mob bosses, Shared-file edits (kept minimal), Stats (defaults; see each boss's config for the same numbers) (+2 more)

### Community 138 - "Mob bosses (Session C)"
Cohesion: 0.22
Nodes (9): Advancements, Deep Brood, what the mine buried (Cave Spider, normal), Drowned Admiral, captain of the last crew (Drowned, normal), Grey Hunt, the pack that does not tire (Wolf, normal), Iron Oath, Warden of the Hearth (Iron Golem, mini-boss), Long Look, Unblinking Enderman (normal), Mob bosses (Session C), Stats (+1 more)

### Community 139 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), on_spawned(), is_fx()

### Community 140 - "turning_eye.rs"
Cohesion: 0.16
Nodes (8): AFTER, CONFIG, HALF_WIDTH, KIND, PIVOT, RADIUS, Settings, TurningEye

### Community 141 - "yielding.rs"
Cohesion: 0.18
Nodes (8): CONFIG, HEART_GLOW, HEART_ITEM, HEART_SCALE, HEARTBEAT, PERCH, Settings, Yielding

### Community 143 - "recorded"
Cohesion: 0.36
Nodes (7): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), record(), recorded(), sample(), wins(), reads_saved_wins_only(), the_dragons_own_advancement_is_not_required()

### Community 145 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 147 - "Move"
Cohesion: 0.40
Nodes (5): Move, Barrage, Blade, Rend, Whirl

### Community 149 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 150 - "grant"
Cohesion: 0.60
Nodes (3): grant(), has_earned(), mark()

### Community 151 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Aim, Done, Fall, Return

## Knowledge Gaps
- **142 isolated node(s):** `mod-just-another-bosses`, `VoidCascade`, `WingGale`, `EnderStorm`, `Breath` (+137 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1319 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `.load` to `damage.rs`, `.blast`, `skyhammer.rs`, `soul_meteor_barrage.rs`, `.tick`, `wing_gale.rs`, `soul_rift.rs`, `SwordThrow`, `turning_eye.rs`, `yielding.rs`, `wither/mod.rs`, `soul_tether.rs`, `soul_whirl.rs`, `Zombie`, `phases.rs`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `MobBoss`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `session_d/boss.rs`, `block`, `skeleton/mod.rs`, `zombie/mod.rs`, `vindicator/mod.rs`, `Wither`, `ender_dragon/effects.rs`, `Summons`, `variant.rs`, `session_d/attacks.rs`, `discard_helper`, `session_d/attacks.rs`, `.living_damage_pre`, `stray/mod.rs`, `Rng`, `sonic_wave.rs`, `lift`, `session_a/attacks.rs`, `Warden`, `witch/mod.rs`, `vex/mod.rs`, `burst`, `zombie_villager/mod.rs`, `sound`, `health.rs`, `common/boss.rs`, `forget`, `Mire`, `husk.rs`, `Progress`, `copper_golem.rs`, `moves.rs`, `ravager/mod.rs`, `blaze.rs`, `EnderDragon`, `State`, `State`, `SoulRift`, `art.rs`, `settings`, `breath.rs`, `ServerHost`, `starless.rs`, `session_a/boss.rs`, `.tick`, `ender_storm.rs`, `crystal_lance.rs`?**
  _High betweenness centrality (0.226) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `Cue` (e.g. with `BREATH_CUE` and `CRYSTAL_LANCE_CUE`) actually correct?**
  _`Cue` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-just-another-bosses`, `VoidCascade`, `WingGale` to the rest of the system?**
  _142 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1339031339031339 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `copper_golem.rs` to `wither/mod.rs`, `arrow_rain.rs`, `block`, `vindicator/mod.rs`, `session_d/attacks.rs`, `stray/mod.rs`, `Rng`, `witch/mod.rs`, `vex/mod.rs`, `zombie_villager/mod.rs`, `parched.rs`, `session_a/profile.rs`, `Tier`, `common/boss.rs`, `bogged.rs`, `polar_bear.rs`, `PhaseSpec`, `forget`, `husk.rs`, `Progress`, `evoker.rs`, `PhaseSpec`, `moves.rs`, `ravager/mod.rs`, `creaking.rs`, `endermite.rs`, `blaze.rs`, `creeper.rs`, `EnderDragon`, `ghast.rs`, `elder_guardian.rs`, `session_d/profile.rs`, `Encounter`, `State`?**
  _High betweenness centrality (0.103) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05454545454545454 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `ghast.rs` to `compendium.rs`, `wither/mod.rs`, `warden/mod.rs`, `advancements.rs`, `grant`, `session_d/boss.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `vindicator/mod.rs`, `variant.rs`, `.living_damage_pre`, `stray/mod.rs`, `witch/mod.rs`, `vex/mod.rs`, `zombie_villager/mod.rs`, `parched.rs`, `session_a/profile.rs`, `Tier`, `BossAdvancement`, `common/boss.rs`, `bogged.rs`, `polar_bear.rs`, `PhaseSpec`, `husk.rs`, `copper_golem.rs`, `evoker.rs`, `PhaseSpec`, `ravager/mod.rs`, `creaking.rs`, `endermite.rs`, `blaze.rs`, `creeper.rs`, `elder_guardian.rs`, `session_d/profile.rs`, `Encounter`, `State`, `ServerHost`, `.clean_up`, `session_b/mod.rs`?**
  _High betweenness centrality (0.086) - this node is a cross-community bridge._