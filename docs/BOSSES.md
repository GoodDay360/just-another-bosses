# Bosses: every ability

> **Spoilers.** This page explains every boss's moveset. If you'd rather learn them the hard
> way, close it now.

Numbers are the defaults. Server owners can change all of them in
`config/just_another_bosses/<boss>.toml`.

## Session A: hostile mob bosses

These are boss versions of ordinary hostile mobs. Their health is the Zombie's ~500 effective
HP baseline (a mini-boss the Wither's ~900), adjusted down for mobs whose vanilla body is
already large. Every one has a configurable chance to be the boss when the world spawns it.
Most roll only for world spawning (spawners, summons and conversions do not count); the
Endermite, Bogged, Breeze, Parched, Phantom, Evoker, Elder Guardian and Creaking also roll for
the other ways their mob enters the world (pearls, trial spawners, insomnia, raids, monuments and
creaking hearts). Each also has a deterministic **rite**, so a fight can be called on purpose:
the same 3x3 shape every time, with a themed block and offering. Lay the eight blocks flat
around the center, then drop the offering into the middle; `/boss` draws the exact pattern.
Above half health each normal boss uses a smaller subset of its kit on a slower cadence; below
half it uses everything, faster, with a short enrage. A mini-boss's first phase has 25% of the
fight and only a few moves; its second rises after a jittered transition with the rest. Every
attack is marked on the ground before it lands. A raised shield facing a physical blow blocks the
hits noted below: no damage is dealt and the shield wears. All numbers below are defaults and
live in the boss's config file.

| Boss | Rite blocks (8) | Offering |
| --- | --- | --- |
| Blaze | magma blocks | 8 blaze powder |
| Bogged | moss blocks | 8 brown mushrooms |
| Breeze | tuff bricks | 4 wind charges |
| Creaking | pale oak logs | 4 resin bricks |
| Creeper | mossy cobblestone | 4 gunpowder |
| Elder Guardian | prismarine bricks | 4 prismarine shards |
| Endermite | obsidian | 4 ender pearls |
| Evoker | dark oak logs | 8 emeralds |
| Ghast | nether bricks | 4 ghast tears |
| Guardian | prismarine | 4 prismarine shards |
| Hoglin | crimson stems | 8 crimson fungi |
| Husk | cut sandstone | 8 sand |
| Magma Cube | blackstone | 4 magma cream |
| Parched | smooth sandstone | 4 bones |
| Phantom | cobbled deepslate | 4 phantom membranes |

### Blaze: The Cinder Sovereign
- **Health:** 25× a Blaze (500 effective HP). **Armor:** 2. **Size:** 2×. **Gear:** none.
- **Spawn:** 3% of world-spawned Blazes. Fireproof.
- **Cinder Nova:** a 6-block ring, 34-tick wind-up, orange for the last 10; 10 soul damage.
- **Ember Volley:** 4 ember shots, 8 ticks apart; 6 soul each.
- **Flame Column:** 3 marked columns fall from 24 blocks; 12 soul each.
- **Inferno Spin:** an 8-block edge expands out from it; 8 soul, jump or step out.
- **Cinder Step:** a 12-block fire dash; 8 soul on the path, 10 at the crash.
- Above half health it opens with Cinder Nova and Ember Volley only.

### Bogged: The Mirebound
- **Health:** 30× a Bogged (480 effective HP). **Armor:** chainmail over 1 hide. **Size:** 2×.
- **Gear:** waterlogged chain coif, byrnie, greaves and boots (Protection II); the bow
  **The Fen's Answer** (Power III, Punch I, Unbreaking II).
- **Spawn:** 5% of Bogged entering the world (world spawn or trial spawner).
- **Mire Volley:** 3 arrows, 5 physical each — a raised shield facing it blocks it.
- **Spore Bloom:** a 6-block poison cloud, 5 s.
- **Bog Grasp:** drags everything within 7 blocks in.
- **Rot Fan:** 5 arrows in a fast fan, 6 physical each — a raised shield facing it blocks it.
- **Fen Shroud:** 5 s of slowness in a 5-block cloud.
- Above half health: Mire Volley and Spore Bloom.

### Breeze: The Hollow Gale
- **Health:** 16× a Breeze (480 effective HP). **Armor:** 2. **Size:** 1.8×. **Gear:** none.
- **Spawn:** 8% of Breezes entering the world (trial spawner or summon).
- **Wind Burst:** a 5-block burst, 8 physical.
- **Gale Leap:** 2 marked landings from 20 blocks up, 9 physical each.
- **Vortex:** drags everything within 7 blocks toward it.
- **Cyclone Arcs:** a 14-block line, 7 physical — a raised shield facing it blocks it.
- **Tempest:** a 9-block edge expands; 6 physical, jump or leave.
- Above half health: Wind Burst and Gale Leap.

### Creaking: The Heartless Wood (mini-boss)
- **Health:** 900 effective HP; 25% in phase 1, 75% in phase 2.
- **Armor:** 6, toughness 3. **Size:** 2.2× then 2.4×. **Gear:** none.
- **Spawn:** 50% of Creakings entering the world (a natural spawn or a creaking heart); it is
  summoned without a heart link so it can be hurt, and the heart is a display, not a block.
- **Phase 1:** Root Snare (slowness II in a 6-block ring) and Pale Stare (blindness), plus its
  vanilla attacks.
- **Transition:** about 6 s plus up to 2 s of jitter; the heart's icon pieces converge and the
  wood rises again.
- **Phase 2:** above half health it uses Heartless Charge (a 14-block dash, 10 along the lane —
  a raised shield facing it blocks that hit — and 12 at the crash) and Root
  Eruption (3 falls, 11); below half it adds Pale Wail, a 10-block soul wave (9).
- **Death:** the wood goes still.

### Creeper: The Last Fuse
- **Health:** 25× a Creeper (500 effective HP). **Armor:** none. **Size:** 2×. **Gear:** none.
- **Spawn:** 2% of world-spawned Creepers. Its vanilla fuse is held at zero; it never
  self-destructs.
- **Blast Ring:** a 7-block ring, 40-tick wind-up, 18 physical.
- **Fuse Charge:** a short dash into a 20-damage blast; 8 physical on the path — a raised shield
  facing it blocks the path hit.
- **Cluster Fuse:** 3 marked TNT falls, 10 physical each.
- **Shock Line:** a 16-block line of blasts, 10 physical.
- **Charged Core:** a 10-block electric edge; 12 physical, jump or leave.
- Above half health: Blast Ring and Fuse Charge.

### Elder Guardian: Tyrant of the Deep (mini-boss)
- **Health:** 12× an Elder Guardian (960 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 10, toughness 4. **Size:** 2.2× then 2.4×. **Gear:** none. Water breathing.
- **Spawn:** 50% of Elder Guardians entering the world (monument or summon). **Advancement:**
  Tyrant of the Deep.
- **Phase 1:** Tide Pull and Prismarine Lance (a 16-block line, 9 soul), plus its vanilla beam.
- **Transition:** about 5 s plus up to 2 s of jitter.
- **Phase 2:** above half health it uses Prismarine Lance and Whirlpool (an expanding 9-block
  edge, 7 soul); below half it adds Guardian Call (2 guardians), Laser Sweep (an 18-block line,
  8 soul) and Abyssal Wave (a 12-block edge, 9 soul).
- **Death:** the deep falls silent.

### Endermite: The Pearl's Debt
- **Health:** 60× an Endermite (480 effective HP). **Armor:** 2. **Size:** 1.2× (small).
- **Gear:** none. **Spawn:** 35% of endermites from thrown pearls or summons, not just world
  spawns.
- **Burrow:** 3 marked strikes, 8 physical each.
- **Blink Bite:** a 6-block blink and bite, 7 on the path — a raised shield facing it blocks
  that hit — and 9 at the end.
- **Chitin Rush:** 2 pulses of a 3.5-block burst, 6 physical.
- **Brood:** 3 endermites.
- **Molt:** 4 s of nausea in a 5-block cloud.
- Above half health: Burrow and Blink Bite.

### Evoker: The Rite Unspoken (mini-boss)
- **Health:** 40× an Evoker (960 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 8, toughness 4. **Size:** 1.9× then 2×.
- **Gear:** a **Riftwood Staff** (blaze rod) and **The Rite's Promise** (totem of undying) in
  the offhand; no armor.
- **Spawn:** 40% of Evokers entering the world (mansion, raid or summon).
- **Phase 1:** Fang Line and its vanilla fangs.
- **Transition:** about 5 s plus up to 2 s of jitter.
- **Phase 2:** above half health it uses Fang Line, Fang Cage (4 falls, 12) and Rift Bolt
  (3 soul shots, 9); below half it adds Vex Swarm (3 vexes), Wololo Pulse (a 9-block soul edge,
  8) and Fang Storm (3 pulses, 9 physical).
- **Death:** the words are spent.

### Ghast: The Weeping Sky
- **Health:** 50× a Ghast (500 effective HP). **Armor:** none. **Size:** 1.4× (a modest bump).
- **Gear:** none. Fireproof. **Spawn:** 5% of world-spawned Ghasts.
- **Fireball Barrage:** 4 fireballs, 9 soul each.
- **Soul Scream:** a 12-block edge, 8 soul; jump or leave.
- **Tear Rain:** 4 marked tears fall from 40 blocks; 8 soul each.
- **Grasp:** drags and lifts everything within 10 blocks.
- **Nether Storm:** 2 pulses of an 8-block ring, 12 soul.
- Above half health: Fireball Barrage and Soul Scream.

### Guardian: The Drowned Watch
- **Health:** 16× a Guardian (480 effective HP). **Armor:** 4, toughness 2. **Size:** 1.8×.
- **Gear:** none. Water breathing. **Spawn:** 3% of world-spawned Guardians.
- **Beam Sweep:** a 14-block line, 7 soul.
- **Spike Ring:** 2 pulses of a 5-block ring, 8 physical.
- **Tide Pull:** drags everything within 7 blocks in.
- **Prismarine Shot:** 3 shots, 6 soul each.
- **Laser Lock:** 3 marked strikes from above, 8 soul each.
- Above half health: Beam Sweep and Spike Ring.

### Hoglin: The Blooded Herd
- **Health:** 12× a Hoglin (480 effective HP). **Armor:** 8, toughness 4. **Size:** 2.2×.
- **Gear:** none. Fireproof. **Spawn:** 5% of world-spawned Hoglins.
- **Tusk Charge:** a 16-block dash, 12 on the path — a raised shield facing it blocks that hit —
  and 14 at the crash.
- **Stampede:** 2 hoglins.
- **Gore:** 2 pulses of a 4-block ring, 10 physical.
- **Bellow:** a 9-block edge, 8 physical.
- **Earthshaker:** 2 marked falls, 14 physical each.
- Above half health: Tusk Charge and Stampede.

### Husk: The Thirst That Remains
- **Health:** 25× a Husk (500 effective HP). **Armor:** 2 hide + 7 leather (9 total), toughness 1.
- **Size:** 2×. **Gear:** sand-dyed leather helm, coat, legs and boots (Protection II) and the
  sword **The Last Drought** (Sharpness III, Knockback I).
- **Spawn:** 3% of world-spawned Husks.
- **Sandstorm:** 5 s of blindness in a 7-block cloud.
- **Burrow Strike:** 3 marked strikes, 9 physical each.
- **Dry Grasp:** drags everything within 7 blocks in.
- **Relentless Advance:** a 12-block dash, 8 on the path — a raised shield facing it blocks that
  hit — and 10 at the crash.
- **Desiccation:** 6 s of hunger in a 6-block cloud.
- Above half health: Sandstorm and Burrow Strike.

### Magma Cube: The Molten Heart
- **Health:** 120× its small body (480 effective HP). **Armor:** 4, toughness 2. **Size:** 2.5×.
- **Gear:** none. Fireproof. **Spawn:** 5% of world-spawned Magma Cubes.
- **Lava Leap:** 2 marked landings, 12 soul each.
- **Split:** 2 smaller magma cubes.
- **Molten Wave:** a 9-block edge, 9 soul.
- **Eruption:** 3 pulses of a 6-block ring, 11 soul.
- **Core Meltdown:** 5 shots, 8 soul each.
- The body is kept at vanilla size 1 so it never splits into ordinary cubes; its vanilla size
  returns when the fight ends. Above half health: Lava Leap and Split.

### Parched: The Sun's Debt
- **Health:** 25× a Parched (500 effective HP). **Armor:** 2 hide + a golden helm (4 total),
  toughness 1. **Size:** 2×. **Gear:** **Crown of Dust** (golden helmet, Protection II) and
  **The Dry Answer** (bow: Power III, Punch I, Unbreaking II).
- **Spawn:** 5% of Parched entering the world.
- **Withering Volley:** 3 arrows, 6 physical each — a raised shield facing it blocks it.
- **Sand Shroud:** 4 s of blindness in a 6-block cloud.
- **Bone Shards:** a 14-block line, 8 physical — a raised shield facing it blocks it.
- **Heat Haze:** 3 marked strikes, 9 physical each.
- **Dry Rain:** 6 arrows in a fast fan, 5 physical each — a raised shield facing it blocks it.
- **Desiccation:** 5 s of weakness II in a 6-block cloud.
- Above half health: Withering Volley, Sand Shroud and Bone Shards.

### Phantom: The Wings in the Dark
- **Health:** 25× a Phantom (500 effective HP). **Armor:** 2. **Size:** 1.4×.
- **Gear:** none. Fireproof. **Spawn:** 5% of Phantoms entering the world (insomnia or summon).
- **Swoop:** a 14-block dive, 10 on the path — a raised shield facing it blocks that hit — and 12
  at the crash.
- **Screech:** a 10-block edge, 7 soul.
- **Nightmare:** 2 phantoms.
- **Talon Storm:** 3 marked dives, 9 physical each.
- **Fade:** 3 s of blindness in a 7-block cloud.
- **Midnight Hunt:** 2 pulses of a 5-block ring, 11 physical.
- Above half health: Swoop, Screech and Talon Storm.

## Session B: hostile mob bosses

Boss versions of the mobs the rest of the roster left. None of these rolls on a natural spawn:
each is called at a rite, a 3×3 block pattern laid flat on the ground with an offering dropped at
its center. Only the summoned one is a boss; natural mobs of the same kind are left alone. Normal
bosses sit around 360–600 effective HP, mini-bosses 720–850. Every number is a default in
`config/just_another_bosses/<boss>.toml`. Above half health each normal boss keeps to a smaller,
slower kit; below half it uses everything, faster. A mini-boss fights its first 25% of health with
a near-vanilla moveset, then a jittered transition brings the second phase and the rest of its
kit. Every attack is marked on the ground before it lands. A raised shield facing the boss stops
direct physical blows — melee cuts, bites and cleaves, charges along their lane, and the archers'
aimed volleys; area bursts, falling strikes and soul damage are not blocked. Gear is for look and
armour only: it never drops, and it is counted inside the boss's armour stat, never on top of it.

### Piglin Brute: The Gilded Brute (mini-boss)
- **Health:** 16× a Piglin Brute (800 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 16, toughness 4. **Size:** 1.3× then 1.7×.
- **Gear:** gold crown, plate, greaves and sabatons; the golden axe **Goldtooth**.
- **Rite:** 3 gold blocks across the top row, nether bricks elsewhere; offering 1 golden axe.
- **Phase 1:** its vanilla attacks; 35% of picks are Gore Charge (a dash, 14 on the path, 14 at
  the crash; a raised shield facing it blocks it).
- **Transition:** about 5 s, jittered; the gold rings it once and it rises larger.
- **Phase 2:** above half, Gore Charge or Axe Combo (2 cuts, 12 each; a raised shield facing it
  blocks it). Below half it adds Ground
  Slam (an 8-block ring around it, 16), War Cry (a 10-block burst, 8, and speed and strength for
  it), Gold Toss (2 golden axes fall from 24 blocks, 10 each) and calls 2 more brutes.

### Pillager: The Red Hand
- **Health:** 21× a Pillager (504 effective HP). **Armor:** 10, toughness 3. **Size:** 1.25×.
- **Gear:** leather hood, coat and boots over its own rags; the crossbow **The Long Toll**, and a
  quiver display.
- **Rite:** cobblestone at the corners, dark oak logs at the edges; offering 1 crossbow.
- **Volley:** 3 arrows, 6 each; a raised shield facing the Pillager blocks it.
  **Arrow Storm:** 5 arrows, 4 each.
- **Raider's Mark:** a 2.5-block ring under its mark, 12.
- **Firebolt:** 3 waves of 2 bolts, 5 each.
- **Smoke Step:** vanishes 10 blocks back in powder; no damage, it resets the range.
- **The horn:** calls 2 pillagers.
- Above half health: Volley, Raider's Mark and Smoke Step.

### Ravager: The Unyoked (mini-boss)
- **Health:** 8.5× a Ravager (850 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 12, toughness 5. **Size:** 1.15× then 1.35×. **Gear:** none.
- **Rite:** hay at the corners, dark oak logs at the edges; offering 1 saddle.
- **Phase 1:** its vanilla attacks; 35% of picks are Gore Charge (14 on the path, 16 at the
  crash; a raised shield facing it blocks it).
- **Transition:** about 6 s, jittered; the road shakes and it rises larger.
- **Phase 2:** above half, Gore Charge or Leap (a 6-block landing, 14). Below half it adds Quake
  (a 9-block ring around it, 16), Bellow (a 12-block burst, 8) and Tusk Frenzy (3 hits, 12 each;
  a raised shield facing it blocks it), and 2 pillagers ride out with it.

### Shulker: The Sealed Choir
- **Health:** 17× a Shulker (510 effective HP). **Armor:** 14, toughness 4. **Size:** 1.4×.
- **Gear:** none.
- **Rite:** deepslate tiles at the corners, amethyst blocks at the edges; offering 2 ender
  pearls.
- **Homing Barrage:** 4 waves of 2 bullets, 5 each.
- **Shell Bloom:** a 10-block burst, 7.
- **Shell Shards:** 2 rings of shards, 9 each; a raised shield facing it blocks it.
- **Levitation Field:** a marked field, 6 soul damage, and it lifts what it catches.
- **Shell Warp:** closes 7 blocks, no damage; it resets the range.
- Above half health: Homing Barrage, Shell Bloom and Shell Warp.

### Silverfish: The Quiet Swarm
- **Health:** 50× a Silverfish (400 effective HP). **Armor:** 4, toughness 2. **Size:** 1.8×.
- **Gear:** none.
- **Rite:** stone bricks at the corners, mossy stone bricks at the edges; offering 8 stone
  bricks.
- **Burrow:** digs out of sight, marks a 3-block ring, bites for 12 where it comes up.
- **Crawl:** a dash, 10 on the path, 10 at the crash, 5 at the edge; a raised shield facing
  the lane blocks it.
- **Shatter:** a 7-block burst, 6.
- **Gnaw:** 3 bites, 6 each; a raised shield facing it blocks it.
- **Swarm:** calls 5 silverfish.
- Above half health: Burrow and Crawl.

### Slime: The Swallowing Mire
- **Health:** 20 max health x 20 (400 effective HP). **Armor:** 2, toughness 1. **Size:** 3.4×.
- **Gear:** none. Its body is a size-1 slime, so it never splits on death; the size comes from
  scale.
- **Rite:** slime blocks at the corners, moss blocks at the edges; offering 8 slime balls.
- **Quake:** leaps to a marked spot, 14 in a 5-block landing.
- **Gel Nova:** an 8-block burst, 9.
- **Downpour:** 4 waves of 4 falling slime, 6 each.
- **Mire:** a soul ring of 4 blocks, 8; armour does not help, step out.
- **Brood:** splits off 3 small slimes.
- Above half health: Quake and Brood.

### Stray: The Rimebound
- **Health:** 20× a Stray (400 effective HP). **Armor:** 8, toughness 2. **Size:** 1.15×.
- **Gear:** leather hood, coat, wraps and boots; the bow **The Long Watch**, and a quiver display.
- **Rite:** packed ice at the corners, snow blocks at the edges; offering 8 tipped arrows.
- **Hail:** 4 waves of 4 arrows, 6 each; a raised shield facing the Stray blocks it.
- **Frost Mark:** a 3.5-block ring under its mark, 8.
- **Cold Snap:** a 7-block soul burst, 7; armour does not help.
- **The watch:** calls 2 strays.
- Above half health: Hail, Frost Mark and the watch.

### Vex: The Uninvited
- **Health:** 26× a Vex (364 effective HP). **Armor:** 4, toughness 1. **Size:** 2×.
- **Gear:** the iron sword **The Grudge**.
- **Rite:** crying obsidian at the corners, soul lanterns at the edges; offering 8 emeralds.
- **Rush:** a dash, 12 on the path, 10 at the crash; a raised shield facing the lane blocks
  it.
- **Flicker:** marks a 2.5-block ring, vanishes, and slashes for 6 where it appears; a raised
  shield facing it blocks it.
- **Ire:** a 3.5-block soul ring, 7.
- **Wail:** a 7-block soul burst, 7.
- **Brood:** calls 3 vexes.
- Above half health: Rush, Flicker and the brood.

### Vindicator: The Last Order
- **Health:** 25× a Vindicator (600 effective HP). **Armor:** 15, toughness 4. **Size:** 1.35×.
- **Gear:** a full suit of iron plate and the axe **The Verdict**.
- **Rite:** dark oak planks at the corners, cobblestone at the edges; offering 1 iron axe.
- **Cleave:** 3 cuts, 10 each; a raised shield facing it blocks it.
- **Rush:** a dash, 14 on the path, 12 at the crash; a raised shield facing the lane blocks it.
- **Hurl:** throws the axe into a 3-block landing, 10.
- **Quake:** a 7.5-block burst, 10.
- **The household:** calls 2 vindicators.
- Above half health: Cleave, Rush and the household.

### Witch: The Unbound Hex
- **Health:** 16× a Witch (416 effective HP). **Armor:** 6, toughness 2. **Size:** 1.2×.
- **Gear:** the splash potion **The Unbound Brew** and a potion in the off hand, display only.
- **Rite:** 8 nether wart blocks; offering 8 nether wart.
- **Volley:** 4 waves of 4 thrown potions, 5 soul each.
- **Hex:** a 3.5-block soul ring, 6.
- **Brew:** a 7-block soul burst, 6.
- **Vanish:** slips 8 blocks away; no damage, it resets the range.
- **Coven:** calls 2 witches.
- Above half health: Volley, Vanish and the coven.

### Wither Skeleton: The Cinder Oath
- **Health:** 25x a Wither Skeleton (500 effective HP). **Armor:** 12, toughness 3.
  **Size:** 1.25×. Fireproof.
- **Gear:** a chain coif, hauberk, greaves and boots; the stone sword **The Blight**.
- **Rite:** soul sand at the corners, blackstone at the edges; offering a wither skeleton
  skull.
- **Cleave:** 3 cuts, 10 each; a raised shield facing it blocks it.
- **Rush:** a dash, 13 on the path, 11 at the crash; a raised shield facing the lane blocks it.
- **Black Flame:** a 3.5-block soul ring, 8.
- **Roar:** a 7-block soul burst, 8.
- **The burned watch:** calls 2 wither skeletons.
- Above half health: Cleave, Rush and the watch.

### Zoglin: The Fearless (mini-boss)
- **Health:** 18x a Zoglin (720 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 10, toughness 4. **Size:** 1.2× then 1.45x. **Gear:** none. Fireproof.
- **Rite:** crimson stems at the corners, netherrack at the edges; offering 8 rotten flesh.
- **Phase 1:** its vanilla attacks; 40% of picks are Gore Charge (14 on the path, 12 at the
  crash; a raised shield facing it blocks it).
- **Transition:** about 2 s, jittered; it snorts, shakes and rises larger.
- **Phase 2:** Gore Charge (a raised shield facing it blocks it), Leap Gore (a 4.5-block landing,
  14), Slam (a 4-block ring, 12), Tusk Frenzy (3 hits, 10 each; a raised shield facing it blocks
  it) and Bellow (an 8-block burst, 10). It starts slower at full health and presses harder as it
  falls.

### Zombie Villager: The Quiet Plague
- **Health:** 22× a Zombie Villager (440 effective HP). **Armor:** 4, toughness 1.
  **Size:** 1.15×.
- **Gear:** an emerald talisman in the off hand, display only.
- **Rite:** dirt at the corners, gravel at the edges; offering 8 emeralds.
- **Lurch:** a dash, 10 on the path, 9 at the crash; a raised shield facing the lane blocks
  it.
- **Rot:** a 3.5-block soul ring, 6.
- **Plague:** a 7.5-block soul burst, 6.
- **Grave:** 3 hits, 8 each; a raised shield facing it blocks it.
- **The taken:** calls 2 zombie villagers.
- Above half health: Lurch, Rot and the taken.

### Rites and stats at a glance

| Boss | Rite pattern / offering | Stats and gear |
| --- | --- | --- |
| The Gilded Brute (mini) | 3 gold blocks / nether bricks; 1 golden axe | 800 HP, armor 16, 1.3×/1.7×, gold gear + Goldtooth |
| The Red Hand | cobblestone / dark oak logs; 1 crossbow | 504 HP, armor 10, 1.25×, leather + The Long Toll |
| The Unyoked (mini) | hay / dark oak logs; 1 saddle | 850 HP, armor 12, 1.15×/1.35×, no gear |
| The Sealed Choir | deepslate tiles / amethyst blocks; 2 ender pearls | 510 HP, armor 14, 1.4×, no gear |
| The Quiet Swarm | stone bricks / mossy stone bricks; 8 stone bricks | 400 HP, armor 4, 1.8×, no gear |
| The Swallowing Mire | slime blocks / moss blocks; 8 slime balls | 400 HP, armor 2, 3.4×, no gear |
| The Rimebound | packed ice / snow blocks; 8 tipped arrows | 400 HP, armor 8, 1.15×, leather + The Long Watch |
| The Uninvited | crying obsidian / soul lanterns; 8 emeralds | 364 HP, armor 4, 2×, The Grudge |
| The Last Order | dark oak planks / cobblestone; 1 iron axe | 600 HP, armor 15, 1.35×, iron plate + The Verdict |
| The Unbound Hex | 8 nether wart blocks; 8 nether wart | 416 HP, armor 6, 1.2×, held potions |
| The Cinder Oath | soul sand / blackstone; 1 wither skeleton skull | 500 HP, armor 12, 1.25×, chainmail + The Blight |
| The Fearless (mini) | crimson stems / netherrack; 8 rotten flesh | 720 HP, armor 10, 1.2×/1.45×, no gear |
| The Quiet Plague | dirt / gravel; 8 emeralds | 440 HP, armor 4, 1.15×, emerald talisman |

## Wither

A two-phase fight. Between its signature attacks it still does everything a vanilla Wither
does (skull volleys, its armored half).

### The fight
- **Health:** 3× a vanilla Wither, shared by both phases.
  - Phase 1 has 25% of it, phase 2 has 75%.
  - Each extra player nearby adds 12.5%, counting up to 6 players.
- **Rhythm:** no fixed beat.
  - The gap between attacks is 1.5–6 s.
  - About 1 in 3 times it follows up almost at once, at most twice in a row.
- **Sounds:** every ability opens with its own sound (a horn, a roar, ringing steel...), so
  you can tell what's coming without looking.
- **Targets:** an ability hurts players and whatever the boss is after. Its own kind and its
  minions are allies and are spared, and unrelated nearby mobs are left alone.
- **Openings:** after each attack it stops for 1.8–3 s, that's your window to hit it.
  After a meteor barrage only briefly (about 1 s), and after Soul Rend not at all.
- **Soul drain:** every time it hurts something, souls tear out of the victim and fly into
  it. When it heals, souls fly in from around it and are absorbed.
- **Soul feast:** when its own blow kills a player, it draws back a quarter of its health
  (souls stream in). Killing a mob gives it nothing extra.
- **Armor:** below 50% health, in both phases, it puts on armor (a heavy clank) and takes
  less damage. It sheds the armor if it heals back above 50%.

### Phase 1: Wither
- **Greeting:** it speaks once when summoned.
- **Soul Meteor Barrage**, its only attack:
  - Rings of soul fire mark spots on the ground around every player.
  - Power over souls has its price: it pays 0.75% of its health for each barrage, torn out
    of it and flung into the sky. Each target a meteor hurts gives that back.
  - Giant soul skulls fall onto the spots, a few at a time.
  - Each ring is exactly the blast's size. Stay out of the rings.
  - Flying or pillaring doesn't help: a falling skull also hits anyone in the air above its
    ring as it passes.
  - A ring turns orange when its skull is on the way.
  - Sometimes a skull hangs in the air before it drops.
  - It rests about 10–17 s after a barrage before calling another.
- **The false end:** when its health runs out, it dies for real (no loot) and goes silent.

### The rebirth
- **Silence:** about 4.5 s of nothing.
- **Rebuilding:** for about 14.5 s it rebuilds itself from soul sand and skulls.
  - The skulls circle, then hover and tremble, then slam into place.
  - Big text on screen: **"Not Yet..."**
- **Soul-fire ring:** while it rebuilds, a ring of soul fire burns on the ground around it.
  - After 1 s, players inside take 2 hearts every second (armor doesn't help).
  - It never kills in one hit. Step out of the ring to be safe.
- **The rise:** a roar and a shockwave, and it's back.

### Phase 2: Wither, Devourer of Souls
- **Bigger:** 1.5× its normal size.
- **Soul Meteor Barrage:** same as phase 1, a little more often.
- **Soul Tether**, once, when its health first reaches 60%:
  - 5 glowing wither skeletons appear around it, plus 1.5 per extra player (up to 16).
  - Soul-fire lines tie each skeleton to the Wither, and each skeleton heals it.
  - Three black shields circle the Wither. While any skeleton lives, it can't be hurt or
    pushed.
  - The skeletons carry diamond axes and shields. Each raises its shield for 3 s, then
    lowers it for 2 s, in turn. Hit them while their guard is down, or from the side or
    behind.
  - When the last skeleton dies, the shields break and the Wither is stunned for 3 s.
- **Soul Rift**, once, when its health first reaches 25%:
  - It panics and pays 5% of its health to tear a rift open on the ground near it.
  - While the rift is open, it can't be hurt.
  - The dead come out of the rift (zombies, zombie villagers, husks, skeletons), a few at
    a time, more with more players. Daylight doesn't burn them. They hunt you, and the
    Wither hunts them, healing on every kill.
  - If the Wither heals back to full health, the rift closes, without a stun. Otherwise it
    never closes on its own. Nether stars float around it; how to seal it is
    for you to work out.
  - Sealed, the rift collapses and the Wither is stunned for 4 s.
- **Below 50% health**, three close-range moves join in. If it heals back above 50%, it stops
  using them, even mid-attack.
- **Soul Rend**, a lunge from up to 16 blocks away:
  - It pays 0.75% of its health in souls to cast it; they flare out around it. Each target
    it hurts gives that back.
  - It rears back while a soul-fire path on the ground shows the lunge, with a ring where
    it lands.
  - The path follows you, then turns orange and locks half a second before it dashes.
  - It dashes along the path, up to 22 blocks, and hits anything on it hard. Breakable blocks
    in the way are torn apart; bedrock and barriers stop it.
  - It lunges once or twice at random. A second lunge turns back for you, with a shorter
    wind-up, so it dashes back and forth.
  - It crashes down inside the ring: most damage at the centre, a push for everyone inside.
  - No rest after: it goes straight back to the fight.
- **Soul Blade**, a giant sword:
  - It summons a giant glowing sword.
  - A strip on the ground shows exactly where the blade will land. It follows you, then
    turns orange and locks just before the cut.
  - The blade chops down edge-first along the strip. Anyone on it is hit and thrown to
    the side.
  - It cuts 2–3 times. Later cuts are usually quick, but sometimes it holds the blade up to
    catch an early dodge.
  - After the last cut the sword shatters.
- **Soul Whirl**, a spinning sword:
  - The giant sword appears and circles the Wither's body, held by nothing. The Wither
    glides down to your level.
  - A ring of soul fire at the blade's height marks its reach. Inside the ring and level with
    it, you get hit. Outside it, or well below it, you're safe.
  - The ring turns orange and locks just before the spin.
  - The sword spins a full circle and hits everything it passes, throwing it outward. The
    Wither drifts toward you while it spins, and the ring moves with it.
  - It spins 2–3 times. The pauses between spins vary, and sometimes it waits longer to
    catch anyone who walks back in early.
  - After the last spin the sword shatters.
- **Death:** it speaks its last words and drops its loot.

### Damage types
- **Physical** (Soul Blade, Soul Whirl, Soul Rend): armor reduces it, and a raised shield
  facing the blow blocks it.
- **Soul** (meteors, the rebirth's soul-fire ring): ignores armor, though Protection still
  reduces it. A shield can't stop it, so get out of the marked zone.
- Blocking with a shield: face the Wither against Soul Rend and Soul Whirl, and face the hilt
  (or look up at the falling blade) against the Soul Blade. A blocked hit does no damage but
  wears the shield.

## The Hollow (zombie), Undead Lord

A giant zombie in old diamond armor, the undead lord of a court that cannot rest. One phase;
it fights with the zombie's own blows, and with its sword.

- **Summoning:** lay a 3×3 altar flat on the ground: soul sand at the four corners, gold blocks
  between them, and get **64 rotten flesh** into the middle — one full stack, or one at a time;
  they add up. **The altar and the offering are consumed** when the lord rises.
- **Size:** the giant's: **6×** a zombie, hitbox included.
- **Armor:** a full diamond set — helmet, chestplate, leggings, boots — each with **Protection V**
  and **Unbreaking I**, but old: every piece starts at a random **5–15% durability**, as though
  he died in it.
- **Hide:** beneath the plates its dead flesh is armor too — **10 base armor and 4 toughness** —
  so a broken set leaves it scarred, not bare.
- **Sword:** a diamond sword at **20% durability**; it wears while he is in melee.
- **Breaking:** every piece that breaks says its own line in chat: the helm, the plate, the
  greaves, the boots, and the sword.
- **Health:** 25× a vanilla zombie — **500 effective HP** at one player, one phase. Each extra
  player nearby adds 12.5%, counting up to 6.
- **Daylight and fire:** the helmet takes the sun's wear; when it breaks, the zombie head
  beneath is revealed and keeps the sun off. It also has fire resistance, and never turns into
  a Drowned.
- **Targets:** its own blows hit what a zombie's do; it leaves other zombies alone.
- **At half health (once):** its hide hardens — **+12 armor, +6 toughness** — a soul-fire aura
  circles it, and **arrows and throwables no longer hurt it**. Melee and soul damage still do.
  The first time it drops to **50% or below**, it also becomes a **meteor**: it vanishes and
  comes back far across the sky at a **45° angle**, clearly visible as it falls the whole way
  onto a random nearby player — but no burning line points at the landing. A wide ring marks
  the impact; the landing is a huge, loud physical blast (40 at the centre, half at the edge)
  and a crater. This happens only once.

### The sword throw
- It tears the diamond sword out of its hand, and a **giant blade falls out of the sky** toward
  a player — **two or three times**, each onto a fresh marked ring.
- Each ring follows the target until it locks, then turns orange just before impact. Anything
  inside takes physical damage; armor and a raised shield help.
- The lord stands still for the whole sequence. After the last drop the sword tears back
  through the air into its hand, its remaining durability with it.
- It cannot throw while its sword is broken.

### The dash
- It rears back, and a path and a crash ring are drawn on the ground. Once the aim locks they
  turn orange.
- It tears along the path at its target: whatever stands on the path is hit once, hard, the
  crash at the end hits the ring, hardest at its centre, and breakable blocks in the way are
  torn apart. Armor helps; a shield facing the dash blocks it.
- It picks between the dash, the sword throw and the stomp; after any it waits 1.5–6 s
  (sometimes a quick follow-up).
- **Stuck?** If it sits idle in one spot for about 3 s — trapped in a hole, walled in — it
  forces a dash to tear itself free. If its target keeps running out of reach for about 4 s,
  it also forces a dash to close the gap.

### The stomp
- It crouches inside a **wide** ring around itself for about **two seconds** — wider than the
  sword throw's ring. That ring is exactly the impact zone, and turns orange just before the
  leap.
- Then it leaps and slams back down on the same spot. Anything on the ground inside the ring
  takes physical damage; a raised shield facing it blocks the landing, and **jumping** keeps
  your feet above the ground shockwave.
- The ground answers: closing charge rings rooted by a soul column, then expanding shockwave
  rings, eight cracks thrown across the ground, a soul pillar and a high sonic ring at the slam.

### The arrival
- The altar and the offering are spent first. Rotten flesh tears out of the bare ground and
  pulls itself into the shape of a giant body — helm, chest, arms, legs — while a storm cracks
  around it, then the lord tears in between the pieces.
- **Death:** its body implodes, then bursts apart into scattered rotten flesh and is gone.

## The Bonewright (skeleton), the Last Archer

A skeleton lord in old diamond armor, its bow already drawn. One phase. It fights with the
skeleton's own bow, made a boss's bow, and with one move of its own: an arrow rain.

- **Summoning:** `/summon minecraft:skeleton ~ ~ ~ {Tags:["just_another_bosses.bonewright"]}`
  for now; its rite is still to come.
- **Armor:** a full diamond set — helmet, chestplate, leggings, boots — each with **Protection V**
  and **Unbreaking I**, old: every piece starts at a random **5–15% durability**.
- **Hide:** beneath the plates, **10 base armor and 4 toughness** — the Hollow's — so a broken
  set leaves it scarred, not bare.
- **Bow:** a bow with every enchantment a bow takes at its highest level — **Power V**, **Punch II**,
  **Flame I**, **Infinity I** and **Unbreaking III**.
- **Health:** 25× a vanilla skeleton — **500 effective HP** at one player, one phase. Each extra
  player nearby adds 12.5%, counting up to 6.
- **Daylight and fire:** the helmet takes the sun; beneath it, fire resistance keeps fire and lava
  from burning the dead.
- **Breaking:** every piece that breaks says its own line in chat.

### Arrow Rain
- The lord plants its feet, turns its bow to the sky and looses a **signal arrow**; a raid horn
  and a drawn string announce it. It stays still for the whole rain, an opening to hit it.
- About **1.5 s** after the shot, arrows begin to fall in a **3×3** patch.
- The patch marches in a **straight line from the lord toward its target**, re-aiming every wave,
  for about **8 s**.
- Each wave is **marked on the ground** — blue, then **orange** just before impact. Its arrows
  fall for about **0.6 s**.
- A wave deals **4 physical damage**; armor reduces it, and a raised shield facing the sky blocks
  it. A target is hit at most once per wave, so **step out of the patch**.
- After the last wave it stands exposed for **1 s**.

## Warden

- **Health:** 1.5× a vanilla Warden. Phase 1 has 25% of it, phase 2 75%.
- **Armor:** it keeps its vanilla armor until it reaches **60% health in either phase**; then
  the shell breaks off completely (armor and toughness to 0).
- **Phase 1:** fights with its vanilla attacks (sonic boom, melee), scaled to the boss fight,
  with its own blue bar.
- **Resonant Wave (phase 2 only):** it charges for 1.5 s, drawing its reach (16 blocks) on the
  ground, red for the last moment; then a sonic ring bursts out from it. The edge is the danger:
  **jump over it, get outside, or raise a shield toward it**. 8 soul damage (a raised shield
  blocks the hit); it spends **0.75% of its health** per wave (a real cost, nothing heals it
  back); after it, it stands exposed for 2 s.
- **The false end:** when it falls it dies for real (no loot) and goes silent for about 6 s.
- **Phase 2:** it rises **bigger (1.5×)**, with its own purple bar, at **1 health**, and roars.
  The sculk answers: **3 mini Wardens** tear out of the ground around it — each has 15% of the
  Warden's health, a quarter of its armor and damage, is smaller than a vanilla Warden, and
  drops nothing.
- **Tether:** while the mini Wardens live they tether to it, healing it **7.5% of its maximum
  health each second**. It **can't attack** while they live, and while it is below 50% health
  it **can't be hurt by anything** (bar `/kill` and the void). Kill them all to break the
  tether; or let it take its fill — at full health it kills them itself.
- **Soul drain:** below 60% health it can drain the **nearest Warden** near it — any the sculk
  shriekers woke. A 1–5 s wind-up, then that Warden dies and it heals **25% of its maximum
  health**. One at a time; it can drain again while still below 60%.
- **No traps:** every other tick it breaks any solid block its body is inside — never
  **unbreakable** blocks (bedrock, barriers, portal frames, command blocks), which it may get
  stuck inside but never deletes. A wall it only leans against stays. Suffocation does not hurt
  it while it breaks out.
- **Spoils:** a sculk catalyst (a 25% chance of a second) and **150 experience**.

## The Ender Dragon, the Last Guardian (final boss)

- **Health:** vanilla 200 (its own bar), about **1200 effective** at one player (`health_scale`
  6.0), **+12.5% per extra player** (up to 6). Its phases take **20%, 35% and 45%** of that.
- **Armor:** none. **Gear:** none. **Size:** unchanged (the vanilla body is already huge).
- Its vanilla fight stays in charge: the pillar crystals, the perching and breathing, the
  strike, and on death the beams, experience, exit portal and egg. The mod adds the phases below.
- **Phase changes:** at the end of a phase's bar it flies to the fountain and is invulnerable
  for **8 s (±15%)**, its bar refills, and the next phase begins with a roar and a push. Each
  phase after the first rekindles **2** then **4** end crystals in a ring above the fountain:
  each beams to it and heals **2 HP/s** until shot down. The vanilla four-crystal respawn is
  untouched.
- **The fight's words:** one line in chat when the first players come near; phases 2 and 3 each
  get a title and a line in chat; its last words as it dies.
- **Void Cascade** (phase 1, and after): a ring on each player; a shard hangs or falls into it,
  the ring turning pale before the drop; **9 soul** centre, **4** edge.
- **Wing Gale** (phase 2+): a **10-block** ring under it; the beat of its wings throws everyone
  out; **12 physical** and a push. A raised shield facing it blocks it.
- **Ender Storm** (phase 2 below half+): **3** lanes drawn through the players, each falling in
  columns of light; **10 soul** along the lane.
- **Breath of the End** (phase 2 below half+): a lasting **26°** cone on the ground; **6 soul**
  each second still inside it.
- **Crystal Lance** (phase 2 below half+): a line from the ground under it to each player. The
  lines follow until half a second before the strike, then **11 soul** along each.
- **Skyhammer** (phase 3): it rises **26 blocks** and dives onto a marked spot; **15 physical**
  centre, **7** edge. A raised shield facing the impact blocks it.
- **Starless Barrage** (phase 3): **4 waves**, **2 shards per player** each, aimed at where they
  stand when each wave falls; **8 soul**.
- **Turning Eye** (phase 3): a beam from the fountain sweeps one full turn; **12 soul** once per
  sweep, so step out of its line.
- **Skyfall** (phase 3 below half, once): everything on the island outside the fountain's
  **13-block** circle; **14 soul** and a push. The pale ring is the only safe ground.
- **The Yielding** (phase 3 below half, once): it sets down, opens its guard and takes
  **double damage** for **7 s**.
- Phase 2 above half **its own** bar brings Void Cascade and Wing Gale; below half it adds Ender
  Storm, Crystal Lance and Breath of the End. Phase 3 uses the full kit, faster.
- Its vanilla bar keeps its name; the mod adds no second one.

## Session D: the summoned

These are neutral or passive mobs given a boss's body, and the Wither's finished fight. Every
one but the Wither is called by a rite. The rite page in `/boss` shows the altar and what to drop
in the middle. Numbers are defaults, tunable in each boss's config file.

### Stats

| Boss | Health (vanilla × scale) | Armor (below 50%) | Size | Gear | Rite |
|---|---|---|---|---|---|
| Wither | 300 × 3 = 900, 25%/75% | vanilla + 12 (both phases) | 1.0 / 1.5 | none | vanilla soul sand + skulls |
| The Gilded (piglin) | 16 × 25 = 400 | 8 (16) | 1.7 | gold helm, gold chest, golden axe | 8 gilded blackstone, 8 gold ingots |
| The Unquiet (zombified piglin) | 20 × 25 = 500 | 9 (19) | 1.9 | gold helm, gold chest, golden sword | 8 nether bricks, 8 rotten flesh |
| The Long Cold (polar bear) | 30 × 30 = 900, 25%/75% | 4 (12) | 1.8 / 2.1 | none | 8 packed ice, 8 cod |
| The Snowbound Sentinel (snow golem) | 4 × 100 = 400 | 2 (6) | 1.35 | none | 8 snow blocks, 1 carved pumpkin |
| The Hourkeeper (copper golem) | 12 × 35 = 420 | 6 (12) | 1.35 | none | 8 cut copper, 1 lightning rod |
| The First Root (sniffer) | 14 × 32 = 448 | 5 (11) | 2.2 | none | 8 mud bricks, 8 rooted dirt |

Armor is base armor at full health; the value in brackets is what it has below half health
(`common::armor`). Gear is part of the base value, not added on top. A boss's weapon never drops.

### The Gilded (piglin)
Gold and debt. Above half health it only tolls and rains coins; below half it uses everything.
- **Golden Toll:** two rings of gold burst from it, 5.5 blocks, 9 physical each. 1.5 s wind-up;
  the ring turns orange for the last half second.
- **Coin Rain:** three marked spots, 7 physical, 2.2 blocks. Gold falls onto them a beat apart.
- **Greed Pull:** 1.2 s wind-up, then an 8-block pull toward it, 4 soul. It sets up the axe.
- **Axe Cleave:** a 6.5-block strip, 3.4 blocks wide, 12 physical. 1.1 s wind-up, locked 0.4 s.
  A raised shield facing it blocks it.
- **Midas Charge:** a 14-block dash along a marked strip, 8 physical on the path, 10 in the
  3.2-block crash at the end. A raised shield facing the lane blocks the path and the crash.
- **Below 50%:** the full kit, faster, with a short roar and a gold burst.

### The Unquiet (zombified piglin)
Rot and anger. It keeps the golden blade it died with.
- **Rotting Cleave:** a 6-block strip, 3.6 blocks wide, 12 physical. 1 s wind-up. A raised shield
  facing it blocks it.
- **Frenzy Leap:** a 12-block leap, 8 physical on the path, 10 in a 3.5-block crash. A raised
  shield facing the lane blocks the path and the crash.
- **Grave Rot:** an expanding ring to 7 blocks, 6 soul, 0.75 blocks a tick.
- **Butcher Flurry:** three swipes around it, 4.5 blocks, 5 physical each, 0.5 s apart.
- **Dread Roar:** 1.1 s wind-up, then a 7-block push outward, 3 soul.
- **Below 50%:** the full kit, faster, with a ragged roar.

### The Long Cold (polar bear, mini-boss)
Two phases. The first is a quarter of its health and only its plainest moves; it falls, and the
winter comes back larger.
- **Phase 1 (25% health):** **Maul** (two swipes, 4 blocks, 10 physical each) and **Ice Charge**
  (a 13-block dash, 8 + 11 in a 3.5-block crash; a raised shield facing the lane blocks both),
  with a slower rhythm.
- **The false end:** it dies for real (no loot), and the cold gathers for 9 s plus up to 2 s of
  jitter. It is untouchable and attacks nothing during the silence.
- **Phase 2 (75% health, size 2.1):** the title and line land as it rises. Above half its own bar
  it uses Maul, Ice Charge and **Glacial Roar** (an expanding 8-block ring, 6 soul); below half
  the rest joins in:
  - **Avalanche:** three marked spots, 11 physical, 26-block fall.
  - **Ice Shards:** six shards thrown at the players, 6 physical each. A raised shield facing
    the volley blocks it.
- **Below half of phase 2:** the full kit, faster, with a roar and a snow burst.

### The Snowbound Sentinel (snow golem)
Small, patient, and entirely snow. Above half health it only throws and lances.
- **Snowball Volley:** eight packed snowballs, 4 physical each, one every quarter second. A
  raised shield facing the volley blocks it.
- **Ice Lance:** a 10-block strip, 2 blocks wide, 8 physical. 1.3 s wind-up.
- **Whiteout:** an expanding ring to 7 blocks, 5 soul, 0.6 blocks a tick.
- **Powder Roll:** a 10-block roll, 6 physical on the path, 8 in a 3-block crash. A raised
  shield facing the lane blocks the path and the crash.
- **Frost Nova:** two pulses, 5 blocks, 6 soul each.
- **Below 50%:** the full kit, faster. It never melts: fire resistance is part of the fight.

### The Hourkeeper (copper golem)
Clockwork and charge. Its copper never oxidizes during the fight.
- **Arc Discharge:** two rings, 5 blocks, 7 soul each. 1.3 s wind-up.
- **Copper Lance:** a 12-block line, 1.8 blocks wide, 9 soul.
- **Magnet Pull:** an 8-block pull toward it, 3 soul, then its next move.
- **Clockwork Spin:** an expanding ring to 6 blocks, 6 physical, 0.8 blocks a tick.
- **Copper Charge:** a 12-block dash, 7 physical on the path, 9 in a 3-block crash. A raised
  shield facing the lane blocks the path and the crash.
- **Below 50%:** the full kit, faster, with a thunder crack.

### The First Root (sniffer, optional)
Old ground given a body. Slow, huge and concrete: it makes the earth move.
- **Root Eruption:** three marked spots, 9 physical, roots breaking upward.
- **Ancient Stomp:** a 6-block stomp, 10 physical. 1.7 s wind-up, the longest telegraph.
- **Seed Volley:** six seeds thrown, 5 physical each. A raised shield facing the volley blocks
  it.
- **Burrow Charge:** a 14-block burrow-dash, 8 physical on the path, 11 in a 4-block crash. A
  raised shield facing the lane blocks the path and the crash.
- **Primordial Wave:** an expanding ring to 8 blocks, 6 soul, 0.55 blocks a tick.
- **Below 50%:** the full kit, faster, with a ground-shaking roar.

### Wither upgrade
The existing two-phase fight is unchanged except for its last moment: when the final phase dies,
the nether stars it kept implode and scatter before its loot drops.

## Advancements
- The **Just Another Bosses** tab lists every boss, each locked until you beat it.
- Beating a boss for good (its last phase) awards its advancement to every player who hurt
  it, however far away, and to those nearby at its fall.
  - Session A mob bosses:
    - Blaze: **Heart of the Furnace**.
    - Bogged: **The Drowned Wood**.
    - Breeze: **What the Wind Left**.
    - Creaking: **The Wood Remembers** (mini-boss).
    - Creeper: **The Last Spark**.
    - Elder Guardian: **Tyrant of the Deep** (mini-boss).
    - Endermite: **The Unwelcome Guest**.
    - Evoker: **The Rite Unspoken** (mini-boss).
    - Ghast: **The Weeping Sky**.
    - Guardian: **The Drowned Watch**.
    - Hoglin: **The Blooded Herd**.
    - Husk: **The Thirst That Remains**.
    - Magma Cube: **The Molten Heart**.
    - Parched: **The Sun's Debt**.
    - Phantom: **The Wings in the Dark**.
  - Session B mob bosses:
    - Piglin Brute: **The Gilded Brute** (mini-boss).
    - Pillager: **The Red Hand**.
    - Ravager: **The Unyoked** (mini-boss).
    - Shulker: **The Sealed Choir**.
    - Silverfish: **The Quiet Swarm**.
    - Slime: **The Swallowing Mire**.
    - Stray: **The Rimebound**.
    - Vex: **The Uninvited**.
    - Vindicator: **The Last Order**.
    - Witch: **The Unbound Hex**.
    - Wither Skeleton: **The Cinder Oath**.
    - Zoglin: **The Fearless** (mini-boss).
    - Zombie Villager: **The Quiet Plague**.
  - Wither: **Devourer of Souls**.
  - The Hollow: **Undead Lord**.
  - The Bonewright: **The Last Archer**.
  - Warden: **What the Silence Hid**.
  - Ender Dragon: **The Last Flight** (final boss).
  - Session D:
    - The Gilded (piglin): **The Gilded Debt**.
    - The Unquiet (zombified piglin): **What Wrath Leaves**.
    - The Long Cold (polar bear): **The Long Cold** (mini-boss).
    - The Snowbound Sentinel (snow golem): **The Buried Crown**.
    - The Hourkeeper (copper golem): **The Last Stroke**.
    - The First Root (sniffer): **The First Root**.

## Souls Power
- Every unique boss you defeat for the first time adds a **permanent damage bonus** to every
  blow you cause — melee, arrows, thrown weapons and potions:
  - mob bosses **+1.5%**, mini bosses **+3%**, major bosses **+5%**, the final boss **+5%**.
  - Each counts once; killing the same boss again adds nothing.
- Each boss also adds **armor toughness** (only matters while wearing armor):
  - mob +1, mini +2, major and final +3; the total is capped at **+15**.
- Each boss's advancement shows its own share under its description (e.g. **“+5% Souls Power”**).
- When a boss falls, every player who just earned its share, however far away, gets a purple
  chat line (e.g. **“+5% Souls Power from Devourer of Souls”**).
- The **Souls Power** icon in the tab explains the system.
  - Vanilla advancement tooltips are shared by every player, so there is no personal total line.

## The Ender Dragon's seal
- Until you hold every boss advancement in the tab (the dragon's own aside), the End is closed
  to you: a portal or a teleport there turns you back, with a line in chat (at most every 10 s).
- Every boss in the tab counts, the dragon's own aside. When they are all done, the sky opens.

## Coming later
- Frostbite (no such entity exists in game 26.3 yet)


## Mob bosses (Session C)

Six mobs, each called by its own rite: a 3×3 altar laid flat, an offering dropped in the middle.
The altar is spent as the boss rises. Only the summoned one is a boss; natural mobs of the same
kind are left alone. Every one of them fights above/below half health the same way: fewer
abilities and a slower cadence above half, the full kit and a faster cadence below.

### Stats

| Boss | Tier | Effective health | Armor / toughness | Size | Summon offering | Gear |
| --- | --- | --- | --- | --- | --- | --- |
| Iron Oath (Iron Golem) | mini, 2 phases | 8× vanilla = 800 (phase 1: 200, phase 2: 600) | 14 / 8, +12 / +6 below half in either phase | 1.35× → 1.55× | 8 iron ingots | none |
| Long Look (Enderman) | normal | 12× vanilla = 480 | 6 / 2 | 1.45× | 4 ender pearls | none |
| Widow (Spider) | normal | 30× vanilla = 480 | 4 / 1 | 1.8× | 3 spider eyes | none |
| Deep Brood (Cave Spider) | normal | 40× vanilla = 480 | 4 / 1 | 1.15× | 3 fermented spider eyes | none |
| Drowned Admiral (Drowned) | normal | 24× vanilla = 480 | 8 / 3 | 1.55× | 4 prismarine shards | trident (Impaling III, Unbreaking II) |
| Grey Hunt (Wolf) | normal | 60× vanilla = 480 | 2 / 0 | 1.45× | 6 bones | none |

Every altar: two iron blocks + carved pumpkins; obsidian + crying obsidian; cobweb + mossy cobblestone;
cobweb + deepslate tiles; prismarine bricks + dark prismarine; bone blocks + white wool. The
`/boss` page shows the pattern and the offering.

### Iron Oath, Warden of the Hearth (Iron Golem, mini-boss)
- **Phase 1 (25%):** one telegraphed **Sweep** (a raised shield facing it blocks it); otherwise
  its vanilla walking and fists.
- **Phase 2 (75%), above half:** Sweep, **Seismic Slam** (a marked circle), **Iron Volley**
  (four marked impacts landing in turn).
- **Phase 2, below half:** adds **Iron Charge** (a locked lane it rushes down; a raised shield
  facing it blocks it) and
  **Magnetic Nova** (a wide pull, then a close slam). Armor goes on below half.
- **Transition:** it dies for real (no loot), a short silence whose length is randomized, its
  iron pulling back together; then phase 2 rises 1.55× with a title and a chat line.

### Long Look, Unblinking Enderman (normal)
- **Above half:** Void Cleave (two quick arcs; a raised shield facing it blocks it), Rift Step (a
  lane dash; a raised shield facing it blocks it), Ender Volley (four soul marks).
- **Below half:** adds Gravity Well (a wide soul pull) and Void Nova (a ring of soul damage).

### Widow, Weaver of Caught Souls (Spider, normal)
- **Above half:** Venom Fang (two bites, poison; a raised shield facing it blocks it), Pounce (a
  leap onto the mark).
- **Below half:** adds Web Storm (three slow marks), Brood Call (three temporary spiders) and
  Skitter (a lane dash; a raised shield facing it blocks it).

### Deep Brood, what the mine buried (Cave Spider, normal)
- Kept near vanilla size by choice; it wins with numbers and venom, not size.
- **Above half:** Venom Spit (three soul marks, poison), Ceiling Drop (it vanishes, hangs
  above the mark, and drops), Toxic Veil (three poison marks).
- **Below half:** adds Frenzy (a quick lane dash; a raised shield facing it blocks it) and Brood
  Call (four temporary cave spiders).

### Drowned Admiral, captain of the last crew (Drowned, normal)
- **Above half:** Trident Volley (three physical marks; a raised shield facing the admiral stops
  them), Anchor Slam (a wide marked slam).
- **Below half:** adds Undertow (a wide pull, then a slam), Brine Geyser (three soul marks,
  weakness) and Drowned Crew (three temporary drowned).

### Grey Hunt, the pack that does not tire (Wolf, normal)
- **Above half:** Savage Bite (a three-blow combo; a raised shield facing it blocks it), Pounce,
  Pack Howl (speed and strength for itself; three temporary wolves).
- **Below half:** adds Frenzy (a lane dash; a raised shield facing it blocks it) and Blood Nova
  (a ring shockwave).

### Advancements
- Iron Oath: **Warden of the Hearth**. Long Look: **The Long Look**. Widow: **The Widow's
  Web**. Deep Brood: **What Waits Below**. Drowned Admiral: **The Last Voyage**. Grey Hunt:
  **The Long Hunt**.
- All six are earnable, so all six now count in the Ender Dragon's seal.
