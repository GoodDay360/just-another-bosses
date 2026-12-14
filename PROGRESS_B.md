# Session B progress — hostile-mob bosses

> **Status: complete; 0.2.3 names/dialogue on branch `session-b-names`.** All 13 Session B bosses are
> built, configured, documented and merged into `main`; they ship in release **0.2.0**. Rites
> were revised after review so every altar is survival-reachable. The 0.2.2 rework gives every
> boss a distinct kit and showpiece (see the last section). The final kits and numbers are in
> `docs/BOSSES.md`; this file keeps the working notes and history.

Branch: `session-b` (worktree `D:\Code\just-another-bosses-b`, based on `main` at `02bb974`,
merged into `main` for 0.2.0). Session A worked separately; this branch only touched Session B
mobs (plus the small shared-file append lines listed below).

## Collaboration (Sessions A, B, D)
- Shared append-only log: `D:\Code\just-another-bosses\AGENT_COMMS.md` (main checkout), entries
  prefixed by session letter. Read before each mob and after each commit; announce shared
  helpers and shared-file edits there.
- Session A inserts at the TOP of shared files, B appends at the BOTTOM. A owns `mob_spawned`;
  B owns only the rite item hook, `session_b::tick_rites` before the gate line, and
  `session_b::forget_rites`.
- Do not edit another session's mob files. Session A's kinds do not overlap Session B's 13.
- Session A built its own framework in `src/bosses/session_a/` at the same time as
  `common/variant.rs`; both are config-driven. Per-session frameworks stay on their branches
  until merge (cross-worktree code cannot be linked); the overlap is announced in AGENT_COMMS.

## SDK pin (final)
`f1bb66f353cf67f2aa4665293fc75c8d91186fc7` — the repo's committed GitHub state at session start.
Do not move to 11cd443. `Cargo.lock` and `[wasm]` as committed; the tool regenerates `[wasm]`.

## Ground rules that override the original brief
- **Server-side only.** No custom textures, models, custom model data or resource packs. Vanilla
  items/blocks, vanilla display entities with transforms, vanilla sounds/particles only.
- **Everything tunable is configurable.** Every stat and every ability number — health scale,
  armor, toughness, knockback, size, melee, damage, radii, ranges, telegraph/wind-up/lock/recovery
  ticks, cadence, phase health/name/lines/size/delay, gear item ids and enchant levels, rite
  offering count — is read from that boss's `config/just_another_bosses/<boss>.toml` with a
  code default. No fight-shaped number is hard-coded without a config key.
- **SDK pinned.** `Cargo.toml` `sdk = "f1bb66f353cf67f2aa4665293fc75c8d91186fc7"` (game 26.3)
  unchanged; the pinned SDK was copied from `main`'s `.horizon/sdk` into this worktree, not
  fetched by version range. `Cargo.lock` and `horizon-mod.toml`'s `[wasm]` table stay untouched
  (the tool owns `[wasm]`). Never run `cargo horizon-mod update`.
- Gear uses vanilla armor/weapons, unique via name, lore, enchantment glint, trims, dye, and
  item components. Gear counts inside the boss's armor stat (never stacked on top twice).
  Gear must not drop (set armor/hand drop chances to 0 on Session B bosses).
- Attacks hit `cx.hits`/`victims` only; each ability declares `damage::Kind`; each has its own
  sound cue (`common::cue`); every telegraph marks exactly the danger zone.

## Inventory before Session B (historical)

*At the start (`main` @ 02bb974) the three bosses below existed and all 13 Session B mobs were
missing. The State column records how each one ended.*

Already done and fully registered (advancement tab, `/boss` GUI, config, registry):
- **Skeleton — The Bonewright**, normal, one phase (`src/bosses/skeleton/`).
- **Warden**, mini-boss, two phases (`src/bosses/warden/`).
- **Zombie — The Hollow**, normal, one phase (`src/bosses/zombie/`).

At the start, none of the 13 below had a folder, registry entry or config. Nothing was
half-built, so there was no partial work to preserve.

| # | Mob | Final state |
|---|-----|--------------|
| 1 | Piglin Brute | done |
| 2 | Pillager | done |
| 3 | Ravager | done |
| 4 | Shulker | done |
| 5 | Silverfish | done |
| 6 | Slime | done |
| 7 | Stray | done |
| 8 | Vex | done |
| 9 | Vindicator | done |
| 10 | Witch | done |
| 11 | Wither Skeleton | done |
| 12 | Zoglin | done |
| 13 | Zombie Villager | done |

## Tier decisions
- **Mini-boss (2 phases):** Piglin Brute, Ravager, Warden (done), **Zoglin**.
  Zoglin is borderline like Wither Skeleton, but it is a heavy vanilla beast (40 HP, high
  damage) that pairs with the Ravager; it has the bulk and arena presence for a 25/75 fight.
- **Normal (1 phase):** everything else, including **Wither Skeleton**.
  Wither Skeleton is a common fortress rank-and-file; the Wither is already the major boss of
  that theme, so its skeleton stays a one-phase elite.
- Mini-boss phase split: phase 1 = 25% of the fight (very few moves, falls back on vanilla
  attacks), phase 2 = 75% (normal-boss design: subset above 50% health, full kit below).
- The phase-2 silence is jittered per fight (0.8–1.2× the configured delay) and plays a
  cinematic prelude; the rising entity is invulnerable and cannot act.

## Stats baseline
- **Normal bosses:** the Hollow is the baseline: 500 effective HP at one player
  (`health_scale × vanilla HP`), 10 base armor / 4 toughness where a hide makes sense,
  +12.5% health per extra player up to 6, size chosen per mob.
- **Mini-bosses:** Wither/Warden territory: ~750–900 effective HP, more armor/toughness,
  25/75 phases, size noticeably above normal bosses.
- Mobs with high vanilla HP (Ravager 100, Warden 500, Zoglin 40, Shulker 30, Piglin Brute 50)
  use a **lower multiplier**, not a blind 25×; effective HP is the target, not `health_scale`.
- One consolidated table (vanilla HP, effective HP, `health_scale`, armor/toughness, size,
  gear, rite offering) goes into `docs/BOSSES.md`; this file keeps the working numbers.

## Architecture (new shared files, minimal shared edits)
- `src/common/variant.rs` (new): reusable Session B boss driver. Owns load/persistence/phase
  tag/size/name/bar/health scaling/cadence/recovery/target, 1- or 2-phase flow, false end +
  randomized rise, death FX, advancement grant, full `clean_up`. Each boss implements a small
  `Brain` (pick an attack by health share, per-tick aura, transition/death/burst hooks).
- `src/common/rite.rs` (new): reusable 3×3 altar rite with offering count, display-entity
  ritual animation, particles/sound/lightning, marker-tagged summon, and a `tick`/`on_item`
  dispatcher. Each Session B boss declares its grid + offering + ritual flavor.
- Shared append-only edits (called out in commits):
  - `src/bosses/mod.rs`: 13 `mod` lines, `create` arms, `advancement_for_kind` arms,
    `ADVANCEMENTS` entries, `configs()` entries, one `tick_rites`/`on_item` dispatch.
  - `src/lib.rs`: a few lines to route dropped items and the server tick into `common::rite`.
  - `src/common/mod.rs`: two `pub mod` lines.
  - `src/common/fx.rs`: only if a distinctly coloured vanilla particle is needed (append only).

## Per-boss plan (written before building; final kits are in `docs/BOSSES.md`)
- **Piglin Brute** (mini) — gold berserker. Gear: golden axe (glint/name), gold helmet +
  chestplate counted in armor. P1 tease: Gore Charge. P2: Axe Combo (2–3 cleaves), Ground Slam
  (physical ring), War Cry (speed/strength + cue), Gold Toss? / Reinforcements (piglins).
  Rite: gold blocks/nether brick, offering a golden axe.
- **Pillager** — crossbow raider. Gear: crossbow (named/glint), dark leather cap. Abilities:
  Aimed Volley, Bolt Rain (line/area), Raider's Mark (delayed heavy bolt), Smoke Retreat
  (dash + counter-shot), Fire Bolt. Rite: cobblestone/dark oak, offering a crossbow.
- **Ravager** (mini) — beast, no gear. P1: vanilla gore/charge. P2: Gore Charge (path+crash),
  Leap Slam, Quake Stomp (rings), Bellow (shockwave/knockback), Pillager Escort (helpers).
  Rite: hay bales/carved stone, offering a saddle.
- **Shulker** — no gear. Abilities: Homing Missiles, Shell Warp (blink), Closing Shell
  (invulnerable burst), Levitation Field, Shulker Bloom (radial barrage), Void Pull.
  Rite: end stone/purpur, offering shulker shells.
- **Silverfish** — tiny, no gear. Abilities: Burrow (underground ambush), Swarm Call,
  Crawl Bite (fast dash), Split (helpers), Stone Hide (invulnerable reposition).
  Rite: stone bricks, offering stone bricks.
- **Slime** — no gear. Abilities: Leap Slam, Bounce Barrage, Split (helpers), Slime Wave,
  Engulf/Pull. Rite: slime blocks, offering slime balls.
- **Stray** — ranged. Gear: bow (glint/name), ragged leather pieces counted in armor.
  Abilities: Frost Volley (slowness), Ice Shard Rain, Frozen Path, Frost Nova, Hunter's Mark.
  Rite: packed ice/snow, offering bow + arrows.
- **Vex** — tiny flyer, no gear (or a named iron sword). Abilities: Blink Strike,
  Phantom Darts, Mirror Images (helpers), Shriek, Phase Through. Rite: dark oak/bookshelf,
  offering emeralds/lapis.
- **Vindicator** — axe. Gear: iron axe (name/glint), leather chest counted in armor.
  Abilities: Cleave, Executioner's Leap, Axe Throw (returning), Rampage combo, Intimidate.
  Rite: dark oak/cobblestone, offering an iron axe.
- **Witch** — no armor; staff as item_display only. Abilities: Curse Volley (potions),
  Hex Circle, Potion Rain (lingering), Bat Swarm (helpers), Withering Bolt (soul), Blink.
  Rite: cauldron/brewing stand wall, offering fermented spider eyes + glowstone dust.
- **Wither Skeleton** — normal. Gear: blackened stone sword (name/glint), iron helmet counted
  in armor. Abilities: Withering Slash, Bone Cleave, Soul Fire Charge, Wither Blast,
  Undying Rage (below 50%), Raise the Dead (helpers).
  Rite: blackstone/soul sand, offering a wither skeleton skull + coal.
- **Zoglin** (mini) — beast, no gear. P1: Tusked Charge. P2: Gore Charge, Leap Gore,
  Berserk Slam, Frenzy (2–3 dashes), Roar. Rite: crimson stems/netherrack, offering rotten
  flesh + crimson fungus.
- **Zombie Villager** — no armor (tattered robe as display tint), emerald talisman display.
  Abilities: Plague Cloud, Rotting Touch (soul), Undead Call (helpers), Lurch, Grave Dirt slam.
  Rite: dirt/gravel/oak, offering emeralds + rotten flesh.

## Work order (one commit per mob)
Foundation (variant + rite + particle keys) → Piglin Brute → Pillager → Ravager → Shulker →
Silverfish → Slime → Stray → Vex → Vindicator → Witch → Wither Skeleton → Zoglin →
Zombie Villager → docs/table/advancements check → build + tests.

## Commit log
- (setup) worktree + this file.
- `a26220e` Session B foundation (variant driver, rites, move kit) + Piglin Brute + Pillager.
- `a3c54af` Ravager: The Unyoked, a two-phase mini-boss.
- `779a48b` Shulker: The Sealed Choir, a one-phase End boss.
- Silverfish: The Quiet Swarm, a one-phase stone boss.
- Slime: The Swallowing Mire, a one-phase slime boss (size-1 body, scaled model, max health
  set and restored). Also replaced "drank" with "fed"/"took" in `LORE.md`.
- Stray: The Rimebound, a one-phase archer (leather gear + named bow, quiver display).
- Vex: The Uninvited, a one-phase summoner (flicker strike, named iron sword).
- Vindicator: The Last Order, a one-phase axeman (full iron gear + named axe).
- Witch: The Unbound Hex, a one-phase caster (soul damage, vanish, coven summons; held potions).
- Wither Skeleton: The Cinder Oath, a one-phase black-flame swordsman (chainmail + named stone sword).
- Zoglin: The Fearless, a two-phase mini-boss (25/75, beast then frenzy).
- Zombie Villager: The Quiet Plague, a one-phase caster (soul plague, emerald talisman).
- Docs: Session B section and rites/stats table in `docs/BOSSES.md`; 13 README entries; 13
  `LORE.md` entries; Session B advancements listed. Merged `origin/main` (A's 15 bosses,
  paginated `/boss`); anchors re-verified; 52 tests pass.
- Rites revised for survival obtainability: Shulker now deepslate tiles + amethyst blocks + 2
  ender pearls (no End deadlock), Silverfish uses mossy stone bricks, Wither Skeleton 1 skull,
  Slime 4 slime blocks + moss + 8 balls, Piglin Brute 3 gold blocks.
- Final integration: merged into `main` with Sessions A/C/D/E; release **0.2.0** built as a draft
  (57/57 tests).

## 0.2.2 rework: distinct kits and showpieces (branch `session-b-rework`)

Reworked all 13 Session B bosses' abilities so no two share a kit skeleton. Kept the tuned
baseline (health scaling, cadence, phase shares, armor/toughness, sizes, gear, rites,
advancements, recovery, half-health structure) and the damage band; changed what each ability
*is*, looks like and sounds like.

New shared shapes in `src/bosses/session_b/specials.rs` (budgeted painting, display props via
`fx::summon_helper` and removed in `clean_up`):
- **Line** — a locked, orange-warned lane the boss fires a prop down; optional shield block
  from the lane's start.
- **Steps** — a sequence of targeted marks, each struck by a prop falling from the sky.
- **Zone** — a marked circle that lingers and pulses on anything inside it.
- **OrbitVolley** — props circling the boss, loosed one by one onto marked spots.
`moves::Burst` now shows the style's icon hovering/spinning overhead while it charges.

Per boss (new identity):
- **Piglin Brute:** Gore Charge, Goldtooth (axe lane), Tribute (falling gold blocks), War Cry
  (bell prop, speed/strength), reinforcements.
- **Pillager:** Volley (shielded), Raider's Mark, Barrage (falling arrows), Firebomb (lingering
  fire zone), Smoke Step, reinforcements.
- **Ravager:** Gore Charge, Tusk Frenzy, Earthbreak (falling rubble), Bellow (bone prop), escort.
- **Shulker:** Choir (orbiting shells), Shell Bloom (shell prop), Shell Shards, Levitation Field,
  Shell Warp.
- **Silverfish:** Burrow, Crawl, Gnaw, Stonefall (falling stone bricks), Swarm.
- **Slime:** Quake, Gel Nova (slime block prop), Globs (orbiting slime balls), Mire (lingering
  soul pool), Brood.
- **Stray:** Glacial Shot (arrow lane, shieldable), Icicle Fall (pointed dripstone), Rime
  (lingering soul frost), Cold Snap (snowball prop), the watch.
- **Vex:** Blades (orbiting swords, shieldable), Flicker, Ire (soul lantern prop), Wail (ghast
  tear prop), brood.
- **Vindicator:** Cleave, Verdict (thrown axe lane, shieldable), Sentence (falling axes), Quake
  (anvil prop), household.
- **Witch:** Flasks (orbiting potions), Hex (nether wart prop), Overboil (cauldron soul zone),
  Vanish, coven.
- **Wither Skeleton:** Cleave, Cinder Wave (skull soul lane), Black Flame (soul campfire prop),
  Roar (blaze powder prop), burned watch.
- **Zoglin:** Phase 1 Gore Charge; Phase 2 adds Leap Gore, Stampede (falling netherrack), Tusk
  Frenzy, Bellow (rotten flesh prop).
- **Zombie Villager:** Lurch, Rot (emerald prop), Plague Cloud (lingering soul cloud, rotten
  flesh prop), Grave Dirt (falling dirt), the taken.

Every new ability has its own layered cue; every new prop/telegraph is budgeted and removed on
death, phase change, unload, stop or cleanup. `docs/BOSSES.md` entries updated for every changed
ability/default. `cargo horizon-mod build --wasm` and `cargo test --lib` pass.


## 0.2.3 names, dialogue and lore rewrite (branch `session-b-names`)

Rewrote every Session B boss's display name, advancement title, dialogue (phase rise/death lines),
LORE.md entry (heading, story, pull-quote matching the in-game main line), README line and
docs/BOSSES.md heading. Advancement keys, mechanics, stats, config keys, phase keys, rites and the
seal are unchanged. Plain, coherent lines tied to the Rift lore; pull-quotes match the phase 1
greeting (or the first line heard).

Old name → new name:
- The Gilded Brute → **The Gilded Warden** (Piglin Brute)
- The Red Hand → **The Raid Captain** (Pillager)
- The Unyoked → **The Unyoked Ravager** (Ravager)
- The Sealed Choir → **The Shulker Choir** (Shulker)
- The Quiet Swarm → **The Infested Nest** (Silverfish)
- The Swallowing Mire → **The Devouring Slime** (Slime)
- The Rimebound → **The Rimebound Archer** (Stray)
- The Uninvited → **The Unbidden Vex** (Vex)
- The Last Order → **The Last Vindicator** (Vindicator)
- The Unbound Hex → **The Coven Matriarch** (Witch)
- The Cinder Oath → **The Cinder Knight** (Wither Skeleton)
- The Fearless → **The Fearless Zoglin** (Zoglin)
- The Quiet Plague → **The Rotting Villager** (Zombie Villager)
