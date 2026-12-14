# Session D — Wither upgrade + neutral/passive mob bosses

**Final state: complete.** Six new bosses and the Wither upgrade are built, their rites are
final (the Sniffer's is 8 rooted dirt), and the whole session is merged into `main` as part of
release **0.2.0**. The inventory table below is the **historical start-of-session state**, not
the current state.

Branch `session-d`, worktree `D:\Code\just-another-bosses-session-d` (started from
`main` @ 02bb974; since merged into `main`). Shared-file edits were append/bottom only and are
listed below.

## Inventory at start (historical)

| Mob | Existing state | Session D result |
| --- | --- | --- |
| Wither | **complete** two-phase overhaul (25/75, six abilities, false end, rebirth, vault rite) | kept; added its final-death nether-star burst |
| Piglin | missing | **The Hoardkeeper**, 1 phase, 5 abilities, rite, advancement |
| Zombified Piglin | missing | **The Wrathful Dead**, 1 phase, 5 abilities, rite, advancement |
| Polar Bear | missing | **The Glacier Bear**, 2-phase mini-boss, 5 abilities, rite, advancement |
| Snow Golem | missing | **The Snow Guardian**, 1 phase, 5 abilities, rite, advancement |
| Copper Golem | missing | **The Copper Timekeeper**, 1 phase, 5 abilities, rite, advancement |
| Sniffer | missing | **The Rootkeeper**, 1 phase, 5 abilities, rite (8 rooted dirt), advancement (built: its ancient-earth-keeper theme holds) |

No Session D mob existed in the advancement tab or the `/boss` chest menu before this session.

## Status

| Work | Status |
| --- | --- |
| `src/bosses/session_d/` framework (profile, brain, attacks, fx, rites, death bursts) | done |
| Wither final-death burst | done |
| Piglin / Zombified Piglin / Polar Bear / Snow Golem / Copper Golem / Sniffer | done |
| Advancements + `/boss` registrations | done (rites open their page) |
| Config files (default text, every number configurable) | done |
| `docs/BOSSES.md` + README + LORE entries | done |
| `cargo horizon-mod check` / `cargo test --lib` / wasm build | passing (53 tests on the merged tree; release 0.2.0 built 57/57 across all sessions) |
| In-game play-test | not run by Session D; the release build is in the integrator’s draft 0.2.0 |

## Design decisions

- **Polar Bear: mini-boss (2 phases).** It is rare, large and neutral rather than common hostile
  filler; 25% / 75% with a 9 s (+2 s jitter) transition suits it. Phase 1 is only Maul + Ice
  Charge at a slower cadence; phase 2 carries the full kit, with the above/below-half split.
- **Sniffer: built.** Theme: an ancient earth-keeper that rooted up what the Dragon's seal had
  buried; slow, huge, ground-based abilities. Strong enough to include.
- **Piglin vs Zombified Piglin** stay distinct: gold/debt (rings, coin rain, greed pull, axe,
  charge, gold gear) vs rot/rage (cleave, leap, rot ring, flurry, roar, corroded gear).
- **Encounters:** all six new bosses are summoned variants with rites. Their kinds spawn
  naturally (piglin, zombified piglin, polar bear) or are player-built (golems) / hatched
  (sniffer), so a normal spawn never becomes a boss. The Wither keeps its vanilla summon.
- **Stats:** normal bosses start from 400–500 effective HP (vanilla HP × a tuned scale, never a
  blind multiplier); Polar Bear is 900 like the Wither's mini-boss reference. Full table in
  `docs/BOSSES.md` and in each boss's config header.
- **Gear:** only the two piglins carry gear, and its armor is part of the documented base armor.
  Drop chances are zeroed on the entity, so a weapon never drops. No new drop system.
- **Size:** 1.35 (snow/copper), 1.7–2.2 (piglins, bear, sniffer); the mini-boss grows from 1.8
  to 2.1. Hitbox scales with the model (`minecraft:scale`); attacks read eyes/positions, so
  reaches and particle origins follow.
- **Aggression:** these vanilla mobs are neutral/passive, so the brain adds a nearest-player
  target goal and a melee goal on load, and keeps the mob's target on a player. They hunt from
  the first tick after the rite.
- **Environment safety:** every Session D boss extinguishes fire each tick; the snow golem has
  fire resistance (no melting); the copper golem's weathering tick is frozen (no statue).

## Shared files touched (append/bottom only)

- `src/bosses/mod.rs`: `pub(crate) mod session_d;`, delegations in `create` and
  `advancement_for_kind`, six `ADVANCEMENTS` entries after `ENDER_DRAGON`, `configs.extend`.
- `src/lib.rs`: `session_d::register`, `session_d::on_item`, `session_d::tick`,
  `session_d::forget` (four lines).
- `src/bosses/wither/mod.rs`: one final-death burst call.
- `docs/BOSSES.md`, `README.md`, `LORE.md`, `AGENT_COMMS.md`: Session D entries; the existing
  "drank" wording was changed to "took" at the user's request.
- `common/`: no edits.

## Merge with `main`

`main` now holds Session A's fifteen hostile-mob bosses and the paginated `/boss` compendium
(28 per page). `session-d` was merged with it: both registries coexist, and the compendium's
28-entry truncation is fixed. The merge was build- and test-checked (52/52).

## Known issues / follow-ups
- Eight **non-blocking dead-code warnings** remain in `src/bosses/session_d/` (unused
  adapted-framework helpers/variants: `discard`, `cue_of`, `size_in`, `advancement`,
  `RiteDef::note`, some `Pattern`/`P` variants and `Pattern::defaults`). They were left as-is
  in 0.2.0; a small cleanup commit can remove them later.
- No in-game play-test yet. Suggested checks: rite completion for each altar; phase 2 rise keeps
  the marker (Session D accepts the phase tag on a raised entity); gear stays on death; ripening
  ritual across a server stop (`rite::forget` flushes it); no leftover `just_another_bosses.fx`
  displays after a quit mid-attack or mid-rite.
- Wither phase 1 still uses only the barrage plus vanilla attacks, by the existing design.

## Commits

- `b6c2e4b` Session D framework
- `34a7029` Wither final-death burst
- `36ca69b` The Gilded (piglin)
- `eaf7e73` The Unquiet (zombified piglin)
- `ab2e60b` The Long Cold (polar bear mini-boss)
- `670b271` The Snowbound Sentinel (snow golem)
- `83536a8` The Hourkeeper (copper golem)
- `8ff5f28` The First Root (sniffer) + docs/progress
- `0e6bf8e` merge main (Session A + paginated `/boss`)
- `65243b3` aggression-goal guard + profile invariant test
- `8e95735` charges break breakable walls
- `3f6309c` graph refresh
- `46ce17f` merge main again (Session A's recovery and balance pass)
- `a85f519` sync with main's final balance pass and graph
- `f4a24b6` Sniffer rite: 8 rooted dirt instead of a sniffer egg
- `f5a65bb` graph refresh after the rite change
- Integrated into `main` in release `0.2.0` (merge `3cc8f57`, integration `78da9ab`)

Final checks on the merged tree: `cargo horizon-mod check` passes, `cargo test --lib` 53/53,
`cargo horizon-mod build --wasm` succeeds.

## 0.2.2 moveset rework (Session D, branch `session-d-moveset-rework`)

Session E asked for each Session D boss to get a distinct mechanical identity, its own look and
its own layered cue, without touching health scaling, cadence, phase shares, roster, rites,
advancement keys/titles or the seal, and with damage kept in the same band.

### What changed

- `src/bosses/session_d/profile.rs`: added 14 new `Pattern` kinds (`Cage`, `Spokes`, `Tether`,
  `Blades`, `Leap`, `Cone`, `Wall`, `Sweep`, `Clock`, `Construct`, `Roll`, `Pod`, `Fissure`,
  `Burrow`) with config specs and `config()`/`load()` arms (defaults parse cleanly; code-only
  `blockable`/`top` fields preserved via `..*d`).
- `src/bosses/session_d/attacks.rs`: implemented all 14 attacks with exact-zone telegraphs
  (blue, then orange for the lock ticks), display-entity constructs, per-tick particle budgets
  and full `clean_up` (every display discarded on finish and in `clean_up`). Shield blocking
  only where `blockable` is set and only for `Physical` (through the existing `hurt` guard).
- `src/bosses/session_d/mod.rs`: removed the now-unused `is_marked` helper.
- Six profiles rewritten with new kits and five unique layered `Cue`s each (verified no duplicate
  Cue arrays across the six files; all five ability names and cues per boss are distinct):
  - **Piglin: The Hoardkeeper** — Golden Toll (bell above, eight radial gold lanes with safe gaps),
    Coin Rain (falling gold blocks, unchanged), Chain of Debt (visible chain tether that snaps
    out of range, soul pull), Axe Cleave (strip, blockable, unchanged), Gilded Cage (12 gold
    ingots rise and slam shut). Drops Greed Pull and Midas Charge.
  - **Zombified Piglin: The Wrathful Dead** — Reaping Arc (96° cone, physical, blockable), Frenzy
    Leap (marked landing circle, teleport-crash), Grave Miasma (Wither rot circle, soul),
    Butcher's Haunt (three orbiting spectral swords dive one after another), Dread Bellow
    (7-block push, soul). Drops the old strip cleave, lane leap, rot ring and flurry.
  - **Polar Bear: The Glacier Bear** — Maul (100° cone, physical, blockable), Ice Charge
    (unchanged, blockable), Glacial Roar (unchanged wave), Avalanche (rolling 11×9 snow-block
    wall, physical), Glacial Breath (56° freezing fan, soul). Drops ice-shard volley and marked
    spots. Phase 1/2 pools and shares untouched.
  - **Snow Golem: The Snow Guardian** — Snowball Volley (unchanged, blockable), Ice Lance
    (unchanged), Whiteout (76° blinding fan, soul), Powder Roll (rolling snowball construct,
    physical, blockable), Snowbound Sentinels (three snowman constructs, stun-burst circles,
    physical). Drops expanding-ring whiteout and frost nova.
  - **Copper Golem: The Copper Timekeeper** — Arc Discharge (unchanged nova, now with blue→orange warn),
    Magnet Pull (unchanged), Hour Hand (rotating 180° clock-hand sweep, physical, blockable),
    Twelve Strokes (four sequential marked zones), Lightning Rods (three rod constructs, soul
    bursts). Drops Copper Lance, Clockwork Spin and Copper Charge.
  - **Sniffer: The Rootkeeper** — Root Eruption (mud-and-root clusters in a ring, physical),
    Ancient Stomp (racing fissure lane, physical), Seed Pods (lobbed pods that sprout then
    burst, physical; renamed from Seed Volley), Burrow Charge (mud mound racing down a lane,
    physical, blockable), Primordial Wave (unchanged). Drops Seed Volley and the plain stomp.
- `docs/BOSSES.md`: updated all six boss entries (unified format, exact defaults, shield notes
  only on the blockable abilities). Health, armor, size, gear and rite lines unchanged.
- `PROGRESS_D.md`: this section.

### Not changed

Version numbers, `Cargo.toml`, the `[wasm]` section of `horizon-mod.toml`, other sessions'
folders, health scaling, cadence numbers, phase shares, roster, rite grids/offerings,
advancement keys/titles, the seal, `common/`, and the Wither final-death burst.

### Checks

- `cargo check --lib`: clean apart from the pre-existing dead-code warnings in session_d
  (unused former helpers/variants).
- `cargo test --lib`: passing (includes `every_default_config_parses_cleanly` with no missing-key
  warnings).
- `cargo horizon-mod build --wasm`: succeeds (`target/horizon-mod/just_another_bosses.hmod`);
  `cargo horizon-mod check` passes on the rebuilt wasm. The build's automatic `[wasm]` sha
  update in `horizon-mod.toml` was reverted, per Session E's instructions.
- In-game play-test: not run in this session; suggested checks: each new attack's telegraph
  matches its hit zone, no leftover `just_another_bosses.fx` displays after quitting mid-attack
  (all new display attacks discard in `clean_up`), shield blocking only on the listed moves.


## 0.2.3 names, dialogue and lore rewrite (Session D, branch `session-d-names-dialogue`)

Rewrote the six bosses' names and all spoken lines for clarity and consistency with the
Rift lore. No mechanics, stats, config keys, phase keys, advancement keys, rites, encounter
types, icons, tiers or seal membership changed; `common/`, other sessions, version numbers,
`Cargo.toml` and `horizon-mod.toml` `[wasm]` untouched.

### Old → new names and advancement titles

| Mob | Old boss name / advancement | New boss name / advancement |
| --- | --- | --- |
| Piglin | The Gilded / The Gilded Debt | **The Hoardkeeper** / **Master of the Vault** |
| Zombified Piglin | The Unquiet / What Wrath Leaves | **The Wrathful Dead** / **Rest for the Wrathful** |
| Polar Bear | The Long Cold / The Long Cold | **The Glacier Bear** / **Winter's End** |
| Snow Golem | The Snowbound Sentinel / The Buried Crown | **The Snow Guardian** / **The Buried Watch** |
| Copper Golem | The Hourkeeper / The Last Stroke | **The Copper Timekeeper** / **The Final Hour** |
| Sniffer | The First Root / The First Root | **The Rootkeeper** / **The Long Sleep** |

Advancement keys are unchanged. Polar Bear phase 2 bar name is now `The Glacier Bear` (same as
phase 1) instead of `The Long Cold: Unending`.

### New dialogue (all plain, complete sentences)

- **The Hoardkeeper** — greeting: "The bastion fell, but I kept this vault. You will not take
  it." Death: "I guarded this gold for centuries, and it never brought me peace. Take it."
- **The Wrathful Dead** — greeting: "I died here long ago. I rose again, and the anger stayed."
  Death: "I have carried this anger long enough. Let it end with me."
- **The Glacier Bear** — phase 1 greeting: "I wintered in this pass once. The Rift made the
  winter stay." Phase 1 death: "The cold has not finished with me yet." Phase 2 rise (big text
  `The Winter Returns`): "The cold kept me alive. It will not let me fall." Phase 2 death:
  "The winter is finally over for me. I can rest."
- **The Snow Guardian** — greeting: "I was built to guard this door. My builder never came
  back." Death: "I have guarded this door long enough. Now I can rest."
- **The Copper Timekeeper** — greeting: "The city that built me is gone. I still keep its
  hours." Death: "The last hour has struck. I can stop counting now."
- **The Rootkeeper** — greeting: "The things buried here are older than the Dragon's seal. I
  keep them buried." Death: "What I kept buried will sleep again. My watch is over."

### Files updated

- Six profile files in `src/bosses/session_d/`: `TITLE`, phase names/lines, advancement titles
  and descriptions, file header comments, and the two piglins' gear display names/lore (flavor
  text only; stats and slots unchanged). `boss.rs`: generic offhand lore text.
- `LORE.md`: all six entries rewritten to match the new names and lore, each pull-quote one of
  the boss's new in-game lines.
- `README.md`: six names, italic advancement titles and blurbs.
- `docs/BOSSES.md`: six headings and the advancement list.
- `PROGRESS_D.md`: this section and the active name references above.

### Checks

- `cargo test --lib`: passed (62/62 on current main).
- `cargo horizon-mod build --wasm`: succeeded; the build's automatic `[wasm]` update was
  reverted.
- `cargo horizon-mod check`: passed on the rebuilt wasm before reverting the `[wasm]` sha.


## 0.2.4 one canonical name per boss (Session D, branch `session-d-single-name`)

The boss's displayed name and its advancement (which `/boss` and the rite page show) are now the
same string everywhere. Each Session D boss has one canonical name; its advancement `title` is
now that name (key, icon, tier, description, encounter and rite unchanged):

| Mob | Canonical name (TITLE, all phases, advancement title, docs) |
| --- | --- |
| Piglin | **The Hoardkeeper** |
| Zombified Piglin | **The Wrathful Dead** |
| Polar Bear | **The Glacier Bear** (both phases) |
| Snow Golem | **The Snow Guardian** |
| Copper Golem | **The Copper Timekeeper** |
| Sniffer | **The Rootkeeper** |

- Six profile files: advancement `title` now uses `TITLE`. Phase names already use the same
  canonical name (`The Glacier Bear` for both phases); `phase.speaker(profile.title)` and
  `phases::apply_name` use `phase.name`, which old config files now refresh through the shared
  `common::phases::TEXT_REVISION` fix on main (`9c83968`, untouched here).
- `README.md`: duplicate italic advancement titles removed where they matched the bold name.
- `docs/BOSSES.md`: advancement list now shows the canonical names; headings were already
  canonical.
- `LORE.md`: headings were already canonical; no change.
- `PROGRESS_D.md`: this section.

Checks: `cargo test --lib` 63/63 passed; `cargo horizon-mod build --wasm` succeeded; `cargo horizon-mod check` passed on the rebuilt wasm (build `[wasm]` update reverted).
