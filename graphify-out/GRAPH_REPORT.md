# Graph Report - just-another-bosses-session-d  (2026-12-14)

## Corpus Check
- 88 files · ~117,171 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 2345 nodes · 6018 edges · 118 communities (104 shown, 14 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 189 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `46ce17fd`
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
- Ctx
- skeleton/mod.rs
- zombie/mod.rs
- altar_flesh
- warden/rebirth.rs
- .load
- Wither
- common/fx.rs
- reset_config.sh
- drowned_reset
- ServerHost
- armor.rs
- session_d/attacks.rs
- .start
- strikes.rs
- .living_damage_pre
- SoulRend
- cue.rs
- sonic_wave.rs
- Step
- Step
- .tick
- session_a/attacks.rs
- gate.rs
- stomp.rs
- hoglin.rs
- ServerHost
- rite.rs
- lift
- Settings
- parched.rs
- session_a/profile.rs
- Outcome
- kills.rs
- P
- The Corrupted
- health.rs
- Settings
- BossAdvancement
- files
- bogged.rs
- session_a/effects.rs
- Session A — Hostile Mob Bosses: progress
- persistent
- polar_bear.rs
- PhaseSpec
- recorded
- ServerHost
- husk.rs
- Ctx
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
- phantom.rs
- Pattern
- Values
- Pattern
- Kind
- session_d/effects.rs
- session_d/profile.rs
- grant
- AGENT_COMMS — shared coordination log
- load_config
- Session D: the summoned
- Step
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- session_d/fx.rs
- Wither
- MarkState
- MarkState
- blade_rotation
- State
- Settings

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
- `MobBoss` --references--> `Scaling`  [INFERRED]
  src/bosses/session_a/boss.rs → src/common/health.rs
- `SoulMeteorBarrage` --references--> `Refund`  [INFERRED]
  src/bosses/wither/soul_meteor_barrage.rs → src/common/souls.rs
- `guarding_against()` --references--> `Kind`  [INFERRED]
  src/common/boss.rs → src/common/damage.rs
- `Zombie` --references--> `Scaling`  [INFERRED]
  src/bosses/zombie/mod.rs → src/common/health.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (118 total, 14 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.14
Nodes (21): Settings, an_older_file_reports_the_settings_it_lacks(), bosses_keep_their_own_values(), counts_and_ranges_clamp(), current(), CURRENT, load(), lock() (+13 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.09
Nodes (20): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+12 more)

### Community 3 - "compendium.rs"
Cohesion: 0.08
Nodes (43): arrow(), BACK_ICON, BACK_SLOT, blank(), build(), clicked(), closed(), COMMAND (+35 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.13
Nodes (8): CUE, lerp(), Phase, Aim, Done, Fall, Return, SWORD_SCALE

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
Cohesion: 0.10
Nodes (28): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), apply_size(), Bar, BAR_MAX, BAR_PREFIX, BAR_RANGE, color(), DIED (+20 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, SWORD, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.07
Nodes (25): AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK, BLOCK_AT (+17 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.08
Nodes (26): BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH, HILT_HEIGHT (+18 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.05
Nodes (40): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+32 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.09
Nodes (18): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+10 more)

### Community 22 - "advancements.rs"
Cohesion: 0.11
Nodes (18): BACKGROUND, COMPENDIUM_LINE, forget(), hurt(), HURT, hurt_players_are_kept_per_boss_and_spent_once(), PERSISTED, ROOT (+10 more)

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
Cohesion: 0.09
Nodes (6): no_loot(), BossKey, is_player(), Mod, SWEEP_EVERY, Tracker

### Community 28 - "session_d/boss.rs"
Cohesion: 0.12
Nodes (7): advancement(), defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings

### Community 29 - "cadence.rs"
Cohesion: 0.43
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 30 - "Ctx"
Cohesion: 0.08
Nodes (19): SoulWhirl, Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge, WindUp (+11 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (46): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+38 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (42): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+34 more)

### Community 33 - "altar_flesh"
Cohesion: 0.25
Nodes (6): altar_at(), altar_flesh(), is_marked(), on_item(), ritual_lightning(), tick_offerings()

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 36 - "Wither"
Cohesion: 0.17
Nodes (8): State, Attacking, Dead, Idle, Recovering, Rising, Wither, clear_size()

### Community 37 - "common/fx.rs"
Cohesion: 0.13
Nodes (10): DIMENSIONS, HELPERS, Particles, particles(), PARTICLES, register(), SWEEP_BUDGET, SWEEP_CURSOR (+2 more)

### Community 40 - "ServerHost"
Cohesion: 0.16
Nodes (13): apply_name(), flush_pending(), mark_phase(), PENDING, pending(), Prelude, raise(), Rise (+5 more)

### Community 41 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 42 - "session_d/attacks.rs"
Cohesion: 0.08
Nodes (29): burst(), cue_of(), DebuffAttack, discard(), horizontal(), hurt(), LineAttack, LineSpec (+21 more)

### Community 43 - ".start"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 44 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 46 - "SoulRend"
Cohesion: 0.17
Nodes (6): Settings, SoulRend, Step, Lunge, WindUp, Refund

### Community 48 - "sonic_wave.rs"
Cohesion: 0.16
Nodes (9): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL, Progress, Done (+1 more)

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 51 - ".tick"
Cohesion: 0.21
Nodes (5): add(), lerp(), orbit(), Rebirth, smooth()

### Community 52 - "session_a/attacks.rs"
Cohesion: 0.07
Nodes (27): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), LineAttack, LineSpec, MarkAttack (+19 more)

### Community 53 - "gate.rs"
Cohesion: 0.19
Nodes (13): DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy(), refuse_entry() (+5 more)

### Community 54 - "stomp.rs"
Cohesion: 0.36
Nodes (3): CUE, KIND, Stomp

### Community 55 - "hoglin.rs"
Cohesion: 0.15
Nodes (11): ABILITIES, ADVANCEMENT, CUE_BELLOW, CUE_CHARGE, CUE_EARTH, CUE_GORE, CUE_STAMPEDE, KIND (+3 more)

### Community 56 - "ServerHost"
Cohesion: 0.22
Nodes (11): armored(), consume_altar(), face(), flesh_start(), flesh_target(), start_spawning(), tick_deaths(), tick_rites() (+3 more)

### Community 57 - "rite.rs"
Cohesion: 0.06
Nodes (41): create(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), forget(), is_marked(), on_spawned() (+33 more)

### Community 58 - "lift"
Cohesion: 0.08
Nodes (37): start_death(), tick(), helper_nbt(), start_look(), tick(), helper_nbt(), exhausted(), rise() (+29 more)

### Community 59 - "Settings"
Cohesion: 0.21
Nodes (3): hit(), Settings, SoulMeteorBarrage

### Community 60 - "parched.rs"
Cohesion: 0.12
Nodes (14): ABILITIES, ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY (+6 more)

### Community 61 - "session_a/profile.rs"
Cohesion: 0.13
Nodes (26): Ability, Aura, DeathFx, DebuffSpec, Display, display_id(), GearPiece, is_block() (+18 more)

### Community 62 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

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

### Community 68 - "BossAdvancement"
Cohesion: 0.13
Nodes (24): advancement_for_kind(), ADVANCEMENTS, ENDER_DRAGON, every_default_config_parses_cleanly(), ADVANCEMENT, advancement_for_kind(), advancement_for_kind(), ADVANCEMENT (+16 more)

### Community 69 - "files"
Cohesion: 0.25
Nodes (10): bonus_line(), defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace(), files(), path(), root() (+2 more)

### Community 70 - "bogged.rs"
Cohesion: 0.13
Nodes (15): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+7 more)

### Community 71 - "session_a/effects.rs"
Cohesion: 0.27
Nodes (5): Burst, BURSTS, forget(), IMPLODE, SCATTER

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.11
Nodes (18): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural boss variants (no Session A rites), Everything configurable, Gear (server-side only), Implementation order (one commit per mob), Inventory (start of Session A) (+10 more)

### Community 73 - "persistent"
Cohesion: 0.31
Nodes (7): float(), floats(), item_display_of(), marker(), persistent(), string(), warden_dig_cooldown()

### Community 74 - "polar_bear.rs"
Cohesion: 0.11
Nodes (17): ABILITIES, ADVANCEMENT, COD, CUE_AVALANCHE, CUE_CHARGE, CUE_MAUL, CUE_ROAR, CUE_SHARDS (+9 more)

### Community 75 - "PhaseSpec"
Cohesion: 0.13
Nodes (13): ABILITIES, CUE_CHARGE, CUE_CLEAVE, CUE_PULL, CUE_RAIN, CUE_TOLL, GEAR, GOLD (+5 more)

### Community 76 - "recorded"
Cohesion: 0.36
Nodes (7): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), record(), recorded(), sample(), wins(), reads_saved_wins_only(), the_dragons_own_advancement_is_not_required()

### Community 77 - "ServerHost"
Cohesion: 0.27
Nodes (10): discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), helpers(), is_fx(), is_helper(), sweep() (+2 more)

### Community 78 - "husk.rs"
Cohesion: 0.13
Nodes (14): ABILITIES, ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, GEAR (+6 more)

### Community 79 - "Ctx"
Cohesion: 0.13
Nodes (5): ground(), SoulTether, SwordThrow, Ctx, distance()

### Community 81 - "zombified_piglin.rs"
Cohesion: 0.12
Nodes (15): ABILITIES, ADVANCEMENT, CUE_CLEAVE, CUE_FLURRY, CUE_LEAP, CUE_ROAR, CUE_ROT, GEAR (+7 more)

### Community 82 - "copper_golem.rs"
Cohesion: 0.08
Nodes (25): PHASES, PHASE, PHASE, PHASE, PHASE, ABILITIES, ADVANCEMENT, CUE_ARC (+17 more)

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
Nodes (14): ABILITIES, ADVANCEMENT, CUE_BURROW, CUE_ERUPTION, CUE_SEEDS, CUE_STOMP, CUE_WAVE, EGG (+6 more)

### Community 88 - "creaking.rs"
Cohesion: 0.14
Nodes (12): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+4 more)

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
Cohesion: 0.14
Nodes (12): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLUSTER, CUE_CORE, CUE_LINE, CUE_RING, KIND (+4 more)

### Community 93 - "breeze.rs"
Cohesion: 0.14
Nodes (12): ABILITIES, ADVANCEMENT, CUE_ARCS, CUE_BURST, CUE_LEAP, CUE_TEMPEST, CUE_VORTEX, KIND (+4 more)

### Community 94 - "ghast.rs"
Cohesion: 0.15
Nodes (11): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+3 more)

### Community 95 - "Cue"
Cohesion: 0.10
Nodes (24): ABILITIES, CUE_ABYSS, CUE_CALL, CUE_LANCE, CUE_PULL, CUE_SWEEP, CUE_WHIRL, KIND (+16 more)

### Community 96 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Enrage, Idle, Recovering

### Community 97 - "phantom.rs"
Cohesion: 0.14
Nodes (12): ABILITIES, ADVANCEMENT, CUE_BROOD, CUE_FADE, CUE_HUNT, CUE_SCREECH, CUE_SWOOP, CUE_TALONS (+4 more)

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
Cohesion: 0.22
Nodes (7): Burst, BURSTS, DeathLook, forget(), IMPLODE, SCATTER, start_death()

### Community 103 - "session_d/profile.rs"
Cohesion: 0.27
Nodes (12): Ability, Aura, DeathFx, Display, display_id(), GearPiece, is_block(), LineSpec (+4 more)

### Community 104 - "grant"
Cohesion: 0.60
Nodes (3): grant(), has_earned(), mark()

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.15
Nodes (12): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed, 2026-12-14 — A — shared helper available: the session_a boss framework (+4 more)

### Community 106 - "load_config"
Cohesion: 0.16
Nodes (5): configs(), file_names_round_trip(), file_of(), name_of(), load_config()

### Community 107 - "Session D: the summoned"
Cohesion: 0.22
Nodes (9): Session D: the summoned, Stats, The First Root (sniffer, optional), The Gilded (piglin), The Hourkeeper (copper golem), The Long Cold (polar bear, mini-boss), The Snowbound Sentinel (snow golem), The Unquiet (zombified piglin) (+1 more)

### Community 108 - "Step"
Cohesion: 0.40
Nodes (5): Step, Crouch, Done, Fall, Jump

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
- **111 isolated node(s):** `Idle`, `Recovering`, `Enrage`, `Dead`, `Number` (+106 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 785 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `.tick`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `session_a/boss.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `session_d/boss.rs`, `Ctx`, `skeleton/mod.rs`, `zombie/mod.rs`, `Wither`, `armor.rs`, `session_d/attacks.rs`, `SoulRend`, `sonic_wave.rs`, `session_a/attacks.rs`, `stomp.rs`, `ServerHost`, `rite.rs`, `lift`, `Settings`, `health.rs`, `session_a/effects.rs`, `meteor.rs`, `session_d/effects.rs`?**
  _High betweenness centrality (0.177) - this node is a cross-community bridge._
- **Are the 71 inferred relationships involving `lift()` (e.g. with `.tick()` and `hurt()`) actually correct?**
  _`lift()` has 71 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Idle`, `Recovering`, `Enrage` to the rest of the system?**
  _111 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13538461538461538 - nodes in this community are weakly interconnected._
- **Why does `BossAdvancement` connect `BossAdvancement` to `compendium.rs`, `wither/mod.rs`, `warden/mod.rs`, `advancements.rs`, `session_d/boss.rs`, `skeleton/mod.rs`, `zombie/mod.rs`, `hoglin.rs`, `rite.rs`, `parched.rs`, `session_a/profile.rs`, `files`, `bogged.rs`, `polar_bear.rs`, `PhaseSpec`, `husk.rs`, `zombified_piglin.rs`, `copper_golem.rs`, `evoker.rs`, `snow_golem.rs`, `sniffer.rs`, `creaking.rs`, `guardian.rs`, `endermite.rs`, `blaze.rs`, `creeper.rs`, `breeze.rs`, `ghast.rs`, `Cue`, `phantom.rs`, `session_d/profile.rs`, `grant`?**
  _High betweenness centrality (0.102) - this node is a cross-community bridge._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0677361853832442 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `sword_throw.rs`, `wither/mod.rs`, `arrow_rain.rs`, `session_d/attacks.rs`, `cue.rs`, `session_a/attacks.rs`, `stomp.rs`, `hoglin.rs`, `parched.rs`, `session_a/profile.rs`, `bogged.rs`, `polar_bear.rs`, `PhaseSpec`, `husk.rs`, `zombified_piglin.rs`, `copper_golem.rs`, `evoker.rs`, `snow_golem.rs`, `sniffer.rs`, `creaking.rs`, `guardian.rs`, `endermite.rs`, `blaze.rs`, `creeper.rs`, `breeze.rs`, `ghast.rs`, `phantom.rs`, `session_d/profile.rs`?**
  _High betweenness centrality (0.083) - this node is a cross-community bridge._