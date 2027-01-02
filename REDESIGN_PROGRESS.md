# Boss redesign — live progress (resume state)

> Updated 2026-12-21. If work stops (crash, reboot, new session), read this file first,
> then `docs/REDESIGN.md` (master plan + per-boss table) and the per-engineer notes.

## Where things live

| Item | Location |
| --- | --- |
| Main repo | `D:\Code\just-another-bosses` (branch `main`) |
| S1 worktree | `D:\Code\jab-s1` (branch `redesign/s1`) |
| S2 worktree | `D:\Code\jab-s2` (branch `redesign/s2`) |
| S3 worktree | `D:\Code\jab-s3` (branch `redesign/s3`) |
| Pinned Horizon SDK | real copy in each worktree's `.horizon/sdk` (restore with `cp -r .horizon <worktree>/`) |
| Tools | `D:\Tool` (cargo/rustup in `D:\Tool\cargo`/`rustup`, python3/graphify in `D:\Tool\venv\Scripts`, easy-horizon in `D:\Tool\bin` — all on PATH; toolchain override 1.99.1) |

Each worktree has `mod.wasm` copied in so `cargo horizon-mod check` works. If a worktree is
recreated: `git worktree add -b redesign/sN D:\Code\jab-sN main`, copy `.horizon` and
`mod.wasm`, run `rustup override set 1.99.1` there.

## Shared commits on `main` (do not redo)

- `db2a437` — master plan `docs/REDESIGN.md` + shared size table `src/common/sizes.rs` wired
  into `common::phases::load_all` (`config/just_another_bosses/sizes.toml`), 78 tests pass.
- `441a37a` — Stray moved to S3.
- `cc03b21` — Wither and Warden removed from scope & size table (keep them original).
- `0fc0697` — `kit: Option<&'static dyn common::kit::Kit>` hook added to neutral and passive
  profiles/brains; all 12 neutral/passive profiles set to `kit: None` until their rework.
  Neutral/passive config text uses `kit.config()` when a kit is present.

Hard rule: **Wither and Warden are not modified** (code, size, config). They are not in the
42-boss redesign scope.

## How the team worked

Manager (main session) owns the plan, shared code (`src/common/**`, registries, `docs/BOSSES.md`,
`README.md`), integration, merge, release. Engineers S1/S2/S3 each own their boss folders only
in their own worktree, commit one boss per commit, run `cargo horizon-mod check` +
`cargo test --lib` before the next boss, never push or touch `main`.

If engineers are gone (new session): spawn a fresh engineer per worktree with the role brief
(`CLAUDE.md`, `LORE.md`, `docs/REDESIGN.md`, their `docs/REDESIGN_S*.md`, full brief from
REDESIGN.md), tell it the worktree path, and have it continue the next tranche from the
status table below. Commits so far are safe on the branches; dirty files in a worktree mean
that boss was mid-flight (inspect with `git -C <worktree> status`).

## Progress table (42 bosses; Wither & Warden excluded)

Legend: **done** = committed on its branch; **wip** = in the current tranche (maybe dirty
files in the worktree); **todo** = not started.

### S1 — `D:\Code\jab-s1`, branch `redesign/s1` (notes: `docs/REDESIGN_S1.md`)

| Boss | Status | Commit / note |
| --- | --- | --- |
| witch | done | `3d21abf` — The Brew interrupt, totems? see REDESIGN_S1.md |
| evoker | done | `845fbbe` — Rune Denial, Fang Chase, Totem Leap, Wololo, Fang Ring, Rite Unbound; mob-brain kit + Presence + Prelude + RiteShow |
| ghast | done | `1d20652` — Grief Echo, cover rain, Mourning Pull, Grounded Wail, Sorrow Bloom; mob-brain kit |
| enderman | done | `6f26fa0` — gaze tether, blink strike, pillar cover, rift step, rift bloom (neutral kit) |
| phantom | done | `1c9750e` — sky ambush shadow dive, swoop pass, night echo, perch, wing gale (mob kit) |
| endermite | done | `3e4e723` — pearl gates, blink bite, debt mark, orbit spin, burrow bite (mob kit) |
| vex | done | `4fa83d0` — Untouchable swing windows, phase slash, cross step, latched grudge, wail |
| guardian | done | `85bd8d7` — Watchful Eye shell gate, beam, blinding flash, tail sweep, spike ring, retreat |
| elder_guardian | done | `d76ce6f` — Curse pylons, beam cross, tide push, phantom charge, whirlpool, sweep |
| drowned | done | `c390975` — anchor chain grapple, undertow pull, trident return, bilge burst, barnacle mines (neutral kit) |
| blaze | done (pick S2) | S1 `087c689` and S2 `7d4d320` both did it — prefer S2 `7d4d320` (Cinder Lattice) at merge |
| bogged | done (pick S2) | S1 `2dba58b` and S2 `093a710` both did it — prefer S2 `093a710` at merge |
| breeze | done | S2 `093a710` — Wind Currents launch + landing marks (shared commit with bogged) |
| parched | done (use S1) | S1 `e673fbc` — The Debt homing arrows, bone shards, volley, sun sweep, mirage, arrow hail; S2 was told to discard its parched WIP |

### S2 — `D:\Code\jab-s2`, branch `redesign/s2` (notes: `docs/REDESIGN_S2.md`)

| Boss | Status | Commit / note |
| --- | --- | --- |
| vindicator | done | `5a19628` — The List execution, wall-ricochet axe, Executioner's Stance (variant brain) |
| husk | done | `5af30a0` — Drought moisture clock, grip drag, dune walk, sand tomb; mob-brain kit |
| zombie (Hollow Lord) | done | `03ebe9f` — Court of Echoes, charge, scepter ring, soul pull, sovereign's fall |
| zombie_villager | done | `2b6d0d4` — The Bad Trade emerald gamble, Rot Bargain, Lurch, Plague Cloud |
| skeleton (Bonewright) | done | `6fe58e6` — Endless Quiver stuck arrows, volley, bone shot, knockback shot, wheel |
| wither_skeleton | done | `39a98db` — Gate Oath blighted line, Cinder Wave, Black Flame, Gate Slam |
| hoglin | done | `dece47c` — Herd Momentum stampede, tusks shove, gore, toss (mob kit) |
| piglin | done | `b8c3ed8` — The Toll gold economy, Coin Toll, Golden Lanes, Gilded Cage, Debt Chain |
| piglin_brute | done | `1575ef9` — Gilded Crown soak blocks, Reforge, Axe Cyclone, Golden Rush, Crown Guard |
| zombified_piglin | done | `b97f293` — Wrath Meter eruption, Reaping Arc, Frenzy Leap, Grave Miasma |
| zoglin | done | `0fcde0b` — Wall Runner charge + wall daze, Wall Bounce, Tusks, Trample |
| ravager | done | `bb6e650` — Shatterfloor hazard tiles, Rampage Stomp, Gore, Roar, Leap (mini, variant) |
| iron_golem | done | `476b9fd` — Ironhide plates/armor gates, Shield Wall flank, Fist Slam, Plate Break, Vine Grasp (mini, neutral kit) |
| creaking | done | `8c82aa9` — The Watcher stare-freeze + heart exposure, Stillness Advance, Root Snare, Trunk Slam, Pale Grove (mini, mob kit) |

### S3 — `D:\Code\jab-s3`, branch `redesign/s3` (notes: `docs/REDESIGN_S3.md`)

| Boss | Status | Commit / note |
| --- | --- | --- |
| stray | done | `3bf93bf` — Rime & Freeze, frost shot/ice lance/rime field/snap/watch |
| pillager | done | `535b32b` — The Horn with killable bearers, mark, volley, barrage, powder keg, smoke step |
| spider | done | `becbf3c` — full Web Bridges kit (cuttable anchors, web line drop/stun, snare, pounce, brood sac, web burst) |
| cave_spider | done | `ce88f30` — Venom Brood (venom charges, milk cleanse, egg sacs, ceiling drop, spray) |
| wolf | done | `0d5ab09` — Pack Circle (gaze/wall-backed wolf shadows, howl, pounce, frenzy) |
| silverfish | done | `c8581ef` — Stone Hide (block disguise, strike/flush stagger, dash, crumble, gnaw) |
| slime | done | `9e692d5` — Devour morsel growth, body slam, absorb pull, mire, wave, split |
| magma_cube | done | `f8fdbf1` — Crust & Core hot/crust window, bounce, molten core, eruption, lava pool |
| creeper | done | `0b3f1c3` — The Fuse knockback reset + blast charging, chain blast, shrapnel, last fuse |
| snow_golem | done | `2015bea` — Whiteout blizzard + decoys, volley, ice lance, powder roll, sentinels |
| copper_golem | done | `b6726dd` — Clockwork Storm bell beat, rod grid, arc discharge, magnet pull, hour hand (passive kit) |
| sniffer | done | `29472c2` — Buried Things relic/pod dig, root eruption, ancient stomp, seed pods, primordial wave (passive kit) |
| polar_bear | **wip** | S1 in progress (mini, passive kit — The Long Winter); S3's prior version is on local backup branch `backup/s3-polar-bear` `1110a03` — do NOT merge unless needed |
| ender_dragon | done | `e2f0083` — The Vigil: crystal-linked guard, crystal guard, trimmed pool, 3 phases/finale kept |

## Current state (all 42 bosses complete and merged)

- `redesign/s1`, `redesign/s2`, `redesign/s3` are ALL merged into `main`:
  merges `ff09399` (S3), `b57ceff` (S2), `3d8a776` (S1).
- Controlled merges: S2 versions of blaze/bogged/breeze kept; S1 versions of parched/polar_bear kept.
- `712f84b`: cleaned dead-code warnings; fixed the all-kit mob shield test (76 tests pass).
- Version bumped to 0.3.0 in `Cargo.toml`, `horizon-mod.toml`, `Cargo.lock` (uncommitted until release commit).
- `graphify update .` regenerated `graphify-out/`; local `cargo horizon-mod build --wasm` succeeded (hmod built, also updated `[wasm]` in horizon-mod.toml).
- Wither and Warden verified untouched (`git diff 462c690..HEAD -- src/bosses/wither src/bosses/warden` empty).
- Pending: S3 updating `docs/BOSSES.md` in `jab-s3` (commit on `redesign/s3`); then merge it, commit release, push main + build.

### Merge note (duplicate work)
S1 and S2 both touched blaze & bogged due to a reassignment race. At merge, resolve:
- blaze: keep S2 `7d4d320`; bogged: keep S2 `093a710`; breeze: S2 `093a710`; parched: keep S1 `e673fbc`.
- polar_bear: S1 only (S2 did not touch it); S3's backup `backup/s3-polar-bear` (`1110a03`) is not to be merged.

## Known notes carried forward

- `common::summoned::moves` emits dead-code warnings (`Rain*`, `Shot`, etc.) after stray/pillager
  moved to bespoke moves — trim or allow when integrating.
- Engineers' `docs/REDESIGN_S{1,2,3}.md` contain per-boss attack tables, config sections,
  assumptions and playtest checklists; merge the user-facing parts into `docs/BOSSES.md` at
  integration (respect the "keep it a mystery" rules in `CLAUDE.md`).
- Each engineer ran `cargo horizon-mod check` + `cargo test --lib` per boss; Manager must
  re-run after merge and run `graphify update .`.
- `graphify-out/` is rewritten by the Manager on merge; engineers did not touch it.

## After all 42 are done (release checklist)

1. Merge `redesign/s1`, `redesign/s2`, `redesign/s3` into `main` in `D:\Code\just-another-bosses`
   (resolve conflicts; shared registry changes were on main already).
2. Re-run `cargo horizon-mod check`, `cargo test --lib`, `cargo horizon-mod build --wasm`;
   clean new compiler warnings.
3. Merge `docs/REDESIGN_S*.md` into `docs/BOSSES.md` (and update README/CLAUDE.md only if
   defaults changed), run `graphify update .`.
4. Bump version in `Cargo.toml` + `horizon-mod.toml` (planned 0.3.0) and update
   `README.md` if it carries version text.
5. Commit on `main`, `git push origin main`.
6. Start the build workflow for a new draft: push the release commit to `build`
   (`.github/workflows/build.yml` runs on push to `build`, builds/tests/checks, and creates
   or updates the **draft** GitHub release `v<version>` with the `.hmod`, SHA-256 and graph
   tarball). Do NOT publish the draft.
7. Report per-boss changes, assumptions and the in-game playtesting list (all 42 bosses'
   playtest notes live in `docs/REDESIGN_S{1,2,3}.md`).


## Done — 2026-12-21

- Release 0.3.0 committed (`120e18f`), docs merged (`d71edd4`), pushed to `origin/main` and `origin/build`.
- GitHub workflow run 50837547258 (Build mod) completed **success**; draft release `v0.3.0` created with the `.hmod`, `.sha256` and graph tarball. Draft is NOT published.
- Wither and Warden untouched. All 42 other bosses redesigned.
- Playtesting notes are in `docs/REDESIGN_S1.md`, `docs/REDESIGN_S2.md`, `docs/REDESIGN_S3.md`.

## Done — 2026-12-27 (0.5.0)

- **Phase-2 plain-mob bug fixed:** the false end raised the next phase with only its phase tag;
  `is_marked` for variants, mobs, zombie and skeleton now accept a phase tag (`phases::is_marked`),
  so the risen phase is tracked as the boss (scaled, geared, named), never a one-shot vanilla mob.
- **Undead sun-shield:** carved pumpkins for all undead bosses except the zombie (zombie head).
- **Every boss has its own rite show and second-wind rise:** 42 bosses (Wither and Warden
  untouched) now bring bespoke `RiteShow` and `Prelude` (variants via `RiteSpec::show` +
  `Brain::transition`; neutral/passive via `Kit::rite`/`Kit::prelude` now wired into their rites;
  zombie/skeleton bespoke). Test `bosses::bespoke_tests::every_boss_has_its_own_rite_and_rise`
  fails if any boss falls back to the shared ring ritual or `RiftRise`.
- **Shared:** every shared brain honours `Attack::shields()` (invulnerability + held scaling);
  `Brain::hold()`; `common::rite::advance_show` shared by all RiteShow callers.
- **Rotting Villager:** plays the Lava Chicken disc to nearby players (restarts each phase, cut on
  end), 157 BPM beat clock (157.0 default, configurable), Speed II, every move starts on a beat,
  `.4 s` recovery and faster cadence; own Stall Rises / Stall Reopens shows.
- **Vindicator:** new set-piece **The Sentence** — once per phase at 62% health, three strikeable
  crimson writs hover around him while he is untouchable; break all three to reel him (64 ticks).
- **Magic circles (`common::magic`):** every boss has its own `CircleStyle` (palette, star
  polygon, rune band, spokes, spin, display glyphs and mote item). All rites and phase rises
  stage the boss's particle circle (`MagicCircle`, with `OPEN`/`FADE` scores), a flat rune
  `text_display` ring with orbiting item motes (`Sigil`) and a `CAST` chord on arrival; the
  Vindicator's Sentence and the Villager's Lava Chicken beats draw their circles mid-fight too.
- Version 0.5.0; `docs/BOSSES.md` and `CLAUDE.md` updated; graph refreshed; pushed `main` + `build`.

## Done — 2026-12-27 (0.6.0)

- **Large magic circles:** `magic::radius(key)` sizes every boss's circle from its size-table
  height (7.5–12.5 blocks of radius: 15–25 across), denser particle drawing, used by all rites,
  rises, the Vindicator's Sentence and the Greedy Villager.
- **The Greedy Villager (was Rotting Villager, zombie villager):** now a normal `minecraft:villager`,
  still plays Lava Chicken to nearby players; **Speed V**; new player-like moves — **Ender Pearl**
  (blinks, twice in phase 2), **Build Up** (places real oak planks: towers up or raises a 3×2
  wall; every block restored in brain cleanup) and **Golden Apple** (heals 6 + Absorption +
  Regeneration unless interrupted). Same rite/rise.
- **Roster hide (Wither and Warden untouched):** `health::Scaling::tick` ×1.35 health, floor 700
  effective HP per player, ×1.25 extra for kinds a damage enchant targets (Smite: undead; Bane:
  arthropods; Impaling: drowned/guardians); `health::boss_hide` adds +7/+3 armor/toughness to
  light hides and +4/+2 to heavy ones (capped). Tuned against Sharpness V, Smite V, Bane V and
  Impaling V math; applied in variant, mob, neutral, passive, zombie and skeleton armor sites.
- **Phase 2 is a full escalation:** shared brains use the whole kit from the start of phase 2
  (no above-half `half_pool` gate), neutral phase 2 fights enraged throughout, and all variant
  brains unlock their below-half extras (`low = phase > 0`) from the first breath of phase 2.
- **Gimmick pressure/failure:**
  - Vindicator Sentence timeout: verdict ring warns for 1.5 s, then the sentence is carried out —
    9 Soul blast in 8 blocks, heals 12% health + Speed II, short breath (no reel).
  - Witch: vanilla healing-potion self-heal rolled back; The Brew sips ~1.4 health every 0.5 s
    while channeled undisturbed.
  - Elder Guardian: curse heals 1.5% max health per standing pylon each second.
  - Magma Cube: hot shell heals 2% max health a second until cooled.
- Version 0.6.0; docs updated; graph refreshed; pushed main + build.

## 0.6.0 addendum (2026-12-27)

- **Ravager:** new phase-2-only **Unstoppable Charge**: warning sound + locked 20-block lane,
  charges unstoppably smashing breakable blocks (no drops), stops at 20 blocks or in front of an
  unbreakable/container block, stuns 2.8 s with `entity.ravager.stunned` and dizzy motes. Phase 1
  no longer skips 45% of its turns.

- **Ability audit (all bosses except Wither/Warden):** static pass over every `Attack::tick`
  (state machines, early returns, loops, strike waits, shields). No other permanent lock found;
  Creaking's stare freeze is its intended Watcher gimmick. Added a global watchdog:
  `common::boss::ATTACK_WATCHDOG` (1200 ticks) force-ends and cleans up any attack that overruns
  in variant, mob, neutral, passive, zombie and skeleton brains, so no ability can lock a fight.
- **Creaking:** the stare freeze is gone — it moves and attacks at all times; looking at it only
  opens its heart to full damage in phase 1 (unobserved still soaks half).
- **Greedy Villager single phase:** one phase at 100% health; the second-wind moves (Rot Feast,
  two pearl hops, the below-half extras and faster rhythm) are merged into phase 1.

## 0.6.2 (2026-12-28)

- **Greedy Villager:** the golden apple bite now spoils on any health loss, not a 0.6 drop;
  a poison tick (scaled to ~0.03 health) counts. Docs updated.

## 0.6.3 (2026-12-28)

- **All bosses past the simulation distance:** while a player is within 256 blocks, every
  tracked boss holds a transient chunk ticket on its current chunk and a matching activation
  range, so it keeps ticking and fighting when the chunk would otherwise sleep. Targets beyond
  256 blocks are dropped, so a boss never chases someone a thousand blocks away.

## 0.6.4 (2026-12-28)

- **Simulation-distance guard trimmed:** the vigil checks five times a second instead of every
  tick, only tickets a chunk that is not already entity ticking (normal nearby fights force no
  chunks), and only within bow reach (128 blocks). The 256-block activation range and target
  leash stay.

## 0.6.5 (2027-01-02)

- **Boss wins recover instead of sticking at 0:** killing a boss now records the win even when its
  advancement was already earned (and skips the command then, so the "already granted" message is
  gone). On login, desynced saves are reconciled once from the advancement into the saved win
  record (and missing advancements are granted back), then marked with
  `just_another_bosses.migrated` so later logins skip the check. A boss still only ever grants its
  Souls Power share once.
