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
creaking hearts). None needs a rite. Above half health each normal boss uses a smaller subset of
its kit on a slower cadence; below half it uses everything, faster, with a short enrage. A
mini-boss's first phase has 25% of the fight and only a few moves; its second rises after a
jittered transition with the rest. Every attack is marked on the ground before it lands. All
numbers below are defaults and live in the boss's config file.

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
- **Mire Volley:** 3 arrows, 5 physical each.
- **Spore Bloom:** a 6-block poison cloud, 5 s.
- **Bog Grasp:** drags everything within 7 blocks in.
- **Rot Fan:** 5 arrows in a fast fan, 6 physical each.
- **Fen Shroud:** 5 s of slowness in a 5-block cloud.
- Above half health: Mire Volley and Spore Bloom.

### Breeze: The Hollow Gale
- **Health:** 16× a Breeze (480 effective HP). **Armor:** 2. **Size:** 1.8×. **Gear:** none.
- **Spawn:** 8% of Breezes entering the world (trial spawner or summon).
- **Wind Burst:** a 5-block burst, 8 physical.
- **Gale Leap:** 2 marked landings from 20 blocks up, 9 physical each.
- **Vortex:** drags everything within 7 blocks toward it.
- **Cyclone Arcs:** a 14-block line, 7 physical.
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
- **Phase 2:** above half health it uses Heartless Charge (a 14-block dash, 10/12) and Root
  Eruption (3 falls, 11); below half it adds Pale Wail, a 10-block soul wave (9).
- **Death:** the wood goes still.

### Creeper: The Last Fuse
- **Health:** 25× a Creeper (500 effective HP). **Armor:** none. **Size:** 2×. **Gear:** none.
- **Spawn:** 2% of world-spawned Creepers. Its vanilla fuse is held at zero; it never
  self-destructs.
- **Blast Ring:** a 7-block ring, 40-tick wind-up, 18 physical.
- **Fuse Charge:** a short dash into a 20-damage blast; 8 physical on the path.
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
- **Blink Bite:** a 6-block blink and bite, 7 on the path, 9 at the end.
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
- **Tusk Charge:** a 16-block dash, 12 on the path, 14 at the crash.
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
- **Relentless Advance:** a 12-block dash, 8 on the path, 10 at the crash.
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
- **Withering Volley:** 3 arrows, 6 physical each.
- **Sand Shroud:** 4 s of blindness in a 6-block cloud.
- **Bone Shards:** a 14-block line, 8 physical.
- **Heat Haze:** 3 marked strikes, 9 physical each.
- **Dry Rain:** 6 arrows in a fast fan, 5 physical each.
- **Desiccation:** 5 s of weakness II in a 6-block cloud.
- Above half health: Withering Volley, Sand Shroud and Bone Shards.

### Phantom: The Wings in the Dark
- **Health:** 25× a Phantom (500 effective HP). **Armor:** 2. **Size:** 1.4×.
- **Gear:** none. Fireproof. **Spawn:** 5% of Phantoms entering the world (insomnia or summon).
- **Swoop:** a 14-block dive, 10 on the path, 12 at the crash.
- **Screech:** a 10-block edge, 7 soul.
- **Nightmare:** 2 phantoms.
- **Talon Storm:** 3 marked dives, 9 physical each.
- **Fade:** 3 s of blindness in a 7-block cloud.
- **Midnight Hunt:** 2 pulses of a 5-block ring, 11 physical.
- Above half health: Swoop, Screech and Talon Storm.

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
| The First Root (sniffer) | 14 × 32 = 448 | 5 (11) | 2.2 | none | 8 mud bricks, 1 sniffer egg |

Armor is base armor at full health; the value in brackets is what it has below half health
(`common::armor`). Gear is part of the base value, not added on top. A boss's weapon never drops.

### The Gilded (piglin)
Gold and debt. Above half health it only tolls and rains coins; below half it uses everything.
- **Golden Toll:** two rings of gold burst from it, 5.5 blocks, 9 physical each. 1.5 s wind-up;
  the ring turns orange for the last half second.
- **Coin Rain:** three marked spots, 7 physical, 2.2 blocks. Gold falls onto them a beat apart.
- **Greed Pull:** 1.2 s wind-up, then an 8-block pull toward it, 4 soul. It sets up the axe.
- **Axe Cleave:** a 6.5-block strip, 3.4 blocks wide, 12 physical. 1.1 s wind-up, locked 0.4 s.
- **Midas Charge:** a 14-block dash along a marked strip, 8 physical on the path, 10 in the
  3.2-block crash at the end.
- **Below 50%:** the full kit, faster, with a short roar and a gold burst.

### The Unquiet (zombified piglin)
Rot and anger. It keeps the golden blade it died with.
- **Rotting Cleave:** a 6-block strip, 3.6 blocks wide, 12 physical. 1 s wind-up.
- **Frenzy Leap:** a 12-block leap, 8 physical on the path, 10 in a 3.5-block crash.
- **Grave Rot:** an expanding ring to 7 blocks, 6 soul, 0.75 blocks a tick.
- **Butcher Flurry:** three swipes around it, 4.5 blocks, 5 physical each, 0.5 s apart.
- **Dread Roar:** 1.1 s wind-up, then a 7-block push outward, 3 soul.
- **Below 50%:** the full kit, faster, with a ragged roar.

### The Long Cold (polar bear, mini-boss)
Two phases. The first is a quarter of its health and only its plainest moves; it falls, and the
winter comes back larger.
- **Phase 1 (25% health):** **Maul** (two swipes, 4 blocks, 10 physical each) and **Ice Charge**
  (a 13-block dash, 8 + 11 in a 3.5-block crash), with a slower rhythm.
- **The false end:** it dies for real (no loot), and the cold gathers for 9 s plus up to 2 s of
  jitter. It is untouchable and attacks nothing during the silence.
- **Phase 2 (75% health, size 2.1):** the title and line land as it rises. Above half its own bar
  it uses Maul, Ice Charge and **Glacial Roar** (an expanding 8-block ring, 6 soul); below half
  the rest joins in:
  - **Avalanche:** three marked spots, 11 physical, 26-block fall.
  - **Ice Shards:** six shards thrown at the players, 6 physical each.
- **Below half of phase 2:** the full kit, faster, with a roar and a snow burst.

### The Snowbound Sentinel (snow golem)
Small, patient, and entirely snow. Above half health it only throws and lances.
- **Snowball Volley:** eight packed snowballs, 4 physical each, one every quarter second.
- **Ice Lance:** a 10-block strip, 2 blocks wide, 8 physical. 1.3 s wind-up.
- **Whiteout:** an expanding ring to 7 blocks, 5 soul, 0.6 blocks a tick.
- **Powder Roll:** a 10-block roll, 6 physical on the path, 8 in a 3-block crash.
- **Frost Nova:** two pulses, 5 blocks, 6 soul each.
- **Below 50%:** the full kit, faster. It never melts: fire resistance is part of the fight.

### The Hourkeeper (copper golem)
Clockwork and charge. Its copper never oxidizes during the fight.
- **Arc Discharge:** two rings, 5 blocks, 7 soul each. 1.3 s wind-up.
- **Copper Lance:** a 12-block line, 1.8 blocks wide, 9 soul.
- **Magnet Pull:** an 8-block pull toward it, 3 soul, then its next move.
- **Clockwork Spin:** an expanding ring to 6 blocks, 6 physical, 0.8 blocks a tick.
- **Copper Charge:** a 12-block dash, 7 physical on the path, 9 in a 3-block crash.
- **Below 50%:** the full kit, faster, with a thunder crack.

### The First Root (sniffer, optional)
Old ground given a body. Slow, huge and concrete: it makes the earth move.
- **Root Eruption:** three marked spots, 9 physical, roots breaking upward.
- **Ancient Stomp:** a 6-block stomp, 10 physical. 1.7 s wind-up, the longest telegraph.
- **Seed Volley:** six seeds thrown, 5 physical each.
- **Burrow Charge:** a 14-block burrow-dash, 8 physical on the path, 11 in a 4-block crash.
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
  - Wither: **Devourer of Souls**.
  - The Hollow: **Undead Lord**.
  - The Bonewright: **The Last Archer**.
  - Warden: **What the Silence Hid**.
  - Ender Dragon: **The Last Flight** (coming later).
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
- The bosses still to come already count, so for now nobody can enter.

## Coming later
- Ender Dragon
- Frostbite (no such entity exists in game 26.3 yet)
