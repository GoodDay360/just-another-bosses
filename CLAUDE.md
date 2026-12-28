# Just Another Bosses

A Horizon **WASM** mod that overhauls vanilla bosses/mini-bosses and (later) gives hostile mobs boss variants.

## Design direction: Elden Ring-style bosses, a notch easier
**EPIC, cinematic.** That's the bar for everything a player sees and hears: wind-ups, sounds,
transitions, speech. Big, heavy and dramatic, never cute (no jingles, no ring-tone sounds).
Every boss should feel like an Elden Ring boss fight, tuned for skilled players but not
Elden Ring-punishing:
- **Readable telegraphs.** Every hit has a visible and audible wind-up. The danger zone shown is
  exactly the zone that hurts: getting hit outside the marker must never happen.
- **Every ability has its own sound.** As it starts, the boss plays the ability's signature:
  a short, cinematic layering of vanilla sounds (horns, roars, thunder, steel, low pitches;
  `common::cue`: a `Cue` of `layer`s per ability, a `Playing` the boss ticks), so players
  know what's coming by ear. No two abilities share one; never note-block tunes.
- **Every attack declares its damage kind** (`common::damage::Kind`): `Physical` (armor
  reduces it, a shield facing it blocks it) or `Soul` (ignores armor, Protection still helps,
  unblockable: dodge it; the Warden's Resonant Wave is the exception — a raised shield blocks
  it). Keep soul numbers lower than physical ones. New kinds go there (one variant: its vanilla
  damage type and rules); only vanilla damage types.
- **Punishing but fair.** Big hits hurt (armor and difficulty still apply), but each one can be
  dodged by moving or reading the tell. No unavoidable chip damage and no stacking effects.
- **Targets.** An ability's damage falls on the players and the mob the boss is currently after
  (`Ctx::hits`/`victims`); its own kind and helpers are allies and are never hit, and unrelated
  nearby mobs are spared. A new ability's damage loops use `cx.hits(entity)`, not every living.
- **Break the rhythm.** Never a fixed gap between attacks: every boss times them with
  `common::cadence` (its `CONFIG` in `[boss]`, a `Cadence` it calls when its recovery ends).
  Mostly a random wait between `min_cooldown_seconds` and `max_cooldown_seconds` (the middle
  likelier), sometimes (`chain_chance`) a follow-up almost at once, at most `max_chain` in a
  row: it can press like a boss stringing moves together, never spam. Delayed attacks with
  their own tell vary it further. Players react instead of memorising a beat.
- **Openings.** After a big attack the boss recovers for a moment: a window to punish it.
- **Phase 2.** At a health threshold: a dramatic transition (roar, shockwave, short pause), then
  a faster, meaner moveset.
- **The lore** lives in `LORE.md` (the README keeps a short summary): the Rift, the Ender
  Dragon holding it shut (why the undead never die), the Corrupted (the bosses) feeding on what
  leaks through. Every boss's speech, advancement and flavour text follows it; add a boss's
  entry there when it's built (story only, never its moveset).
- **Keep it a mystery.** Player-facing text (README, release notes, in-game messages) never
  explains movesets, tells or Elden Ring inspiration: a line of flavour per boss at most.
  Mechanics live only in code, code docs and this file, for those who dig. The one exception
  is `docs/BOSSES.md`: every ability of every boss, behind a spoiler warning, in short bullets
  (it's read, not studied). Keep it in step whenever an ability, a default number or a boss is
  added or changed.
- **Never spam.** Cooldowns between signature attacks. Several players means more pressure,
  scaled by config, never a wall of damage.

## Tuned baseline: the Wither's numbers (play-tested, they feel right)
Confirmed good in play (Dec 2026). Start every new boss from these and keep them unless
play-testing says otherwise; don't "rebalance" them on a hunch.
- **Rhythm** (`[boss]`, `common::cadence`): gaps 1.5–6 s (the middle likelier); a quick
  follow-up 35% of the time (within 1 s), at most 2 in a row.
- **Openings:** after an attack at most 3 s (`recovery_seconds = 3`, down to 40% shorter);
  the big area attack (barrage) only ~1 s (1.2 s ± 40%) and rests 14 s ± 25% before it comes
  again; the pressure move (Soul Rend) none; a shield phase breaking: 3 s.
- **Telegraphs:** aim follows until locked, 8 to 10 ticks before the hit (blue turns orange);
  wind-ups jittered; later hits of a combo quicker, 30% of them held to catch early dodges.
- **Health:** `health_scale` 3.0 for the whole fight, +0.125 per extra player (up to 6);
  phases 25% / 75%.
- **Armor below 50% health** (both phases, `common::armor`): +12 armor, +6 toughness (about
  55% off an ~8-damage hit); shed if healed above.
- **Close-range moves only below 50%** (and dropped at once if healed above). Weights:
  barrage 1, blade 1, whirl 1, rend 1.2; the last move and the last target less likely next.
- **Damage:** physical: sword cut 12, spin 10, lunge 14, crash 8 (centre) to 4 (edge),
  blockable; soul (ignores armor, unblockable): meteor 9 (centre) to 4 (edge), rebirth ring 4.
- **Combos:** sword 2–3 cuts, spin 2–3 spins, lunge 1–2 dashes.

## Ground rules
- **Server-side only** (`side = "server"`). Players must be able to join with a vanilla client and no download.
  Build every effect from vanilla parts: particles, sounds, explosions, effects, AI goals, vanilla entities,
  display entities (`item_display`/`block_display`/`text_display`) and armor stands.
  **Never** register items, blocks, entity types, or ship textures/sounds/models: that forces a client install.
- **WASM, not native.** Same `mod_api` as native, but no threads, no mixins, no APIs marked `Not on wasm`.
- **No `entity_tick_*` hooks**: they cross into WASM for every mob every tick. Bosses are tracked on
  `entity_join_level`/`entity_leave_level` and ticked from `server_tick` (`src/lib.rs`).
- **Ignore simulation distance, with a leash**: `common::vigil` gives every tracked boss a
  256-block activation range, and every 5 ticks checks whether a player is within bow reach
  (128 blocks) of a chunk that is not already entity ticking; if so it holds a transient chunk
  ticket there (following the boss from chunk to chunk, released when nobody is near, it
  leaves or the server stops). Any target more than 256 blocks away is dropped, so it can't be
  shot from outside simulation distance but never chases someone a thousand blocks off either.
- **Never hold a lock across a host call.** A host call can fire one of our hooks at once (`summon` fires
  `entity_join_level` inside it); a WASM mutex taken twice panics and Horizon stops the whole mod.
  See `Tracker` in `src/lib.rs`.
- **Clean-up is mandatory**: see "Clean-up" below.
- Host calls are handle methods: `entity.position(host)`, `level.explode(host, ..)`, `living.add_effect(host, ..)`.
  Find one with `grep 'backend\.<backend_fn>(' .horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated_host.rs`.

## Clean-up: a fight must never leave anything behind
Players quit mid-fight, close the world, walk away until chunks unload, or crash. Whatever a boss
summons or changes must not outlive the fight, or it's saved with the world forever (frozen
skulls floating in the sky). Every boss and attack must:
- **Summon helpers only through `fx::summon_helper`** (displays, armor stands, any entity the
  attack spawns) with NBT tagged `FX_TAG` (`fx::item_display` does it), and remove them with
  `fx::discard_helper`. Never `host.summon` directly.
- **Implement `clean_up`** (`Boss` and `Attack`): remove its helpers and boss bars, and undo
  every change it made to its own entity that is saved with it (AI pause, attribute modifiers,
  effects, NoAI). The phase tag and phase name are the exception: they're its identity. The entity may already be gone, so don't rely on it.
- Start from a clean slate on load: a boss's first tick must clear state a crash could have
  saved (the Wither starts with `paused = true` to clear a saved AI pause).

What already covers you, in `src/lib.rs`:
| When | What runs |
| --- | --- |
| The boss dies, unloads or changes dimension | `entity_leave_level` → `Boss::clean_up` |
| World closed, game quit, server stopped | `server_stopping` (before the last save) → every `Boss::clean_up`, then `fx::discard_all` |
| A custom boss bar was left behind (crash) | swept on the first server tick (`phases::sweep_bars`) |
| An old boss of a kind whose natural spawn is now off (`spawn.chance` 0), saved by an older version without `mob::rite::RITE_TAG` | removed from the world on load (`entity_join_level` → `bosses::mobs::retire`) |
| A helper was saved anyway (chunk unloaded mid-attack, quit/crash after an autosave) | `fx::sweep` removes every `FX_TAG` entity nothing tracks: first server tick, every 5 s, and at stop. (Displays are never told to `entity_join_level`, so don't rely on refusing them there.) |

Test it: quit mid-attack, reload, and check nothing's left (`/kill @e[tag=just_another_bosses.fx]`
should find nothing).

## Config: one file per boss
`config/just_another_bosses/<boss>.toml` (`wither.toml`); a world's
`serverconfig/just_another_bosses/<boss>.toml` wins. Saved edits apply within a second.
- A boss's default text lives beside its code (`config_text()` / attack `CONFIG` consts) and is
  registered in `bosses::configs`. Read values with `config::current(NAME)`, always with a
  default in code, so an older file missing a key still works.
- Every file starts `[boss]` with `common::health::CONFIG`: `health_scale` (the whole fight,
  default 3.0), `extra_player_health_scale` (default 0.125 per extra close player) and
  `max_scaled_players` (default 6; 0 for no cap). Then one `[phase_N]` per phase (its
  `health_percent` of the fight; the Wither's are 25 then 75), then one `[section]` per attack.

## Roster hide (never the Wither or Warden)
`common::health` also applies a global roster tune in `Scaling::tick` and `boss_hide`, checked
against Sharpness V / Smite V / Bane V / Impaling V math: +35% health, an effective-health
floor of 700 (one player), ×1.25 more for kinds a damage enchant specializes against (undead,
arthropods, drowned and guardians), and +7 armor/+3 toughness for light hides or +4/+2 for
heavy hides (capped). The Wither and the Warden are exempt and never retuned.

## Boss health: scaled damage, not max health
Every boss keeps a `common::health::Scaling` ticking and clears it in `clean_up`. Hits on it are
divided by `health_scale × phase share × (1 + extra_player_health_scale × (min(players, max_scaled_players) − 1))`
(`living_damage_pre` in `src/lib.rs`). Don't raise max health: vanilla caps it at 1024, and it
would be saved on the entity. `/kill` and void damage are never scaled.

## Phases
Any boss can have several phases (`common::phases`): each has its own name, boss-bar colour,
`health_percent` (its share of `[boss] health_scale`; scaled to add up to 100) and (after the
first) `delay_seconds`, set in a `[phase_N]` section of its config file. Each phase is a fresh
entity at full vanilla health, so its hits are divided by `health_scale × share`.
- **The false end.** A phase that isn't the last dies for real: the vanilla death, and its bars
  go with it. That's the only way to hide a mob's vanilla bar, since the API can't touch it.
  `living_death` marks it (`phases::on_death`), `living_drops`/`living_experience_drop`
  cancel its loot, and its tick `schedule`s the next phase. After the delay, `server_tick`
  summons a fresh entity at the spot, tagged with its phase and `RISING_TAG`, which plays the
  rise (roar, health refilling, shockwave). `/kill` and the void end the fight for real.
- A rising phase can carry a `phases::Prelude`: an animation at its spot in the last ticks of
  the silence (the Wither rebuilds itself from soul sand and skulls, `wither/rebirth.rs`).
  Display entities through `fx::summon_helper`, removed in its `clean_up` as the phase rises.
- The server stopping mid-silence summons waiting phases at once (`flush_pending`), so they're
  saved. A crash mid-silence loses the boss: acceptable.
- The phase number is a tag on the entity, so a reload resumes it. The tag and the phase's
  custom name are its identity and stay with it.
- Mobs with a vanilla bar (Wither, Ender Dragon) keep it while alive: their phases change its
  name only, and `bar_color` defaults to `none` (a second bar reads as a duplicate). Bosses
  without one get the mod's own bar (vanilla `/bossbar`). It's saved with the world: removed
  in `clean_up` and on death, and leftovers are swept at server start/stop.
- **Speech** (`common::speech`): a line is `Big text|chat words`: a short word large
  mid-screen (vanilla `/title`) and the full line in chat after the boss's name (`/tellraw`),
  to the players near. A phase's `death_line` as it dies; a later phase's `rise_line` as its
  rebirth begins (`rise_title`/`rise_subtitle`, if set, a moment before it rises); the first
  phase's `rise_line` is its greeting, once when it's summoned (its phase tag, added then,
  stops a reload greeting again). Commands run as the boss (or a short-lived helper at its
  spot), so they're silent. Flavour only: never explain a moveset.
- Default phase health grows phase by phase: an early phase should feel easy, a later one is the
  real fight.
- A config file saved by an older version keeps working on defaults for its missing keys; the
  log names them (`config::missing`).

## The cinematic toolkit and boss kits (the bar is the Wither and the Warden)
Every boss's look, sound and moves are its own: **never share an ability, a prop animation, a
death, a rite show or a sound signature between bosses**. Every boss brings its **own rite show
and its own second-wind rise**: `Kit::rite`/`Kit::prelude` for kit bosses, `RiteSpec::show` +
`Brain::transition` for variants, bespoke code for the zombie/skeleton. Never leave a boss on the
shared ring ritual or `common::rise::RiftRise` (a test in `bosses::bespoke_tests` fails if any
does). **Holding invulnerability:** every shared brain honours `Attack::shields()` (the Wither's
pattern): while it returns true the boss can't be hurt and its scaling is held, so a set-piece
gimmick (writs to break, adds, objectives) is an `Attack` whose `shields()` reports its state.
`Brain::hold()` lets a beat-timed brain (the Rotting Villager's Lava Chicken dance) wait for its
next beat. **Watchdog:** no single ability may hold a boss longer than `common::boss::ATTACK_WATCHDOG`
(1200 ticks); every shared brain (variant, mob, neutral, passive) and the zombie/skeleton own
brains force-end and clean up an attack that overruns it, so a stuck state machine can never lock
a fight. **Magic circles** live in `common::magic`: every boss has its own `CircleStyle`
(palette, `{sides/step}` star polygon, rune band, spokes, spin, glyphs and mote item); `draw` /
`MagicCircle` is the dust circle, `Sigil` the flat rune `text_display` with orbiting item motes,
`OPEN`/`CAST`/`FADE` its arcane scores. Every rite and phase rise stages the boss's own circle
and sigil automatically; gimmick attacks (Vindicator's Sentence, the Villager's beats) draw it
in the thick of the fight — never reuse a plain item-display ring. Bosses on a shared brain (`common::mob`'s
`MobBoss`) plug in a `common::kit::Kit`: its abilities (`Kit::start`), its `Presence` (props,
ambience, its turn below half health, its death) and its `RiteShow` (the summoning cinematic).
Build them from `common::cine`, ingredients only:
- `budget`: one per-tick budget for every effect (`Tier::Danger` telegraphs/hits, `Show`,
  `Ambient`), reset in `server_tick`; shapes thin out as more bosses share the tick. Every draw,
  sound and display keyframe goes through it, so a crowd of fights can't overrun the hook.
- `look`: ~80 vanilla particles (`Pt`), coloured dust, block bits; a shape is one
  `send_particles` call per point (the pinned SDK has no batched call; a newer local
  `.horizon/sdk` may, so CI is the judge). `shape`: rings, arcs, strips, wedges, helices, cracks, quaternions.
- `sound`: `Score`s of layered `hit`s and `roll`s (repeats with a pitch ramp). Goat horns,
  low roars, stone and steel; never note blocks.
- `prop`: display props. `Prop::pose` eases a transformation client-side via
  `/data merge entity @s` (one command per keyframe; never pose on the spawn tick);
  `Prop::glide` teleports with `teleport_duration` easing.
- `impact::blast`: a harmless vanilla explosion for its packet (custom centre particle,
  scatter, sound). `stage`: fire-and-forget effects ticked after the bosses (`Shockwave`,
  `Column`, `Fissure`, `Vortex`, `Rain`, `Debris`, `Keyframed`, `Sound`), capped in number.
- `common::strike`: hits on a `disc`, `band` or `lane`, exactly the shape drawn.
The Cinder Blaze (`bosses/blaze/`) is the first boss built this way: copy its shape
(a folder, `kit.rs` plus one file per move), never its content.

## Rites: one altar per boss (`common::altar`)
Every rite-summoned boss declares one `Altar` beside its code (`pub const ALTAR`), carried by
its advancement as `Encounter::Altar(&ALTAR)`; its brain's rite, the `/boss` page and the tests
all read it.
- **Shape:** rows up to 5×5 (`.` any block, `@` the middle), accepted in any of four turns.
  Give each boss its own shape and materials; never fall back to one ring for everyone.
- **What wakes it:** an `Offering` dropped in the middle, or a `Keystone` block placed in the
  middle last (the `entity_place` hook, read on the next tick). Mix both across bosses.
- **What it asks for:** what the boss's lore holds on to (the Creaking's heart, the Husk's
  lost name, the Evoker's totem), found in its home. Medium to find: a structure, a biome, a
  drop, a craft with a rare part. Never stacks of common junk, never boss loot, never anything
  from the End (sealed until every boss falls). No two bosses share what wakes them.

## Layout
- `src/lib.rs`: hooks only (tracking and the per-tick loop).
- `src/common/`: `boss.rs` (`Boss`, `Attack`, `Ctx`), `altar.rs` (rite altars and keystones), `cadence.rs` (gaps between attacks),
  `compendium.rs` (the `/boss` chest menu: every boss in the advancement tab, and how a rite
  summons the ones that need one), `armor.rs`
  (armor below a health share), `souls.rs` (soul drain on hits and heals, fed by the
  `living_damage_post`/`living_heal` hooks; `souls::spend`: an ability's health cost), `fx.rs` (particles, sounds, display NBT), `rng.rs`,
  `config.rs`, `health.rs`, `phases.rs`, `speech.rs` (chat lines and mid-screen words), `strikes.rs` (puzzle targets players
  strike, via the `attack_entity` hook), `vigil.rs` (keeps every boss ticking and active past
  the simulation distance, within 256 blocks of a player), `gate.rs` (the Ender Dragon's seal: only a player
  holding every boss advancement may enter the End — a portal or a teleport turns them back
  with a line in chat; add a boss's advancement and it joins the seal).
- `src/bosses/mod.rs`: **the registry**: entity kind → boss. One line per overhauled entity.
- `src/bosses/<entity>/`: one folder per boss, flat, never grouped in a parent folder.
  `mod.rs` is its brain (phases, cooldowns, attack choice), or for a boss on a shared brain
  its profile, with its `kit.rs` and moves beside it.
- Shared brains live in `src/common/`: `mob` (`MobBoss`), `summoned`, `neutral`, `passive`.
  Their registries are `src/bosses/mobs.rs`, `variants.rs`, `neutrals.rs`, `passives.rs`.
- `src/bosses/<entity>/<attack>.rs`: one attack, with its tuning constants at the top.

To add an entity, copy `src/bosses/wither/`, then add `mod <entity>;` and a `match` arm in `bosses::create`.
Every boss also gets an entry in the mod's advancement tab (`common::advancements`, pushed from
the `data_pack_files` hook as plain data-pack JSON, so vanilla clients see it): add its
`BossAdvancement` to `bosses::ADVANCEMENTS` and call `advancements::grant` when its last phase
dies a fair death (`phases::take_fair`: not `/kill`, not the void). A boss with no encounter yet
(only a command summons it) uses `Encounter::Summoned`: it is listed in the tab and `/boss`,
but `gate` leaves it out of the End's seal until it has a rite.
**Souls Power:** a boss's advancement is its visible tab entry, and its win is also written to
the player's persistent data under `PlayerPersisted` (the part that survives death); the API
cannot read an advancement's progress, so that saved win is the record Souls Power and the End's
seal read. Its `Tier`
(`common::advancements::Tier`) adds a permanent, once-only damage bonus to each player who earns
it (`common::souls_power`, applied in `living_damage_pre` to every blow the player causes: melee,
arrows, throwables and potions). After `advancements::grant`,
call `souls_power::granted`; the total is recomputed from the player's saved wins (so a repeat
kill adds nothing) and cached per player entity. `grant` returns the players who just earned it:
pass them to `souls_power::announce` and each gets a purple chat line, `+X% Souls Power from
<boss title>` (chat only). Each boss's advancement description carries its
own **`+X% Souls Power`** line under the lore (Souls Power covers both the damage and the
toughness, so the toughness isn't listed); the tab has a **Souls Power** icon
explaining the system. The toughness comes from the same tiers (mob 1, mini 2, major and final 3,
total capped at 15) as a transient `minecraft:armor_toughness` modifier, re-applied on
login/level entry; it only matters while the player wears armor. Vanilla advancement tooltips
are static and shared by every player, so there is no personal total display. A new boss's tier
must be set in its `ADVANCEMENT`.

**Advancement text: short, serious, epic.** A title of two to four words, a name or a myth
("Devourer of Souls", "Tyrant of the Deep", "What the Silence Hid"); a description of one
plain line, an imperative that tells the deed without explaining it ("Set its stolen souls
free", "Slay what the Deep Dark kept buried", "Grant the last guardian its rest"). Tie it to
the boss's lore when it can (the Wither's echoes its last words). Never
jokes, slang, exclamation marks, "epic"/"legendary"-style boasts, or a hint of its moveset.

**Working on one boss: don't read the other bosses' code** (it costs tokens and teaches nothing
new). Each boss folder is self-contained; what they share lives in `src/common/` and is described
in this file (`cadence`, `cue`, `damage`, `souls`, `armor`, `health`, `phases`, `speech`, `fx`, `boss::guarding`/`block`,
`Ctx::ground_below`, ...). To reuse one, look it up with `graphify def`/`graphify outline` on
`src/common/` and read only those lines. Read another boss only to copy a pattern you know it
has, and then only the lines `graphify` points to. When adding an entity, copy the Wither's
folder with `cp`, then trim it: no need to read it through first.

## Build and test
- `./build.sh`: `cargo horizon-mod build --wasm`, then installs the `.hmod` into the
  **Just Another Bosses Dev** instance (`horizon-mods/` + `horizon-mods.txt`).
- `./play.sh [--world Test --creative]`: starts that instance.
- `cargo horizon-mod check`: compile check against the pinned SDK; `cargo test --lib`: unit tests.
- Pinned to Horizon SDK `0342a42` (Dec 25 build, game 26.4.1): `[package.metadata.horizon] sdk` in `Cargo.toml`. CI builds against it, so keep the local `.horizon/sdk` on that pin too (`sdk.json` → `build.commit`): a newer local SDK compiles calls CI lacks.
  The SDK lives in `.horizon/sdk` (gitignored); `cargo-horizon-mod` must be built from the same commit.
- The `[wasm]` table in `horizon-mod.toml` is written by the tool: don't edit it by hand.
- No `rust-toolchain.toml`: the package refuses it. This folder has `rustup override set 1.99.1` locally.
- `capabilities = ["registries"]` is mandatory boilerplate in every Horizon manifest, not a content declaration.

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, use the graph before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. For a precise structural lookup, run a terse `file:line` command — `graphify def NAME`, `graphify callers NAME` / `graphify callees NAME` (add `--depth 3` for callers of callers), `graphify chain FROM TO`, `graphify importers FILE`, `graphify tests NAME`, or `graphify outline FILE`; `callers` already cross-checks with rg, so do not grep again to confirm. Use `graphify query "<question>"` for a broad question about how a feature spans files. Read raw files only for the lines these commands point to. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
