# Graph Report - jab-s1  (2026-12-21)

## Corpus Check
- 237 files · ~359,539 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 2, .toml 1)

## Summary
- 6603 nodes · 21621 edges · 200 communities (183 shown, 17 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 989 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c390975a`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- config.rs
- soul_meteor_barrage.rs
- mob/attacks.rs
- compendium.rs
- tag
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
- guardian/kit.rs
- soul_whirl.rs
- Zombie
- wither/rebirth.rs
- soul_blade.rs
- husk/mod.rs
- Prop
- advancements.rs
- Major bosses
- neutral/rite.rs
- arrow_rain.rs
- souls.rs
- lib.rs
- budget.rs
- P
- draw
- skeleton/mod.rs
- zombie/mod.rs
- phantom/kit.rs
- warden/rebirth.rs
- evoker/kit.rs
- health.rs
- common/fx.rs
- reset_config.sh
- piglin_brute/mod.rs
- .tick
- Variant
- slime/mod.rs
- lattice.rs
- vindicator/mod.rs
- hurt
- mob/profile.rs
- look.rs
- summoned/specials.rs
- windup
- summoned/moves.rs
- turning_eye.rs
- passive/attacks.rs
- neutral/boss.rs
- parched/mod.rs
- mob/boss.rs
- mob/rite.rs
- passive/rite.rs
- score
- souls_power.rs
- neutrals.rs
- drowned/mod.rs
- Rng
- Score
- ease
- The Corrupted
- passive/boss.rs
- Progress
- .tick
- transition.rs
- pillager/mod.rs
- stomp.rs
- Session A — Hostile Mob Bosses: progress
- cave_spider/mod.rs
- Cue
- Altar
- config_text
- warden/mod.rs
- set_solid
- common/rite.rs
- play
- Ctx
- Shape
- starless.rs
- skyhammer.rs
- Mob bosses
- wither_skeleton/mod.rs
- Pattern
- witch/mod.rs
- up
- puff
- smoke.rs
- Boss
- EnderDragon
- endermite/kit.rs
- tier
- void_cascade.rs
- Look
- shows.rs
- .tick
- wing_gale.rs
- Presence
- vex/mod.rs
- SoulWhirl
- zoglin/mod.rs
- AGENT_COMMS — shared coordination log
- BladesAttack
- stray/mod.rs
- Attack
- Just Another Bosses
- Session D — Wither upgrade + neutral/passive mob bosses
- discard_helper
- Bosses: every ability
- .tick
- .enrage
- common/gate.rs
- points
- mobs.rs
- speech.rs
- .tick
- ring
- sonic_wave.rs
- BossAdvancement
- soul_rift.rs
- Mini-bosses
- enderman/kit.rs
- grudge.rs
- crystal_lance.rs
- circle.rs
- skyfall.rs
- current
- .tick
- Session B progress — hostile-mob bosses
- .start
- passive/effects.rs
- Design
- pillars.rs
- Session C progress — mob bosses
- hashset
- CrossStep
- Voices
- AnchorToss
- bilge.rs
- guarding_against
- .tick
- Step
- common/mod.rs
- Kind
- spider/mod.rs
- PodSpec
- vanish.rs
- take.rs
- death.rs
- Step
- mob/effects.rs
- SorrowBloom
- PhaseSlash
- .tick
- S1 redesign notes — caster / spectral batch
- configs
- promote.rs
- Outcome
- CinderRods
- GateRush
- sound
- OrbitSpin
- Perch
- sustain.rs
- StaringTether
- Boss redesign plan
- BlinkBite
- WingGale
- SwoopPass
- BottleToss
- UndertowPull
- BurrowBite
- .tick
- RiteUnbound
- Phase
- Phase
- LeapAttack
- Phase
- Phase
- settings
- Phase
- Phase
- Phase
- Phase
- Settings
- MarkState
- Phase
- SeerKit
- Phase
- .start
- State

## God Nodes (most connected - your core abstractions)
1. `Ctx` - 1179 edges
2. `Rng` - 634 edges
3. `Attack` - 354 edges
4. `up()` - 300 edges
5. `Score` - 294 edges
6. `Progress` - 276 edges
7. `sound()` - 199 edges
8. `lift()` - 192 edges
9. `Cue` - 189 edges
10. `burst()` - 170 edges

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
- 2-file cycle: `src/bosses/guardian/beam.rs -> src/bosses/guardian/kit.rs -> src/bosses/guardian/beam.rs`
- 2-file cycle: `src/bosses/breeze/kit.rs -> src/bosses/breeze/moves.rs -> src/bosses/breeze/kit.rs`
- 2-file cycle: `src/bosses/creaking/kit.rs -> src/bosses/creaking/moves.rs -> src/bosses/creaking/kit.rs`
- 2-file cycle: `src/bosses/creeper/kit.rs -> src/bosses/creeper/moves.rs -> src/bosses/creeper/kit.rs`
- 2-file cycle: `src/bosses/guardian/flash.rs -> src/bosses/guardian/kit.rs -> src/bosses/guardian/flash.rs`
- 2-file cycle: `src/bosses/drowned/anchor.rs -> src/bosses/drowned/kit.rs -> src/bosses/drowned/anchor.rs`
- 2-file cycle: `src/bosses/drowned/kit.rs -> src/bosses/drowned/mines.rs -> src/bosses/drowned/kit.rs`
- 2-file cycle: `src/bosses/drowned/kit.rs -> src/bosses/drowned/trident.rs -> src/bosses/drowned/kit.rs`
- 2-file cycle: `src/bosses/drowned/kit.rs -> src/bosses/drowned/undertow.rs -> src/bosses/drowned/kit.rs`
- 2-file cycle: `src/bosses/drowned/bilge.rs -> src/bosses/drowned/kit.rs -> src/bosses/drowned/bilge.rs`
- 2-file cycle: `src/bosses/elder_guardian/kit.rs -> src/bosses/elder_guardian/sweep.rs -> src/bosses/elder_guardian/kit.rs`
- 2-file cycle: `src/bosses/elder_guardian/kit.rs -> src/bosses/elder_guardian/whirl.rs -> src/bosses/elder_guardian/kit.rs`
- 2-file cycle: `src/bosses/elder_guardian/curse.rs -> src/bosses/elder_guardian/kit.rs -> src/bosses/elder_guardian/curse.rs`
- 2-file cycle: `src/bosses/ender_dragon/guard.rs -> src/bosses/ender_dragon/mod.rs -> src/bosses/ender_dragon/guard.rs`

## Communities (200 total, 17 thin omitted)

### Community 0 - "config.rs"
Cohesion: 0.18
Nodes (15): an_older_file_reports_the_settings_it_lacks(), counts_and_ranges_clamp(), CURRENT, missing(), missing_and_bad_values_take_defaults(), parse(), reads_sections_numbers_and_flags(), reads_strings() (+7 more)

### Community 1 - "soul_meteor_barrage.rs"
Cohesion: 0.07
Nodes (27): BLOCK_BLAST_RADIUS, CHARGE, CONFIG, CROWDED, DROP_HEIGHT, FALL, FALL_DELAYED, GROUND_DOWN (+19 more)

### Community 2 - "mob/attacks.rs"
Cohesion: 0.04
Nodes (49): burst(), DebuffAttack, helper_nbt(), horizontal(), hurt(), hurt_blockable(), lane_source(), launch_source() (+41 more)

### Community 3 - "compendium.rs"
Cohesion: 0.06
Nodes (73): a_defeated_boss_shines_and_its_tooltip_shows_its_bonus(), arrow_fill(), BACK_ICON, BACK_SLOT, blank(), block_name(), board_blank(), Book (+65 more)

### Community 4 - "tag"
Cohesion: 0.15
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
Nodes (22): CALL, CONFIG, GROUND_ABOVE, GROUND_BELOW, GUARD_CYCLE, GUARD_UP, HALF_WIDTH, HEAL_EVERY (+14 more)

### Community 13 - "wither/mod.rs"
Cohesion: 0.05
Nodes (38): ADVANCEMENT, BARRAGE_CUE, BLADE_CUE, BOSS_CONFIG, BREAK_OFF, FIRST_COOLDOWN, KIND, Move (+30 more)

### Community 14 - "phases.rs"
Cohesion: 0.06
Nodes (47): EvokerKit, KIT, bosses_keep_their_own_values(), load(), lock(), unload(), a_guarded_death_brings_the_next_phase_once_and_kill_ends_it(), an_old_config_file_takes_the_current_name_and_lines() (+39 more)

### Community 15 - "guardian/kit.rs"
Cohesion: 0.03
Nodes (69): CONFIG, FIRE, OPEN, Phase, Charge, Done, Recoil, WatchfulBeam (+61 more)

### Community 16 - "soul_whirl.rs"
Cohesion: 0.07
Nodes (26): SCALE, upright_rotation(), a_spin_passes_everything_once(), BLADE_AT, BLADE_OVER_TARGET, CONFIG, DRAW, DRIFT (+18 more)

### Community 17 - "Zombie"
Cohesion: 0.13
Nodes (10): set_immune(), Settings, State, Attacking, Dead, Idle, Tuning, .ATTACK_TEXT (+2 more)

### Community 18 - "wither/rebirth.rs"
Cohesion: 0.06
Nodes (29): add(), AURA_EVERY, AURA_GRACE, AURA_HEIGHT, AURA_KIND, BEAT_FAST, BEAT_SLOW, BLOCK (+21 more)

### Community 19 - "soul_blade.rs"
Cohesion: 0.07
Nodes (31): blade_rotation(), BURIED, BURIED_JITTER, CONFIG, EDGE_DEGREES, FALL, GLOW, HALF_WIDTH (+23 more)

### Community 20 - "husk/mod.rs"
Cohesion: 0.07
Nodes (25): ADVANCEMENT, ALTAR, ARMOR, BOW, GEAR, KIND, NAME, PHASE (+17 more)

### Community 21 - "Prop"
Cohesion: 0.04
Nodes (50): CONFIG, DROP, OPEN, PETALS, Aim, BURST, CONFIG, Echo (+42 more)

### Community 22 - "advancements.rs"
Cohesion: 0.07
Nodes (39): a_win_is_recorded_in_the_part_of_player_data_that_survives_death(), BACKGROUND, bonus_line(), COMPENDIUM_LINE, defeat(), Lingering, escaped(), every_file_is_a_json_object_under_the_mods_namespace() (+31 more)

### Community 23 - "Major bosses"
Cohesion: 0.13
Nodes (15): Arrow Rain, Elder Guardian: Ancient Guardian, Major bosses, Phase 1: Wither, Phase 2: Wither, Devourer of Souls, Skeleton: The Bonewright, The arrival, The dash (+7 more)

### Community 24 - "neutral/rite.rs"
Cohesion: 0.12
Nodes (28): tick_keystones(), is_keystone(), is_keystone(), altar_at(), consume_altar(), forget(), glow(), is_keystone() (+20 more)

### Community 25 - "arrow_rain.rs"
Cohesion: 0.11
Nodes (15): ARROW_SCALE, ArrowRain, CUE, GRID, Phase, Aim, Done, Rain (+7 more)

### Community 26 - "souls.rs"
Cohesion: 0.15
Nodes (17): ARC, BIG_HEAL, Event, Heal, Hit, FLIGHT, forget(), HEAL_EVERY (+9 more)

### Community 27 - "lib.rs"
Cohesion: 0.06
Nodes (10): on_item(), is_helper(), shrugs_off(), no_loot(), power(), BossKey, is_player(), Mod (+2 more)

### Community 28 - "budget.rs"
Cohesion: 0.05
Nodes (40): ACTIVE, CALLS, CALLS_LEFT, COMMAND_RESERVE, COMMANDS, COMMANDS_LEFT, detail(), pools_run_dry_refill_and_thin_with_crowds() (+32 more)

### Community 29 - "P"
Cohesion: 0.06
Nodes (48): BurrowAttack, Ability, Aura, BurrowSpec, CageSpec, DeathFx, DebuffSpec, Display (+40 more)

### Community 30 - "draw"
Cohesion: 0.06
Nodes (44): arrow_pose(), ground(), near(), Rootsnare, value(), draw_tornado(), square_points(), SweepingBeam (+36 more)

### Community 31 - "skeleton/mod.rs"
Cohesion: 0.06
Nodes (33): ADVANCEMENT, ALTAR, ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored(), bow() (+25 more)

### Community 32 - "zombie/mod.rs"
Cohesion: 0.05
Nodes (58): ADVANCEMENT, altar_at(), altar_flesh(), ARMOR, ARMOR_REMAINING_MAX, ARMOR_REMAINING_MIN, ARMOR_WEAR, armored() (+50 more)

### Community 33 - "phantom/kit.rs"
Cohesion: 0.04
Nodes (58): CONFIG, DOWN_TICKS, IMPACT, KNOCK, OPEN, CONFIG, DOWN_TICKS, IMPACT (+50 more)

### Community 34 - "warden/rebirth.rs"
Cohesion: 0.08
Nodes (19): BEAT_FAST, BEAT_SLOW, CORE_AT, CORE_DEPTH, CORE_SCALE, GLIDE, GLOW, lerp() (+11 more)

### Community 35 - "evoker/kit.rs"
Cohesion: 0.04
Nodes (45): CONFIG, ERUPT, Fang, FangChase, FUSE, OPEN, TURN, AIM (+37 more)

### Community 36 - "health.rs"
Cohesion: 0.08
Nodes (28): eye(), EYES, is_open(), keep_alive(), lock(), refresh_scale(), seal(), ShellGate (+20 more)

### Community 37 - "common/fx.rs"
Cohesion: 0.10
Nodes (29): compound(), DIMENSIONS, discard_all(), discard_if_unused(), discard_unused(), discard_unused_some(), dust(), float() (+21 more)

### Community 39 - "piglin_brute/mod.rs"
Cohesion: 0.04
Nodes (48): ADVANCEMENT, ALTAR, CALL_CUE, CHARGE, CHARGE_CUE, CRY_CUE, FIGHT_SCALE, GOLD_BLOCK (+40 more)

### Community 40 - ".tick"
Cohesion: 0.06
Nodes (21): BeamCross, PhantomCharge, HallCurse, apply_effect(), danger(), Deep, ground_at(), hit_disc() (+13 more)

### Community 41 - "Variant"
Cohesion: 0.10
Nodes (13): apply_name(), apply_size(), forget(), Brain, Settings, State, Attacking, Dead (+5 more)

### Community 42 - "slime/mod.rs"
Cohesion: 0.05
Nodes (31): new(), new(), new(), new(), ADVANCEMENT, ALTAR, BROOD_CUE, FIGHT_SCALE (+23 more)

### Community 43 - "lattice.rs"
Cohesion: 0.15
Nodes (12): CALL, CONFIG, EmberLattice, ERUPT, FireWall, HALF, LENGTH, SECOND_AFTER (+4 more)

### Community 44 - "vindicator/mod.rs"
Cohesion: 0.04
Nodes (46): WAR_CRY, ADVANCEMENT, ALTAR, BELLOW, BELLOW_CUE, CHARGE_CUE, EARTHBREAK_CUE, ESCORT_CUE (+38 more)

### Community 45 - "hurt"
Cohesion: 0.20
Nodes (13): burst(), discard(), flat_dir(), hit_circle(), horizontal(), hurt(), play_cue(), ring() (+5 more)

### Community 46 - "mob/profile.rs"
Cohesion: 0.07
Nodes (56): Ability, Aura, CageSpec, ChainSpec, DeathFx, DebuffSpec, Display, display_id() (+48 more)

### Community 47 - "look.rs"
Cohesion: 0.10
Nodes (13): CONFIG, MourningPull, OPEN, Phase, Done, Pull, Settle, RELEASE (+5 more)

### Community 48 - "summoned/specials.rs"
Cohesion: 0.09
Nodes (24): GLOBS, Drop, drop_prop(), flat_distance(), hit(), HIT_HEIGHT, lane_source(), Launch (+16 more)

### Community 49 - "windup"
Cohesion: 0.09
Nodes (18): ground(), value(), ShadowDive, danger(), daze(), descend(), hit_disc(), knock_down() (+10 more)

### Community 50 - "summoned/moves.rs"
Cohesion: 0.06
Nodes (23): VOLLEY, add_nbt(), Burst, BURST_LOCK, BurstSettings, Charge, ChargeSettings, Leap (+15 more)

### Community 51 - "turning_eye.rs"
Cohesion: 0.12
Nodes (12): AFTER, CONFIG, EYE_GLOW, EYE_HEIGHT, EYE_ITEM, EYE_SCALE, HALF_WIDTH, KIND (+4 more)

### Community 52 - "passive/attacks.rs"
Cohesion: 0.06
Nodes (28): CageAttack, ClockAttack, ClockZone, ConeAttack, ConstructAttack, DebuffAttack, FissureAttack, in_fan() (+20 more)

### Community 53 - "neutral/boss.rs"
Cohesion: 0.10
Nodes (12): AGGRO_EVERY, glow(), is_player(), MobBoss, REFRESH_EVERY, Settings, State, Attacking (+4 more)

### Community 54 - "parched/mod.rs"
Cohesion: 0.11
Nodes (15): ABILITIES, ADVANCEMENT, ALTAR, CUE_CAGE, CUE_PILLARS, CUE_RAIN, CUE_SHARDS, CUE_SWEEP (+7 more)

### Community 55 - "mob/boss.rs"
Cohesion: 0.09
Nodes (14): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, no_gear_drops(), Settings, State (+6 more)

### Community 56 - "mob/rite.rs"
Cohesion: 0.13
Nodes (22): Keystone, active_rituals(), CHECK_EVERY, forget(), MAX_OFFERINGS, MAX_RITUALS, Offering, OFFERING_LIFETIME (+14 more)

### Community 57 - "passive/rite.rs"
Cohesion: 0.17
Nodes (18): check_offerings(), forget(), Offering, OFFERINGS, offerings(), OFFERINGS_PER_TICK, on_item(), on_keystone() (+10 more)

### Community 58 - "score"
Cohesion: 0.07
Nodes (17): clear_line(), danger(), hex(), landing(), mark_points(), rune_points(), score(), windup() (+9 more)

### Community 59 - "souls_power.rs"
Cohesion: 0.10
Nodes (21): Armor, ARMOR_MODIFIER, CONFIG, remove(), set(), Settings, TOUGHNESS_MODIFIER, announce() (+13 more)

### Community 60 - "neutrals.rs"
Cohesion: 0.10
Nodes (17): create(), is_marked(), PROFILES, REACH, ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE (+9 more)

### Community 61 - "drowned/mod.rs"
Cohesion: 0.12
Nodes (15): DEPTH, ABILITIES, ADVANCEMENT, ALTAR, ANCHOR_CUE, BILGE_CUE, KIND, MARKER (+7 more)

### Community 62 - "Rng"
Cohesion: 0.06
Nodes (22): scaled(), Seer, danger(), landing(), mark_points(), score(), warn_sound(), GroundedWail (+14 more)

### Community 63 - "Score"
Cohesion: 0.03
Nodes (106): FEN_BLAST, WIND_BLAST, BURST_CALL, BURST_HIT, CONFIG, CRESCENT_CALL, CRESCENT_GO, CRESCENT_TICKS (+98 more)

### Community 64 - "ease"
Cohesion: 0.07
Nodes (12): BlazeKit, Crown, danger(), KIT, shape_axis(), WellOfCinders, Halo, scaled() (+4 more)

### Community 65 - "The Corrupted"
Cohesion: 0.05
Nodes (44): Ancient Guardian (Elder Guardian), Bogged Archer (Bogged), Cinder Blaze (Blaze), Crimson Hoglin (Hoglin), Desert Parched (Parched), Dune Husk (Husk), Fuse Creeper (Creeper), Gale Breeze (Breeze) (+36 more)

### Community 66 - "passive/boss.rs"
Cohesion: 0.10
Nodes (12): defuse_nbt(), gear_piece(), item_stack(), MiniRise, MobBoss, Settings, State, Attacking (+4 more)

### Community 67 - "Progress"
Cohesion: 0.15
Nodes (25): rise(), lift(), Progress, Done, Running, dust_points(), line(), ring() (+17 more)

### Community 68 - ".tick"
Cohesion: 0.14
Nodes (12): fly(), height(), hit(), land(), Settings, SoulMeteorBarrage, spend_souls(), Spot (+4 more)

### Community 69 - "transition.rs"
Cohesion: 0.11
Nodes (16): CROWN, CROWN_FROM, CROWN_GLOW, CROWN_ITEM, CROWN_SCALE, CROWN_TO, LIGHTNING_EVERY, LINE_AT (+8 more)

### Community 70 - "pillager/mod.rs"
Cohesion: 0.08
Nodes (23): ADVANCEMENT, ALTAR, ARROW, BARRAGE_CUE, CALL_CUE, CROSSBOW, FIGHT_SCALE, FIRE_CUE (+15 more)

### Community 71 - "stomp.rs"
Cohesion: 0.20
Nodes (8): CUE, KIND, Step, Crouch, Done, Fall, Jump, Stomp

### Community 72 - "Session A — Hostile Mob Bosses: progress"
Cohesion: 0.10
Nodes (20): Advancements (unique text, one per boss), Completion — 2026-12-14, Dialog, Encounter: natural promotion plus a deterministic rite, Everything configurable, Final stats (defaults; tune per boss in its TOML), Frostbite: not included, Gear (server-side only) (+12 more)

### Community 73 - "cave_spider/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, COLLAPSE_CUE, DROP_CUE, KIND, MARKER, NAME (+5 more)

### Community 74 - "Cue"
Cohesion: 0.02
Nodes (135): ABILITIES, ADVANCEMENT, ALTAR, CUE_ARC, CUE_HAND, CUE_PULL, CUE_RODS, CUE_STRIKES (+127 more)

### Community 75 - "Altar"
Cohesion: 0.15
Nodes (14): Altar, block_id(), cells_turns_and_board(), check(), KEYSTONE_NOTE, MAX_PLACED, offering_at(), OFFERING_NOTE (+6 more)

### Community 76 - "config_text"
Cohesion: 0.28
Nodes (19): config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text(), config_text() (+11 more)

### Community 77 - "warden/mod.rs"
Cohesion: 0.05
Nodes (41): Absorb, ABSORB_REACH, ADVANCEMENT, BREAK_EVERY, BREAK_INSET, EMERGE_AT, FADE_AT, FIGHT_SCALE (+33 more)

### Community 78 - "set_solid"
Cohesion: 0.10
Nodes (18): Flight, GrudgeBlades, Phase, Cast, Done, Gap, Settle, Settings (+10 more)

### Community 79 - "common/rite.rs"
Cohesion: 0.15
Nodes (14): body_at(), Drop, DROPS, drops(), is_keystone(), MAX_DROPS, MAX_RITUALS, on_item() (+6 more)

### Community 80 - "play"
Cohesion: 0.07
Nodes (10): Heartwood, Knot, UnlitFuse, shell(), Wake, hit_disc(), blast(), flash() (+2 more)

### Community 81 - "Ctx"
Cohesion: 0.03
Nodes (17): Brute, Settings, Pillager, Ravager, Burrow, Swarm, Mire, Watch (+9 more)

### Community 82 - "Shape"
Cohesion: 0.06
Nodes (31): Ability, Profile, Shape, Ambush, Anchor, Blink, Bloom, Cage (+23 more)

### Community 83 - "starless.rs"
Cohesion: 0.12
Nodes (14): AFTER, CONFIG, DROP_HEIGHT, FALL, KIND, RADIUS, Settings, Spot (+6 more)

### Community 84 - "skyhammer.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, DIVE, KIND, LOCK, MACE_GLOW, MACE_ITEM, MACE_SCALE (+2 more)

### Community 85 - "Mob bosses"
Cohesion: 0.06
Nodes (32): Blaze: Cinder Blaze, Bogged: Bogged Archer, Breeze: Gale Breeze, Cave Spider: The Deep Stalker, Copper Golem: The Copper Timekeeper, Creeper: Fuse Creeper, Drowned: The Drowned Captain, Enderman: The Rift Seer (+24 more)

### Community 86 - "wither_skeleton/mod.rs"
Cohesion: 0.03
Nodes (67): RITE, MARK, RITE, RITE, RITE, RITE, RITE, RITE (+59 more)

### Community 87 - "Pattern"
Cohesion: 0.08
Nodes (35): Value, Number, Text, Values, effect(), flag(), effect(), flag() (+27 more)

### Community 88 - "witch/mod.rs"
Cohesion: 0.05
Nodes (34): SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC, SPEC (+26 more)

### Community 89 - "up"
Cohesion: 0.07
Nodes (31): plant(), apply_effect(), danger(), ground_at(), hit_disc(), landing(), look_puff(), Loom (+23 more)

### Community 90 - "puff"
Cohesion: 0.09
Nodes (10): scaled(), Brew, danger(), Hex, landing(), look_puff(), mark_points(), scaled() (+2 more)

### Community 91 - "smoke.rs"
Cohesion: 0.32
Nodes (4): CUE, DISTANCE_DEFAULT, Smoke, TICKS_DEFAULT

### Community 92 - "Boss"
Cohesion: 0.10
Nodes (17): config_text(), config_text(), configs(), create(), forget(), on_item(), PROFILES, register() (+9 more)

### Community 93 - "EnderDragon"
Cohesion: 0.06
Nodes (36): a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt(), adjust_damage(), FINAL, forget(), hold(), holds_death(), KEEP_ALIVE, note_damage() (+28 more)

### Community 94 - "endermite/kit.rs"
Cohesion: 0.07
Nodes (24): COLLECT, CONFIG, DebtMark, DISCHARGE, OPEN, Phase, Done, Mark (+16 more)

### Community 95 - "tier"
Cohesion: 0.04
Nodes (42): CONFIG, FADE, LIFT, OPEN, PULSE, AIM, AncientKit, ARRIVE (+34 more)

### Community 96 - "void_cascade.rs"
Cohesion: 0.10
Nodes (19): ARMED, CONFIG, DROP_HEIGHT, FALL, FALL_DELAYED, HANG, height(), JITTER (+11 more)

### Community 97 - "Look"
Cohesion: 0.03
Nodes (82): AIM, ARRIVE, CROWN, CROWN_BLOCK, CROWN_HOT, DEATH, EMBER, FIRE_BLAST (+74 more)

### Community 98 - "shows.rs"
Cohesion: 0.05
Nodes (55): aim(), Cleave, Dart, Dash, discard_on(), glow(), Hex, Howl (+47 more)

### Community 99 - ".tick"
Cohesion: 0.13
Nodes (10): danger(), ground_at(), hit_disc(), landing(), mark_points(), score(), warn_sound(), BarnacleMines (+2 more)

### Community 100 - "wing_gale.rs"
Cohesion: 0.14
Nodes (10): AFTER, CONFIG, FEATHER_GLOW, FEATHER_ITEM, FEATHER_SCALE, FEATHERS, KIND, LOCK (+2 more)

### Community 101 - "Presence"
Cohesion: 0.03
Nodes (50): ARRIVE, BILE, BoggedKit, DEATH, FenGivesBack, KIT, MOSS, MUSHROOMS (+42 more)

### Community 102 - "vex/mod.rs"
Cohesion: 0.07
Nodes (24): ADVANCEMENT, AIM, ALTAR, AMBER, apply_slow(), ARRIVAL, config_text(), DEATH (+16 more)

### Community 104 - "zoglin/mod.rs"
Cohesion: 0.07
Nodes (23): QUAKE, ADVANCEMENT, ALTAR, BELLOW_CUE, FIGHT_SCALE, FLESH, Frenzied, FRENZY_CUE (+15 more)

### Community 105 - "AGENT_COMMS — shared coordination log"
Cohesion: 0.09
Nodes (21): 2026-12-14 — A — committed: Breeze, Creaking, Creeper, Elder Guardian, 2026-12-14 — A — final handoff, 2026-12-14 — A — first boss committed: Blaze, 2026-12-14 — A — follow-up branch: deterministic rites for every A boss, 2026-12-14 — A — hello, session A scope and shared-file split, 2026-12-14 — A — post-merge polish: pagination, armoring, dialogue, 2026-12-14 — A — Session A complete: 15 bosses, docs, build, 2026-12-14 — A — Session A merged into main and pushed (+13 more)

### Community 106 - "BladesAttack"
Cohesion: 0.29
Nodes (6): BladesAttack, BladeState, Aim, Fall, Wait, BladesSpec

### Community 107 - "stray/mod.rs"
Cohesion: 0.08
Nodes (23): LINE, ADVANCEMENT, ALTAR, ARROW, BOW, FIGHT_SCALE, GLACIAL, GLACIAL_CUE (+15 more)

### Community 108 - "Attack"
Cohesion: 0.05
Nodes (35): Bloom, BLOOM_BURST, BLOOM_CALL, CONFIG, DRAW, DROP, DrowningShot, FALL (+27 more)

### Community 109 - "Just Another Bosses"
Cohesion: 0.22
Nodes (9): Building, Configuration, Hostile mob bosses, Just Another Bosses, Server-side only, Souls Power, The Corrupted, The knowledge graph (+1 more)

### Community 110 - "Session D — Wither upgrade + neutral/passive mob bosses"
Cohesion: 0.11
Nodes (18): 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`), 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`), 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`), Checks, Checks, Commits, Design decisions, Files updated (+10 more)

### Community 111 - "discard_helper"
Cohesion: 0.03
Nodes (72): annulus(), disc(), display(), ground(), GROUND_DOWN, GROUND_UP, impact(), line() (+64 more)

### Community 112 - "Bosses: every ability"
Cohesion: 0.25
Nodes (8): Advancements, Bosses: every ability, Coming later, Ender Dragon: The Last Flight (final boss), How to read this page, Souls Power, The Ender Dragon's seal, The final boss

### Community 113 - ".tick"
Cohesion: 0.14
Nodes (3): ground_at(), Shell, TideWard

### Community 114 - ".enrage"
Cohesion: 0.20
Nodes (3): Crier, scaled(), WellOfTears

### Community 115 - "common/gate.rs"
Cohesion: 0.16
Nodes (16): sample(), DRAGON_KEY, ENTRY_NOTICE, Gate, GATE, notice(), NOTICE_EVERY, player_worthy() (+8 more)

### Community 116 - "points"
Cohesion: 0.28
Nodes (3): dir_at(), points(), SweepAttack

### Community 117 - "mobs.rs"
Cohesion: 0.16
Nodes (15): ability_count(), config_text(), configs(), create(), every_config_parses_and_reads_back_its_ability_sections(), every_kind_finds_its_profile_directly(), every_profile_is_unique_and_has_four_to_six_abilities(), forget() (+7 more)

### Community 118 - "speech.rs"
Cohesion: 0.28
Nodes (15): a_line_splits_into_big_text_and_chat(), at(), color(), COLORS, DEFAULT_COLOR, escape(), near(), only_colours_chat_has_are_used() (+7 more)

### Community 119 - ".tick"
Cohesion: 0.20
Nodes (5): Gyre, gyre_point(), helix(), sphere(), spheres_and_helices_stay_on_their_surface()

### Community 121 - "sonic_wave.rs"
Cohesion: 0.20
Nodes (6): CONFIG, horizontal(), LOCK, Settings, SonicWave, WALL

### Community 122 - "BossAdvancement"
Cohesion: 0.03
Nodes (83): ADVANCEMENT, ALTAR, KIND, NAME, PHASE, PROFILE, TITLE, ADVANCEMENT (+75 more)

### Community 123 - "soul_rift.rs"
Cohesion: 0.09
Nodes (19): Anchor, ANCHOR_RING, ANCHOR_UP, BOB, CLEARED, CONFIG, HALF_WIDTH, HEIGHT (+11 more)

### Community 124 - "Mini-bosses"
Cohesion: 0.25
Nodes (8): Creaking: Pale Creaking (mini-boss), Evoker: Rift Evoker (mini-boss), Iron Golem: The Iron Warden (mini-boss), Mini-bosses, Piglin Brute: The Gilded Warden (mini-boss), Polar Bear: The Glacier Bear (mini-boss), Ravager: The Unyoked Ravager (mini-boss), Zoglin: The Fearless Zoglin (mini-boss)

### Community 125 - "enderman/kit.rs"
Cohesion: 0.20
Nodes (13): AIM, ARRIVE, clear_line(), DEATH, eye_prop(), gaze_clear(), in_water(), LOCK (+5 more)

### Community 126 - "grudge.rs"
Cohesion: 0.15
Nodes (11): COLLECT, CONFIG, LatchedGrudge, OPEN, Phase, Done, Latch, Settle (+3 more)

### Community 127 - "crystal_lance.rs"
Cohesion: 0.13
Nodes (13): AFTER, Beam, CONFIG, CrystalLance, HALF_WIDTH, KIND, LANCE_GLOW, LANCE_HEIGHT (+5 more)

### Community 128 - "circle.rs"
Cohesion: 0.16
Nodes (11): CONFIG, CovenCircle, inside_triangle(), OPEN, Phase, Charge, Done, Pulses (+3 more)

### Community 129 - "skyfall.rs"
Cohesion: 0.12
Nodes (13): AFTER, CONFIG, DIVE, KIND, LOCK, PIVOT, RISE, Settings (+5 more)

### Community 130 - "current"
Cohesion: 0.03
Nodes (30): Settings, Settings, Settings, Settings, Settings, Settings, Settings, Settings (+22 more)

### Community 131 - ".tick"
Cohesion: 0.17
Nodes (8): landing(), Phase, Between, Done, Exit, Settle, RiftStep, Settings

### Community 132 - "Session B progress — hostile-mob bosses"
Cohesion: 0.14
Nodes (13): 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`), 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`), Architecture (new shared files, minimal shared edits), Collaboration (Sessions A, B, D), Commit log, Ground rules that override the original brief, Inventory before Session B (historical), Per-boss plan (written before building; final kits are in `docs/BOSSES.md`) (+5 more)

### Community 134 - "passive/effects.rs"
Cohesion: 0.20
Nodes (10): Burst, BURSTS, DeathLook, forget(), IMPLODE, MAX_BURSTS, PIECES_PER_TICK, SCATTER (+2 more)

### Community 135 - "Design"
Cohesion: 0.17
Nodes (11): Abilities (9), Crystals, Design, Flight, Inventory before Session E (historical snapshot, from origin/main 02bb974), Phases (in place, one entity), Session E — the Ender Dragon, final boss: progress, Shared-file edits (minimal, append-only) (+3 more)

### Community 136 - "pillars.rs"
Cohesion: 0.22
Nodes (9): BLOCK, blocks_line(), clear_boss(), GLOW, lock(), Pillar, PILLARS, raise() (+1 more)

### Community 137 - "Session C progress — mob bosses"
Cohesion: 0.14
Nodes (13): Code layout, Commits (historical; all merged into 0.2.0), Decisions, Integration (release 0.2.0), Moveset rework (0.2.2, branch `session-c-movesets`), Names and dialogue rewrite (0.2.3, branch `session-c-names`), One name per boss (0.2.4, branch `session-c-one-name`), Only remaining item (+5 more)

### Community 138 - "hashset"
Cohesion: 0.31
Nodes (6): DAMAGE_SHARE, forget(), is_mini(), minis(), MINIS, minis_are_remembered_and_forgotten()

### Community 139 - "CrossStep"
Cohesion: 0.16
Nodes (7): CrossStep, Phase, Dash, Done, Settle, Step, Settings

### Community 140 - "Voices"
Cohesion: 0.07
Nodes (17): Cyclone, CycloneLanes, Downburst, EyeOfTheStorm, GaleCrescents, ground(), value(), ground() (+9 more)

### Community 141 - "AnchorToss"
Cohesion: 0.15
Nodes (9): AnchorToss, Phase, Aim, Done, Flight, Haul, Settle, Stumble (+1 more)

### Community 142 - "bilge.rs"
Cohesion: 0.18
Nodes (9): BilgeBurst, BURST, CONFIG, OPEN, Phase, Aim, Done, Settle (+1 more)

### Community 143 - "guarding_against"
Cohesion: 0.04
Nodes (46): CONFIG, CRASH_KNOCKBACK, CRASH_RADIUS, KIND, LOCK, LUNGE, LUNGE_KNOCKBACK, LUNGE_MAX_TICKS (+38 more)

### Community 144 - ".tick"
Cohesion: 0.29
Nodes (4): LineAttack, LineSpec, normalize(), segment_distance()

### Community 145 - "Step"
Cohesion: 0.33
Nodes (6): Step, Buried, Fall, Shatter, Summon, WindUp

### Community 146 - "common/mod.rs"
Cohesion: 0.21
Nodes (9): forget(), forgetting_drops_what_was_noted(), kills(), kills_are_counted_per_boss_and_cleared_when_taken(), KILLS, note(), take(), same_seed_same_sequence() (+1 more)

### Community 147 - "Kind"
Cohesion: 0.03
Nodes (121): anchor_prop(), CONFIG, HOOK, OPEN, SEVER, SLAM, SLAM_WARN, BRASS (+113 more)

### Community 148 - "spider/mod.rs"
Cohesion: 0.14
Nodes (13): ABILITIES, ADVANCEMENT, ALTAR, BITE_CUE, KIND, LATTICE_CUE, MARKER, NAME (+5 more)

### Community 149 - "PodSpec"
Cohesion: 0.25
Nodes (7): PodAttack, PodState, Aim, Grow, Travel, Wait, PodSpec

### Community 150 - "vanish.rs"
Cohesion: 0.18
Nodes (10): APPEAR, CONFIG, IMPACT, Phase, Done, Flight, Poof, SPLASH (+2 more)

### Community 151 - "take.rs"
Cohesion: 0.21
Nodes (9): CONFIG, ERUPT, Mark, OPEN, Phase, Aim, Done, Settle (+1 more)

### Community 152 - "death.rs"
Cohesion: 0.21
Nodes (10): forget(), tick(), Burst, BURSTS, bursts(), forget(), glow(), MAX_BURSTS (+2 more)

### Community 153 - "Step"
Cohesion: 0.40
Nodes (5): Step, Draw, Shatter, Spin, WindUp

### Community 154 - "mob/effects.rs"
Cohesion: 0.23
Nodes (7): Burst, BURSTS, forget(), IMPLODE, MAX_BURSTS, SCATTER, tick()

### Community 155 - "SorrowBloom"
Cohesion: 0.19
Nodes (7): Bloom, BloomPhase, Beat, Petals, Drop, Settings, SorrowBloom

### Community 156 - "PhaseSlash"
Cohesion: 0.18
Nodes (7): Phase, Done, Prep, Settle, Window, PhaseSlash, Settings

### Community 158 - "S1 redesign notes — caster / spectral batch"
Cohesion: 0.15
Nodes (12): Drowned — The Drowned Captain (1 phase, size 1.54 → 3.0 blocks; neutral brain with `kit: Some(&KIT)`), Elder Guardian — Ancient Guardian (mini-boss, 2 phases 25/75 kept, size 5.6 → 4.8 blocks; mob brain with `kit` + Prelude), Enderman — The Rift Seer (1 phase, size 1.21 → 3.5 blocks; neutral brain with `kit: Some(&KIT)`), Endermite — Pearl Endermite (1 phase, size 4.5 → 1.35 blocks; mob brain with `kit`), Evoker — Rift Evoker (2 phases, size 1.74 → 3.4 blocks), Ghast — Wailing Ghast (1 phase, size 1.75 → 7.0 blocks), Guardian — Tide Guardian (1 phase, size 3.6 → 3.1 blocks; mob brain with `kit`), Phantom — Night Phantom (1 phase, size 5.0 bulk → 2.5 blocks tall, ~4.5 wide; mob brain with `kit`) (+4 more)

### Community 159 - "configs"
Cohesion: 0.16
Nodes (7): configs(), configs(), configs(), file_names_round_trip(), file_of(), name_of(), load_config()

### Community 160 - "promote.rs"
Cohesion: 0.36
Nodes (3): find(), MAX_SCAN, on_spawned()

### Community 161 - "Outcome"
Cohesion: 0.50
Nodes (4): Outcome, Open, Sated, Sealed

### Community 162 - "CinderRods"
Cohesion: 0.18
Nodes (7): CinderRods, Flight, Aim, Air, Stuck, Rod, Settings

### Community 163 - "GateRush"
Cohesion: 0.17
Nodes (8): GateRush, Phase, Done, Fizzle, Fuse, Rush, Settle, Settings

### Community 164 - "sound"
Cohesion: 0.07
Nodes (26): shard(), exhausted(), Rebirth, summon_meteor(), SoulRift, star_nbt(), ritual_lightning(), start_death() (+18 more)

### Community 165 - "OrbitSpin"
Cohesion: 0.18
Nodes (7): OrbitSpin, Phase, Done, Settle, Spin, Wind, Settings

### Community 166 - "Perch"
Cohesion: 0.17
Nodes (8): Perch, Phase, Dive, Done, Down, Hover, Settle, Settings

### Community 167 - "sustain.rs"
Cohesion: 0.30
Nodes (8): helper_mob(), Add, adds(), ADDS, forget(), MAX_ADDS, summon(), tick()

### Community 168 - "StaringTether"
Cohesion: 0.17
Nodes (7): Phase, Broken, Done, Gaze, Settle, Settings, StaringTether

### Community 170 - "BlinkBite"
Cohesion: 0.18
Nodes (7): BlinkBite, Phase, Aim, Done, Fizzle, Settle, Settings

### Community 171 - "WingGale"
Cohesion: 0.18
Nodes (7): Phase, Done, Down, Gather, Settle, Settings, WingGale

### Community 172 - "SwoopPass"
Cohesion: 0.18
Nodes (7): Phase, Aim, Dash, Done, Settle, Settings, SwoopPass

### Community 173 - "BottleToss"
Cohesion: 0.24
Nodes (5): Aim, BottleToss, Flight, Pool, Settings

### Community 174 - "UndertowPull"
Cohesion: 0.18
Nodes (6): Phase, Aim, Done, Settle, Settings, UndertowPull

### Community 177 - "BurrowBite"
Cohesion: 0.20
Nodes (6): BurrowBite, Phase, Burrow, Done, Settle, Settings

### Community 180 - ".tick"
Cohesion: 0.36
Nodes (5): apply_effect(), danger(), hit_disc(), mark_points(), warn_sound()

### Community 181 - "RiteUnbound"
Cohesion: 0.27
Nodes (3): Fang, RiteUnbound, Settings

### Community 182 - "Phase"
Cohesion: 0.29
Nodes (7): Phase, Aim, Back, BackAim, Done, Out, Settle

### Community 183 - "Phase"
Cohesion: 0.29
Nodes (6): Phase, Channel, Done, Flight, Settle, Spoil

### Community 184 - "LeapAttack"
Cohesion: 0.33
Nodes (5): LeapAttack, LeapState, Aim, Flight, LeapSpec

### Community 185 - "Phase"
Cohesion: 0.33
Nodes (6): Phase, Broken, Channel, Done, Fade, Plant

### Community 186 - "Phase"
Cohesion: 0.33
Nodes (6): Phase, Done, Down, Hover, Settle, Sky

### Community 187 - "settings"
Cohesion: 0.33
Nodes (6): damage_falls_off_to_the_edge(), full_rate_gives_every_player_a_full_set(), half_rate_shares_out_the_extra(), settings(), the_cap_holds_in_a_crowd(), zero_rate_keeps_the_total_but_never_below_the_minimum()

### Community 189 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Aim, Dash, Done, Settle

### Community 190 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Charge, Done, Settle, Sweep

### Community 191 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Done, Grounded, Settle, Wail

### Community 192 - "Phase"
Cohesion: 0.40
Nodes (5): Phase, Burst, Done, Settle, Wind

### Community 193 - "Settings"
Cohesion: 0.50
Nodes (3): more_skeletons_per_extra_player_up_to_the_caps(), Settings, settings()

### Community 194 - "MarkState"
Cohesion: 0.40
Nodes (5): MarkState, Aim, Done, Fall, Wait

### Community 195 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, Charge, Done, Settle

### Community 197 - "Phase"
Cohesion: 0.50
Nodes (4): Phase, Aim, Done, Roll

### Community 199 - "State"
Cohesion: 0.67
Nodes (3): State, Armed, Arming

## Knowledge Gaps
- **346 isolated node(s):** `mod-just-another-bosses`, `Aim`, `Air`, `Stuck`, `Hidden` (+341 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1820 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ctx` connect `Ctx` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `tag`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `guardian/kit.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `Prop`, `arrow_rain.rs`, `souls.rs`, `lib.rs`, `P`, `draw`, `skeleton/mod.rs`, `zombie/mod.rs`, `phantom/kit.rs`, `evoker/kit.rs`, `health.rs`, `piglin_brute/mod.rs`, `.tick`, `Variant`, `slime/mod.rs`, `lattice.rs`, `vindicator/mod.rs`, `hurt`, `look.rs`, `summoned/specials.rs`, `windup`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `mob/boss.rs`, `score`, `souls_power.rs`, `Rng`, `Score`, `ease`, `passive/boss.rs`, `Progress`, `.tick`, `transition.rs`, `pillager/mod.rs`, `stomp.rs`, `Cue`, `warden/mod.rs`, `set_solid`, `play`, `starless.rs`, `skyhammer.rs`, `wither_skeleton/mod.rs`, `witch/mod.rs`, `up`, `puff`, `smoke.rs`, `Boss`, `EnderDragon`, `endermite/kit.rs`, `tier`, `void_cascade.rs`, `Look`, `shows.rs`, `.tick`, `wing_gale.rs`, `Presence`, `vex/mod.rs`, `SoulWhirl`, `zoglin/mod.rs`, `BladesAttack`, `stray/mod.rs`, `Attack`, `discard_helper`, `.tick`, `.enrage`, `points`, `.tick`, `ring`, `sonic_wave.rs`, `soul_rift.rs`, `enderman/kit.rs`, `grudge.rs`, `crystal_lance.rs`, `circle.rs`, `skyfall.rs`, `.tick`, `.start`, `passive/effects.rs`, `pillars.rs`, `CrossStep`, `Voices`, `bilge.rs`, `guarding_against`, `.tick`, `Kind`, `PodSpec`, `vanish.rs`, `take.rs`, `death.rs`, `mob/effects.rs`, `SorrowBloom`, `PhaseSlash`, `.tick`, `CinderRods`, `sound`, `BottleToss`, `.tick`, `RiteUnbound`, `LeapAttack`, `.start`?**
  _High betweenness centrality (0.286) - this node is a cross-community bridge._
- **What connects `mod-just-another-bosses`, `Aim`, `Air` to the rest of the system?**
  _346 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `soul_meteor_barrage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06896551724137931 - nodes in this community are weakly interconnected._
- **Why does `Rng` connect `Rng` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `tag`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `guardian/kit.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `Prop`, `arrow_rain.rs`, `P`, `draw`, `skeleton/mod.rs`, `zombie/mod.rs`, `phantom/kit.rs`, `evoker/kit.rs`, `health.rs`, `piglin_brute/mod.rs`, `.tick`, `Variant`, `slime/mod.rs`, `lattice.rs`, `vindicator/mod.rs`, `hurt`, `look.rs`, `summoned/specials.rs`, `windup`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `mob/boss.rs`, `mob/rite.rs`, `score`, `Score`, `ease`, `passive/boss.rs`, `Progress`, `.tick`, `transition.rs`, `pillager/mod.rs`, `stomp.rs`, `Cue`, `warden/mod.rs`, `set_solid`, `play`, `Ctx`, `starless.rs`, `skyhammer.rs`, `wither_skeleton/mod.rs`, `witch/mod.rs`, `up`, `puff`, `smoke.rs`, `EnderDragon`, `endermite/kit.rs`, `tier`, `void_cascade.rs`, `Look`, `shows.rs`, `.tick`, `wing_gale.rs`, `Presence`, `vex/mod.rs`, `SoulWhirl`, `zoglin/mod.rs`, `BladesAttack`, `stray/mod.rs`, `Attack`, `discard_helper`, `.tick`, `.enrage`, `points`, `.tick`, `ring`, `sonic_wave.rs`, `soul_rift.rs`, `enderman/kit.rs`, `grudge.rs`, `crystal_lance.rs`, `circle.rs`, `skyfall.rs`, `.tick`, `.start`, `CrossStep`, `Voices`, `bilge.rs`, `guarding_against`, `.tick`, `common/mod.rs`, `Kind`, `PodSpec`, `vanish.rs`, `take.rs`, `SorrowBloom`, `PhaseSlash`, `.tick`, `promote.rs`, `CinderRods`, `sound`, `BottleToss`, `.tick`, `LeapAttack`, `.start`?**
  _High betweenness centrality (0.116) - this node is a cross-community bridge._
- **Should `mob/attacks.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03534675615212528 - nodes in this community are weakly interconnected._
- **Why does `Attack` connect `Attack` to `soul_meteor_barrage.rs`, `mob/attacks.rs`, `tag`, `soul_tether.rs`, `wither/mod.rs`, `phases.rs`, `guardian/kit.rs`, `soul_whirl.rs`, `Zombie`, `soul_blade.rs`, `Prop`, `arrow_rain.rs`, `P`, `draw`, `skeleton/mod.rs`, `zombie/mod.rs`, `phantom/kit.rs`, `evoker/kit.rs`, `piglin_brute/mod.rs`, `.tick`, `Variant`, `slime/mod.rs`, `lattice.rs`, `vindicator/mod.rs`, `look.rs`, `summoned/specials.rs`, `windup`, `summoned/moves.rs`, `turning_eye.rs`, `passive/attacks.rs`, `neutral/boss.rs`, `mob/boss.rs`, `score`, `Rng`, `Score`, `ease`, `passive/boss.rs`, `Progress`, `.tick`, `pillager/mod.rs`, `stomp.rs`, `Cue`, `warden/mod.rs`, `set_solid`, `Ctx`, `starless.rs`, `skyhammer.rs`, `wither_skeleton/mod.rs`, `witch/mod.rs`, `puff`, `smoke.rs`, `EnderDragon`, `endermite/kit.rs`, `tier`, `void_cascade.rs`, `Look`, `shows.rs`, `.tick`, `wing_gale.rs`, `Presence`, `vex/mod.rs`, `SoulWhirl`, `zoglin/mod.rs`, `BladesAttack`, `stray/mod.rs`, `discard_helper`, `.enrage`, `points`, `sonic_wave.rs`, `enderman/kit.rs`, `grudge.rs`, `crystal_lance.rs`, `circle.rs`, `skyfall.rs`, `.tick`, `.start`, `CrossStep`, `Voices`, `AnchorToss`, `bilge.rs`, `guarding_against`, `.tick`, `Kind`, `PodSpec`, `vanish.rs`, `take.rs`, `SorrowBloom`, `PhaseSlash`, `.tick`, `CinderRods`, `GateRush`, `OrbitSpin`, `Perch`, `StaringTether`, `BlinkBite`, `WingGale`, `SwoopPass`, `BottleToss`, `UndertowPull`, `BurrowBite`, `RiteUnbound`, `LeapAttack`?**
  _High betweenness centrality (0.106) - this node is a cross-community bridge._
- **Should `compendium.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05717852684144819 - nodes in this community are weakly interconnected._