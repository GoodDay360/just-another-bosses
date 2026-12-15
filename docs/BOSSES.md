# Bosses: every ability

> **Spoilers.** This page explains every boss's moveset. If you'd rather learn them the hard
> way, close it now.

Numbers are the defaults. Server owners can change all of them in
`config/just_another_bosses/<boss>.toml`.

## How to read this page

- **Mob bosses** are boss versions of ordinary mobs. Normal bosses sit around 360–600
  effective HP (the Zombie's ~500 is the baseline; mobs whose vanilla body is already large
  are adjusted down). Mini-bosses sit around 720–960. Many also have a chance to be the boss
  when the world spawns their mob (listed per boss); every one can also be called on purpose
  with its **rite**. Only the summoned one is a boss; natural mobs of the same kind are left
  alone.
- **Mini-bosses** fight in two phases: the first is a quarter of the health with a
  near-vanilla or plain moveset; after a jittered transition (about 2–6 s) the second phase
  rises larger with the rest of its kit.
- **Major bosses** (Wither, Warden, Hollow, Bonewright, Ancient Guardian) and the **final boss**
  (Ender Dragon)
  have their own rules, described in their sections.
- **Rhythm.** There is no fixed gap between attacks: mostly a random pause, sometimes a quick
  follow-up. Above half health a normal boss keeps to a smaller, slower kit; below half it
  uses everything, faster (often with a short enrage) and, where noted, puts on armor.
  Mini-boss "above half" lists are similarly the opening kit; the rest joins in below half.
- **Telegraphs.** Every attack is marked on the ground before it lands. The marker follows
  you until it locks, then turns orange just before the hit; the marked zone is the zone that
  hurts.
- **Openings.** After an attack the boss rests for a moment — that pause is your window to
  hit it.
- **Damage.**
  - **Physical:** armor reduces it, and a raised shield facing the blow blocks it.
  - **Soul:** ignores armor (Protection still reduces it) and a shield can't stop it unless
    noted; step out of the marked zone.
  - **Shields:** a raised shield facing a physical hit blocks it — no damage is dealt and the
    shield wears. Area bursts, clouds and falling sky strikes are not blocked unless the
    entry says otherwise. The Warden's Resonant Wave is a Soul wave a raised shield can stop.
- **Rites.** An altar laid flat on the ground, up to 5×5, in any of its four turns: the
  pattern is shown row by row, north first, `@` the middle, `.` any block. It wakes one of two
  ways: an **offering** dropped into the middle, or a **keystone** block placed in the middle
  last. The altar, the offering and the keystone are consumed as the boss rises. `/boss`
  draws the exact pattern and what wakes it. Every rite needs something found in the world
  (a structure, a biome, a drop, a craft with a rare part), and nothing from the End. The
  Hollow has its own altar.
- **Gear** is for look and armor only: it never drops, and it is counted inside the boss's
  armor stat, never on top of it. A bracketed armor value is the one it has below half health.
- **Scaling.** Unless an entry says otherwise, each extra player nearby adds 12.5% health,
  counting up to 6 players.

## Mob bosses

### Blaze: Cinder Blaze
- **Health:** 25× a Blaze (500 effective HP). **Armor:** 2. **Size:** 2×. **Gear:** none.
- **Spawn:** 3% of world-spawned Blazes. Fireproof.
- **Rite:** `MMMMM / M...M / M.@.M / M...M / MMMMM` (M magma block; `.` any block, any turn); drop 4 fire charges in the middle.
- **Rite show:** the Well of Cinders: the altar boils, a magma core rises and swells, three rods close in, and it bursts.
- **Presence:** a crown of five magma blocks circles its head; at its second wind it flies apart and reforms white-hot.
- **Telegraphs:** ember orange while aiming, white-hot for the last 0.45 s (locked).
- **Cinder Rods:** 3 rods (4 in its second wind) thrown at marked 1.6-block rings; 10 physical each (a shield facing the ring holds). Each rod sticks, then bursts in a marked cross (two 9-block arms, 1.4 wide) 0.9 s later; 6 soul.
- **Ember Lattice:** 3 parallel 20-block lanes (1.8 wide, 4.2 apart; one through the target) erupt in flame walls; 1.1 s later a second set across them. 8 soul each. Stand in the gaps. Second wind: 4 lanes, 3.7 apart, the second set slanted.
- **Flare Step:** vanishes in smoke; a 3.5-block ring kindles behind the target, an inner ring growing to meet it; it bursts out for 8 soul (centre) to 4 (rim). Twice in its second wind.
- **Sunfall** (second wind only): climbs 6 blocks and gathers a magma sun for 2.3 s over a 9-block ring (inner ring growing as a countdown), then drives it down: 11 soul at the centre to 4.4 at the rim. Run out of the ring. About 1 s spent afterwards.
- Above half health: Cinder Rods, Ember Lattice and Flare Step.

### Bogged: Bogged Archer
- **Health:** 30× a Bogged (480 effective HP). **Armor:** chainmail over 1 hide. **Size:** 2×.
- **Gear:** waterlogged chain coif, byrnie, greaves and boots (Protection II); the bow
  **The Fen's Answer** (Power III, Punch I, Unbreaking II).
- **Spawn:** 5% of Bogged entering the world (world spawn or trial spawner).
- **Rite:** `.R.R. / RMMMR / .M@M. / RMMMR / .R.R.` (R mangrove roots, M mud; `.` any block, any turn); drop 4 tipped arrows in the middle.
- **Rite show:** the fen gives it back: mist rolls in, two rings of mangrove roots tear up, mushroom caps swell on the corners, a bow climbs out of the mud, and the fen bursts.
- **Presence:** four mushrooms circle its knees (they swell in its second wind), mist at its feet, spores drifting off it.
- **Telegraphs:** moss green while aiming, bile yellow for the last 0.45 s.
- **Fen Rain:** one arrow up; 5 marks (7 in its second wind, 1.8 blocks) bloom one after another, the first on the target; an arrow falls into each: 7 physical (a shield held up holds).
- **Rootsnare:** a 16-block lane (2 wide) from the archer to the target; roots tear along it from the archer out, throwing what stands there up: 9 physical, once. Three lanes, fanned, in its second wind.
- **Spore Bloom:** a giant mushroom swells on the target over a marked 4-block ring (about 2 s), then bursts: 7 soul at the centre to 3.9 at the rim. Two in its second wind.
- **Drowning Shot** (second wind only): a boat-long arrow drawn along a marked 26-block lane (2.6 wide), then loosed: 13 physical.
- Above half health: Fen Rain, Rootsnare and Spore Bloom.

### Breeze: Gale Breeze
- **Health:** 16× a Breeze (480 effective HP). **Armor:** 2. **Size:** 1.8×. **Gear:** none.
- **Spawn:** 8% of Breezes entering the world (trial spawner or summon).
- **Rite:** `..T.. / .CTC. / TT@TT / .CTC. / ..T..` (T tuff bricks, C chiseled tuff bricks; `.` any block, any turn); drop 3 breeze rods in the middle.
- **Rite show:** the gale gathers: gusts spiral in, a funnel of cloud climbs out of the altar, six breeze rods spin up from a slow gyroscope to a screaming one, and it bursts.
- **Presence:** six breeze rods spin around it on two tilted rings, air shearing off it in a spiral; in its second wind the rings widen and storm-violet dust whips around it.
- **Telegraphs:** sky blue while aiming, storm violet for the last 0.45 s.
- **Cyclone Lanes:** 16-block lanes (3.2 wide) drawn across the target, then a tornado tears down each, tossing what it touches: 6 physical, once per tornado. Two tornadoes (three in its second wind), 0.7 s apart.
- **Downburst:** a 2.6-block ring under the target and up to 2 other fighters (2 more near the target in its second wind); the sky slams down: 8 physical (a shield held up holds).
- **Gale Crescents:** an 18-block wedge (about 70°) toward the target; a crescent of wind rolls across it in 0.4 s: 7 physical. Three wedges, fanned, in its second wind.
- **Eye of the Storm** (second wind only): it rises 3 blocks into a storm that drags everyone within 20 blocks toward it (walkable against) for 2.8 s over a marked 6-block ring; harmless lightning walks the edge; then the storm bursts: 12 physical at the centre to 6 at the rim.
- Above half health: Cyclone Lanes, Downburst and Gale Crescents.

### Cave Spider: The Deep Stalker
- **Health:** 40× a Cave Spider (480 effective HP). **Armor:** 4, toughness 1. **Size:**
  1.15×. **Gear:** none.
- **Rite:** `FPF / ... / .@. / ... / FPF` (F oak fence, P oak planks; `.` any block, any turn); drop 3 fermented spider eyes in the middle.
- Kept near vanilla size by choice; it wins with venom, the ceiling and the dark, not size.
- **Venom Spray:** a 5-block cone in front of it (about 55° wide), aim locked 8 ticks before
  the hit; 7 soul, poison.
- **Ceiling Drop:** it vanishes, hangs above the marked 3.2-block circle, and drops; 12
  physical.
- **Toxic Veil:** 3 marked spore eruptions in turn, 6 ticks apart; 7 soul each, poison.
- **Tunnel Collapse:** a 4.8-block ring: the outer ring bursts first (9 physical) while the
  1.6-block centre is safe; 12 ticks later the centre core bursts too (9 physical).
- **Stalactites:** 3 pointed dripstone stalactites fall from the roof onto their marks, 5
  ticks apart; 8 physical each.
- Above half health: Venom Spray, Ceiling Drop and Toxic Veil. Below half health: adds
  Tunnel Collapse and Stalactites.

### Copper Golem: The Copper Timekeeper
- **Health:** 12 × 35 = 420 effective HP. **Armor:** 6 (12 below half health). **Size:**
  1.35×. **Gear:** none.
- **Rite:** `GCG / C@C / GCG` (G waxed copper grate, C waxed cut copper; `.` any block, any turn); place a bell in the middle last (keystone).
Clockwork and lightning. Its copper never oxidizes during the fight. Above half health it only
discharges and pulls; below half the clockwork joins in.
- **Arc Discharge:** two rings, 5 blocks, 7 soul each. 1.3 s wind-up; the rings turn orange for
  the last 0.4 s.
- **Magnet Pull:** an 8-block pull toward it, 3 soul, then its next move.
- **Hour Hand:** a clock hand sweeps a 180° arc around it to 7 blocks, 8 physical, after a 1.4 s
  wind-up and a 0.4 s lock; the marked lane turns orange for the last 0.4 s, then the hand sweeps
  it around in 1.7 s. A raised shield facing it blocks it.
- **Twelve Strokes:** four marked 2.4-block zones strike one after another half a second apart,
  6 physical each. A zone is safe once it has struck.
- **Lightning Rods:** three lightning rods rise in a 4.6-block ring around it and discharge in
  2.4-block bursts, 6 soul each. 1.3 s wind-up.
- **Below 50%:** the full kit, faster, with a thunder crack.

### Creeper: Fuse Creeper
- **Health:** 25× a Creeper (500 effective HP). **Armor:** none. **Size:** 2×. **Gear:** none.
- **Spawn:** 2% of world-spawned Creepers. Its vanilla fuse is held at zero; it never
  self-destructs.
- **Rite:** `M...M / .M.M. / ..@.. / .M.M. / M...M` (M mossy cobblestone; `.` any block, any turn); place a tnt in the middle last (keystone).
- **Rite show:** the fuse is lit: a spark races round the altar faster each lap, two rings of TNT rise out of the ground, every block flashes faster and faster, then all of it goes off with lightning and a pillar of smoke.
- **Presence:** a crown of four TNT blocks circles its head, sparks and smoke curling off them. Below half health: struck by lightning, it comes out charged, arcs crackling off it. Its death: the crown shrinks, it flashes four times, and it goes off.
- **Telegraphs:** creeper green while aiming, flashing white for the last 0.45 s.
- **Minefield:** TNT tossed onto 6 marked rings (r 2.8) around the target (9 in its second wind); they go off in a ripple out from the first: 9 physical.
- **Fuse Line:** a zigzag of powder (4 stretches, 6 in its second wind, 2 wide) marked from it to past its target; a spark runs along it and each stretch goes off 0.35 s after the spark passes: 8 physical.
- **Shrapnel Bloom:** it hisses and flashes; 3 wedges (40°, reach 11) fan around it, 5 in its second wind; stone blasts along each: 10 physical. Stand in a gap.
- **The Last Fuse** (second wind only): it climbs a column of smoke; three volleys of lightning on marked rings (r 2.2) under the fighters (7 soul); then it drops into a marked crater (r 7) between it and its target: 13 physical at the centre, less at the edge.

### Drowned: The Drowned Captain
- **Health:** 24× a Drowned (480 effective HP). **Armor:** 8, toughness 3. **Size:** 1.55×.
- **Gear:** a trident (Impaling III, Unbreaking II).
- **Rite:** `.S. / S.S / S@S / S.S / .S.` (S spruce planks; `.` any block, any turn); drop 1 heart of the sea in the middle.
- **Trident Volley:** 3 tridents arc from the captain to their 2.5-block marks, landing 6
  ticks apart; 10 physical each — a raised shield facing the captain blocks them.
- **Anchor Chain:** the anchor falls on the marked 5.5-block circle (16 physical), then is
  dragged back to the captain down a 1.3-block-wide lane: 18 ticks to clear the lane from
  the circle back to him, 10 physical if caught.
- **Below half health:** adds **Tide Wave** (a 4.5-block-wide wall of water rolls up to 20
  blocks out from the captain and across the target; 12 physical and a shove — step aside),
  **Brine Geysers** (3 geysers erupt in a line from him toward the target, 6 ticks apart; 9
  soul each, weakness) and **Whirlpool** (at the target's spot: a 4-block core bursts after
  38 ticks for 11 physical; the last 24 ticks drag everything within 6.6 blocks toward it).
- Above half health: Trident Volley and Anchor Chain only.

### Enderman: The Rift Seer
- **Health:** 12× an Enderman (480 effective HP). **Armor:** 6, toughness 2. **Size:** 1.45×.
  **Gear:** none.
- **Rite:** `O.O.O / ..... / O.@.O / ..... / O.O.O` (O obsidian; `.` any block, any turn); drop 3 eyes of ender in the middle.
- **Void Cleave:** two crossing 10-block rift slashes centred on the mark (1.8 blocks wide,
  aim locked 8 ticks before each hit), the second quicker; 13 physical each — a raised
  shield facing it blocks it.
- **Rift Step:** a 2.6-block circle tracks until 8 ticks before the lock; the enderman
  blinks to its rim and slashes across it; 14 physical — a raised shield facing it blocks
  it.
- **The Long Look:** a giant floating eye tethers the mark, tracking until 8 ticks before
  the lock; 9 soul in a 2.8-block burst.
- **Gravity Well:** drags everything within 9 blocks in, then slams; 12 soul.
- **Void Bloom:** 5 eye-petals in a ring around it, each a 2.1-block burst at once; the
  gaps between the petals and the centre are safe; 10 soul each.
- Above half health: Void Cleave, Rift Step and The Long Look. Below half health: adds
  Gravity Well and Void Bloom.

### Endermite: Pearl Endermite
- **Health:** 60× an Endermite (480 effective HP). **Armor:** 2. **Size:** 1.2× (small).
- **Gear:** none. **Spawn:** 35% of endermites from thrown pearls or summons, not just world
  spawns.
- **Rite:** `COC / O@O / COC` (C chiseled stone bricks, O obsidian; `.` any block, any turn); drop 4 ender pearls in the middle.
- **Showpiece:** two ender eyes circle it.
- **Blink Bite:** a 6-block blink and bite, 7 on the path — a raised shield facing it blocks
  that hit — and 9 at the end.
- **Burrow Chain:** 4 marked pearl spots detonate in sequence 0.4 s apart; 8 physical each, each ring turning orange just before its turn.
- **Pearl Orbit:** 4 ender pearls circle at 3.5 blocks for 0.9 s, then spin; the band deals 6 physical, at most once a second.
- **Void Cage:** a ring of 8 obsidian pillars closes from 5.5 to 1.8 blocks over 1.3 s; the moving ring deals 5 physical.
- **Brood:** 3 endermites.
- Above half health: Burrow Chain and Blink Bite.

### Ghast: Wailing Ghast
- **Health:** 50× a Ghast (500 effective HP). **Armor:** none. **Size:** 1.4× (a modest bump).
- **Gear:** none. Fireproof. **Spawn:** 5% of world-spawned Ghasts.
- **Rite:** `B.S.B / .SSS. / SS@SS / .SSS. / B.S.B` (S soul soil, B bone block; `.` any block, any turn); place a crying obsidian in the middle last (keystone).
- **Showpiece:** three ghast tears circle it.
- **Tear Orbit:** 4 ghast tears circle at 5 blocks for 1.5 s, then spin; the band deals 8 soul, at most once a second.
- **Tear Rain:** 4 marked tears fall from 40 blocks; 8 soul each.
- **Soul Cage:** a ring of 8 nether brick pillars closes from 8 to 3 blocks over 1.8 s; the moving ring deals 7 soul. Run to the center or stay outside.
- **Soul Wall:** a 6-column fire-charge wall marches 14 blocks along a marked lane; 9 soul once.
- **Fireball Barrage:** 4 fireballs, 9 soul each.
- Above half health: Fireball Barrage and Tear Rain.

### Guardian: Tide Guardian
- **Health:** 16× a Guardian (480 effective HP). **Armor:** 4, toughness 2. **Size:** 1.8×.
- **Gear:** none. Water breathing. **Spawn:** 3% of world-spawned Guardians.
- **Rite:** `DPD / P@P / DPD` (P prismarine bricks, D dark prismarine; `.` any block, any turn); place a sea lantern in the middle last (keystone).
- **Showpiece:** three prismarine crystals circle it.
- **Beam Sweep:** a ray sweeps a 160° sector out to 12 blocks over 1.6 s; 7 soul once.
- **Prismarine Pillars:** 3 marked prismarine pillars rise over 0.8 s and burst; 8 soul each.
- **Spike Orbit:** 3 prismarine shards circle at 4 blocks for 1.1 s, then spin; the band deals 7 soul, at most once a second.
- **Bubble Cage:** a ring of 8 prismarine pillars closes from 6 to 2 blocks over 1.4 s; the moving ring deals 5 soul.
- **Tidal Wall:** a 5-column prismarine wall marches 12 blocks along a marked lane; 7 soul once.
- Above half health: Beam Sweep and Spike Orbit.

### Hoglin: Crimson Hoglin
- **Health:** 12× a Hoglin (480 effective HP). **Armor:** 8, toughness 4. **Size:** 2.2×.
- **Gear:** none. Fireproof. **Spawn:** 5% of world-spawned Hoglins.
- **Rite:** `C.C / NNN / N@N / NNN / C.C` (C crimson stem, N nether wart block; `.` any block, any turn); place a shroomlight in the middle last (keystone).
- **Showpiece:** two crimson fungi circle it.
- **Tusk Charge:** a 16-block dash, 12 on the path — a raised shield facing it blocks that hit —
  and 14 at the crash.
- **Gore Orbit:** 3 crimson fungi circle at 3.5 blocks for 1.2 s, then spin; the band deals 9 physical, at most once a second.
- **Quake Cage:** a ring of 8 netherrack pillars closes from 7 to 2.5 blocks over 1.6 s; the moving ring deals 8 physical.
- **Stampede Front:** a 6-column crimson-stem wall marches 16 blocks along a marked lane; 10 physical once.
- **Stampede:** 2 hoglins.
- Above half health: Tusk Charge and Stampede Front.

### Husk: Dune Husk
- **Health:** 25× a Husk (500 effective HP). **Armor:** 2 hide + 7 leather (9 total), toughness 1.
- **Size:** 2×. **Gear:** sand-dyed leather helm, coat, legs and boots (Protection II) and the
  sword **The Last Drought** (Sharpness III, Knockback I).
- **Spawn:** 3% of world-spawned Husks.
- **Rite:** `..S.. / .S.S. / S.@.S / .S.S. / ..S..` (S chiseled sandstone; `.` any block, any turn); drop 1 name tag in the middle.
- **Showpiece:** three dead bushes circle it.
- **Relentless Advance:** a 12-block dash, 8 on the path — a raised shield facing it blocks that
  hit — and 10 at the crash.
- **Sand Tomb:** a ring of 8 sand pillars closes from 6.5 to 2.2 blocks over 1.5 s; the moving ring deals 7 physical.
- **Quicksand:** marks the target's ground for 1.2 s, then a 4-block sand pool lingers 5 s; every second inside: 3 physical and slowness II.
- **Dune Pillars:** 3 marked cut-sandstone pillars rise over 0.8 s and burst; 9 physical each.
- **Dry Orbit:** 3 iron swords circle at 4.5 blocks for 1.1 s, then spin; the band deals 7 physical, at most once a second.
- Above half health: Sand Tomb and Relentless Advance.

### Magma Cube: Molten Cube
- **Health:** 120× its small body (480 effective HP). **Armor:** 4, toughness 2. **Size:** 2.5×.
- **Gear:** none. Fireproof. **Spawn:** 5% of world-spawned Magma Cubes.
- **Rite:** `KBK / B@B / KBK` (B basalt, K blackstone; `.` any block, any turn); drop 6 magma cream in the middle.
- **Showpiece:** two magma blocks circle it.
- **Lava Pool:** a 4.5-block magma pool lingers 5 s at the boss; every second inside: 4 soul.
- **Eruption Pillars:** 4 marked magma pillars rise over 0.8 s and burst; 10 soul each.
- **Molten Orbit:** 5 magma blocks circle at 4.5 blocks for 1.3 s, then spin; the band deals 8 soul, at most once a second.
- **Split:** 2 smaller magma cubes.
- **Lava Wall:** a 5-column magma wall marches 12 blocks along a marked lane; 8 soul once.
- The body is kept at vanilla size 1 so it never splits into ordinary cubes; its vanilla size
  returns when the fight ends. Above half health: Lava Pool and Molten Orbit.

### Parched: Desert Parched
- **Health:** 25× a Parched (500 effective HP). **Armor:** 2 hide + a golden helm (4 total),
  toughness 1. **Size:** 2×. **Gear:** **Crown of Dust** (golden helmet, Protection II) and
  **The Dry Answer** (bow: Power III, Punch I, Unbreaking II).
- **Spawn:** 5% of Parched entering the world.
- **Rite:** `.B. / SSS / S@S / SSS / .B.` (B bone block, S smooth sandstone; `.` any block, any turn); drop 1 skull pottery sherd in the middle.
- **Showpiece:** three bones circle it.
- **Withering Volley:** 3 arrows, 6 physical each — a raised shield facing it blocks it.
- **Dune Chain:** 4 marked arrow spots detonate in sequence 0.3 s apart; 5 physical each, each ring turning orange just before its turn.
- **Bone Shards:** a 14-block line, 8 physical — a raised shield facing it blocks it.
- **Sun Sweep:** a ray sweeps a 160° sector out to 12 blocks over 1.5 s; 5 soul once.
- **Sandstone Pillars:** 3 marked smooth-sandstone pillars rise over 0.8 s and burst; 9 physical each.
- **Mirage Cage:** a ring of 8 cut-sandstone pillars closes from 6 to 2 blocks over 1.4 s; the moving ring deals 6 physical.
- Above half health: Withering Volley and Sandstone Pillars.

### Phantom: Night Phantom
- **Health:** 25× a Phantom (500 effective HP). **Armor:** 2. **Size:** 1.4×.
- **Gear:** none. Fireproof. **Spawn:** 5% of Phantoms entering the world (insomnia or summon).
- **Rite:** `..W.. / ..W.. / WW@WW / ..W.. / ..W..` (W black wool; `.` any block, any turn); drop 4 phantom membranes in the middle.
- **Showpiece:** three phantom membranes circle it.
- **Swoop:** a 14-block dive, 10 on the path — a raised shield facing it blocks that hit — and 12
  at the crash.
- **Talon Orbit:** 3 phantom membranes circle at 4 blocks for 1.1 s, then spin; the band deals 8 physical, at most once a second.
- **Night Cage:** a ring of 8 cobbled-deepslate pillars closes from 6 to 2 blocks over 1.5 s; the moving ring deals 6 physical.
- **Dive Chain:** 4 marked membrane spots detonate in sequence 0.4 s apart; 7 physical each.
- **Nightmare:** 2 phantoms.
- Above half health: Swoop and Dive Chain.

### Piglin: The Hoardkeeper
- **Health:** 16 × 25 = 400 effective HP. **Armor:** 8 (16 below half health). **Size:** 1.7×.
  **Gear:** gold helm, gold chest, golden axe.
- **Rite:** `RBR / B@B / RBR` (R nether gold ore, B polished blackstone bricks; `.` any block, any turn); place a gold block in the middle last (keystone).
Gold and debt. Above half health it only tolls and rains coins; below half it wants the rest.
- **Golden Toll:** a bell tolls above it and eight gold lanes burst outward 5.5 blocks, 9
  physical each; the gaps between the lanes are safe. 1.5 s wind-up; the lanes turn orange for
  the last half second.
- **Coin Rain:** three marked spots, 7 physical, 2.2 blocks. Gold blocks fall onto them a beat
  apart.
- **Chain of Debt:** a gold chain locks onto one player within 14 blocks after a 1.2 s wind-up,
  then hauls them toward it for 4 soul. Outrunning the chain's reach snaps it; a shield cannot
  stop soul.
- **Gilded Cage:** twelve gold ingots rise around the marked spot, close in and slam shut, 10
  physical in a 2.6-block ring. 1.4 s wind-up, locked 0.4 s.
- **Axe Cleave:** a 6.5-block strip, 3.4 blocks wide, 12 physical. 1.1 s wind-up, locked 0.4 s.
  A raised shield facing it blocks it.
- **Below 50%:** the full kit, faster, with a short roar and a gold burst.

### Pillager: The Raid Captain
- **Health:** 21× a Pillager (504 effective HP). **Armor:** 10, toughness 3. **Size:** 1.25×.
- **Gear:** leather hood, coat and boots over its own rags; the crossbow **The Long Toll**, and a
  quiver display.
- **Rite:** `..L.. / .C.C. / L.@.L / .C.C. / ..L..` (L dark oak log, C cobblestone; `.` any block, any turn); drop 1 goat horn in the middle.
- **Volley:** 3 arrows, 6 each; a raised shield facing the Pillager blocks it.
- **Raider's Mark:** a 2.5-block ring under its mark, 12.
- **Barrage:** 5 marked spots falling in quick succession, 5 physical each, 2.2 blocks.
- **Firebomb:** a 4-block fire zone; lingers 4 s, pulsing every 0.8 s for 5 physical.
- **Smoke Step:** vanishes 10 blocks back in powder; no damage, it resets the range.
- **The horn:** calls 2 pillagers.
- Above half health: Volley, Raider's Mark, Barrage and Smoke Step.

### Silverfish: The Infested Nest
- **Health:** 50× a Silverfish (400 effective HP). **Armor:** 4, toughness 2. **Size:** 1.8×.
- **Gear:** none.
- **Rite:** `CMC / M@M / CMC` (C cracked stone bricks, M mossy stone bricks; `.` any block, any turn); place a chiseled stone bricks in the middle last (keystone).
- **Burrow:** digs out of sight, marks a 3-block ring, bites for 12 where it comes up.
- **Crawl:** a dash, 10 on the path, 10 at the crash, 5 at the edge; a raised shield facing
  the lane blocks it.
- **Gnaw:** 3 bites, 6 each; a raised shield facing it blocks it.
- **Stonefall:** 4 marked spots, 8 physical each, 2.2 blocks; stone drops onto them in turn.
- **Swarm:** calls 5 silverfish.
- Above half health: Burrow and Crawl.

### Slime: The Devouring Slime
- **Health:** 20 max health x 20 (400 effective HP). **Armor:** 2, toughness 1. **Size:** 3.4×.
- **Gear:** none. Its body is a size-1 slime, so it never splits on death; the size comes from
  scale.
- **Rite:** `..M.. / .MBM. / MB@BM / .MBM. / ..M..` (M mud, B bone block; `.` any block, any turn); place a slime block in the middle last (keystone).
- **Quake:** leaps to a marked spot, 14 in a 5-block landing.
- **Gel Nova:** an 8-block burst, 9.
- **Globs:** 4 globs circle it, then drop one by one onto 2.4-block marks, 6 physical each.
- **Mire:** a 4.5-block soul zone; lingers 4.5 s, pulsing every 0.9 s for 4 soul.
- **Brood:** splits off 3 small slimes.
- Above half health: Quake and Brood.

### Sniffer: The Rootkeeper
- **Health:** 14 × 32 = 448 effective HP. **Armor:** 5 (11 below half health). **Size:** 2.2×.
  **Gear:** none.
- **Rite:** `M.R.M / ..R.. / RR@RR / ..R.. / M.R.M` (R rooted dirt, M moss block; `.` any block, any turn); drop 1 sniffer egg in the middle.
Old ground given a body. Slow, huge and concrete: it makes the earth move.
- **Root Eruption:** three mud-and-root clusters rise in a 4.4-block ring around it, then burst
  in 2.6-block circles for 9 physical each. 1.5 s wind-up, locked 0.4 s.
- **Ancient Stomp:** the ground splits along a 12-block, 2.8-block-wide lane toward the marked
  player; the fissure races out over half a second and erupts for 10 physical as it passes.
  1.7 s wind-up, locked 0.5 s; step out of the lane.
- **Seed Pods:** three seed pods are lobbed onto marked 2.2-block spots, sprout for 0.8 s and
  burst for 6 physical each. 1 s wind-up.
- **Burrow Charge:** a mound of mud races 14 blocks down the marked lane; the path is 8
  physical, the 4-block eruption at the end is 11 physical, and the boss surfaces there. A
  raised shield facing the lane blocks the path and the eruption.
- **Primordial Wave:** an expanding ring to 8 blocks, 6 soul, 0.55 blocks a tick.
- **Below 50%:** the full kit, faster, with a ground-shaking roar.

### Snow Golem: The Snow Guardian
- **Health:** 4 × 100 = 400 effective HP. **Armor:** 2 (6 below half health). **Size:** 1.35×.
  **Gear:** none.
- **Rite:** `SSS / S@S / SSS` (S snow block; `.` any block, any turn); place an iron door in the middle last (keystone).
Small, patient, and entirely snow. Above half health it only throws and lances.
- **Snowball Volley:** eight packed snowballs, 4 physical each, one every quarter second. A
  raised shield facing the volley blocks it.
- **Ice Lance:** a 10-block strip, 2 blocks wide, 8 physical. 1.3 s wind-up.
- **Whiteout:** a 7-block, 76° fan of blinding snow in front of it, 5 soul. 1.4 s wind-up,
  locked 0.5 s; step out of the fan or behind it.
- **Powder Roll:** a snowball of snow blocks rolls 10 blocks down a marked lane, 6 physical on
  the path and 8 in a 3-block shatter at the end. A raised shield facing the lane blocks the
  path and the shatter.
- **Snowbound Sentinels:** three snowmen rise in a 4.5-block ring around it and burst in
  2.5-block frost circles after 1.5 s for 5 physical each. The snowmen mark the circles; step
  out before they burst.
- **Below 50%:** the full kit, faster. It never melts: fire resistance is part of the fight.

### Spider: The Silk Widow
- **Health:** 30× a Spider (480 effective HP). **Armor:** 4, toughness 1. **Size:** 1.8×.
  **Gear:** none.
- **Rite:** `W...W / .W.W. / ..@.. / .W.W. / W...W` (W cobweb; `.` any block, any turn); drop 4 spider eyes in the middle.
- **Venom Fang:** two quick bites; 11 physical each, poison — a raised shield facing her
  blocks each bite.
- **Pounce:** a leap onto the marked 3.5-block circle; 13 physical.
- **Web Weave:** 2 cobwebs land on marked 3-block circles: the landing bites for 5 physical,
  then the web lingers 4 s, slowing anyone standing in it (no damage over time).
- **Brood Swarm:** 3 glowing spiderlings scurry after the fighters; one that reaches its
  prey stops for 10 ticks, then bursts a 2.2-block circle for 8 physical and poison; they
  fade after 3.5 s.
- **Web Lattice:** 6 thin web strands radiate 6 blocks from her; the strands hurt for 9
  physical, the wedges between them are safe.
- Above half health: Venom Fang and Pounce. Below half health: adds Web Weave, Brood Swarm
  and Web Lattice.

### Stray: The Rimebound Archer
- **Health:** 20× a Stray (400 effective HP). **Armor:** 8, toughness 2. **Size:** 1.15×.
- **Gear:** leather hood, coat, wraps and boots; the bow **The Long Watch**, and a quiver display.
- **Rite:** `SSS / P.P / P@P / P.P / SSS` (S snow block, P packed ice; `.` any block, any turn); place a blue ice in the middle last (keystone).
- **Glacial Shot:** a 2.4-block-wide lane, 40 blocks long, 12 physical; a raised shield facing
  the Stray blocks it.
- **Icicle Fall:** 4 marked spots, 8 physical each, 2 blocks; icicles fall from 16 blocks.
- **Rime:** a 4.5-block soul zone; lingers 4.5 s, pulsing every 0.9 s for 3 soul.
- **Cold Snap:** a 7-block soul burst, 7; armour does not help.
- **The watch:** calls 2 strays.
- Above half health: Glacial Shot, Icicle Fall, Rime and the watch.

### Vex: The Unbidden Vex
- **Health:** 26× a Vex (364 effective HP). **Armor:** 4, toughness 1. **Size:** 2×.
- **Gear:** the iron sword **The Grudge**.
- **Rite:** `L.P.L / ..... / P.@.P / ..... / L.P.L` (L soul lantern, P dark oak planks; `.` any block, any turn); drop 1 iron sword in the middle.
- **Blades:** 4 swords circle it, then dive one by one onto 2-block marks, 6 physical each; a
  raised shield facing the Vex blocks them.
- **Flicker:** marks a 2.5-block ring, vanishes, and slashes for 6 where it appears; a raised
  shield facing it blocks it.
- **Ire:** a 3.5-block soul ring, 7.
- **Wail:** a 7-block soul burst, 7.
- **Brood:** calls 3 vexes.
- Above half health: Blades, Flicker and the brood.

### Vindicator: The Last Vindicator
- **Health:** 25× a Vindicator (600 effective HP). **Armor:** 15, toughness 4. **Size:** 1.35×.
- **Gear:** a full suit of iron plate and the axe **The Verdict**.
- **Rite:** `CPC / P@P / CPC` (C cobblestone, P dark oak planks; `.` any block, any turn); drop 1 book and quill in the middle.
- **Cleave:** 3 cuts, 10 each; a raised shield facing it blocks it.
- **Verdict:** a 3-block-wide lane, 30 blocks long, 14 physical; a raised shield facing the
  Vindicator blocks it.
- **Sentence:** 3 marked spots, 10 physical each, 2.2 blocks; axes fall onto them in turn.
- **Quake:** a 7.5-block burst, 10.
- **The household:** calls 2 vindicators.
- Above half health: Cleave, Verdict and the household.

### Witch: The Coven Matriarch
- **Health:** 16× a Witch (416 effective HP). **Armor:** 6, toughness 2. **Size:** 1.2×.
- **Gear:** the splash potion **The Unbound Brew** and a potion in the off hand, display only.
- **Rite:** `..N.. / .SSS. / NS@SN / .SSS. / ..N..` (N nether wart block, S spruce planks; `.` any block, any turn); place a cauldron in the middle last (keystone).
- **Flasks:** 4 flasks circle her, then fly one by one onto 2.4-block marks, 5 soul each.
- **Hex:** a 3.5-block soul ring, 6.
- **Overboil:** a 4-block soul zone; lingers 4.5 s, pulsing every 0.8 s for 4 soul.
- **Vanish:** slips 8 blocks away; no damage, it resets the range.
- **Coven:** calls 2 witches.
- Above half health: Flasks, Vanish and the coven.

### Wither Skeleton: The Cinder Knight
- **Health:** 25x a Wither Skeleton (500 effective HP). **Armor:** 12, toughness 3.
  **Size:** 1.25×. Fireproof.
- **Gear:** a chain coif, hauberk, greaves and boots; the stone sword **The Blight**.
- **Rite:** `BNB / S.S / S@S / S.S / BNB` (B blackstone, N nether bricks, S soul sand; `.` any block, any turn); drop 1 wither skeleton skull in the middle.
- **Cleave:** 3 cuts, 10 each; a raised shield facing it blocks it.
- **Cinder Wave:** a 4-block-wide lane, 26 blocks long, 10 soul; armour does not help.
- **Black Flame:** a 3.5-block soul ring, 8.
- **Roar:** a 7-block soul burst, 8.
- **The burned watch:** calls 2 wither skeletons.
- Above half health: Cleave, Cinder Wave and the watch.

### Wolf: The Grey Alpha
- **Health:** 60× a Wolf (480 effective HP). **Armor:** 2, toughness 0. **Size:** 1.45×.
  **Gear:** none.
- **Rite:** `S.S.S / .BBB. / SB@BS / .BBB. / S.S.S` (S snow block, B bone block; `.` any block, any turn); drop 2 rabbit's feet in the middle.
- **Savage Bite:** a three-blow combo; 10 physical each — a raised shield facing it blocks
  each blow.
- **Pounce:** a leap onto the marked 3.2-block circle; 12 physical.
- **Pack Howl:** speed and strength for itself, and three temporary wolves; 20-tick wind-up.
- **Frenzy:** crouches 18 ticks, then bounds after the nearest fighter for up to 24 ticks;
  its 2.2-block body hurts for 9 physical once. Slower than a sprint: turn off its path.
- **Blood Nova:** a 6-block ring around it, 30-tick wind-up; 11 physical.
- Above half health: Savage Bite, Pounce and Pack Howl. Below half health: adds Frenzy and
  Blood Nova.

### Zombie Villager: The Rotting Villager
- **Health:** 22× a Zombie Villager (440 effective HP). **Armor:** 4, toughness 1.
  **Size:** 1.15×.
- **Gear:** an emerald talisman in the off hand, display only.
- **Rite:** `P.P / C@C / PCP` (P oak planks, C cobblestone; `.` any block, any turn); place an emerald block in the middle last (keystone).
- **Lurch:** a dash, 10 on the path, 9 at the crash; a raised shield facing the lane blocks
  it.
- **Rot:** a 3.5-block soul ring, 6.
- **Plague Cloud:** a 4.5-block soul zone; lingers 5 s, pulsing every 0.9 s for 4 soul.
- **Grave Dirt:** 4 marked spots, 8 physical each, 2.4 blocks; dirt falls onto them in turn.
- **The taken:** calls 2 zombie villagers.
- Above half health: Lurch, Rot and the taken.

### Zombified Piglin: The Wrathful Dead
- **Health:** 20 × 25 = 500 effective HP. **Armor:** 9 (19 below half health). **Size:** 1.9×.
  **Gear:** gold helm, gold chest, golden sword.
- **Rite:** `..N.. / .N.N. / N.@.N / .N.N. / ..N..` (N red nether bricks; `.` any block, any turn); drop 1 golden sword in the middle.
Rot and anger. It keeps the golden blade it died with.
- **Reaping Arc:** a 5.2-block, 96° fan in front of it, 12 physical. 1 s wind-up, locked 0.4 s.
  A raised shield facing it blocks it.
- **Frenzy Leap:** it marks a 3.5-block circle under its target, crouches, then leaps and
  crashes down for 10 physical. Step out of the circle; the leap takes half a second.
- **Grave Miasma:** a 3.2-block rot circle gathers around it for 1.5 s, then leaves Wither and
  deals 5 soul to anyone still inside.
- **Butcher's Haunt:** three spectral swords circle it and dive one after another into marked
  2.4-block circles, 6 physical each; each circle is marked for about a second before its sword
  falls.
- **Dread Bellow:** 1.1 s wind-up, then a 7-block push outward, 3 soul.
- **Below 50%:** the full kit, faster, with a ragged roar.

## Mini-bosses

### Creaking: Pale Creaking (mini-boss)
- **Health:** 900 effective HP; 25% in phase 1, 75% in phase 2.
- **Armor:** 6, toughness 3. **Size:** 2.2× then 2.4×. **Gear:** none.
- **Spawn:** 50% of Creakings entering the world (a natural spawn or a creaking heart); it is
  summoned without a heart link so it can be hurt, and the heart is a display, not a block.
- **Rite:** `L...L / .PPP. / .P@P. / .PPP. / L...L` (L pale oak log, P pale moss block; `.` any block, any turn); place a creaking heart in the middle last (keystone).
- **Rite show:** eyes in the pale: orange eyes open one pair after another in the dark around the altar, pale leaves spiral in, trunks rise, a creaking heart climbs out of the ground beating, and it bursts.
- **Presence:** phase 1: a creaking heart beats in its chest (faster below half), leaves falling off it. Phase 2: pale moss hangs swaying off its shoulders, ash drifting. The heart bursts at the false death; phase 2 rises out of rings of roots knotting together.
- **Telegraphs:** bark pale while aiming, heart orange for the last 0.45 s; squares and rings of roots.
- **Stillbreak:** it goes rigid, a 15-block lane (2.2 wide) marked to the target, then is suddenly at its end: 11 physical. Twice in its second wind.
- **Rootsquares:** 3.2-block squares (crossed corner to corner) under the target and other fighters, 3 (5 in its second wind); roots burst from each: 8 physical, thrown up.
- **Heartbeat** (phase 2): three beats; each a ring rolls out from it to 16 blocks, ankle high (0.9): jump it. 6 soul.
- **Pale Grove** (phase 2, second wind only): it roots itself; 10 trunks tear up out of marked 2.4-block squares around it over 3.5 s, about half on fighters: 9 physical each.
- Phase 1: Stillbreak and Rootsquares. Phase 2 above half health: those and Heartbeat.

### Evoker: Rift Evoker (mini-boss)
- **Health:** 40× an Evoker (960 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 8, toughness 4. **Size:** 1.9× then 2×.
- **Gear:** a **Riftwood Staff** (blaze rod) and **The Rite's Promise** (totem of undying) in
  the offhand; no armor.
- **Spawn:** 40% of Evokers entering the world (mansion, raid or summon).
- **Rite:** `D.D.D / .WWW. / DW@WD / .WWW. / D.D.D` (D dark oak log, W dark oak planks; `.` any block, any turn); drop 1 totem of undying in the middle.
- **Showpiece:** its totem circles it.
- **Phase 1:** Fang Cascade (4 marked bone spots detonate in sequence 0.3 s apart; 9 physical each) and its vanilla fangs.
- **Transition:** about 5 s plus up to 2 s of jitter.
- **Phase 2:** above half health it uses Fang Cascade and Totem Orbit (the totem circles at 4.5 blocks for 1.3 s, then spins; 8 soul band); below half it adds Fang Pillars (3 bone pillars rise and burst, 10 physical), Vex Swarm (3 vexes), Rift Bolt (3 soul shots, 9) and Wololo Sweep (a ray sweeps 180° out to 10 blocks over 1.6 s; 8 soul).
- **Death:** the words are spent.

### Iron Golem: The Iron Warden (mini-boss)
- **Health:** 8× an Iron Golem (800 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 14, toughness 8, and +12 armor / +6 toughness below half health in either phase.
  **Size:** 1.35× then 1.55×. **Gear:** none.
- **Rite:** `MIM / I@I / MIM` (I iron block, M mossy cobblestone; `.` any block, any turn); place a carved pumpkin in the middle last (keystone).
- **Phase 1 (25%):** one telegraphed **Sweep** (a raised shield facing it blocks it); otherwise
  its vanilla walking and fists.
- **Transition:** it dies for real (no loot), a short silence whose length is randomized, its
  iron pulling back together; then phase 2 rises 1.55× with a title and a chat line.
- **Phase 2 (75%), above half:** Sweep, **Seismic Slam** (an iron construct assembles and
  hovers over the marked 6.5-block circle, shaking, then crashes down; 20 physical),
  **Iron Cage** (iron bars close around the mark: a 4.5-block ring with a safe 1.7-block
  centre; only the ring hurts, 12 physical).
- **Phase 2, below half:** adds **Iron Charge** (a locked lane it rushes down; a raised shield
  facing it blocks it; 15 physical) and **Magnetic Nova** (a 9-block pull with orbiting
  lodestones, then a 5-block slam; 14 physical). Armor goes on below half.

### Piglin Brute: The Gilded Warden (mini-boss)
- **Health:** 16× a Piglin Brute (800 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 16, toughness 4. **Size:** 1.3× then 1.7×.
- **Gear:** gold crown, plate, greaves and sabatons; the golden axe **Goldtooth**.
- **Rite:** `G...G / .PPP. / .P@P. / .PPP. / G...G` (G gilded blackstone, P polished blackstone bricks; `.` any block, any turn); drop 1 golden helmet in the middle.
- **Phase 1:** its vanilla attacks; 35% of picks are Gore Charge (a dash, 14 on the path, 14 at
  the crash; a raised shield facing it blocks it).
- **Transition:** about 5 s, jittered; the gold rings it once and it rises larger.
- **Phase 2:** above half, Gore Charge or Goldtooth (a 3.6-block-wide lane, 34 blocks long, 14
  physical; a raised shield facing it blocks it). Below half it adds Tribute (4 gold blocks fall
  on marked spots, 12 physical each, 2.8 blocks), War Cry (a 10-block burst, 8, and speed and
  strength for it) and calls 2 more brutes.

### Polar Bear: The Glacier Bear (mini-boss)
- **Health:** 30 × 30 = 900 effective HP; 25% in phase 1, 75% in phase 2. **Armor:** 4 (12
  below half health). **Size:** 1.8× then 2.1×. **Gear:** none.
- **Rite:** `S.P.S / ..P.. / PP@PP / ..P.. / S.P.S` (P packed ice, S snow block; `.` any block, any turn); drop 8 salmon in the middle.
Two phases. The first is a quarter of its health and only its plainest moves; it falls, and the
winter comes back larger.
- **Phase 1 (25% health):** **Maul** (a 4-block, 100° swipe in front of it, 10 physical; a raised
  shield facing it blocks it) and **Ice Charge** (a 13-block dash, 8 + 11 in a 3.5-block crash;
  a raised shield facing the lane blocks both), with a slower rhythm.
- **The false end:** it dies for real (no loot), and the cold gathers for 9 s plus up to 2 s of
  jitter. It is untouchable and attacks nothing during the silence.
- **Phase 2 (75% health, size 2.1):** the title and line land as it rises. Above half its own bar
  it uses Maul, Ice Charge and **Glacial Roar** (an expanding 8-block ring, 6 soul); below half
  the rest joins in:
  - **Avalanche:** a wall of snow blocks rolls out 11 blocks from it across a 9-block width for
    11 physical; the wall is the zone. 1.5 s wind-up, locked 0.4 s.
  - **Glacial Breath:** an 8-block, 56° fan of freezing air in front of it, 6 soul. 1.4 s
    wind-up, locked 0.5 s; step out of the fan or behind it.
- **Below half of phase 2:** the full kit, faster, with a roar and a snow burst.

### Ravager: The Unyoked Ravager (mini-boss)
- **Health:** 8.5× a Ravager (850 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 12, toughness 5. **Size:** 1.15× then 1.35×. **Gear:** none.
- **Rite:** `.H. / HLH / H@H / HLH / .H.` (H hay block, L dark oak log; `.` any block, any turn); drop 1 saddle in the middle.
- **Phase 1:** its vanilla attacks; 35% of picks are Gore Charge (14 on the path, 16 at the
  crash; a raised shield facing it blocks it).
- **Transition:** about 6 s, jittered; the road shakes and it rises larger.
- **Phase 2:** above half, Gore Charge or Tusk Frenzy (3 hits, 12 each; a raised shield facing it
  blocks it). Below half it adds Earthbreak (4 marked spots, 12 physical each, 3.2 blocks; rubble
  falls onto them in turn) and Bellow (a 12-block burst, 8), and 2 pillagers ride out with it.

### Zoglin: The Fearless Zoglin (mini-boss)
- **Health:** 18x a Zoglin (720 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 10, toughness 4. **Size:** 1.2× then 1.45x. **Gear:** none. Fireproof.
- **Rite:** `.C.C. / C...C / ..@.. / C...C / .C.C.` (C crimson stem; `.` any block, any turn); drop 4 warped fungi in the middle.
- **Phase 1:** its vanilla attacks; 40% of picks are Gore Charge (14 on the path, 12 at the
  crash; a raised shield facing it blocks it).
- **Transition:** about 2 s, jittered; it snorts, shakes and rises larger.
- **Phase 2:** Gore Charge (a raised shield facing it blocks it), Leap Gore (a 4.5-block landing,
  14), Stampede (4 marked spots, 10 physical each, 2.8 blocks; the ground bursts under them in
  turn), Tusk Frenzy (3 hits, 10 each; a raised shield facing it blocks it) and Bellow (an 8-block
  burst, 10). It starts slower at full health and presses harder as it falls.

## Major bosses

### Wither: Devourer of Souls

A two-phase fight. Between its signature attacks it still does everything a vanilla Wither
does (skull volleys, its armored half).

#### The fight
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
- **Damage kinds:** Soul Rend, Soul Blade and Soul Whirl are physical; the meteors and the
  rebirth's soul-fire ring are soul.
- **Blocking:** face the Wither against Soul Rend and Soul Whirl, and face the hilt (or look up
  at the falling blade) against the Soul Blade. A blocked hit does no damage but wears the
  shield.

#### Phase 1: Wither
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

#### The rebirth
- **Silence:** about 4.5 s of nothing.
- **Rebuilding:** for about 14.5 s it rebuilds itself from soul sand and skulls.
  - The skulls circle, then hover and tremble, then slam into place.
  - Big text on screen: **"Not Yet..."**
- **Soul-fire ring:** while it rebuilds, a ring of soul fire burns on the ground around it.
  - After 1 s, players inside take 2 hearts every second (armor doesn't help).
  - It never kills in one hit. Step out of the ring to be safe.
- **The rise:** a roar and a shockwave, and it's back.

#### Phase 2: Wither, Devourer of Souls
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
- **Death:** it speaks its last words and drops its loot; the nether stars it kept implode and
  scatter first.

### Warden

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

### Zombie: The Hollow Lord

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

#### The sword throw
- It tears the diamond sword out of its hand, and a **giant blade falls out of the sky** toward
  a player — **two or three times**, each onto a fresh marked ring.
- Each ring follows the target until it locks, then turns orange just before impact. Anything
  inside takes physical damage; armor and a raised shield help.
- The lord stands still for the whole sequence. After the last drop the sword tears back
  through the air into its hand, its remaining durability with it.
- It cannot throw while its sword is broken.

#### The dash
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

#### The stomp
- It crouches inside a **wide** ring around itself for about **two seconds** — wider than the
  sword throw's ring. That ring is exactly the impact zone, and turns orange just before the
  leap.
- Then it leaps and slams back down on the same spot. Anything on the ground inside the ring
  takes physical damage; a raised shield facing it blocks the landing, and **jumping** keeps
  your feet above the ground shockwave.
- The ground answers: closing charge rings rooted by a soul column, then expanding shockwave
  rings, eight cracks thrown across the ground, a soul pillar and a high sonic ring at the slam.

#### The arrival
- The altar and the offering are spent first. Rotten flesh tears out of the bare ground and
  pulls itself into the shape of a giant body — helm, chest, arms, legs — while a storm cracks
  around it, then the lord tears in between the pieces.
- **Death:** its body implodes, then bursts apart into scattered rotten flesh and is gone.

### Skeleton: The Bonewright

A skeleton lord in old diamond armor, its bow already drawn. One phase. It fights with the
skeleton's own bow, made a boss's bow, and with one move of its own: an arrow rain.

- **Rite:** `B.B.B / .D.D. / B.@.B / .D.D. / B.B.B` (B bone block, D deepslate diamond ore; `.` any block, any turn); drop 16 spectral arrows in the middle.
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

#### Arrow Rain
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

### Elder Guardian: Ancient Guardian

A two-phase major boss found in Ocean Monuments; no rite calls it.

- **Health:** 12× an Elder Guardian (960 effective HP); 25% in phase 1, 75% in phase 2.
- **Armor:** 10, toughness 4. **Size:** 2.2× then 2.4×. **Gear:** none. Water breathing.
- **Spawn:** an Elder Guardian in an Ocean Monument has a 50% chance to be the boss (no rite).
- **Showpiece:** the heart of the sea circles it.
- **Phase 1:** Prismarine Sweep (a ray sweeps a 140° sector out to 16 blocks over 1.6 s; 8 soul) and Tide Cage (a ring of 8 prismarine pillars closes from 8 to 2.5 blocks over 1.7 s; the moving ring deals 5 soul), plus its vanilla beam.
- **Transition:** about 5 s plus up to 2 s of jitter.
- **Phase 2:** above half health it uses Prismarine Sweep and Rift Orbit (3 prismarine crystals circle at 6 blocks for 1.4 s, then spin; 9 soul band); below half it adds Abyssal Pillars (3 prismarine-brick pillars rise and burst, 10 soul), Guardian Call (2 guardians) and Tidal Wall (a 6-column prismarine-brick wall marches 16 blocks along a marked lane; 9 soul once).
- **Death:** the deep falls silent.

## The final boss

### Ender Dragon: The Last Flight (final boss)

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
- **Void Cascade** (phase 1, and after): a shard is called out of the dark for each player and
  circles the dragon while the sky gathers, then flies out to hang over a ring; it hangs or falls
  into it, the ring turning pale before the drop; **9 soul** centre, **4** edge. The shard aimed at where each
  player stood is the one so called.
- **Wing Gale** (phase 2+): a **10-block** ring under it; feathers ride the gathering wind and are
  thrown out with the beat, which throws everyone out; **12 physical** and a push. A raised shield
  facing it blocks it.
- **Ender Storm** (phase 2 below half+): a storm band on the ground around each player — **2.6**
  to **4.4** blocks out hurts, the eye inside **2.6** is safe, and so is ground beyond **4.4**.
  A lightning spire hangs over each eye while the bands gather; when they turn pale, lightning
  falls all around each band for **10 soul**. One ring may strike a moment later.
- **Breath of the End** (phase 2 below half+): a lasting **26°** cone on the ground; once it is
  breathing the cone turns to follow its target at **32°** a second, so run wide of it;
  **6 soul** each second still inside it.
- **Crystal Lance** (phase 2 below half+): a line from the ground under it to each player, with a
  crystal lance hanging over it. The lines follow until half a second before the strike, then
  **11 soul** along each.
- **Skyhammer** (phase 3): it rises **26 blocks** with a giant hammer of sky over the mark and
  dives onto it; **15 physical** centre, **7** edge. A raised shield facing the impact blocks it.
- **Starless Barrage** (phase 3): **4 waves**, **2 stars per player** each. The first ring hunts
  its player for **1 s** before locking; the rest mark the ground around them. Each star falls
  once its ring locks; **8 soul**.
- **Turning Eye** (phase 3): a great eye floats over the fountain and a beam sweeps one full turn
  from it; **12 soul** once per sweep, so step out of its line.
- **Skyfall** (phase 3 below half, once): a ward of crystals rises around the fountain's
  **13-block** circle; everything on the island outside it is **14 soul** and a push. The pale
  ward ring is the only safe ground.
- **The Yielding** (phase 3 below half, once): it sets down, opens its guard and takes
  **double damage** for **7 s**; a light and circling motes show its opened heart.
- Phase 2 above half **its own** bar brings Void Cascade and Wing Gale; below half it adds Ender
  Storm, Crystal Lance and Breath of the End. Phase 3 uses the full kit, faster.
- Its vanilla bar keeps its name; the mod adds no second one.

## Advancements

- The **Just Another Bosses** tab lists every boss, each locked until you beat it.
- Beating a boss for good (its last phase) awards its advancement to every player who hurt
  it, however far away, and to those nearby at its fall.
- **Mob bosses:**
  - Blaze: **Cinder Blaze**.
  - Bogged: **Bogged Archer**.
  - Breeze: **Gale Breeze**.
  - Cave Spider: **The Deep Stalker**.
  - Copper Golem: **The Copper Timekeeper**.
  - Creeper: **Fuse Creeper**.
  - Drowned: **The Drowned Captain**.
  - Enderman: **The Rift Seer**.
  - Endermite: **Pearl Endermite**.
  - Ghast: **Wailing Ghast**.
  - Guardian: **Tide Guardian**.
  - Hoglin: **Crimson Hoglin**.
  - Husk: **Dune Husk**.
  - Magma Cube: **Molten Cube**.
  - Parched: **Desert Parched**.
  - Phantom: **Night Phantom**.
  - Piglin: **The Hoardkeeper**.
  - Pillager: **The Raid Captain**.
  - Silverfish: **The Infested Nest**.
  - Slime: **The Devouring Slime**.
  - Sniffer: **The Rootkeeper**.
  - Snow Golem: **The Snow Guardian**.
  - Spider: **The Silk Widow**.
  - Stray: **The Rimebound Archer**.
  - Vex: **The Unbidden Vex**.
  - Vindicator: **The Last Vindicator**.
  - Witch: **The Coven Matriarch**.
  - Wither Skeleton: **The Cinder Knight**.
  - Wolf: **The Grey Alpha**.
  - Zombie Villager: **The Rotting Villager**.
  - Zombified Piglin: **The Wrathful Dead**.
- **Mini-bosses:**
  - Creaking: **Pale Creaking**.
  - Evoker: **Rift Evoker**.
  - Iron Golem: **The Iron Warden**.
  - Piglin Brute: **The Gilded Warden**.
  - Polar Bear: **The Glacier Bear**.
  - Ravager: **The Unyoked Ravager**.
  - Zoglin: **The Fearless Zoglin**.
- **Major bosses:**
  - Wither: **Devourer of Souls**.
  - Warden: **What the Silence Hid**.
  - Hollow: **Undead Lord**.
  - Bonewright: **The Last Archer**.
  - Elder Guardian: **Ancient Guardian**.
- **Final boss:**
  - Ender Dragon: **The Last Flight**.
- All boss advancements are earnable and count toward the End's seal.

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
