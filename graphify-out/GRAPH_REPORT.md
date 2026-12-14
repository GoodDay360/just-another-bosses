# Graph Report - just-another-bosses-b  (2026-12-14)

## Corpus Check
- 97 files · ~134,098 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 2719 nodes · 7540 edges · 129 communities (113 shown, 16 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 205 edges (avg confidence: 0.81)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d0909e10`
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
- Rng
- speech.rs
- block
- skeleton/mod.rs
- zombie/mod.rs
- altar_flesh
- warden/rebirth.rs
- .load
- current
- fx.rs
- reset_config.sh
- sound
- Warden
- armor.rs
- ServerHost
- Settings
- strikes.rs
- .living_damage_post
- .tick
- cue.rs
- sonic_wave.rs
- Step
- Step
- discard_helper
- SwordThrow
- State
- stomp.rs
- Cue
- ServerHost
- variant.rs
- Kind
- Settings
- session_a/boss.rs
- tick_spawning
- Outcome
- pillager/mod.rs
- fly
- witch/mod.rs
- health.rs
- common/mod.rs
- souls_power.rs
- BossAdvancement
- shulker/mod.rs
- stray/mod.rs
- The Corrupted
- minis.rs
- Boss
- load
- Bar
- ravager/mod.rs
- rite.rs
- Mod
- Pattern
- moves.rs
- zoglin/mod.rs
- discard
- slime/mod.rs
- Ability
- bogged.rs
- vex/mod.rs
- wither_skeleton/mod.rs
- config_text
- piglin_brute/mod.rs
- vindicator/mod.rs
- zombie_villager/mod.rs
- silverfish/mod.rs
- Session A — Hostile Mob Bosses: progress
- Style
- Session A: hostile mob bosses
- BurstDefaults
- Session B: hostile mob bosses
- session_a/mod.rs
- VariantSpec
- creaking.rs
- endermite.rs
- evoker.rs
- husk.rs
- magma_cube.rs
- parched.rs
- ArrowRain
- field.rs
- AGENT_COMMS — shared coordination log
- Session B progress — hostile-mob bosses
- P
- compound
- load_config
- kills.rs
- effects.rs
- .key
- Just Another Bosses
- .living_damage_pre
- promote.rs
- session_b/mod.rs
- cadence.rs
- Wither
- The Hollow (zombie), Undead Lord
- config
- State

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 403 edges
2. `Cue` - 191 edges
3. `particles()` - 160 edges
4. `Rng` - 143 edges
5. `sound()` - 129 edges
6. `burst()` - 126 edges
7. `Attack` - 110 edges
8. `BossAdvancement` - 96 edges
9. `lift()` - 82 edges
10. `points()` - 76 edges

## Surprising Connections (you probably didn't know these)
- `AURA_KIND` --references--> `Kind`  [INFERRED]
  src/bosses/wither/rebirth.rs → src/common/damage.rs
- `every_default_config_parses_cleanly()` --calls--> `parse()`  [EXTRACTED]
  src/bosses/mod.rs → src/common/config.rs
- `start_with()` --references--> `Values`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/common/config.rs
- `burst()` --references--> `P`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/bosses/session_a/profile.rs
- `points()` --references--> `P`  [INFERRED]
  src/bosses/session_a/attacks.rs → src/bosses/session_a/profile.rs

## Import Cycles
- 1-file cycle: `src/common/boss.rs -> src/common/boss.rs`

## Communities (129 total, 16 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.20
Nodes (15): an_older_file_reports_the_settings_it_lacks(), counts_and_ranges_clamp(), CURRENT, file_names_round_trip(), file_of(), missing(), missing_and_bad_values_take_defaults(), name_of() (+7 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.06
Nodes (33): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, damage_falls_off_to_the_edge(), DROP_HEIGHT, FALL, FALL_DELAYED (+25 more)

### Community 2 - "soul_rift.rs"
Cohesion: 0.08
Nodes (21): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+13 more)

### Community 3 - "compendium.rs"
Cohesion: 0.08
Nodes (43): arrow(), BACK_ICON, BACK_SLOT, blank(), build(), clicked(), closed(), COMMAND (+35 more)

### Community 4 - "sword_throw.rs"
Cohesion: 0.13
Nodes (9): CUE, display_nbt(), lerp(), Phase, Aim, Done, Fall, Return (+1 more)

### Community 5 - "steps"
Cohesion: 0.05
Nodes (43): runs-on, steps, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, GAME_COMMIT (+35 more)

### Community 6 - "Just Another Bosses"
Cohesion: 0.17
Nodes (11): Boss health: scaled damage, not max health, Build and test, Clean-up: a fight must never leave anything behind, Config: one file per boss, Design direction: Elden Ring-style bosses, a notch easier, graphify, Ground rules, Just Another Bosses (+3 more)

### Community 7 - "The Lore of the Rift"
Cohesion: 0.25
Nodes (6): The Dragon's Vigil, The Last Flight, The Lore of the Rift, The Rift, The Seal, The Undying

### Community 12 - "soul_tether.rs"
Cohesion: 0.08
Nodes (22): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+14 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (35): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+27 more)

### Community 14 - "phases.rs"
Cohesion: 0.10
Nodes (33): a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), BAR_MAX, BAR_PREFIX, BAR_RANGE, DIED, FAIR, FINAL, flush_pending() (+25 more)

### Community 15 - "points"
Cohesion: 0.14
Nodes (7): rise(), SoulBlade, Meteor, ritual_lightning(), line(), points(), ring()

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): HILT_OFFSET, SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.23
Nodes (3): set_immune(), Zombie, forget()

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (30): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+22 more)

### Community 20 - "warden/mod.rs"
Cohesion: 0.08
Nodes (24): ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE, FIRST_COOLDOWN (+16 more)

### Community 21 - "soul_rend.rs"
Cohesion: 0.07
Nodes (21): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+13 more)

### Community 22 - "advancements.rs"
Cohesion: 0.06
Nodes (50): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+42 more)

### Community 23 - "Bosses: every ability"
Cohesion: 0.22
Nodes (8): Advancements, Arrow Rain, Bosses: every ability, Coming later, Souls Power, The Bonewright (skeleton), the Last Archer, The Ender Dragon's seal, Warden

### Community 24 - "Ctx"
Cohesion: 0.04
Nodes (21): summon_adds(), Brute, Pillager, Ravager, Choir, Swarm, Mire, Watch (+13 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (13): ARROW_SCALE, CUE, GRID, Phase, Aim, Done, Rain, Recover (+5 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.08
Nodes (3): BossKey, SWEEP_EVERY, Tracker

### Community 28 - "Rng"
Cohesion: 0.06
Nodes (27): horizontal(), hurt(), LineAttack, LineSpec, play_cue(), points(), ring(), sound() (+19 more)

### Community 29 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 30 - "block"
Cohesion: 0.07
Nodes (22): segment_distance(), Flicker, Dash, KIND, REAR_BACK, REAR_UP, Step, Lunge (+14 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (32): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow(), BOW_ENCHANTMENTS (+24 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (42): ADVANCEMENT, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, BODY, BREAK_LINES, DEATH_EXPLODE (+34 more)

### Community 33 - "altar_flesh"
Cohesion: 0.29
Nodes (5): altar_at(), altar_flesh(), is_marked(), on_item(), tick_offerings()

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.10
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - ".load"
Cohesion: 0.33
Nodes (4): Settings, Tuning, .ATTACK_TEXT, .BOSS_TEXT

### Community 36 - "current"
Cohesion: 0.07
Nodes (16): Settings, Settings, Settings, Settings, Settings, FlickerSettings, Settings, Settings (+8 more)

### Community 37 - "fx.rs"
Cohesion: 0.17
Nodes (8): DIMENSIONS, HELPERS, PARTICLES, register(), SWEEP_BUDGET, SWEEP_CURSOR, SWEEP_RANGE, VANILLA_DIMENSIONS

### Community 39 - "sound"
Cohesion: 0.09
Nodes (20): burst(), start_death(), exhausted(), land(), summon_meteor(), orbit(), SoulRift, ground() (+12 more)

### Community 40 - "Warden"
Cohesion: 0.24
Nodes (4): Absorb, Summon, Tether, Warden

### Community 41 - "armor.rs"
Cohesion: 0.16
Nodes (7): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER

### Community 42 - "ServerHost"
Cohesion: 0.30
Nodes (9): discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), helpers(), is_helper(), sweep(), sweep_dimensions() (+1 more)

### Community 43 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 44 - "strikes.rs"
Cohesion: 0.36
Nodes (6): forget(), on_attack(), take(), watch(), watched(), WATCHED

### Community 46 - ".tick"
Cohesion: 0.26
Nodes (5): SoulMeteorBarrage, spend_souls(), SoulRend, Refund, spend()

### Community 47 - "cue.rs"
Cohesion: 0.12
Nodes (14): ABILITIES, ADVANCEMENT, CUE_BARRAGE, CUE_GRASP, CUE_SCREAM, CUE_STORM, CUE_TEARS, KIND (+6 more)

### Community 48 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 49 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 50 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 53 - "State"
Cohesion: 0.33
Nodes (6): State, Attacking, Dead, Idle, Recovering, Rising

### Community 54 - "stomp.rs"
Cohesion: 0.21
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 55 - "Cue"
Cohesion: 0.05
Nodes (65): CUE_COLUMN, CUE_NOVA, CUE_SPIN, CUE_STEP, CUE_VOLLEY, KIND, NAME, PHASE (+57 more)

### Community 56 - "ServerHost"
Cohesion: 0.33
Nodes (8): armored(), consume_altar(), face(), forget_rites(), start_spawning(), tick_rites(), weapon(), worn_down()

### Community 57 - "variant.rs"
Cohesion: 0.08
Nodes (20): apply_name(), apply_size(), Death, DEATH_IMPLODE, DEATH_SCATTER, DEATHS, no_drop(), RISE (+12 more)

### Community 58 - "Kind"
Cohesion: 0.11
Nodes (33): DebuffAttack, helper_nbt(), MarkAttack, MarkState, Aim, Done, Fall, Wait (+25 more)

### Community 60 - "session_a/boss.rs"
Cohesion: 0.10
Nodes (13): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+5 more)

### Community 61 - "tick_spawning"
Cohesion: 0.33
Nodes (5): drowned_reset(), flesh_start(), flesh_target(), summon_nbt(), tick_spawning()

### Community 62 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 63 - "pillager/mod.rs"
Cohesion: 0.06
Nodes (30): RainDefaults, RainSettings, GOLD_TOSS, ADVANCEMENT, ARROW, CALL_CUE, COBBLESTONE, CROSSBOW (+22 more)

### Community 64 - "fly"
Cohesion: 0.24
Nodes (6): fly(), height(), hit(), Settings, Spot, strike_in_air()

### Community 65 - "witch/mod.rs"
Cohesion: 0.06
Nodes (32): Ring, RingDefaults, RingSettings, SLAM, MARK, QUAKE, MIRE, MARK (+24 more)

### Community 66 - "health.rs"
Cohesion: 0.13
Nodes (18): an_invulnerable_boss_refuses_every_hit_but_kill_and_void(), CONFIG, default_scale_grows_a_quarter_per_extra_player(), EXTRA_PLAYER_HEALTH_SCALE, HEALTH_SCALE, hits_are_divided_except_kill_and_void(), MAX_SCALED_PLAYERS, only_the_capped_number_of_players_count() (+10 more)

### Community 68 - "souls_power.rs"
Cohesion: 0.20
Nodes (14): announce(), apply_toughness(), cached(), ensure(), forget(), granted(), POWER, power_map() (+6 more)

### Community 69 - "BossAdvancement"
Cohesion: 0.08
Nodes (31): advancement_for_kind(), ADVANCEMENTS, create(), ENDER_DRAGON, every_default_config_parses_cleanly(), ADVANCEMENT, ADVANCEMENT, ADVANCEMENT (+23 more)

### Community 70 - "shulker/mod.rs"
Cohesion: 0.07
Nodes (28): Sweep, SweepDefaults, SweepSettings, SWEEP, FRENZY, ADVANCEMENT, AMETHYST, BLOOM_CUE (+20 more)

### Community 71 - "stray/mod.rs"
Cohesion: 0.06
Nodes (32): RITE, RITE, RITE, RITE, RITE, RITE, ADVANCEMENT, ARROW (+24 more)

### Community 72 - "The Corrupted"
Cohesion: 0.06
Nodes (33): The Blooded Herd (Hoglin), The Bonewright, the Last Archer, The Cinder Oath (Wither Skeleton), The Cinder Sovereign (Blaze), The Corrupted, The Drowned Watch (Guardian), The Elder Guardian, Tyrant of the Deep, The Fearless (Zoglin) (+25 more)

### Community 73 - "minis.rs"
Cohesion: 0.31
Nodes (7): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten(), note()

### Community 74 - "Boss"
Cohesion: 0.09
Nodes (16): create(), new(), new(), new(), new(), new(), is_marked(), new() (+8 more)

### Community 75 - "load"
Cohesion: 0.27
Nodes (8): bosses_keep_their_own_values(), load(), lock(), unload(), default_text_reads_back_as_the_defaults(), none_turns_the_bar_off_and_junk_keeps_the_default(), phase_shares_are_scaled_to_add_up_to_the_whole(), spec()

### Community 76 - "Bar"
Cohesion: 0.27
Nodes (5): Bar, color(), display_name(), load_all(), Phase

### Community 77 - "ravager/mod.rs"
Cohesion: 0.08
Nodes (23): LeapDefaults, LeapSettings, ADVANCEMENT, BELLOW_CUE, CHARGE_CUE, DARK_OAK, ESCORT_CUE, FIGHT_SCALE (+15 more)

### Community 78 - "rite.rs"
Cohesion: 0.16
Nodes (19): altar_at(), body_at(), consume_altar(), Drop, DROPS, drops(), forget(), offering_at() (+11 more)

### Community 79 - "Mod"
Cohesion: 0.18
Nodes (3): sweep_bars(), is_player(), Mod

### Community 80 - "Pattern"
Cohesion: 0.17
Nodes (16): effect(), flag(), kind(), kind_name(), num(), Pattern, Debuff, Line (+8 more)

### Community 81 - "moves.rs"
Cohesion: 0.12
Nodes (16): add_nbt(), BURST_LOCK, Charge, ChargeDefaults, ChargeSettings, lunge_spot(), segment_distance(), Shot (+8 more)

### Community 82 - "zoglin/mod.rs"
Cohesion: 0.09
Nodes (19): ADVANCEMENT, BELLOW_CUE, CRIMSON, FIGHT_SCALE, FLESH, FRENZY_CUE, FUNGUS, GORE_CUE (+11 more)

### Community 84 - "slime/mod.rs"
Cohesion: 0.10
Nodes (20): ADVANCEMENT, BROOD_CUE, DOWNPOUR_CUE, FIGHT_SCALE, KIND, MARKER_TAG, MAX_HEALTH, MIRE_CUE (+12 more)

### Community 85 - "Ability"
Cohesion: 0.10
Nodes (20): ABILITIES, ABILITIES, ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_CLUSTER, CUE_CORE, CUE_LINE (+12 more)

### Community 86 - "bogged.rs"
Cohesion: 0.11
Nodes (19): ABILITIES, ADVANCEMENT, ARMOR, BOW, CUE_BLOOM, CUE_FAN, CUE_GRASP, CUE_SHROUD (+11 more)

### Community 87 - "vex/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, BROOD_CUE, CRYING, EMERALD, FIGHT_SCALE, FLICKER_CUE, IRE_CUE, is_marked() (+11 more)

### Community 88 - "wither_skeleton/mod.rs"
Cohesion: 0.10
Nodes (19): ADVANCEMENT, BLACKSTONE, CLEAVE_CUE, FIGHT_SCALE, FLAME_CUE, GUARD_CUE, is_marked(), KIND (+11 more)

### Community 89 - "config_text"
Cohesion: 0.32
Nodes (20): burst_config(), charge_config(), leap_config(), rain_config(), ring_config(), sweep_config(), config_text(), config_text() (+12 more)

### Community 90 - "piglin_brute/mod.rs"
Cohesion: 0.11
Nodes (18): ADVANCEMENT, CALL_CUE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK, GOLDEN_AXE, is_marked() (+10 more)

### Community 91 - "vindicator/mod.rs"
Cohesion: 0.11
Nodes (18): ADVANCEMENT, AXE, CLEAVE_CUE, COBBLE, FIGHT_SCALE, GUARD_CUE, HURL_CUE, is_marked() (+10 more)

### Community 92 - "zombie_villager/mod.rs"
Cohesion: 0.11
Nodes (18): ADVANCEMENT, CALL_CUE, DIRT, EMERALD, FIGHT_SCALE, GRAVE_CUE, GRAVEL, is_marked() (+10 more)

### Community 93 - "silverfish/mod.rs"
Cohesion: 0.11
Nodes (16): ADVANCEMENT, CRAWL_CUE, FIGHT_SCALE, GNAW_CUE, INFESTED, is_marked(), KIND, MARKER_TAG (+8 more)

### Community 94 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.11
Nodes (18): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural boss variants (no Session A rites), Everything configurable, Gear (server-side only), Implementation order (one commit per mob), Inventory (start of Session A) (+10 more)

### Community 95 - "Style"
Cohesion: 0.21
Nodes (4): Burst, Leap, Rain, Style

### Community 96 - "Session A: hostile mob bosses"
Cohesion: 0.12
Nodes (16): Blaze: The Cinder Sovereign, Bogged: The Mirebound, Breeze: The Hollow Gale, Creaking: The Heartless Wood (mini-boss), Creeper: The Last Fuse, Elder Guardian: Tyrant of the Deep (mini-boss), Endermite: The Pearl's Debt, Evoker: The Rite Unspoken (mini-boss) (+8 more)

### Community 97 - "BurstDefaults"
Cohesion: 0.12
Nodes (14): BurstDefaults, BurstSettings, WAR_CRY, BELLOW, BLOOM, SHATTER, NOVA, SNAP (+6 more)

### Community 98 - "Session B: hostile mob bosses"
Cohesion: 0.13
Nodes (15): Piglin Brute: The Gilded Brute (mini-boss), Pillager: The Red Hand, Ravager: The Unyoked (mini-boss), Rites and stats at a glance, Session B: hostile mob bosses, Shulker: The Sealed Choir, Silverfish: The Quiet Swarm, Slime: The Swallowing Mire (+7 more)

### Community 99 - "session_a/mod.rs"
Cohesion: 0.24
Nodes (9): config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), forget(), is_marked(), on_spawned(), PROFILES (+1 more)

### Community 100 - "VariantSpec"
Cohesion: 0.14
Nodes (14): SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC (+6 more)

### Community 101 - "creaking.rs"
Cohesion: 0.15
Nodes (12): ABILITIES, ADVANCEMENT, CUE_CHARGE, CUE_ERUPT, CUE_SNARE, CUE_STARE, CUE_WAIL, KIND (+4 more)

### Community 102 - "endermite.rs"
Cohesion: 0.15
Nodes (12): ABILITIES, ADVANCEMENT, CUE_BLINK, CUE_BROOD, CUE_BURROW, CUE_MOLT, CUE_RUSH, KIND (+4 more)

### Community 103 - "evoker.rs"
Cohesion: 0.15
Nodes (12): ADVANCEMENT, CUE_BOLT, CUE_CAGE, CUE_LINE, CUE_PULSE, CUE_STORM, CUE_VEXES, KIND (+4 more)

### Community 104 - "husk.rs"
Cohesion: 0.15
Nodes (12): ADVANCEMENT, CUE_ADVANCE, CUE_BURROW, CUE_GRASP, CUE_STORM, CUE_THIRST, KIND, NAME (+4 more)

### Community 105 - "magma_cube.rs"
Cohesion: 0.15
Nodes (12): ABILITIES, ADVANCEMENT, CUE_ERUPT, CUE_LEAP, CUE_MELT, CUE_SPLIT, CUE_WAVE, KIND (+4 more)

### Community 106 - "parched.rs"
Cohesion: 0.15
Nodes (12): ADVANCEMENT, CUE_DRY, CUE_HAZE, CUE_RAIN, CUE_SHARDS, CUE_SHROUD, CUE_VOLLEY, KIND (+4 more)

### Community 108 - "field.rs"
Cohesion: 0.24
Nodes (3): CUE, Field, Settings

### Community 109 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.17
Nodes (11): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed, 2026-12-14 — A — shared helper available: the session_a boss framework, 2026-12-14 — B — committed: Piglin Brute, Pillager, Ravager, Shulker, Silverfish (+3 more)

### Community 110 - "Session B progress — hostile-mob bosses"
Cohesion: 0.17
Nodes (11): Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory (inspected 2026-12-14, `main` @ 02bb974), Per-boss plan (abilities: 4–6 each, unique cue each), SDK pin (final), Session B progress — hostile-mob bosses (+3 more)

### Community 111 - "P"
Cohesion: 0.17
Nodes (12): P, Electric, Explosion, Flame, LargeSmoke, Portal, ReversePortal, Sculk (+4 more)

### Community 112 - "compound"
Cohesion: 0.32
Nodes (10): block_display(), compound(), float(), floats(), item_display_of(), marker(), persistent(), set_transformation() (+2 more)

### Community 113 - "load_config"
Cohesion: 0.22
Nodes (3): configs(), configs(), load_config()

### Community 114 - "kills.rs"
Cohesion: 0.35
Nodes (7): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take()

### Community 115 - "effects.rs"
Cohesion: 0.29
Nodes (6): Burst, BURSTS, forget(), IMPLODE, SCATTER, tick()

### Community 116 - ".key"
Cohesion: 0.20
Nodes (3): Settings, Settings, Settings

### Community 117 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 119 - "promote.rs"
Cohesion: 0.46
Nodes (3): find(), on_spawned(), is_fx()

### Community 120 - "session_b/mod.rs"
Cohesion: 0.36
Nodes (5): forget_rites(), on_item(), RITES, tick_rites(), forget()

### Community 121 - "cadence.rs"
Cohesion: 0.36
Nodes (5): Cadence, CONFIG, never_more_chains_in_a_row_than_allowed(), Settings, settings()

### Community 123 - "Wither"
Cohesion: 0.33
Nodes (6): Damage types, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, The fight, The rebirth, Wither

### Community 124 - "The Hollow (zombie), Undead Lord"
Cohesion: 0.40
Nodes (5): The arrival, The dash, The Hollow (zombie), Undead Lord, The stomp, The sword throw

### Community 125 - "config"
Cohesion: 0.50
Nodes (4): config_text(), config_text(), config_text(), config()

### Community 126 - "State"
Cohesion: 0.50
Nodes (4): State, Attacking, Dead, Idle

## Knowledge Gaps
- **81 isolated node(s):** `mod-just-another-bosses`, `Aim`, `Fall`, `Wait`, `Done` (+76 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 895 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `soul_rift.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `points`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `Rng`, `block`, `skeleton/mod.rs`, `zombie/mod.rs`, `current`, `sound`, `Warden`, `armor.rs`, `.tick`, `sonic_wave.rs`, `SwordThrow`, `stomp.rs`, `ServerHost`, `variant.rs`, `Kind`, `session_a/boss.rs`, `pillager/mod.rs`, `fly`, `witch/mod.rs`, `health.rs`, `shulker/mod.rs`, `stray/mod.rs`, `Boss`, `Bar`, `ravager/mod.rs`, `moves.rs`, `zoglin/mod.rs`, `slime/mod.rs`, `vex/mod.rs`, `wither_skeleton/mod.rs`, `piglin_brute/mod.rs`, `vindicator/mod.rs`, `zombie_villager/mod.rs`, `silverfish/mod.rs`, `Style`, `ArrowRain`, `field.rs`, `effects.rs`?**
  _High betweenness centrality (0.235) - this node is a cross-community bridge._
- **What connects `mod-just-another-bosses`, `Aim`, `Fall` to the rest of the system?**
  _81 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06349206349206349 - nodes in this community are weakly interconnected._
- **Why does `Cue` connect `Cue` to `sword_throw.rs`, `wither/mod.rs`, `arrow_rain.rs`, `Rng`, `cue.rs`, `stomp.rs`, `Kind`, `pillager/mod.rs`, `witch/mod.rs`, `BossAdvancement`, `shulker/mod.rs`, `stray/mod.rs`, `ravager/mod.rs`, `Pattern`, `moves.rs`, `zoglin/mod.rs`, `slime/mod.rs`, `Ability`, `bogged.rs`, `vex/mod.rs`, `wither_skeleton/mod.rs`, `piglin_brute/mod.rs`, `vindicator/mod.rs`, `zombie_villager/mod.rs`, `silverfish/mod.rs`, `Style`, `creaking.rs`, `endermite.rs`, `evoker.rs`, `husk.rs`, `magma_cube.rs`, `parched.rs`, `field.rs`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Should `soul_rift.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Ctx` to `soul_meteor_barrage.rs`, `sword_throw.rs`, `soul_tether.rs`, `wither/mod.rs`, `points`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `warden/mod.rs`, `soul_rend.rs`, `arrow_rain.rs`, `Rng`, `block`, `skeleton/mod.rs`, `zombie/mod.rs`, `current`, `sound`, `.tick`, `sonic_wave.rs`, `SwordThrow`, `State`, `stomp.rs`, `variant.rs`, `Kind`, `session_a/boss.rs`, `pillager/mod.rs`, `witch/mod.rs`, `shulker/mod.rs`, `stray/mod.rs`, `ravager/mod.rs`, `moves.rs`, `zoglin/mod.rs`, `slime/mod.rs`, `vex/mod.rs`, `wither_skeleton/mod.rs`, `piglin_brute/mod.rs`, `vindicator/mod.rs`, `zombie_villager/mod.rs`, `silverfish/mod.rs`, `Style`, `ArrowRain`, `field.rs`, `State`?**
  _High betweenness centrality (0.055) - this node is a cross-community bridge._
- **Should `compendium.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0750151240169389 - nodes in this community are weakly interconnected._