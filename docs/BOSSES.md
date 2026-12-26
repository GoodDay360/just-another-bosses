# Bosses: every ability

> **Spoilers.** This page explains every boss's moveset. If you'd rather learn them the hard
> way, close it now.

Numbers are the defaults. Server owners can change all of them in
`config/just_another_bosses/<boss>.toml`.

## How to read this page

- **Two phases.** Every boss fights in two phases. The first is a smaller, slower opening
  moveset; when it falls, the boss's own second-wind rise plays where it fell and the second
  phase rises with the rest of its kit, a faster rhythm and a new name. **Major bosses** (Wither, Warden,
  Hollow Lord, Bonewright, Ancient Guardian) and the **final boss** (Ender Dragon) have their
  own rules, described in their sections; the Wither and the Warden keep their original
  numbers.
- **Undead bosses** never burn in sunlight: the Rift's hold keeps the daylight off them.
- **Rites.** Every boss is called by its **rite** (the Wither and the dragon are met where
  they already are). The Creaking, Evoker and Elder Guardian can also be the boss when the
  world spawns one of their mob (noted on their entries).
- **Sizes.** Every boss's size comes from one shared table (`sizes.toml`): entries give the
  tier, the final height in blocks (a player is 1.8) and the scale over vanilla; flat or wide
  mobs are sized by bulk, noted per boss. Reach, radii, particles and displays scale with it.
- **Bespoke fights.** Every boss has its own moves, look, sound, rite and second-wind rise;
  no move or animation is shared between bosses. Each rite and second wind is cast inside the
  boss's own rotating magic circle (dust rings, rune band, star polygon, glowing runes and
  motes carried by displays) with its own arcane chord.
- **Rhythm.** There is no fixed gap between attacks: mostly a random pause, sometimes a quick
  follow-up. Phase 1 keeps to a smaller, slower kit; phase 2 brings the whole kit out at once
  from its first breath, and below half of phase 2 it uses everything faster (often with a
  short enrage) and, where noted, puts on armor. "Above half" lists are the opening kit; the
  rest joins in below half of phase 1 and all of phase 2.
- **Telegraphs.** Every attack is marked on the ground before it lands. Each boss has its own
  aiming and locked colours (listed on its entry): the marker follows you until it locks,
  turns its locked colour for the last few ticks, and the marked zone is the zone that hurts.
- **Openings.** After an attack the boss rests for a moment — that pause (and any stagger or
  opening noted on its entry) is your window to hit it.
- **Damage.**
  - **Physical:** armor reduces it, and a raised shield facing the blow blocks it.
  - **Soul:** ignores armor (Protection still reduces it) and a shield can't stop it unless
    noted; step out of the marked zone.
  - **Shields:** a raised shield facing a physical hit blocks it — no damage is dealt and the
    shield wears. Area bursts, clouds and falling sky strikes are not blocked unless the entry
    says otherwise. The Warden's Resonant Wave is a Soul wave a raised shield can stop.
- **Rites.** An altar laid flat on the ground, up to 5×5, in any of its four turns: the
  pattern is shown row by row, north first, `@` the middle, `.` any block. It wakes one of two
  ways: an **offering** dropped into the middle, or a **keystone** block placed in the middle
  last. Every rite plays the boss's own summoning cinematic. The altar, the offering and the
  keystone are consumed as the boss rises. `/boss` draws the exact pattern and what wakes it. Every rite needs something found in the world
  (a structure, a biome, a drop, a craft with a rare part), and nothing from the End.
- **Gear** is for look and armor only: it never drops, and it is counted inside the boss's
  armor stat, never on top of it. A bracketed armor value is the one it has below half health.
- **Scaling.** Unless an entry says otherwise, each extra player nearby adds 12.5% health,
  counting up to 6 players. The whole roster except the Wither and the Warden also fights with
  a global hide: +35% health (+25% more for kinds Smite, Bane of Arthropods or Impaling strike:
  undead, arthropods, drowned and guardians), never below 700 effective health with one player,
  and bonus armor (+7 armor/+3 toughness for light hides, +4/+2 for heavy hides). The Health
  and Armor numbers on each entry are the base before that hide.

## Mob bosses

### Blaze: Cinder Blaze
- **Tier & size:** Humanoid duelist, 3.6 blocks (2.00×). **Two phases** (35% / 65%; phase 2 **Cinder Blaze: The Unquenched**). **Health:** 25× a Blaze. **Armor:** 3, toughness 1. Fireproof.
- **Rite:** `MMMMM / M...M / M.@.M / M...M / MMMMM` (M magma block); drop 4 fire charges. The Well of Cinders boils the altar and climbs out of it.
- **Tells:** ember orange while aiming, white-hot once locked.
- **Signature — Cinder Lattice (Soul):** two sets of parallel burning lanes (3 lanes, 4 below half; 10.5 Soul each; 22 long, 1.15 wide), the second set crossing the first a beat later. Every lane is anchored by a planted **blaze rod**: strike its hitbox before the set locks to snuff that lane (one more gap). Stand in the gaps.
- **Cinder Rods (Physical impact / Soul burst):** 3 rods (4 below half) thrown onto 2.1-block marks, 14 Physical (a shield facing the mark holds); each sticks, then bursts in a marked cross (5.5 long, 0.9 wide), 9 Soul.
- **Flare Step (Soul):** vanishes in smoke; a 4.4-block ring behind the target closes and bursts, 11 Soul centre to 5.5 at the rim. Twice below half.
- **Sunfall (Soul, phase 2 below half):** climbs 6 blocks and gathers a magma sun over an 11.5-block ring (1.9 s), then drives it down, 12 Soul centre to 4.8 at the rim; about 0.8 s spent afterwards.
- **Weakness & prep:** break the lattice rods to open lanes; fire resistance and a shield (for the rod impact) help; step off the drawn rings and strips.
- Phase 1: Cinder Rods, Cinder Lattice. Phase 2 adds Flare Step, then Sunfall below half.

### Bogged: Bogged Archer
- **Tier & size:** Humanoid duelist, 3.6 blocks (1.81×). **Two phases** (35% / 65%; phase 2 **Bogged Archer: The Sunken Oath**). **Health:** 30× a Bogged. **Armor:** 2, toughness 2. **Gear:** the bow *The Fen's Answer*.
- **Rite:** `.R.R. / RMMMR / .M@M. / RMMMR / .R.R.` (R mangrove roots, M mud); drop 4 tipped arrows. The fen gives it back in a burst of mud and spores.
- **Tells:** moss green while aiming, bile yellow once locked.
- **Signature — Rootsnare (Physical bind):** 3 patches (4 below half) around its prey; the centre one tracks until locked, then they stay active 4 s. **Standing still (< 0.035 blocks/tick) winds root coils around you for 16 ticks, then they seize: 9 Physical and Slowness III for 2 s. Moving snaps the coils.** A lane of roots also tears from the archer outward along the ground (18 long, 1.3 wide; Physical; three lanes fanned below half).
- **Fen Rain (Physical, overhead shield blocks):** 5 marks (7 below half) bloom around the target, an arrow falling into each, 11 Physical (2.25-block marks).
- **Spore Bloom (Soul):** a giant mushroom swells on a 5-block ring (about 1.7 s) and bursts, 10.5 Soul centre to 5.8 at the rim; two below half.
- **Drowning Shot (Physical, phase 2):** a giant arrow down a marked 28-block lane (1.65 wide), 16 Physical.
- **Weakness & prep:** keep moving (movement resets the coils); a shield turns Fen Rain and Drowning Shot; stay out of the patches and the lane; ranged pressure helps.
- Phase 1: Fen Rain, Rootsnare. Phase 2 adds Spore Bloom, then Drowning Shot below half.

### Breeze: Gale Breeze
- **Tier & size:** Humanoid duelist, 3.6 blocks (2.03×). **Two phases** (35% / 65%; phase 2 **Gale Breeze: The Endless Gale**). **Health:** 16× a Breeze. **Armor:** 3, toughness 1.
- **Rite:** `..T.. / .CTC. / TT@TT / .CTC. / ..T..` (T tuff bricks, C chiseled tuff bricks); drop 3 breeze rods. The gale gathers and climbs out of the altar.
- **Tells:** sky blue while aiming, storm violet once locked.
- **Signature — Wind Currents (Cyclone Lanes, Physical):** tornado lanes (4.1 wide, 19 long) drawn across the target toss what they touch, 9 Physical each, and **launch** victims upward; a ring marks where you will land (20 ticks), then bursts for 10 Physical (shield blocks; half at the rim; 2.3-block ring). Two tornadoes (three below half), 0.6 s apart.
- **Downburst (Physical, overhead shield blocks):** a 3.3-block ring under the target and up to two other fighters; the sky slams down, 11.5 Physical. Two more rings below half.
- **Gale Crescents (Physical):** an 18-block, ~86° wedge; a crescent of wind rolls across it, 10.5 Physical. Three wedges below half.
- **Eye of the Storm (Physical, phase 2 below half):** rises into a storm that drags everyone within 20 blocks toward it for 2.3 s over a 7.5-block ring, then bursts, 15 Physical centre to 7.5 at the rim.
- **Weakness & prep:** steer off the landing marks in the air; keep moving off the lanes; a shield and Feather Falling help.
- Phase 1: Cyclone Lanes, Downburst. Phase 2 adds Gale Crescents, then Eye of the Storm below half.

### Cave Spider: The Deep Stalker
- **Tier & size:** Humanoid duelist (wide), 3.4 blocks (6.8×). **Two phases** (35% / 65%; phase 2 **The Brood-Mother Below**). **Health:** 40× a Cave Spider. **Armor:** 4, toughness 1.
- **Rite:** `FPF / ... / .@. / ... / FPF` (F oak fence, P oak planks); drop 3 fermented spider eyes.
- **Tells:** deep venom teal while aiming, acid green once locked.
- **Signature — Venom Brood:** venom blows lay charges (max 4) shown as a green halo and a **Weakness** icon (I–III). **Milk** clears them, and they fade over time; at 3 charges a ring closes on you as warning, at 4 the venom bursts for 9 Soul. **Egg Sacs** hang overhead: break one (strike hitbox) to pop it, or it hatches venom on its circle (8 Soul) and cave spiderlings.
- **Venom Bite (Physical, shield facing it blocks):** a 120° fang arc, 15 damage, two bites (three below half); each bite lays a venom charge.
- **Venom Spray (Soul):** a 58° cone, 10 blocks, 10 damage; lays a venom charge. A quicker second cone below half.
- **Ceiling Drop (Physical, overhead shield blocks):** hangs on a silk thread (under a low roof if there is one) and drops onto the locked circle, 16 damage + venom; a second drop below half.
- **Egg Sacs (phase 2):** 3 hanging sacs timed 8 ticks apart; each hatch is 8 Soul in its circle plus 2 cave spiderlings.
- **Toxic Veil (Soul, phase 2 below half):** a circle bursts for 9 Soul + venom, then mists for 3.2 s, laying venom (no damage) on whoever stays in it.
- **Weakness & prep:** milk cleanses venom; a shield blocks Venom Bite and Ceiling Drop; break sacs before they hatch; step out of cones and circles.
- Phase 1: Venom Bite, Venom Spray, Ceiling Drop. Phase 2 adds Egg Sacs and Toxic Veil below half.

### Copper Golem: The Copper Timekeeper
- **Tier & size:** Humanoid duelist (small), 3.6 blocks (3.6×). **Two phases** (35% / 65%; phase 2 **The Final Hour**). **Health:** 35× a Copper Golem. **Armor:** 6 (12 below half). It never oxidizes during the fight.
- **Rite:** `GCG / C@C / GCG` (G waxed copper grate, C waxed cut copper); place a bell in the middle last (keystone).
- **Tells:** warm copper while aiming, electric gold once locked.
- **Signature — Clockwork Storm:** every beat (`beat_seconds` 1.75) the bell tolls and lightning strikes a closing mark placed half a beat early on each fighter's ground (8.5 Soul, radius 2.75). **Move on the beat.**
- **Bell Toll (Physical, shield facing it blocks):** three rings roll out from its body (radius 7.8, 12.5 each) and hasten the next 3 beats to half interval.
- **Rod Grid (Physical spark 8.5):** plants 4 copper rods in a ring around the mark. **Each standing rod conducts its own storm mark every beat** (rod radius 2.95) and lasts 10 s; break a rod (strike hitbox) to stop it.
- **Arc Discharge (Soul):** a ring around its body (radius 6.2, 10.5) discharges twice, a beat apart.
- **Magnet Pull (no damage):** a 9.5-block marked ring drags everything inside toward its body for 0.7 s.
- **Hour Hand (Physical, shield facing it blocks; phase 2 below half):** a half-disc clock face (radius 8.0); the hand sweeps across it over 1.2 s, 12.5 to whatever it passes.
- **Weakness & prep:** break the rods to thin the storm; step out of the marked rings; a shield stops Bell Toll and Hour Hand; keep moving on the beat.
- Phase 1: Bell Toll, Rod Grid. Phase 2 adds Arc Discharge and Magnet Pull, then Hour Hand below half.

### Creeper: Fuse Creeper
- **Tier & size:** Humanoid duelist, 3.6 blocks (2.12×). **Two phases** (35% / 65%; phase 2 **Fuse Creeper: Fuse Unbound**). **Health:** 25× a Creeper. **Armor:** 2, toughness 1. Its vanilla fuse is held at zero; it never self-destructs.
- **Rite:** `M...M / .M.M. / ..@.. / .M.M. / M...M` (M mossy cobblestone); place a tnt in the middle last (keystone). The fuse is lit and everything goes off.
- **Tells:** creeper green while aiming, flashing white once locked. A closing ring and a hiss climbing in pitch show the fuse.
- **Signature — The Fuse:** a hiss counts down (6 s) to a detonation (Physical 15, radius 9.5, shield facing it blocks) that then re-lights. **Knockback resets it** (any real shove, punch or blast push); **its own blasts charge it** (each knocks 1.5 s off, with a short grace).
- **Fuse (Physical, shield facing it blocks):** a quick self-detonation: a ring closes around its body (radius 7.5), then 16 damage.
- **Chain Blast (Physical):** a spark runs down a marked zigzag of powder (4 stretches, 6 below half; 1.3 wide); each stretch explodes as it passes, 11 damage, feeding the fuse.
- **Shrapnel Bloom (Physical):** 3 wedges (5 below half; ~49°, reach 13.5) fan around it and blast stone, 13 damage each; stand in a gap. Feeds the fuse.
- **The Last Fuse (Physical / Soul, phase 2 below half):** climbs a smoke column; three volleys of lightning on marked 2.7-block rings under the fighters (10 Soul), then drops into a marked crater (radius 8.5) for 16 Physical centre to rim. Feeds the fuse.
- **Weakness & prep:** hit it with knockback to reset the fuse, and step away from its own blasts; a shield stops the detonation and the physical blasts; burst it after it commits.
- Phase 1: Fuse, Chain Blast. Phase 2 adds Shrapnel Bloom, then The Last Fuse below half.

### Drowned: The Drowned Captain
- **Tier & size:** Humanoid duelist, 3.6 blocks (1.85×). **Two phases** (35% / 65%; phase 2 **Admiral of the Sunken Fleet**). **Health:** 24× a Drowned. **Armor:** 8, toughness 3. **Gear:** a trident.
- **Rite:** `.S. / S.S / S@S / S.S / .S.` (S spruce planks); drop a heart of the sea.
- **Tells:** brine green while aiming, brass gold once locked.
- **Signature — Anchor Chain (Anchor Toss, Physical, shield facing the Captain blocks):** hurls an anchor onto a 3.0-block circle, 10 Physical. Anyone inside is **hooked**: a chain drags them toward him for 3.2 s while a 3.5-block slam circle winds up at his feet (15 Physical, 50% rim). **Strike the anchor's hitbox to sever the chain:** the haul and slam end and he stumbles dazed 1.6 s.
- **Undertow Pull (Soul):** an 11-block, 115° cone surges back toward him, 10 Soul and a strong drag; step out of the cone.
- **Trident Return (Physical):** a marked 16-block lane; 11 Physical out, then the trident hovers and returns along it for 15 Physical. A shield facing him blocks the throw, a shield facing the far end blocks the return. Twice below half.
- **Bilge Burst (Soul):** a 5.6-block circle around him bursts for 12 Soul + shove; no safe centre.
- **Barnacle Mines (Soul, phase 2 below half):** 3 (4 below half) sea mines arm around the prey (1.9-block trigger, 2.9-block blast, 13 Soul); stepping inside the trigger ring sets one off, untripped mines fizzle.
- **Weakness & prep:** sever the anchor chain; shields for the throws (both ends); step out of cones, circles and mine rings; soul moves ignore armor.
- Phase 1: Anchor Toss, Undertow Pull, Trident Return. Phase 2 adds Bilge Burst and Barnacle Mines below half.

### Enderman: The Rift Seer
- **Tier & size:** Humanoid duelist, 3.5 blocks (1.21×). **Two phases** (35% / 65%; phase 2 **The Unblinking Eye**). **Health:** 12× an Enderman. **Armor:** 6, toughness 2.
- **Rite:** `O.O.O / ..... / O.@.O / ..... / O.O.O` (O obsidian); drop 3 eyes of ender.
- **Tells:** violet while aiming, pale flare-pink once locked.
- **Signature — The Gaze (Staring Tether, Soul):** locks a tether and marks the ground under its prey (3.8-block circle, follows you); at the end, 12 Soul (40% rim) and Blindness 5 s. **Break the stare** with cover, a standing Pillar Take pillar or water: the tether snaps and it reels dazed 15 ticks (milk lifts Blindness).
- **Blink Strike (Physical, shield facing the landing circle blocks):** marks a 2.8-block circle past the prey; two crossing strips through it are the hitbox, 14 Physical. Twice below half.
- **Pillar Take (Physical, shield facing a footprint blocks):** 3 footprints (4 below half); obsidian pillars erupt from each (2.4-block), 13 Physical, and stay 4 s as cover you can use to break the Gaze.
- **Rift Step (Soul, phase 2 below half):** a rift circle on the prey's spot; it blinks onto the mark and bursts, 11 Soul; a second rift follows.
- **Rift Bloom (Soul, phase 2 below half):** 6 petals (8 below half) on a 4.2-block ring (2.0-block petals), 12 Soul each; the centre and outside are safe.
- **Weakness & prep:** break line of sight or stand in water; shields for the physical teleports and pillars; step off marks; a water bucket is a handy stare-breaker.
- Phase 1: Staring Tether, Blink Strike, Pillar Take. Phase 2 adds Rift Step and Rift Bloom below half.

### Endermite: Pearl Endermite
- **Tier & size:** Humanoid duelist (small), 3.4 blocks (11.33×). **Two phases** (35% / 65%; phase 2 **Pearl Endermite: The Opened Door**). **Health:** 60× an Endermite. **Armor:** 4, toughness 1.
- **Rite:** `COC / O@O / COC` (C chiseled stone bricks, O obsidian); drop 4 ender pearls.
- **Tells:** pearl teal while aiming, pale mint once locked.
- **Signature — Pearl Gates:** leaves glowing **pearls** standing in the arena (pearl display + strike hitbox); each hit shatters a pearl. **Gate Rush (Physical, shield facing a pearl blocks):** tops its pearls up to 3 and marks a 2.8-block burst on each; it rushes them one after another 6 ticks apart, 11 Physical each, spending each pearl. Smash every pearl and it stumbles out dazed 40 ticks.
- **Blink Bite (Physical, shield facing the pearl blocks):** blinks to the nearest pearl and snaps down a marked lane (12 long, 1.05 wide; 14 Physical) into a 2.6-block bite circle (14 Physical). With no pearl standing it twitches dazed 34 ticks.
- **Debt Mark (Soul):** a 3.5-block circle under the prey snaps for 10 Soul + Slowness 3.5 s; a pearl inside the circle shatters and pays the debt instead.
- **Orbit Spin (Physical):** blinks onto a 4.2-block ring and spins a 2.3-block blade around you, 11 Physical, once each; step out or into the centre.
- **Burrow Bite (Physical, shield facing the burst blocks):** tunnels under the ground and bursts up through a 3.0-block circle, 13 Physical.
- **Weakness & prep:** destroy the pearls (fast weapon or bow); shields block Gate Rush, Blink Bite, Orbit Spin and Burrow Bite; milk for the debt's slowness.
- Phase 1: Gate Rush, Blink Bite. Phase 2 adds Debt Mark, then Orbit Spin and Burrow Bite below half.

### Ghast: Wailing Ghast
- **Tier & size:** Giant, 7.0 blocks (1.75×). **Two phases** (35% / 65%; phase 2 **Wailing Ghast: The Endless Cry**). **Health:** 16× a Ghast. **Armor:** 2, toughness 1.
- **Rite:** `B.S.B / .SSS. / SS@SS / .SSS. / B.S.B` (S soul soil, B bone block); place crying obsidian in the middle last (keystone).
- **Tells:** tear-blue while aiming, stark white once locked; ghost blue for echoes.
- **Signature — Grief Echo (Wail Echo, Soul):** 3 tears (4 below half) strike marked 4.0-block circles (10.5 Soul, 50% rim). Each loosed tear also blooms a **ghost mark where you stood 1 s earlier**; it bursts 0.5 s after the tear, 8 Soul. Keep moving.
- **Sorrow Rain (Soul):** 5 tears (6 below half) fall onto marked 3.3-block circles around the prey, 10 Soul each; **overhead cover catches them** (no ring, nothing struck).
- **Mourning Pull (Soul):** inhales for 1.25 s, dragging everyone in a 15-block reach with a clear line (cover blocks the pull) toward its marked 6.8-block circle; the circle bursts for 12 Soul (40% rim).
- **Grounded Wail (Soul, the counter):** stops and wails 2.1 s over a 12-block circle that bursts for 12 Soul. **Deal 7% of its health while it wails** to break the wail: it crashes to the ground and lies dazed 2.5 s — the longest opening.
- **Sorrow Bloom (Soul):** 3 (4 below half) circles fall in sequence (8.5 Soul); each blooms 8 petal circles on a 4.0-block ring that all erupt for 8 Soul; centre and outside are safe.
- **Weakness & prep:** shoot it while it wails to ground it; fight under cover or behind walls; keep moving; sprint out of circles.
- Phase 1: Wail Echo, Sorrow Rain. Phase 2 adds Sorrow Bloom, then Mourning Pull and Grounded Wail below half.

### Guardian: Tide Guardian
- **Tier & size:** Humanoid duelist (wide), 3.6 blocks (4.24×). **Two phases** (35% / 65%; phase 2 **Tide Guardian: The Unblinking Eye**). **Health:** 12× a Guardian. **Armor:** 5, toughness 3.
- **Rite:** `DPD / P@P / DPD` (P prismarine bricks, D dark prismarine); place a sea lantern in the middle last (keystone).
- **Tells:** sea-cyan while aiming, coral once locked; a floating eye and mint ring show when its shell is open.
- **Signature — The Watchful Eye:** its shell is sealed between moves (hits do nothing). Every attack opens a window — a floating eye and mint glint — when it takes full damage; the beam's charge and recoil is the longest.
- **Watchful Beam (Soul):** a 16.5-block, 128° wedge sweeps its prey for ~1.2 s (locks 8 ticks), then 12 Soul; the eye stays open through a 1.1 s recoil — punish there.
- **Blinding Flash (Soul):** a 0.65 s charge of a 9.5-block, 96° cone, 9 Soul and Blindness 3 s; the eye stays open 0.4 s after.
- **Spike Ring (Physical, shield facing it blocks):** a 3.0–5.2-block ring band bursts with prismarine spikes for 11.5 Physical + launch; the eye opens 0.7 s after.
- **Tail Sweep (Physical, shield facing it blocks; phase 2):** a 3.0–5.8-block, 220° arc band lashes for 12 Physical + shove; the eye opens 0.7 s after.
- **Retreat (phase 2 below half):** seals its shell and teleports 8 blocks straight back — a range reset with no window.
- **Weakness & prep:** only strike while the eye is open (best: the beam's recoil); sidestep wedges and cones; stand inside 3.0 or beyond the ring's outer edge; milk lifts Blindness.
- Phase 1: Watchful Beam, Blinding Flash. Phase 2 adds Spike Ring, then Tail Sweep and Retreat below half.

### Hoglin: Crimson Hoglin
- **Tier & size:** Large brute, 4.5 blocks (3.21×). **Two phases** (35% / 65%; phase 2 **Crimson Hoglin: The Blooded Herd**). **Health:** 22× a Hoglin. **Armor:** 9, toughness 5. Fireproof.
- **Rite:** `C.C / NNN / N@N / NNN / C.C` (C crimson stem, N nether wart block); place a shroomlight in the middle last (keystone).
- **Tells:** blood rose while aiming, pale rose-white once locked (burning orange below half).
- **Signature — Herd Momentum (Stampede Run, Physical, shield facing the start blocks):** a long lane (8.5× bulk, 1.4 wide) whose bearing turns at most 4.5° per tick while winding up — **circle to make it lag**; it runs the whole lane, building speed, 15 Physical + shove. **If the lane ends at a wall it is dazed 55 ticks** (the opening).
- **Tusks Shove (Physical, shield blocks):** a 137° tusk arc (2.4-block radius), 10 damage but a big shove (2.2); a quick back-swing 30% of the time.
- **Herd Gore (Physical, shield blocks):** three short tusk lanes fan out in front — the centre one tracks the target, the two flanks open at ±32° (2.55×bulk long); each lane stops at cover, 16 damage each. Stand between the lanes or shield.
- **Toss (Physical, shield blocks; phase 2 below half):** a 2.5×bulk tusk hook that flings victims high (launch 1.05), 12 damage.
- **Weakness & prep:** bait the run into a wall (stand near one and sidestep), shield everything, keep circling.
- Phase 1: Tusks Shove, Stampede Run. Phase 2 adds Gore, then Toss below half.

### Husk: Dune Husk
- **Tier & size:** Humanoid duelist, 3.6 blocks (1.85×). **Two phases** (35% / 65%; phase 2 **Dune Husk: The Thirst**). **Health:** 24× a Husk. **Armor:** 4, toughness 2 (extra below half).
- **Rite:** `..S.. / .S.S. / S.@.S / .S.S. / ..S..` (S chiseled sandstone); drop a name tag.
- **Tells:** sun-baked ochre while aiming, bleached white-sand once locked.
- **Signature — Drought:** a moisture meter (100) on every fighter: open sky drains it (2.2/s), every hit drains more, and at zero you are **parched** (Slowness II). **Water or shade (roof, cave, canopy) refills it fast; milk clears the slow.**
- **Dry Cleave (Physical, shield blocks):** a 160° tracking arc (2.8×bulk), 13 damage (overhead 16); a quick or held back-swing 30% of the time, an overhead lane 28% (40% below half). Drains moisture.
- **Withering Grip (Physical, shield blocks):** a lane hand (4.8×bulk, 0.7 wide) that drains and drags whoever it catches toward him (12); if it catches anyone, a quick follow-up arc hits them (14).
- **Sand Shroud (Physical, shield blocks):** a moving sand vortex (1.7×bulk ring) hunts its prey for 3.2 s, hitting and draining once per target (13 + 20 moisture); outrun it or leave the ring.
- **Sand Tomb (Physical, phase 2 below half):** 3 pit circles around the target erupt staggered (12), then stay as quicksand 2.5 s (Slowness II and moisture drain, no damage).
- **Weakness & prep:** don't trade — hydrate in water or shade, carry a water bucket and milk; shield the physical blows; stay off the tiles and out of the pits.
- Phase 1: Dry Cleave, Withering Grip. Phase 2 adds Sand Shroud, then Sand Tomb below half.

### Magma Cube: Molten Cube
- **Tier & size:** Humanoid duelist (wide), 3.6 blocks (7.06×). **Two phases** (35% / 65%; phase 2 **Molten Cube: The Kept Soul**). **Health:** 120× a Magma Cube. **Armor:** 5, toughness 3. Fireproof.
- **Rite:** `KBK / B@B / KBK` (B basalt, K blackstone); drop 6 magma cream.
- **Tells:** amber while aiming, hot red-orange once locked; hot shell = bright flame and lava, **crusted** shell = grey basalt and ash.
- **Signature — Crust & Core:** while **hot** its shell carries Resistance V — hits glance off, and it slowly mends itself (2% health a second). **Bounce** landings and **water** (a bucket at its feet) cool it: it is **crusted** for 2.4 s and takes full damage, glowing grey, then re-heats with a flare. Hit it in the crusted window.
- **Bounce (Physical, shield facing the landing blocks):** a locked-circle leap and slam (5.8-block circle), 15 damage; the landing is what cools its shell.
- **Molten Core (Soul):** an annulus (inner 2.7, outer 8.2 around it) bursts for 12; inside the inner ring and outside the outer ring are safe.
- **Eruption (Soul):** 4 staggered geysers (3.0-block) in a line from it toward the mark (5 below half), 11 each.
- **Lava Pool (Soul):** a 5.7-block marked circle bursts for 7.5, then stays molten 4.2 s, pulsing 4.2 Soul to whoever stands in it; wider below half.
- **Cinder Buds (Soul, phase 2 below half):** cracks off 2 volatile small magma cubes on a 12 s cooldown; each bursts after 3 s (or when killed) for 9 Soul in a 3.2-block circle. Stay clear or kill them from range.
- **Weakness & prep:** dodge a Bounce and burst it during the crusted window, or quench it with water (a bucket); fire resistance helps against its fire; shields for Bounce.
- Phase 1: Bounce, Molten Core. Phase 2 adds Eruption and Lava Pool, then Cinder Buds below half.

### Parched: Desert Parched
- **Tier & size:** Humanoid duelist, 3.6 blocks (1.81×). **Two phases** (35% / 65%; phase 2 **Desert Parched: The Dry Answer**). **Health:** 22× a Parched. **Armor:** 4, toughness 2 + gear. **Gear:** Crown of Dust, the bow *The Dry Answer*.
- **Rite:** `.B. / SSS / S@S / SSS / .B.` (B bone block, S smooth sandstone); drop a skull pottery sherd.
- **Tells:** sun-gold while aiming, burnt crimson once locked; pale gold for the debt ring.
- **Signature — The Debt:** **Debt Mark** (Physical, shield reflects) looses a sigil on a tracked 3.0-block circle; whoever is inside is **in debt** for 3.6 s. Every point of damage the Parched takes meanwhile is tallied and **repaid as homing arrows** (4 Physical each, up to 6, 8 below half) when the debt falls due. Deal no damage during the Debt and nothing is owed; a shield facing the Parched **reflects** an arrow back into it (4 damage).
- **Bone Shards (Physical, shield facing it blocks):** three narrow fanned lanes (17 blocks long, 0.95 wide), 12 Physical each.
- **Withering Volley (Physical, shield blocks):** 3 arrows (4 below half) in a quick string onto tracked 2.8-block marks, 10 Physical + Wither 3.5 s (milk lifts).
- **Sun Sweep (Soul):** a curved row of 5 (6 below half) 2.8-block solar bursts along a 125° arc 10 blocks out, lighting in turn, 9 Soul each.
- **Mirage (Soul, phase 2 below half):** vanishes in a heat haze; a 4.4-block sun-flash bursts where it stood (9 Soul + Blindness 2.5 s) while it reappears 8 blocks to one side.
- **Arrow Hail (Physical, shield held up blocks):** 6 (8 below half) 2.15-block circles clustered around the prey all burst together, 10 Physical each.
- **Weakness & prep:** stop hitting during the Debt or shield the arrows back; a shield blocks the physical moves and turns falling arrows; milk lifts Wither and Blindness.
- Phase 1: Debt Mark, Withering Volley. Phase 2 adds Mirage, then Bone Shards, Sun Sweep and Arrow Hail below half.

### Phantom: Night Phantom
- **Tier & size:** Humanoid duelist (wide), 3.4 blocks tall, ~6.1 wide (6.8×). **Two phases** (35% / 65%; phase 2 **Night Phantom: The Sleepless Sky**). **Health:** 16× a Phantom. **Armor:** 4, toughness 1.
- **Rite:** `..W.. / ..W.. / WW@WW / ..W.. / ..W..` (W black wool); drop 4 phantom membranes.
- **Tells:** dusk violet while aiming, moon-white once locked; a dark shadow for dives. It is untouchable in the sky and comes low only to act: **hitting it while low knocks it down** (dazed ~2.3 s — the opening).
- **Signature — Sky Ambush (Shadow Dive, Physical, shield blocks):** a shadow slides after its prey at 6.2 blocks/s, locks, then it dives onto the 3.8-block circle for 15 Physical (40% rim), hovers low, then climbs. Below half it dives twice.
- **Sleepless Stare (Soul):** drops low and stares; a 14-block ring marks its gaze. At the lock, anyone inside the ring **looking at the Phantom** (55° cone, clear line of sight) takes 11 Soul + Blindness 4 s. **Look away, leave the ring, or hit it while low** to knock it down and cancel the stare. Twice when enraged.
- **Night Echo (Physical, shield facing up blocks):** 3 marked 3.0-block circles (4 below half) around the prey; it and its echo props dive onto all at once, 11.5 Physical each, then it hovers low.
- **Perch (no damage unless ignored):** hovers low over its prey for ~2.3 s (the bait — hit it to knock it down); if ignored, a 3.8-block ring below goes off for 10 Physical, then a quick Shadow Dive follows.
- **Wing Gale (Physical, shield blocks; phase 2):** a 7.2-block outer and 2.6-block inner ring with a **90° safe gap**; the band bursts for 12 Physical + shove. Hit it while it gathers to cancel it.
- **Weakness & prep:** knock it from the air (sword or bow); shields block all its physical moves; walk away from the shadow; look away from Sleepless Stare; stand in Wing Gale's gap, inside 2.6 or outside 7.2.
- Phase 1: Shadow Dive, Perch. Phase 2 adds Sleepless Stare, then Night Echo and Wing Gale below half.

### Piglin: The Hoardkeeper
- **Tier & size:** Humanoid duelist, 3.8 blocks (1.95×). **Two phases** (35% / 65%; phase 2 **The Gilded Sovereign**). **Health:** 22× a Piglin. **Armor:** golden armor + gear.
- **Rite:** `RBR / B@B / RBR` (R nether gold ore, B polished blackstone bricks); place a gold block in the middle last (keystone).
- **Tells:** rich gold while aiming, pale gold-white once locked.
- **Signature — The Toll:** his moves drop **coins** on the floor (glowing gold ingots, 6 s, then drift to him). **Step on a coin first to deny it** and gain Speed 4 s; a coin that reaches him gives him a stack of golden armor (+2 armor, up to 6 stacks, 10 s each).
- **Coin Toll (Physical, shield blocks):** a tracked 2.6×bulk disc, 13 damage, and a ring of 5 coins around it.
- **Golden Lanes (Physical, shield blocks):** 3 parallel tracking lanes, 14 Physical each, flooding with gold.
- **Gilded Cage (Physical, shield blocks):** a ring band around himself bursts (13 Physical + shove) and 10 gold bars rise 20 ticks, shaking 3 coins loose.
- **Debt Chain (Physical, shield blocks; phase 2 below half):** a lane chain catches for 13 Physical, Slowness 3 s and a strong pull toward him.
- **Weakness & prep:** grab coins (you also get Speed), shield every move (all Physical), burst when his coin field is clear or his armor has lapsed.
- Phase 1: Coin Toll, Gilded Cage. Phase 2 adds Golden Lanes, then Debt Chain below half.

### Pillager: The Raid Captain
- **Tier & size:** Humanoid duelist, 3.8 blocks (1.95×). **Two phases** (35% / 65%; phase 2 **The Raid Unending**). **Health:** 21× a Pillager. **Armor:** 11, toughness 4. **Gear:** red hood, raider's coat, *The Long Toll* crossbow.
- **Rite:** `..L.. / .C.C. / L.@.L / .C.C. / ..L..` (L dark oak log, C cobblestone); drop 1 goat horn.
- **Tells:** raid red while aiming, gold flare once locked.
- **Signature — The Horn:** raises a great horn (22-tick blow), then a **horn bearer** appears (1 above half, 2 below), rooted with a ring counting down a 2.6 s channel. **Kill every bearer before the rings close** to break the call; otherwise each survivor summons 2 raiders (up to 4 adds alive). 16 s horn cooldown.
- **Raider's Mark (Physical, overhead shield blocks):** a reticle tracks, stops (clack), sometimes holds 10–18 ticks, locks gold, then a javelin falls for 15 damage (3.2-block mark); a second chasing stab below half.
- **Raider Volley (Physical, overhead shield blocks):** 4 marks (6 below half) around the target, arrows falling in turn, 10 Physical (2.5-block marks); a second wave below half.
- **Barrage (Physical, shield facing him blocks):** 6 (8 below half) single bolts down locking lanes, 8 Physical (1.2 wide); the last one (two below half) is a heavy slug (1.5× damage, wider).
- **Powder Keg (Soul, phase 2):** a keg arcs onto a 5-block mark, fuses 1.0 s, bursts for 9 Soul, then burns 3.5 s pulsing 3 Soul; a second keg below half.
- **Smoke Step (phase 2):** 0.5 s charge wind-up, then teleports behind the target; below half it leaves a crossbow decoy and a feint shot in the smoke.
- **Weakness & prep:** kill horn bearers fast; shields turn all crossbow fire; stay off the marks; chase it down after Smoke Step.
- Phase 1: Raider's Mark, Raider Volley, The Horn. Phase 2 adds Barrage, Powder Keg and Smoke Step.

### Silverfish: The Infested Nest
- **Tier & size:** Humanoid duelist (small), 3.4 blocks (11.33×). **Two phases** (35% / 65%; phase 2 **The Swarming Nest**). **Health:** 50× a Silverfish. **Armor:** 6, toughness 3.
- **Rite:** `CMC / M@M / CMC` (C cracked stone bricks, M mossy stone bricks); place chiseled stone bricks in the middle last (keystone).
- **Tells:** ash grey while aiming, hot rust once locked.
- **Signature — Stone Hide:** shivers for a moment, then **merges into a cube of the local stone** (invisible, rooted; block display + strike hitbox). It gives itself away with crumbling grit, chitter and a tremor. **Break the block (3 strikes)** — or deal any damage while hidden — to flush it out dazed 2.8 s (the opening). Untouched, it slips out after 4.5 s with only a short recovery.
- **Skitter (Physical, shield facing the start blocks):** a cover-limited 7-block lane rush, 11 damage (1.3 wide); **any hit on the Nest while it winds up breaks the rush and dazes it 30 ticks**. A second shorter skitter below half.
- **Crumble (Physical):** a 4-block marked circle bursts for 12, then a smaller ring tightens inside it and collapses for 14; a second spot below half.
- **Gnaw (Physical, shield blocks):** three quick ring bites around its body (4.2 blocks, 9 each) if you hug it.
- **Swarm (phase 2):** calls 5 silverfish (helpers) on a 15 s cooldown.
- **Weakness & prep:** hit the hidden block (or splash damage) to flush it; interrupt Skitter's wind-up; a shield blocks its physical moves; step out of the circles and lane.
- Phase 1: Stone Hide, Crumble, Gnaw. Phase 2 adds Skitter and Swarm.

### Slime: The Devouring Slime
- **Tier & size:** Humanoid duelist (wide), 3.6 blocks (7.06×). **Two phases** (35% / 65%; phase 2 **The Bottomless Hunger**). **Health:** 20× a Slime (its vanilla max health is kept low so it never splits on death). **Armor:** 4, toughness 2.
- **Rite:** `..M.. / .MBM. / MB@BM / .MBM. / ..M..` (M mud, B bone block); place a slime block in the middle last (keystone).
- **Tells:** pale mint while aiming, vivid lime once locked.
- **Signature — Devour:** its attacks pop **slime-ball morsels** (real dropped items). **Grab them yourself to deny the Slime**; each one it eats is a stack (max 5): it grows larger and its blows hit harder and reach wider.
- **Body Slam (Physical, shield blocks):** a locked-circle leap and slam, 16 damage (5.4-block circle), popping 1 morsel (+1 below half, +1 at 3+ stacks).
- **Absorb Pull (no damage):** an 11-block marked ring drags players and morsels in it toward its body for 0.8 s.
- **Mire (Soul burst):** a 5.5-block circle bursts for 8 Soul, then slows (Slowness II, no damage) for 5 s; a morsel hides in its middle. Two patches below half.
- **Slime Wave (Physical, shield blocks):** a forward 150° arc wave (5.5 blocks), 12 damage + shove; get behind it or out of the wedge.
- **Split (phase 2):** calls 3 small slimes (helpers) on a 15 s cooldown.
- **Weakness & prep:** grab the morsels, keep it small, keep moving off the rings; knockback and ranged work well.
- Phase 1: Body Slam, Absorb Pull, Mire. Phase 2 adds Slime Wave and Split.

### Sniffer: The Rootkeeper
- **Tier & size:** Giant beast, 6.5 blocks (3.71×). **Two phases** (35% / 65%; phase 2 **The First Root**). **Health:** 32× a Sniffer. **Armor:** 6, toughness 4.
- **Rite:** `M.R.M / ..R.. / RR@RR / ..R.. / M.R.M` (R rooted dirt, M moss block); drop a sniffer egg.
- **Tells:** turned earth while aiming, sprout green once locked.
- **Signature — Buried Things (Burrow Dig, Physical, shield facing it blocks):** stays rooted and erupts a tracked 4.2-block circle under its prey for 13 damage, turning up **two relics** (glowing seeds on the ground: step on one for Absorption II 10 s and Speed 4 s) and **one root pod** that bursts a beat later in a 3.0-block circle for 9.5 Soul (leave the pod, grab the relics).
- **Root Eruption (Physical, shield facing it blocks):** 3 (4 below half) staggered root bursts around the mark, 12.5 each.
- **Ancient Stomp (Physical, shield blocks):** a ring around its body (6.8 blocks, wider below half) bursts for 13.5 + shove, then it is slow to turn (8-tick opening).
- **Seed Pods (Soul):** 4 (6 below half) lobbed pods burst on marks around the mark, 9.5 each.
- **Primordial Wave (Soul, phase 2 below half):** a ring rolls from its feet out to 10 blocks, 9.5 damage; solid cover stops it.
- **Weakness & prep:** grab relics before it can, step off the pod's ring; shields block Burrow Dig, Root Eruption and Stomp; cover blocks the Wave; ranged keeps you out of its reach.
- Phase 1: Burrow Dig, Ancient Stomp. Phase 2 adds Root Eruption and Seed Pods, then Primordial Wave below half.

### Snow Golem: The Snow Guardian
- **Tier & size:** Humanoid duelist, 3.6 blocks (1.89×). **Two phases** (35% / 65%; phase 2 **The Ever-Winter Warden**). **Health:** 100× a Snow Golem. **Armor:** 3, toughness 2 (extra below half). Fire is its weakness (no fire resistance).
- **Rite:** `SSS / S@S / SSS` (S snow block); place an iron door in the middle last (keystone).
- **Tells:** pale snow while aiming, glacier blue once locked.
- **Signature — Whiteout:** a snowstorm blinds everyone near it for 6 s while snow drifts across the arena. It slips to a new spot and leaves **two snowman decoys** that throw phantom snowballs; read the sound cues (its real throw comes from its own position) and dodge the closing circles (9.5 Physical each, overhead shield blocks). The storm hides 2 volleys (3 below half).
- **Snowball Volley (Physical, overhead shield blocks):** 6 (9 below half) marks around the target, snowballs falling in turn, 7.5 each.
- **Ice Lance (Physical):** a cover-limited lane of ice spikes, 12.5 damage; two parallel lanes below half.
- **Avalanche (Physical, shield facing it blocks):** a ring band around itself (inner 2.8, outer 7.8) bursts for 13 + shove; hug inside the inner ring or stay beyond the outer.
- **Snowbound Sentinels (Physical, phase 2 below half):** 3 (4 below half) snow-and-pumpkin sentinels swell on marked circles around the target and burst, 9.5 each.
- **Weakness & prep:** fire hurts it; a shield for the volleys and the crashes; read the sound cues in the whiteout; close the distance.
- Phase 1: Snowball Volley, Ice Lance. Phase 2 adds Whiteout and Avalanche, then Snowbound Sentinels below half.

### Spider: The Silk Widow
- **Tier & size:** Large beast (wide), 3.6 blocks (4.00×). **Two phases** (35% / 65%; phase 2 **The Soul-Weaver**). **Health:** 30× a Spider. **Armor:** 4, toughness 1.
- **Rite:** `W...W / .W.W. / ..@.. / .W.W. / W...W` (W cobweb); drop 4 spider eyes.
- **Tells:** pale silk while aiming, soul-green once locked.
- **Signature — Web Bridges (Web Line, Physical):** three silk anchor pillars stand around her. She climbs onto the bridge between the two nearest her mark; the supporting anchors glow green. **Cut either supporting anchor** (strike its hitbox) and she falls to the ground, stunned 3 s. If the bridge holds, she drops onto the locked circle for 18 Physical.
- **Web Snare (Soul):** a patch bursts for 10, then tightens over ~0.9 s and **roots anyone still inside** (Slowness VI, no damage); two patches below half.
- **Silk Reel (Physical, shield blocks):** a 150° silk lash arc (16 Physical) hooks and drags caught players toward her; a second lash below half.
- **Brood Sac (Soul, phase 2 below half):** 3 glowing sacs land on marks and hatch 2 cave spiderlings each, with a drop circle.
- **Web Burst (Physical, phase 2 below half):** a 9.4-block ring around her lashes out, 13 damage + shove.
- **Weakness & prep:** cut the supporting anchors to drop her; fire and swords work; step out of patches and arcs; mind the broodlings.
- Phase 1: Web Line, Web Snare, Silk Reel. Phase 2 adds Brood Sac and Web Burst below half.

### Stray: The Rimebound Archer
- **Tier & size:** Humanoid duelist, 3.6 blocks (1.81×). **Two phases** (35% / 65%; phase 2 **The Rimebound Sentinel**). **Health:** 20× a Stray. **Armor:** 9, toughness 3. **Gear:** the bow *The Long Watch*.
- **Rite:** `SSS / P.P / P@P / P.P / SSS` (S snow block, P packed ice); place blue ice in the middle last (keystone).
- **Tells:** cold blue while aiming, frost-white once locked.
- **Signature — Rime & Freeze:** every frost blow lays rime charges (max 4), shown as a snowflake halo and a **Slowness** icon. **Milk** clears them, moving decays them faster, heat melts them fastest. At 4 charges you freeze for 1.4 s (rooted, no damage).
- **Frost Shot (Physical, shield facing the archer blocks):** a marked lane (1.5 wide) that follows then locks; cover stops the lane short; 14 damage. A second re-aimed shot below half.
- **Ice Bloom (Physical, shield facing the archer blocks):** a frozen bolt lands on a 2-block marked circle and bursts ice spikes outward in a star of 4 spokes (8 below half; 7.5 long, 2.2 wide); walls stop each spoke; 12 damage + rime. Stand between the spokes.
- **Rime Field (Soul):** a 5.5-block circle bursts for 9 (half at the rim) and lingers 4.5 s as frozen ground that only feeds rime; two fields below half.
- **Glacial Snap (Physical, shield blocks; phase 2):** an 8-block ring around the archer bursts for 10 + strong shove if you hug it.
- **Long Watch (phase 2):** calls 2 strays out of the snow (15 s cooldown; only when none live).
- **Weakness & prep:** milk, keep moving, stay near fire, break line of sight; a shield blocks the lane attacks; close in to force Glacial Snap.
- Phase 1: Frost Shot, Ice Bloom, Rime Field. Phase 2 adds Glacial Snap and Long Watch.

### Vex: The Unbidden Vex
- **Tier & size:** Humanoid duelist (small), 3.4 blocks (4.25×). **Two phases** (35% / 65%; phase 2 **The Grudge Unbound**). **Health:** 12× a Vex. **Armor:** 5, toughness 2.
- **Rite:** `L.P.L / ..... / P.@.P / ..... / L.P.L` (L soul lantern, P dark oak planks); drop an iron sword. **Gear:** *The Grudge* (iron sword).
- **Tells:** spectral blue while aiming, sold amber once locked; a **golden glint ring** marks every moment it is solid.
- **Signature — Untouchable:** between moves it is a ghost and takes no damage. Every move opens short **swing windows** — 14–16 ticks, shown by the golden glint — when it is solid and can be hurt.
- **Phase Slash (Physical, shield facing it blocks):** marks a 2.9-block circle beside its prey and phases there, solid for 14 ticks while the circle locks; 12 damage, 2 cuts (3 below half).
- **Spectral Echoes (Physical, shield facing an arm's start blocks):** the real Vex stays still and solid (a 14-tick swing window) while phantom copies sweep 2 (3 below half) 5.5-block lanes crossing at the prey, 10 damage; **hit the Vex in the window to shatter the copies**.
- **Latched Grudge (Soul):** blinks beside its prey and latches a 2.2-block pulse ring (3 Soul every 0.8 s, Slowness 2 s) ending in a 3.4-block collection (11 Soul). **Hit it during its twice-only solid wrenches** to shatter the grudge outright.
- **Wail (Soul):** solid for 1 s (**hit it to break the scream**); otherwise 3 concentric ring bands burst outward 8 ticks apart, 9 Soul each (4 bands below half).
- **Grudge Blades (Physical, shield blocks):** 3 (4 below half) spectral swords thrown onto tracking 2.5-block marks, 10 damage each, each cast solid ~10 ticks.
- **Weakness & prep:** learn the glint and strike only in swing windows; hit the Wail wind-up, Spectral Echoes window or Grudge wrench to cancel; shield the physical moves; milk clears the grudge's slowness.
- Phase 1: Phase Slash, Wail, Grudge Blades. Phase 2 adds Spectral Echoes and Latched Grudge.

### Vindicator: The Last Vindicator
- **Tier & size:** Humanoid duelist, 3.5 blocks (1.79×). **Two phases** (35% / 65%; phase 2 **The Final Verdict**). **Health:** 22× a Vindicator. **Armor:** 16, toughness 5. **Gear:** old iron armor, his axe.
- **Rite:** `CPC / P@P / CPC` (C cobblestone, P dark oak planks); drop a writable book.
- **Tells:** dried-blood crimson while aiming, pale gold once locked; the phantom axe glows crimson.
- **Signature — The List:** **Named Mark** brands a player (name tag, crimson ring, 14 s). His next Verdict Cleave becomes the **execution** on them: two arcs, then a 9-block lane wound up 19–25 ticks (35% held), 17 Physical (shield blocks).
- **Verdict follow-up:** a dodged Verdict plants the axe and leaves him stumbling 2.6 s extra; a **blocked** one leaves him staggered 3.5 s — the biggest openings.
- **Cleave (Physical, shield blocks):** a 2.9×bulk, 132° arc (14 damage); a quick or held second arc (30% held), and an overhead lane branch 30% of the time (15).
- **Axe Throw (Physical, shield blocks):** traces the whole ricochet path off solid walls first, then the axe flies it (9-block legs, bounces twice) for 15 (0.75×bulk path); walls and corners are part of the attack.
- **Executioner's Stance (phase 2):** guards for 40 ticks with a ring; hitting him triggers a 3.0×bulk counter disc (16 Physical). If you don't hit him, the guard becomes a held lane cut (15) and a long stumble.
- **The Sentence (once in each phase, at 62% health):** he halts and three crimson **writs** hover around him; while any stands he can't be hurt. Strike each writ down (a 1-block hitbox at sword height, its circle drawn on the ground) to break the sentence: all three down leaves him reeling wide open for ~3.2 s. Left standing, the writs burn out after 16 s (a verdict ring warns for the last 1.5 s) and the sentence is carried out: a Soul blast (9, 8-block disc) hits everyone near him, he heals 12% of his health and gains Speed II for 6 s, with only a short breath before his next move.
- **Weakness & prep:** read crimson vs gold; break the Sentence's writs; block the Verdict for the longest stagger, dodge it for the next longest; fight in the open for Axe Throw; don't swing into the stance.
- Phase 1: Cleave, Named Mark, Axe Throw. Phase 2 adds Executioner's Stance.

### Witch: The Coven Matriarch
- **Tier & size:** Humanoid duelist, 3.6 blocks (1.85×). **Two phases** (35% / 65%; phase 2 **The Unending Brew**). **Health:** 22× a Witch. **Armor:** 7, toughness 3. All her damage is Soul.
- **Rite:** `..N.. / .SSS. / NS@SN / .SSS. / ..N..` (N nether wart block, S spruce planks); place a cauldron in the middle last (keystone).
- **Tells:** violet while aiming, acid green once locked.
- **Signature — The Brew (Cauldron Hex, Soul):** plants a cauldron and channels ~2.0 s (~1.7 s below half; sometimes held) while a violet ring tracks your ground and turns acid green 7 ticks before impact. **Deal any damage during the channel to spoil the brew:** no curse, and she reels dizzy ~1.3 s. Uninterrupted, she sips from the cauldron (healing ~1.4 health every half second) and a flask arcs out and bursts in a 5.2-block ring for 11 Soul (40% rim) + Poison II, Slowness I and Weakness I (6 s; milk lifts them). Her vanilla healing potions are suppressed: The Brew is the only thing that heals her.
- **Bottle Toss (Soul):** 3 flasks (4 below half) arc onto tracked 2.8-block marks for 8 Soul + Slowness and leave a 2.8-block pool 2.4 s pulsing 3 Soul. **Overhead cover shatters the arc** (the pool sits on the roof; the ground below is never struck).
- **Coven Circle (Soul, phase 2):** three spectral brewing stands rise in a triangle around the marked ground and pulse 3 times (4 below half), 0.6 s apart, 6 Soul each to everyone inside the triangle; the edges are the boundary.
- **Vanish (Soul):** vanishes 0.45 s and steps out ~8 blocks to a flank; a flask bursts where you stood 1.0 s later (8 Soul, 3.0 blocks) + Slowness.
- **Weakness & prep:** interrupt the Brew with any hit; milk clears her hexes; fight under cover against Bottle Toss; leave the triangle; keep moving against Vanish.
- Phase 1: Cauldron Hex, Bottle Toss, Vanish. Phase 2 adds Coven Circle.

### Wither Skeleton: The Cinder Knight
- **Tier & size:** Large knight, 4.5 blocks (1.88×). **Two phases** (35% / 65%; phase 2 **The Oath Unbroken**). **Health:** 25× a Wither Skeleton. **Armor:** 13, toughness 4. **Gear:** blighted chainmail, his sword.
- **Rite:** `BNB / S.S / S@S / S.S / BNB` (B blackstone, N nether bricks, S soul sand); drop a wither skeleton skull.
- **Tells:** blight green while aiming, pale blight-white once locked; the standing line glows dark blight with soul flames.
- **Signature — Gate Oath (Oath Line, Soul):** plants a 12-block blight line across the ground in front of him and fights from behind it. The line stands 12 s, pulsing 5 Soul every 12 ticks to anyone standing on it (0.75×bulk half-width). **Lure him across his own line (or knock him over it):** he burns on it, the line collapses and he reels staggered 2 s.
- **Cinder Wave (Soul):** a marked lane (7 long, half-width 1.2×bulk); a front of soul fire rolls its length, 11 damage once.
- **Black Flame (Soul, phase 2):** 3 (4 below half) marked 2.2×bulk circles around the target erupt in turn, 11 each.
- **Gate Slam (Physical, shield blocks):** a 3.1×bulk disc around him slams for 16 (50% at the rim) + back-throw, then he leans on the blade (16 ticks).
- **Weakness & prep:** don't stand on the line; stand beyond it or shove him over it; soul moves ignore armor — move; a shield turns Gate Slam; fire resistance helps.
- Phase 1: Oath Line, Cinder Wave, Gate Slam. Phase 2 adds Black Flame.

### Wolf: The Grey Alpha
- **Tier & size:** Humanoid duelist (quadruped), 3.6 blocks (4.24×). **Two phases** (35% / 65%; phase 2 **The Unending Hunt**). **Health:** 60× a Wolf. **Armor:** 2. Fireproof.
- **Rite:** `S.S.S / .BBB. / SB@BS / .BBB. / S.S.S` (S snow block, B bone block); drop 2 rabbit's feet.
- **Tells:** pale moonlight while aiming, ember orange once locked.
- **Signature — Pack Circle:** three wolf-shadows ride a ring around the mark; when it breaks, **a shadow lunges only if your back is turned to it and no wall stands between you** (watched or walled shadows fade). Lunging shadows draw a locked lane for 10 ticks (12 Physical, shield facing the shadow blocks); below half the ring lunges twice. Keep them in front of you or put your back to a wall.
- **Savage Bite (Physical, shield facing her blocks):** a 115° fang arc, 14 damage, 2 bites (3 below half).
- **Alpha Howl (Physical, shield facing her blocks):** a ring rolls out to 8.8 blocks, 12 damage; calls 2 wolf helpers (3 below half) and gives her Speed (removed at clean-up).
- **Pounce (Physical, shield blocks):** leaps in an arc over the mark onto a landing circle 5 blocks beyond it; the flight lane (12) and landing circle (16) both hurt.
- **Frenzy (Physical, shield blocks; phase 2 below half):** a shockwave circle around her bursts for 11 + push, then she and nearby pack wolves gain Speed II and Strength I for 6 s; step out, then kite until the buffs lapse.
- **Weakness & prep:** face the shadows or use a wall; shields block every blow; step out of the lanes and circles; AoE for the pack.
- Phase 1: Pack Circle, Savage Bite, Alpha Howl. Phase 2 adds Pounce, then Frenzy below half.

### Villager: The Greedy Villager
- **Tier & size:** Humanoid duelist, 3.6 blocks (1.85×). **Two phases** (35% / 65%; phase 2 **The Rot Unbound**). **Health:** 22× a Villager. **Armor:** 6, toughness 2. **Gear:** an emerald in each hand. A player-like opponent: it sprints, throws ender pearls, places blocks and eats golden apples.
- **Rite:** `P.P / C@C / PCP` (P oak planks, C cobblestone); place an emerald block in the middle last (keystone).
- **Tells:** rot green while aiming, pale sick-white once locked; emerald rings glow living green (good) or dull moss-green (bad).
- **Signature — Lava Chicken:** its stall plays the **Lava Chicken** disc to the players around it (restarted each phase, cut when the fight ends). At its 157 BPM the boss keeps Speed V, every move starts on a beat and the beats pulse ember rings; its recoveries are short (~0.4 s) and its rhythm is quick.
- **Ender Pearl (reposition, no damage):** it throws a pearl 5–9 blocks around its prey (a glowing pearl arc) and blinks to where it lands — once a throw in phase 1, twice in a row in phase 2.
- **Build Up (blocks):** it places real blocks like a player — either towers up three oak planks under itself and hops to the top, or throws up a three-wide, two-high plank wall between itself and its prey for cover. Every block it placed is put back when the fight ends.
- **Golden Apple:** it eats a golden apple over ~1.3 s, healing 6 and gaining Absorption and Regeneration. Any hit during the bite spoils it.
- **The Bad Trade:** **Emerald Toss** throws 3 (4 below half) emeralds onto marked spots (half good, fewer good below half). Each lies 4.0 s (1.35-block pickup). **Step on a good one** (living green) for instant health, Regeneration 3 s and a cure of hexes; **step on a bad one** (dull moss-green) for Poison + Slowness 5 s and the rot heals him. Read the colour and refuse the bad ones.
- **Rot Bargain (Soul):** a tracked 2.6×bulk disc with a rotten emerald above it; 9 Soul + Poison and Slowness 4 s. Dodge out.
- **Rot Feast (Soul, phase 2):** a 3.6×bulk ring closes around it; everyone inside takes 9 Soul and the rot **heals him 3 per victim caught** (capped at 8). Step out before it locks.
- **Plague Cloud (Soul):** a locked 2.8-block disc that blooms into a 2.6 s cloud pulsing 6 Soul every 12 ticks to whoever stays in it; it is drawn the whole time.
- **Weakness & prep:** take good emeralds, refuse bad ones; hit it while it eats the golden apple; break its wall; milk clears the hexes; step out of Rot Feast's ring; keep distance.
- Phase 1: Emerald Toss, Rot Bargain, Pearl Toss, Build Up, Golden Apple, Plague Cloud. Phase 2 adds Rot Feast, two pearl hops, and the full kit from the start.

### Zombified Piglin: The Wrathful Dead
- **Tier & size:** Large knight, 4.0 blocks (2.05×). **Two phases** (35% / 65%; phase 2 **The Unquenched Wrath**). **Health:** 22× a Zombified Piglin. **Armor:** 6, toughness 2. **Gear:** golden sword.
- **Rite:** `..N.. / .N.N. / N.@.N / .N.N. / ..N..` (N red nether bricks); drop a golden sword.
- **Tells:** wrath red while aiming, pale wrath-white once locked; a ring of 12 ember segments around him shows his rage.
- **Signature — Wrath Meter:** every hit a player lands adds rage (max 10; shown on the ring and an action bar meter). When full — or 75% below half — his next move is forced to **Wrath Unbound** and the meter resets. Stop hitting before it fills.
- **Reaping Arc (Physical, shield blocks):** a 2.9×bulk arc (15.5 damage) with a 30% quick back-swing.
- **Butcher's Haunt (Physical, shield blocks):** 3 (4 below half) spectral golden swords circle him and plunge in turn onto tracked circles, 10.5 damage each; step off each locking circle.
- **Grave Miasma (Soul):** a tracked disc blooms into a 2.4 s cloud pulsing 9.5 Soul + Wither to whoever stands in it.
- **Wrath Unbound (Soul, unblockable):** a wide locked disc (3.0×bulk) erupts for 14.5 + shove, and he gains Speed and Strength for 6 s; step out of the disc before it settles.
- **Weakness & prep:** don't spam — burst, then stop before the meter fills; shields turn the physical moves; leave the miasma; punish after Wrath Unbound.
- Phase 1: Reaping Arc, Grave Miasma. Phase 2 adds Butcher's Haunt, then Wrath Unbound below half.

## Mini-bosses

### Creaking: Pale Creaking (mini-boss)
- **Tier & size:** Giant, 7.0 blocks (2.59×). **Two phases** (25% / 75%). **Health:** 30× a Creaking. **Armor:** 7, toughness 4. Natural: 50% of spawned Creakings can be the boss; rite: `L...L / .PPP. / .P@P. / .PPP. / L...L` (L pale oak log, P pale moss block); place a creaking heart in the middle last (keystone).
- **Tells:** bark-pale while aiming, heart orange once locked; its heart prop opens when it watches you.
- **Signature — The Watcher:** it only moves while **not looked at**. A player within 24 blocks looking at it (within 50°, clear line of sight) freezes it.
- **Heart phase:** while watched it never starts or advances a move and takes full damage (its heart opens); unobserved it heals back half of every hit (the bark hides its heart). Hold your gaze to open it, then strike.
- **Heartless phase (phase 2):** after the heart shatters it can no longer be frozen — a stare only halves its speed, and the soak is gone.
- **Stillness Advance (Physical, shield facing it blocks):** a marked lane (12.5 blocks, 1.65 wide); it is suddenly at the far end, 14 damage; twice below half. Holds under a stare.
- **Root Snare (Physical):** 3 (5 below half) 4-block squares of ground around the target; roots burst out (10) and snare caught players (Slowness III 2 s). Countdowns pause when stared at.
- **Trunk Slam (Physical, shield facing it blocks; phase 2):** a bough comes down along a 3.5×bulk lane (1.5 wide), 16 damage; roots erupt along it.
- **Pale Grove (Physical, below half only):** 12 trunks tear up out of marked squares around the fight, 12 each.
- **Weakness & prep:** look at it to stop it (and open its heart in phase 1); a shield turns the lane attacks; step off squares; cover breaks the stare.

### Evoker: Rift Evoker (mini-boss)
- **Tier & size:** Humanoid duelist, 3.4 blocks (1.74×). **Two phases** (25% / 75%). **Health:** 22× an Evoker. **Armor:** 9, toughness 5. Natural: 40% of spawned Evokers can be the boss; rite: `D.D.D / .WWW. / DW@WD / .WWW. / D.D.D` (D dark oak log, W dark oak planks); drop a totem of undying.
- **Tells:** jade while aiming, bone-white once locked.
- **Signature — Rune Denial (Spoken Runes, Soul):** speaks 4 runes (5 below half) onto the ground (one under the prey); each is a 2.1-block circle with its own fuse, 11 Soul (50% rim). **Stand inside a live rune for 0.5 s to silence it** (a ring collapses inward as the hold builds; leaving resets it). Below half a second delayed pair (under prey and under itself) follows.
- **Fang Chase (Physical, shield facing the Evoker blocks):** 7 fangs (10 below half) tear out of the floor toward the prey, turning at most ~23° per fang, 11 each; strafe to make it trail.
- **Fang Jaws (Physical, shield facing the Evoker blocks):** marks a 12-block corridor across the prey; two parallel fang walls grind inward and meet in the middle, 13 Physical (1.05 half-width); run out of the corridor's ends.
- **Wololo (Soul, cover blocks it):** a 112° wedge, 12.5 blocks; **the drawn wedge is clipped to line of sight**, so walls cut holes in it; 10.5 Soul + Nausea 4 s (milk lifts).
- **Fang Ring (Physical, shield facing it blocks):** 8 fang circles (1.55 radius) on a 3.5-block ring around the prey, 12 each; the centre is safe; a second ring answers 12 ticks later below half.
- **Rite Unbound (Physical, shield facing it blocks; below half only):** two arms of fangs spiral out from its feet to 10.5 blocks, 11 each; run between the arms or outside.
- **Weakness & prep:** stand in runes to silence them; a shield stops all fang spells; cover blanks Wololo; milk for Nausea.
- Phase 1 teases Spoken Runes only.

### Iron Golem: The Iron Warden (mini-boss)
- **Tier & size:** Giant, 7.5 blocks (2.78×). **Two phases** (25% / 75%; phase 2 **Forged Anew**). **Health:** 16× an Iron Golem. **Armor:** 14 base + plates. Rite: `MIM / I@I / MIM` (I iron block, M mossy cobblestone); place a carved pumpkin in the middle last (keystone).
- **Tells:** cold iron grey while aiming, pale steel once locked.
- **Signature — Ironhide:** 4 iron plates ride on its body, each worth +3 armor; one falls off at **75%, 50% and 25%** of each phase's health (a fresh phase brings a fresh set). With the last plate gone it is **exposed**: Plate Break and Fist Slam wind up 25% faster, Fist Slam always doubles, Shield Wall holds 20% shorter.
- **Shield Wall flank weakness:** while its wall holds, a hit is refunded whole unless **someone stands behind it** (the wall swallows frontal hits). Circle behind; co-op can split front and back.
- **Fist Slam (Physical, shield blocks):** a front slam (2.5×bulk lane), 17 damage; a 60% second slam (100% exposed).
- **Plate Break (Soul):** an iron slab hangs over a tracked 2.5×bulk circle and crashes down, 14 damage + shove.
- **Shield Wall (Physical, shield blocks):** a ring band bursts outward (11 + shove, 2.75×bulk), then the wall holds 50 ticks.
- **Vine Grasp (Physical, shield blocks; phase 2 below half):** a 5.6×bulk vine lane catches, yanks you toward it (13) and slows you 3 s.
- **Weakness & prep:** strip the plates to expose it; flank Shield Wall; leave Plate Break's circle; shields for the physical moves.
- Phase 1: Fist Slam, Plate Break; phase 2 adds Shield Wall, Vine Grasp below half.

### Piglin Brute: The Gilded Warden (mini-boss)
- **Tier & size:** Large brute, 4.5 blocks (2.31×). **Two phases** (25% / 75%; the Rift opens before phase 2). **Health:** 16× a Piglin Brute. **Armor:** 17, toughness 5, plus crown. **Gear:** golden armor, axe. Rite: `G...G / .PPP. / .P@P. / .PPP. / G...G` (G gilded blackstone, P polished blackstone bricks); drop a golden helmet.
- **Tells:** bronze-gold while aiming, pale gold-white once locked; gold blocks orbit his head.
- **Signature — Gilded Crown:** 5 gold blocks orbit his head. Every hit while the crown is whole is **soaked** (half healed back) and knocks **one block off**; hits during Crown Guard are soaked whole. When the last block falls he reels staggered 40 ticks (open); **Reforge** (40 ticks, not interrupted by hits) restores the full crown.
- **Axe Cyclone (Physical, shield blocks):** 3 (4 below half) full-circle discs in turn, 12 each (2.8-block radius).
- **Golden Hook (Physical, shield blocks):** a chain lashes out to a tracked 2.6×bulk circle at the target and **yanks everyone caught toward him** (11 damage, pull 1.3); a shield facing him turns both the blow and the pull. A second hook follows 45% of the time below half.
- **Crown Guard (Physical, shield blocks):** a ring band around him bursts (9 + shove, 2.3-block radius), then the guard holds 30 ticks (hits soaked, no blocks lost).
- **Reforge (broken crown only):** kneels at a forge circle for 40 ticks; strike him freely — it does not stop.
- **Weakness & prep:** strip the crown with fast/heavy hits then burst the reel; don't hit into Crown Guard; shield the physical moves; step off Golden Hook's circle or shield it.
- Phase 1: Axe Cyclone, Golden Hook. Phase 2 adds Crown Guard and Reforge.

### Polar Bear: The Glacier Bear (mini-boss)
- **Tier & size:** Large beast, 4.5 blocks (3.21×). **Two phases** (25% / 75%; the Rift opens before phase 2). **Health:** 30× a Polar Bear. **Armor:** 5, toughness 4. Rite: `S.P.S / ..P.. / PP@PP / ..P.. / S.P.S` (P packed ice, S snow block); drop 8 salmon.
- **Tells:** pale frost while aiming, deep freeze blue once locked; snowflake drift and frost rings show cold.
- **Signature — The Long Winter:** a Cold meter (0–100) builds on anyone near the bear (8-block aura, faster in phase 2 and while its Ice Armor is up) or in a Blizzard Aura; it is shown as Slowness I–IV. **Milk clears it**, and **fire** warms (burning players gain no Cold and lose it fast). At 100 you are **frozen**: Slowness IV plus 2 freeze damage every second.
- **Snow Quake (Physical, shield facing the bear blocks):** an 8.5-block circle around it bursts for 13.5 + launch, +25 Cold; wider below half.
- **Ice Charge (Physical, shield facing the start blocks):** a tracked lane charge (16 + 25 Cold) and a crash burst at the far end (11.5 + 15 Cold).
- **Blizzard Aura (Soul):** an 11-block ring stands ~6 s: inside, Cold builds 3× faster and it pulses 7.5 Soul + 12 Cold every second; leave the ring.
- **Ice Armor (self-buff):** for ~6 s gains +10 armor and +5 toughness (frost plates), Cold builds 1.5× faster; **fire melts it** (burns down twice as fast).
- **Hibernate (the opening):** curls up ~4.5 s healing 2.5 health a second; **any damage interrupts it at once** and wakes it dazed 1.5 s.
- **Weakness & prep:** interrupt Hibernate; milk and fire (fire aspect/flame) counter the cold and armor; shields stop the physical moves; keep leaving the aura/ring.
- Phase 1: Snow Quake, Ice Charge; phase 2 adds Blizzard Aura, Ice Armor, Hibernate.

### Ravager: The Unyoked Ravager (mini-boss)
- **Tier & size:** Large brute, 4.5 blocks (2.05×). **Two phases** (25% / 75%; the Rift opens before phase 2). **Health:** 20× a Ravager. **Armor:** 13, toughness 6. Rite: `.H. / HLH / H@H / HLH / .H.` (H hay block, L dark oak log); drop a saddle.
- **Tells:** road dust while aiming, pale road-bone once locked; cracking dark tiles mark hazard pits.
- **Signature — Shatterfloor:** its stomps **crack the floor into hazard pits** (blackstone tiles, 10 s): each pulses 3 Soul every 10 ticks to whoever stands on it, and re-stomping refreshes rather than stacks. Keep to intact floor.
- **Rampage Stomp (Physical, shield blocks):** marks a 1.9×bulk impact disc and a cross of 5 tiles (9 below half, 1.2×bulk) around it; the slam hits for 16 (50% rim) + shove and every marked tile shatters into a pit. It kneels 14 ticks afterwards — the opening.
- **Horn Sweep (Physical, shield blocks):** a wide 160° arc in front (2.8×bulk) that tracks until locked, 16 damage + shove, and **shatters every floor tile inside into a pit**. Get behind it or out of the wedge.
- **Gore (Physical, shield blocks):** steps into a 2.4×bulk lane (1.1×bulk half-width) and drives its tusks down it, 16 damage.
- **Roar (Physical, shield blocks):** an expanding ring (to 5.0×bulk), the moving band hits for 11 + shove; hug it or stand past the rim.
- **Unstoppable Charge (Physical, shield facing it blocks; phase 2 only):** it bellows and locks a 20-block lane ahead; then charges down it, smashing every breakable block in its path to rubble (no drops) and knocking whoever stands in the lane once for 20 + shove. It stops at the end of the lane — or in front of an unbreakable block (bedrock, barrier, containers; those are never broken) — and reels **stunned** for 2.8 s (dizzy motes, the ravager's stunned snort), wide open.
- **Weakness & prep:** keep to intact tiles; punish the kneel after a stomp and the stun after a charge (step out of the marked lane, then hit it); shields block everything; mobility to leave marks and pits.
- Phase 1: Gore, Rampage Stomp. Phase 2 brings Horn Sweep, Roar and Unstoppable Charge out at once.

### Zoglin: The Fearless Zoglin (mini-boss)
- **Tier & size:** Large brute, 4.5 blocks (3.21×). **Two phases** (25% / 75%; the Rift opens before phase 2). **Health:** 22× a Zoglin. **Armor:** 11, toughness 5. Fireproof. Rite: `.C.C. / C...C / ..@.. / C...C / .C.C.` (C crimson stem); drop 4 warped fungus.
- **Tells:** burnt orange while aiming, pale ember once locked.
- **Signature — Wall Runner (Fearless Charge, Physical, shield facing the start blocks):** a lane (1.4 wide) that **ends at the first solid wall** (it does not stop for players in it), tracking until locked, then it runs the whole lane, building speed, 15 damage + shove. **If the lane ended at a wall it hits the wall and is dazed 60 ticks** — the opening. Bait it into walls.
- **Wall Bounce (Physical, shield blocks; second wind only):** the whole bent path off a wall is drawn first, then it runs both legs (14 each, 1.3 wide) and stumbles 26 ticks.
- **Tusks (Physical, shield blocks):** a fast 114° gore arc (2.0-block radius), 13 damage, a second swipe 30% of the time (45% enraged).
- **Trample (Physical, shield blocks):** 3 (+1 enraged) locked discs (2.1-block radius), 13 (50% at the rim), stepping toward the target between slams.
- **Weakness & prep:** bait the charge into a wall (stand near one and sidestep at the last moment) for a 3 s daze; shields block everything; step off Wall Bounce's path and Trample's discs.
- Phase 1: Fearless Charge, Tusks, Trample. Phase 2 adds Wall Bounce.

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
- **Tier & size:** Large knight, 4.5 blocks (2.31×). **Two phases** (35% / 65%; phase 2 **The Lord of Echoes**). **Health:** 16× a Zombie. **Armor:** diamond armor (worn down as the fight goes on). **Gear:** nearly-broken diamond armor, a diamond sword.
- **Rite:** its own altar; a heap of rotten flesh calls him home.
- **Tells:** grave violet while aiming, pale soul-white once locked; the court's echoes are pale teal.
- **Signature — Court of Echoes:** **Audience** channels 40 ticks to raise 2 spectral courtiers (teal displays). **Deal any damage during the channel to shatter it** (no courtiers). Once raised, the next 3 of his Hollow Cleave and Hollow Scepter blows are **echoed by the courtiers 10 ticks later** — their own teal danger marks, 10.5 Physical (shield blocks). Read violet vs teal; dodge his blow, then the teal beat, then punish.
- **Hollow Cleave (Physical, shield blocks):** a stationary 150° front arc (17 damage; a second 170° arc below half, 14); echoed by the courtiers.
- **Hollow Scepter (Physical, shield blocks):** a phantom mace slams an expanding ring band (hug him inside or stand past the outer edge), 18; a held beat and a wider second ring below half (14).
- **Soul Pull (Soul, phase 2; cover blocks the pull):** a 5.25×bulk disc locks; everyone inside with line of sight is yanked toward him, then a 2.5×bulk disc at his feet bursts for 14 Soul. Stand behind cover or run clear.
- **Sovereign's Fall (Soul, the half-health turn each phase):** a dark sun of crying obsidian gathers over a 4.0×bulk ring and falls, 15 Soul centre to 40% rim; his armor and arrow immunity then join in.
- **Weakness & prep:** interrupt Audience; read the teal echoes and punish after they commit; cover for Soul Pull; hug or stand far for the Scepter; AoE and shields.
- Phase 1: Hollow Cleave, Hollow Scepter, Audience. Phase 2 adds Soul Pull.

### Skeleton: The Bonewright
- **Tier & size:** Large knight, 4.5 blocks (2.26×). **Two phases** (35% / 65%; phase 2 **The Bonewright Ascendant**). **Health:** 20× a Skeleton. **Armor:** old diamond armor. **Gear:** his enchanted bow.
- **Rite:** `B.B.B / .D.D. / B.@.B / .D.D. / B.B.B` (B bone block, D deepslate diamond ore); drop 16 spectral arrows.
- **Tells:** cold steel-grey while aiming, moonlit bone-white once locked; stuck arrows glow deeper blue.
- **Signature — Endless Quiver:** every arrow that misses **sticks where it lands** (arrow display + strike hitbox with a shrinking countdown ring). **Break a stuck arrow** to cancel it; unbroken after ~2.8 s it lifts, draws a lane toward the nearest player (**stopped by cover**) and fires itself for 12 Physical (shield blocks). Up to 10 lie at once (14 in phase 2, where the wait is a quarter shorter).
- **Stuck Arrow Volley (Physical, overhead shield blocks):** 5 circles around the target, arrows falling in turn, 12 each; every circle that hits nobody leaves a stuck arrow.
- **Bone Shot (Physical, shield blocks):** a fast, narrow 5-block lane arrow, 18 damage; a miss sticks.
- **Knockback Shot (Physical, shield blocks):** a heavy wide arrow, 10 damage and a big shove (2.6) + lift; a miss sticks.
- **Wheel (Physical, shield blocks; phase 2):** 8 (10 below half) spinning spokes of lanes from him, each cut short by cover, 13 each (second turn 11); after 14 ticks the wheel turns again rotated half a gap.
- **Weakness & prep:** close in and punish his 1.6 s recoveries; break stuck arrows; cover stops lanes and refires; a shield turns his arrows.
- Phase 1: Stuck Arrow Volley, Bone Shot, Knockback Shot. Phase 2 adds Wheel.

### Elder Guardian: Ancient Guardian
- **Tier & size:** Giant (wide), 4.8 blocks (5.6×). **Two phases** (25% / 75%). **Health:** 12× an Elder Guardian. **Armor:** 11, toughness 5. Never found outside its hall: **50% of naturally spawned Elder Guardians can be the boss** (no rite).
- **Tells:** deep sea-blue while aiming, curse violet once locked; mint glints for beams.
- **Signature — Curse Pylons (Hall Curse):** plants strikeable prismarine-brick **pylons** in a ring around it and channels the curse (6.5 s). While any pylon stands, everyone in the hall gets **Darkness** and **Mining Fatigue** refreshed each second, and the curse heals the Elder 1.5% of his health per standing pylon (up to three) every second. **Break every pylon** to lift the curse on the spot, stop the healing and leave it dazed 2.0 s (the opening); an unchannelled run scatters the remaining pylons.
- **Beam Cross (Soul):** two 17-block crossing beam strips (1.4 wide; one along the bearing to its prey), 12 Soul each, 60% at the arm ends; stand in a corner between the arms.
- **Tide Push (Physical, shield blocks):** an 11-block circle bursts outward, 11 (50% rim) + strong shove and lift; no safe centre.
- **Deep Pressure (Soul):** an 11.5-block circle of crushing pressure charges around it, with one small mint **pocket of air** (3-block safe ring, 5.5 from the centre); at the lock everyone inside the big circle takes 12 Soul except whoever stands in the pocket. Run out or stand in the pocket.
- **Whirlpool (Soul):** a 5.7-block circle pulls players toward its centre for 3.0 s and pulses 3.5 Soul every 0.8 s; walk or sprint out.
- **Sweeping Beam (Soul):** a 17-block, 165° sector; the beam sweeps across it over ~1.0 s, 11 Soul once per sweep; read the direction and step out of its arc.
- **Weakness & prep:** break pylons (milk clears the curse; night vision helps see); sidestep beams and arcs; get outside Tide Push's circle or into Deep Pressure's air pocket; shields for Tide Push.
- Phase 1 teases Hall Curse and Beam Cross; phase 2 adds Tide Push and Deep Pressure, then below half Whirlpool and Sweeping Beam.

## The final boss

### Ender Dragon: The Last Flight (final boss)
- **Tier & size:** Colossal, 12.0 blocks (1.5×). **Three phases** (20% / 35% / 45% of a 6× vanilla health pool, ≈1200 effective HP with one player). **Armor:** none. Its real death is the end of the fight; the vanilla crystals, perch, death runs, exit portal, egg and experience stay in charge.
- **Tells:** the dragon's own palette per move; a phase ends invulnerable while it is drawn to the fountain and remakes itself (a jittered transition of ~8 s) and the next phase begins with a roar and a push.
- **Signature — The Vigil:** phases 2 and 3 rekindle **end crystals** above the fountain (2, then 4), each beaming to it and healing it (2 health per second). Each standing crystal also **guards the dragon: 20% less damage taken per crystal, up to 80%**. **Break the crystals to wound it** — the guard lifts with the last one, at a phase change, and when the fight ends.
- **Crystal Guard (Soul):** offered only while a rekindled crystal stands: a crystal shard hangs over each fighter's mark (a second ring for a lone player), then falls as a 5.2-block disc, 11 Soul centre to 6 at the rim + push.
- **Downwash (Physical, shield blocks):** a flap blasts the marked ring band (inner 4, outer 12) around the dragon outward, 14 damage + shove; the centre under it is a safe pocket.
- **Breath (Soul):** a 26-block, 32° cone of dragon's breath that turns to follow its prey before firing, 8 Soul a second; step out of the cone.
- **Turning Eye (Soul):** a great eye over the fountain leads a 1.9-wide beam around a full turn along a drawn line, 13 damage; step out of the line's way.
- **Skyfall (Soul, last phase below half, once):** the island answers: the marked safe ring around the fountain (11.5 blocks) holds, everything outside up to 70 blocks takes the hit (15 Soul + shove).
- **The Yielding (last phase below half, once):** the dragon comes to rest and opens its guard for 7 s — it does not attack, and every hit on it lands for 2× damage; finish it.
- **Weakness & prep:** shoot down the rekindled crystals first; stay near the fountain's centre; water, blocks and a bow help; the stance break is The Yielding.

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
  - Villager: **The Greedy Villager**.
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
