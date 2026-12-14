# Session E — the Ender Dragon, final boss: progress

Branch `session-e`, worktree `D:\Code\just-another-bosses-e`. Only `src/bosses/ender_dragon/`
is mine; shared edits are listed at the bottom and in `AGENT_COMMS.md`.

## Status — complete

Session E is finished and merged into `main` (release 0.2.0, draft). The Ender Dragon is built
in `src/bosses/ender_dragon/`: 3 phases (20/35/45 of `health_scale` 6.0, 1200 effective HP),
in-place transitions with rekindled end crystals, ten abilities each with its own cue
(Void Cascade, Wing Gale, Ender Storm, Breath of the End, Crystal Lance, Skyhammer, Starless
Barrage, Turning Eye, Skyfall, The Yielding), the defeat finale, dialog, the **The Last Flight**
advancement (last in the tab) and `/boss` entry, its config file (`ender_dragon.toml`), and its
docs and lore. All stages 0–9 below are done; the table under "Inventory" is what existed
*before* the session started.

## Inventory before Session E (historical snapshot, from origin/main 02bb974)

| Item | State |
| --- | --- |
| Dragon boss code | **missing** |
| Advancement | **planned only**: `ENDER_DRAGON` const in `src/bosses/mod.rs` (key `ender_dragon`, "The Last Flight", "Grant the last guardian its rest", dragon head icon, `Tier::FinalBoss`, `Lingering`) |
| `/boss` chest GUI | listed through that const (no separate registration) |
| Config file | none (`ender_dragon.toml` to add) |
| Lore | the Dragon's Vigil is already in `LORE.md`; no boss entry yet |

## Design

### Phases (in place, one entity)
The dragon must never really die before its last phase: its vanilla death runs the fight's
`setDragonKilled` (exit portal, egg, XP). So phases are **in place**:
- `[boss] health_scale = 6.0` (dragon base 200 HP -> ~1200 effective, above the Wither's
  3 x 300 = 900; documented in the config, no max-health change). Shares 20 / 35 / 45.
- A phase ends at ~0.5 HP. The damage hook caps the last hits so a phase cannot be overdrawn
  into a real death (the cap is a shared `lib.rs` line, see below).
- Transition: 7-9 s (jittered), invulnerable, dragon perched/hovering above the fountain,
  cinematic FX, phase title + line. Then health refills via NBT (`Health`), phase tag advances,
  scale refreshes. Phase names in chat: Ender Dragon -> "The Vigil Kept" -> "The Last Flight".
- Final phase's real death: vanilla beams/XP/portal/egg kept; our defeat FX + last line + the
  advancement (fair death only, never `/kill`/void).

### Flight
No competing AI: the vanilla dragon phase manager is read (`DragonRef::phase`) and steered with
`set_phase` (HoldingPattern / Hover / Takeoff / ChargingPlayer) when an ability needs it.
Abilities are world effects around the dragon and the players, so they read wherever it flies.

### Abilities (9)
| Ability | First in | Kind | Notes |
| --- | --- | --- | --- |
| Void Cascade | P1 (teased) | Soul | rings around players, falling void shards |
| Wing Gale | P2 | Physical | radial beat of the wings, knockback |
| Ender Storm | P2 below 50% | Soul | three marked lanes, void columns in sequence |
| Breath of the End | P2 below 50% | Soul | lasting cone on the ground, re-hits slowly |
| Crystal Lance | P2 below 50% | Soul | lances from the ground under the dragon to each player |
| Skyhammer | P3 | Physical | marked dive onto a spot, shockwave |
| The Yielding | P3 below 50%, once | - | it stops, lands and offers its heart: x2 damage for 7 s |
| Starless Barrage | P3 | Soul | shard rain sweeping with the dragon |
| Turning Eye | P3 | Soul | rotating beam from the fountain, sweep 360 |
| Skyfall | P3 at 50%, long cooldown | Soul | arena-wide shockwave with a safe ring |

Phase 2 above 50% of its own bar: Void Cascade, Wing Gale; below: + Ender Storm, Crystal
Lance, Breath.
Phase 3: full kit, fastest cadence, chains, Skyfall as the climax.

### Crystals
Each phase transition summons 2 (P2) / 4 (P3) end crystals in a ring above the fountain, tagged
helpers, beaming and healing the dragon (own beam + `merge_nbt` Health) until shot down. Removed
on phase change and in `clean_up`. The vanilla 4-crystal respawn is untouched.

### Stats (documented in `ender_dragon.toml`)
- Max health: vanilla 200 (never raised).
- Effective health: 1200 at one player (`health_scale` 6.0), +12.5% per extra, cap 6.
- Armor: none. Gear: none. Size: unchanged (part hitboxes do not follow `scale`).
- Damage: Soul 8-15, Physical 12-16, per ability, tuned below "one-shot" and above the Wither.

## Stages

- [x] 0. Plan, `PROGRESS_E.md`, `AGENT_COMMS.md` entry — commit
- [x] 1. Base hooks and stats: module, registry, config, phase skeleton, in-place transitions,
      damage cap/death hold, crystal anchors, first-tick load, clean_up
- [x] 2. Phase 1: Void Cascade
- [x] 3. Phase 2: Wing Gale, Ender Storm, Breath of the End
- [x] 4. Phase 3: Skyhammer, Crystal Lance, Starless Barrage, Turning Eye, Skyfall
- [x] 5. Transitions: final cinematic (display animation, particles, sounds, shake)
- [x] 6. Dialog: fight start, phase starts, final death
- [x] 7. Defeat sequence
- [x] 8. Advancement and chest GUI (module const, same last slot)
- [x] 9. Docs: `docs/BOSSES.md`, `LORE.md` entry, README summary if needed

## Shared-file edits (minimal, append-only)
- `bosses/mod.rs`: mod/create/advancement/config lines; `ENDER_DRAGON` const replaced by
  `ender_dragon::ADVANCEMENT` in the same (last) slot.
- `lib.rs`: `bosses::ender_dragon::register(r)`; `holds_death` in `living_death`;
  `clamp_damage` in `living_damage_pre`; `note_damage` in `living_damage_post`.
- Nothing else outside `src/bosses/ender_dragon/` and this file.
