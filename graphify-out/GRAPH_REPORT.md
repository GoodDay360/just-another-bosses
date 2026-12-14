# Graph Report - just-another-bosses-session-d  (2026-12-14)

## Corpus Check
- 88 files · ~117,266 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 2346 nodes · 6018 edges · 120 communities (100 shown, 20 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 189 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f4a24b63`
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
- .tick
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- warden/mod.rs
- soul_rend.rs
- advancements.rs
- Bosses: every ability
- session_a/boss.rs
- arrow_rain.rs
- souls.rs
- lib.rs
- session_d/boss.rs
- cadence.rs
- block
- skeleton/mod.rs
- zombie/mod.rs
- altar_flesh
- warden/rebirth.rs
- .load
- Wither
- common/fx.rs
- reset_config.sh
- sound
- Attack
- armor.rs
- session_d/attacks.rs
- .start
- discard_helper
- .living_damage_pre
- SoulRend
- cue.rs
- sonic_wave.rs
- Step
- Step
- points
- session_a/attacks.rs
- Warden
- stomp.rs
- hoglin.rs
- ServerHost
- rite.rs
- burst
- Settings
- parched.rs
- session_a/profile.rs
- SoulRift
- kills.rs
- P
- The Corrupted
- health.rs
- lift
- BossAdvancement
- common/boss.rs
- bogged.rs
- .tick
- Session A — Hostile Mob Bosses: progress
- minis.rs
- polar_bear.rs
- PhaseSpec
- forget
- is_helper
- husk.rs
- distance
- meteor.rs
- zombified_piglin.rs
- copper_golem.rs
- evoker.rs
- snow_golem.rs
- Session A: hostile mob bosses
- common/mod.rs
- sniffer.rs
- creaking.rs
- guardian.rs
- endermite.rs
- blaze.rs
- creeper.rs
- breeze.rs
- ghast.rs
- Cue
- State
- State
- Pattern
- Values
- Pattern
- Kind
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
- MarkState
- MarkState
- blade_rotation
- State
- helper_nbt

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 292 edges
2. `Cue` - 149 edges
3. `lift()` - 92 edges
4. `Rng` - 86 edges
5. `BossAdvancement` - 84 edges
6. `burst()` - 79 edges
7. `sound()` - 78 edges
8. `Attack` - 64 edges
9. `PhaseSpec` - 59 edges
10. `Kind` - 53 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `ADVANCEMENT` --references--> `BossAdvancement`  [EXTRACTED]
  src/bosses/session_d/sniffer.rs → src/common/advancements.rs
- `CUE_ERUPTION` --references--> `Cue`  [EXTRACTED]
  src/bosses/session_d/sniffer.rs → src/common/cue.rs
- `CUE_STOMP` --references--> `Cue`  [EXTRACTED]
  src/bosses/session_d/sniffer.rs → src/common/cue.rs
- `CUE_SEEDS` --references--> `Cue`  [EXTRACTED]
  src/bosses/session_d/sniffer.rs → src/common/cue.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (120 total, 20 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.13
Nodes (21): an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), CURRENT, file_names_round_trip(), load(), lock(), missing() (+13 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (27): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, DROP_HEIGHT, FALL, FALL_DELAYED, GROUND_DOWN (+19 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.06
Nodes (32): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+24 more)

### Community 3 - "compendium.rs"
Cohesion: 0.08
Nodes (43): arrow(), BACK_ICON, BACK_SLOT, blank(), build(), clicked(), closed(), COMMAND (+35 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.08
Nodes (16): Burst, BURSTS, forget(), IMPLODE, SCATTER, tick(), CUE, display_nbt() (+8 more)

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
Nodes (21): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+13 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.06
Nodes (30): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+22 more)

### Community 14 - "phases.rs"
Cohesion: 0.09
Nodes (33): apply_name(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, color(), DIED (+25 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.07
Nodes (26): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+18 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.10
Nodes (17): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+9 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+42 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.15
Nodes (13): Advancements, Arrow Rain, Bosses: every ability, Coming later, Souls Power, The arrival, The Bonewright (skeleton), the Last Archer, The dash (+5 more)

### Community 24 - "session_a/boss.rs"
Cohesion: 0.09
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.08
Nodes (5): BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.12
Nodes (7): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings

### Community 29 - "cadence.rs"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 30 - "block"
Cohesion: 0.17
Nodes (9): Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp, block() (+1 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.05
Nodes (48): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+40 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (44): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+36 more)

### Community 33 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 36 - "Wither"
Cohesion: 0.13
Nodes (10): State, Attacking, Dead, Idle, Recovering, Rising, Wither, Rebirth (+2 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.09
Nodes (28): helper_nbt(), block_display(), compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some() (+20 more)

### Community 39 - "sound"
Cohesion: 0.23
Nodes (12): start_death(), start_look(), flesh_start(), ritual_lightning(), start_death(), start_spawning(), summon_nbt(), tick_spawning() (+4 more)

### Community 40 - "Attack"
Cohesion: 0.10
Nodes (12): DebuffAttack, MarkAttack, PullAttack, Shot, start_with(), VolleyAttack, WaveAttack, DebuffAttack (+4 more)

### Community 41 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 42 - "session_d/attacks.rs"
Cohesion: 0.10
Nodes (22): burst(), cue_of(), horizontal(), hurt(), LineAttack, LineSpec, MarkAttack, normalize() (+14 more)

### Community 43 - ".start"
Cohesion: 0.38
Nodes (4): ground(), more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 44 - "discard_helper"
Cohesion: 0.12
Nodes (6): SummonAttack, discard(), helper_nbt(), SummonAttack, discard_helper(), note()

### Community 46 - "SoulRend"
Cohesion: 0.19
Nodes (6): lunge_ticks(), Settings, SoulRend, Step, Lunge, WindUp

### Community 48 - "sonic_wave.rs"
Cohesion: 0.19
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - "points"
Cohesion: 0.17
Nodes (5): rise(), Meteor, line(), points(), ring()

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.15
Nodes (17): burst(), horizontal(), hurt(), LineAttack, LineSpec, normalize(), NovaAttack, play_cue() (+9 more)

### Community 54 - "stomp.rs"
Cohesion: 0.21
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 55 - "hoglin.rs"
Cohesion: 0.14
Nodes (12): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+4 more)

### Community 56 - "ServerHost"
Cohesion: 0.24
Nodes (8): armored(), consume_altar(), face(), forget_rites(), set_immune(), tick_rites(), weapon(), worn_down()

### Community 57 - "rite.rs"
Cohesion: 0.05
Nodes (49): advancement_for_kind(), ADVANCEMENTS, configs(), create(), ENDER_DRAGON, every_default_config_parses_cleanly(), advancement_for_kind(), config_text() (+41 more)

### Community 58 - "burst"
Cohesion: 0.14
Nodes (14): exhausted(), fly(), height(), land(), SoulMeteorBarrage, spend_souls(), Spot, summon_meteor() (+6 more)

### Community 59 - "Settings"
Cohesion: 0.28
Nodes (3): hit(), Settings, strike_in_air()

### Community 60 - "parched.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+6 more)

### Community 61 - "session_a/profile.rs"
Cohesion: 0.11
Nodes (26): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+18 more)

### Community 63 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 64 - "P"
Cohesion: 0.07
Nodes (26): P, Composter, CopperFire, Crit, DustPlume, Electric, Enchanted, Explosion (+18 more)

### Community 65 - "The Corrupted"
Cohesion: 0.08
Nodes (26): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Sovereign (Blaze), The Corrupted, The Drowned Watch (Guardian), The Elder Guardian, Tyrant of the Deep, The First Root, What the Earth Kept, The Gilded, a Piglin That Kept Counting (+18 more)

### Community 66 - "health.rs"
Cohesion: 0.11
Nodes (22): config_text(), config_text(), config_text(), an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, config(), default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE (+14 more)

### Community 67 - "lift"
Cohesion: 0.29
Nodes (3): Settings, SoulWhirl, lift()

### Community 68 - "BossAdvancement"
Cohesion: 0.19
Nodes (17): ADVANCEMENT, BossAdvancement, announce(), apply_toughness(), cached(), ensure(), forget(), granted() (+9 more)

### Community 69 - "common/boss.rs"
Cohesion: 0.20
Nodes (9): a_guard_holds_toward_the_blow_or_up(), BREAK_INSET, break_path(), faces(), guarding(), guarding_against(), keeps_items(), NEAR_WEIGHT_BLOCKS (+1 more)

### Community 70 - "bogged.rs"
Cohesion: 0.13
Nodes (15): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+7 more)

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.11
Nodes (18): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural boss variants (no Session A rites), Everything configurable, Gear (server-side only), Implementation order (one commit per mob), Inventory (start of Session A) (+10 more)

### Community 73 - "minis.rs"
Cohesion: 0.31
Nodes (6): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten()

### Community 74 - "polar_bear.rs"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, COD, CUE_AVALANCHE, CUE_CHARGE, CUE_MAUL, CUE_ROAR, CUE_SHARDS (+5 more)

### Community 75 - "PhaseSpec"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLEAVE, CUE_PULL, CUE_RAIN, CUE_TOLL, GEAR (+7 more)

### Community 76 - "forget"
Cohesion: 0.48
Nodes (7): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), forget(), guard(), insert(), on_death(), remove(), take_died()

### Community 78 - "husk.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+6 more)

### Community 80 - "meteor.rs"
Cohesion: 0.20
Nodes (4): METEOR_GLOW, Progress, Done, Running

### Community 81 - "zombified_piglin.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CLEAVE, CUE_FLURRY, CUE_LEAP, CUE_ROAR, CUE_ROT, GEAR (+7 more)

### Community 82 - "copper_golem.rs"
Cohesion: 0.08
Nodes (25): PHASE, PHASE, PHASE, PHASE, ABILITIES, ADVANCEMENT, CUE_ARC, CUE_CHARGE (+17 more)

### Community 83 - "evoker.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES (+6 more)

### Community 84 - "snow_golem.rs"
Cohesion: 0.10
Nodes (19): ABILITIES, ADVANCEMENT, CUE_BLIZZARD, CUE_LANCE, CUE_NOVA, CUE_ROLL, CUE_VOLLEY, KIND (+11 more)

### Community 85 - "Session A: hostile mob bosses"
Cohesion: 0.12
Nodes (16): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Creaking: The Heartless Wood (mini-boss), Creeper: The Last Fuse, Elder Guardian: Tyrant of the Deep (mini-boss), Endermite: The Pearl's Debt, Evoker: The Rite Unspoken (mini-boss) (+8 more)

### Community 87 - "sniffer.rs"
Cohesion: 0.13
Nodes (13): ABILITIES, ADVANCEMENT, CUE_BURROW, CUE_ERUPTION, CUE_SEEDS, CUE_STOMP, CUE_WAVE, KIND (+5 more)

### Community 88 - "creaking.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+7 more)

### Community 89 - "guardian.rs"
Cohesion: 0.14
Nodes (12): ABILITIES, ADVANCEMENT, CUE_LOCK, CUE_PULL, CUE_SHOT, CUE_SPIKES, CUE_SWEEP, KIND (+4 more)

### Community 90 - "endermite.rs"
Cohesion: 0.15
Nodes (11): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_BURROW, CUE_MOLT, CUE_RUSH, KIND (+3 more)

### Community 91 - "blaze.rs"
Cohesion: 0.14
Nodes (12): ABILITIES, ADVANCEMENT, CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND (+4 more)

### Community 92 - "creeper.rs"
Cohesion: 0.15
Nodes (11): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLUSTER, CUE_CORE, CUE_LINE, CUE_RING, KIND (+3 more)

### Community 93 - "breeze.rs"
Cohesion: 0.14
Nodes (12): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_BURST, CUE_LEAP, CUE_TEMPEST, CUE_VORTEX, KIND (+4 more)

### Community 94 - "ghast.rs"
Cohesion: 0.15
Nodes (11): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+3 more)

### Community 95 - "Cue"
Cohesion: 0.07
Nodes (37): ABILITIES, ADVANCEMENT, CUE_ABYSS, CUE_CALL, CUE_LANCE, CUE_PULL, CUE_SWEEP, CUE_WHIRL (+29 more)

### Community 96 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 97 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 98 - "Pattern"
Cohesion: 0.23
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 99 - "Values"
Cohesion: 0.19
Nodes (9): effect(), flag(), num(), ticks(), effect(), flag(), num(), ticks() (+1 more)

### Community 100 - "Pattern"
Cohesion: 0.24
Nodes (12): kind(), kind_name(), Pattern, Debuff, Line, Mark, Nova, Pull (+4 more)

### Community 101 - "Kind"
Cohesion: 0.18
Nodes (7): PullSpec, DebuffSpec, PullSpec, WaveSpec, Kind, Physical, Soul

### Community 102 - "session_d/effects.rs"
Cohesion: 0.23
Nodes (8): Burst, BURSTS, DeathLook, forget(), IMPLODE, SCATTER, start_death(), tick()

### Community 103 - "session_d/profile.rs"
Cohesion: 0.27
Nodes (12): Ability, Aura, DeathFx, Display, display_id(), GearPiece, is_block(), LineSpec (+4 more)

### Community 104 - "settings"
Cohesion: 0.33
Nodes (6): damage_falls_off_to_the_edge(), full_rate_gives_every_player_a_full_set(), half_rate_shares_out_the_extra(), settings(), the_cap_holds_in_a_crowd(), zero_rate_keeps_the_total_but_never_below_the_minimum()

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.14
Nodes (13): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed, 2026-12-14 — A — shared helper available: the session_a boss framework (+5 more)

### Community 107 - "Session D: the summoned"
Cohesion: 0.22
Nodes (9): Session D: the summoned, Stats, The First Root (sniffer, optional), The Gilded (piglin), The Hourkeeper (copper golem), The Long Cold (polar bear, mini-boss), The Snowbound Sentinel (snow golem), The Unquiet (zombified piglin) (+1 more)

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

### Community 114 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 115 - "blade_rotation"
Cohesion: 1.00
Nodes (3): blade_rotation(), multiply(), the_blade_stands_on_its_edge()

### Community 116 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

## Knowledge Gaps
- **111 isolated node(s):** `Number`, `Physical`, `Soul`, `Crouch`, `Done` (+106 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 786 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `session_a/attacks.rs` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `.tick`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `session_a/boss.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `session_d/boss.rs`, `block`, `skeleton/mod.rs`, `zombie/mod.rs`, `Wither`, `sound`, `Attack`, `armor.rs`, `session_d/attacks.rs`, `.start`, `discard_helper`, `SoulRend`, `sonic_wave.rs`, `points`, `Warden`, `stomp.rs`, `ServerHost`, `rite.rs`, `burst`, `Settings`, `SoulRift`, `health.rs`, `lift`, `common/boss.rs`, `.tick`, `distance`, `meteor.rs`, `session_d/effects.rs`, `ServerHost`?**
  _High betweenness centrality (0.174) - this node is a cross-community bridge._
- **Are the 71 inferred relationships involving `lift()` (e.g. with `.tick()` and `hurt()`) actually correct?**
  _`lift()` has 71 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Number`, `Physical`, `Soul` to the rest of the system?**
  _111 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13230769230769232 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `BossAdvancement` to `compendium.rs`, `wither/mod.rs`, `warden/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `hoglin.rs`, `rite.rs`, `parched.rs`, `session_a/profile.rs`, `bogged.rs`, `polar_bear.rs`, `PhaseSpec`, `husk.rs`, `zombified_piglin.rs`, `copper_golem.rs`, `evoker.rs`, `snow_golem.rs`, `sniffer.rs`, `creaking.rs`, `guardian.rs`, `endermite.rs`, `blaze.rs`, `creeper.rs`, `breeze.rs`, `ghast.rs`, `Cue`, `session_d/profile.rs`?**
  _High betweenness centrality (0.100) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07142857142857142 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `sword_throw.rs`, `wither/mod.rs`, `arrow_rain.rs`, `Attack`, `session_d/attacks.rs`, `cue.rs`, `stomp.rs`, `hoglin.rs`, `parched.rs`, `session_a/profile.rs`, `bogged.rs`, `polar_bear.rs`, `PhaseSpec`, `husk.rs`, `zombified_piglin.rs`, `copper_golem.rs`, `evoker.rs`, `snow_golem.rs`, `sniffer.rs`, `creaking.rs`, `guardian.rs`, `endermite.rs`, `blaze.rs`, `creeper.rs`, `breeze.rs`, `ghast.rs`, `session_d/profile.rs`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._