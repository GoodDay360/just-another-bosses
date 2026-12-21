# Boss redesign — S2 (melee / brute / undead)

Owner: S2 · worktree `D:\Code\jab-s2`, branch `redesign/s2`.
Only `src/bosses/<boss>/` and this file are edited here. Shared files (`src/common/**`, registries,
`docs/BOSSES.md`, `README.md`) are for the Manager to merge.

## Master plan (first tranche: Vindicator, Husk, Zombie)

| Boss | Fantasy | Fight identity | Tier (height, scale) | Signature mechanic (unique) | Attacks | Weakness | Prep |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Vindicator — The Last Vindicator | Last servant of a fallen house | Pure melee read-and-punish duel | Humanoid duelist (3.5, 1.79) | **The List**: brands one player; the next Verdict Cleave is a 3-cut execution on that player, ending in a held lane cut | Verdict Cleave (2-cut combo with quick/held second and optional overhead branch; 3-cut execution with the held Verdict), Named Mark, Axe Throw (wall ricochet), Executioner's Stance (second wind) | Bait the held cut; shield the Verdict (longest stagger); stay out of walls for Axe Throw | Shield, blocks, open ground |
| Husk — Dune Husk | Desert debt-collector | Attrition under a thirst clock | Humanoid duelist (3.1, 1.59) | **Drought**: a per-player moisture meter; hits and the open sky drain it, at zero you slow; water and shade refill it | Dry Cleave, Withering Grip (drags into a follow-up cleave), Dune Walk (rides an erupting sand wave along a lane), Sand Tomb (second wind, quicksand pits) | Hydrate in water or shade (the action bar shows moisture); don't trade; milk clears the slow of zero | Water bucket, milk, shade/water |
| Zombie — The Hollow Lord | First lord who stole from the Rift | Court duel with mirror copies | Large knight (4.5, 2.31) | **Court of Echoes**: calls spectral courtiers that mimic his next blows a beat later (crimson = the Lord's true tell, pale teal = echoes); strike him while he calls them to shatter the court | Court Charge (lane charge + crash), Hollow Scepter (double ring slam), Soul Pull (cover breaks the pull, then burst), Audience (court call), Sovereign's Fall (half-health transition) | Interrupt the Audience; read the crimson tell, not the teal echoes; break line of sight for Soul Pull | AoE, shield, cover |

Duplicate check against `docs/REDESIGN.md`: no boss in this tranche shares a signature with another (List vs.
Drought vs. Court of Echoes), and none reuses the removed templates (no orbit band, no closing cage, no
generic adds). Attack shapes differ: Vindicator = arcs/lanes + wall-ricochet, Husk = moisture clock + lane
wave + pit zones, Zombie = mirrored-damage echoes + pull/burst + rings.

---

## Vindicator — The Last Vindicator (pilot, done)

**Identity.** A duelist in household iron, 3.5 blocks tall, still working through a dead house's list of
names. No adds, no projectile barrage: every hit is his axe, read and answered. His palette is dried blood
crimson (`#8E1B1B`) while a danger can still follow, pale gold (`#FFE7C2`) once it locks, and a glowing
crimson phantom axe (`#B01818`) for the held cuts. His audio signature is the house bell and iron: the
booking bell (`block.bell.resonate`), steel (`item.armor.equip_iron`, `entity.vindicator.*`), anvil weight
(`block.anvil.*`, `item.mace.smash_ground_heavy`) and the low horn (`item.goat_horn.sound.0`) for the turn.

**The List (signature).** `Named Mark` (22–30 ticks wind-up) brands one player: a glowing name-tag hangs
over their head, a crimson ring follows their feet, the named player gets an action bar line, and a
`tellraw` line. The next `Verdict Cleave` becomes the **execution** on that player:
1. tracking arc (crimson → pale gold, 8-tick lock),
2. second arc, quick or held (varied timing),
3. **the Verdict**: a 9-block lane (3.5× bulk) wound up 22–30 ticks (35% held 10–20 ticks longer), the
   phantom axe overhead growing at lock. It hits once, physical 17, blockable.
- **Hit**: the name is crossed off and he recovers normally (~1.6 s opening).
- **Dodged**: the axe plants in the ground — 52 ticks (2.6 s) extra stumble, plus the opening.
- **Blocked (facing shield)**: the axe rebounds — 70 ticks (3.5 s) stagger, plus the opening.
- In multiplayer only the named player is hunted by the sequence; everyone else is safe unless standing in
  the drawn zone (the zone drawn is exactly the zone that hurts). A name lapses after 14 s.

**Attacks and config sections** (`config/just_another_bosses/vindicator.toml`):
- `[cleave]` `damage = 12`, `overhead_damage = 14`, `verdict_damage = 17`. Regular combo: arc (4.3-block
  reach, 120°), second arc quick (8–12) or held (16–22) 30% of the time, optional overhead branch (30%) on
  a 5.4-block lane. All physical, blockable.
- `[named_mark]` `list_seconds = 14`.
- `[axe_throw]` `damage = 13`, `bounces = 2`. The whole ricochet path off solid walls is traced and drawn
  before the throw, then the axe flies exactly along it (9 blocks × bulk max leg, 0.9 blocks/tick),
  hitting anyone in its 0.55×bulk half-width as it passes, then returns to his hand. Walls and corners are
  the arena piece.
- `[stance]` `guard_ticks = 44`, `counter_damage = 15`, `rebuke_damage = 13` (second wind only, below 50%).
  Guard ring at his feet. Hitting him during the guard triggers a 10-tick full-turn disc cut (radius
  4.5 blocks). Not hitting him lets the guard run out into a held 12-tick lane cut and a 38-tick stumble.
- Second wind (≤50% health): stance unlocks, cadence speeds up (1.35×), the crimson turn swell plays.

**Weakness / counterplay.** Read the tint and the bell: crimson is still tracking, pale gold cannot move.
Roll or sidestep the Verdict; if you have a shield, block it facing the boss for the longest stagger.
Fight in the open for Axe Throw — corners and walls bounce the axe back across you. Don't swing into
Executioner's Stance; step back and punish the rebuke's stumble.

**Preparation.** Shield (turns the Verdict and axes; best punish window), blocks/cover to break line of
sight on Axe Throw, open ground away from corners.

**Clean-up.** Every prop (phantom axe, name-tag brand) is spawned through `Prop::spawn` (tracked helper)
and removed on attack end/`clean_up` and `Brain::clean`; the List state is in-memory on the brain.

**Assumptions.** Ability count is 4 (the table's working set); the old guard summons, falling axes and
quake were folded into the combo, the execution and the stance to remove generic adds and duplicate shapes
(per the duplicate audit). Walk/knockback of the boss itself stays vanilla-paused during attacks (shared
`Variant` brain).

**Needs in-game playtesting.** Reach numbers at scale 1.79 (arc 4.3, lane 9.0, stance disc 4.5) vs. player
reach; stagger lengths (52 / 70 / 38 ticks) vs. DPS; `AxeThrow` bounce readability in low ceilings and
corners; whether the mark → execution gap (1.6 s recovery) feels fair; audio mix of bell vs. ambient.

---

## Husk — Dune Husk (in progress)

_(filled in when built)_

---

## Zombie — The Hollow Lord (in progress)

_(filled in when built)_
