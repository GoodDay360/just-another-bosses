# Boss redesign plan

The single source of truth for the redesign: every boss gets a fantasy, a fight identity, a
unique signature mechanic, a bespoke moveset, a weakness to learn, gear/prep that matters, and
an Elden-Ring-proportioned size from the shared size table (`src/common/sizes.rs`,
`config/just_another_bosses/sizes.toml`).

Hard rules: server-side only; vanilla client; keep phase counts, ability counts and rites
unless a change clearly improves the fight; no two bosses share a signature mechanic (a
reskinned dash, slam, volley or minion call counts as shared); every attack has a tell and a
punish window; every boss has at least one arena-using attack; every boss has delayed attacks
and combos with branches; every attack shows its real hitbox in particles.

Owners: **S1** caster/spectral/tide/ranged · **S2** melee/brute/undead · **S3** swift/beast/major.
The **Wither** and the **Warden** are kept exactly as they are: original code and original size, do not modify.

| Boss | Owner | Fantasy | Fight identity | Tier | Height (scale) | Signature mechanic (unique) | Attacks (working set) | Weakness | Prep |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Witch | S1 | Rift brewer, bound to her cauldron | Risk/interruption puzzle in a radius | Humanoid duelist | 3.6 (1.85) | **The Brew**: she channels a brew; interrupt her or the flask lands as a curse | Cauldron Hex (poison/slowness/harming flasks), Bottle Toss (arcing pools), Coven Circle (3 stands), Vanish | Hit her mid-brew to spoil it; milk lifts hexes | Milk bucket, ranged interrupt, cover |
| Evoker | S1 | Illager whose word outlived him | Rune dance; deny the spell by standing in it | Humanoid duelist | 3.4 (1.74) | **Rune Denial**: glowing runes; standing in one silences it | Spoken Runes (erupt unless silenced), Fang Chase, Totem Leap, Wololo | Stand on runes; shield fangs | Speed, shield |
| Ghast | S1 | Grief that never ended | Moving target in a vertical arena | Giant | 7.0 (1.75) | **Grief Echo**: its shots repeat where you stood a second ago | Wail Echo, Sorrow Rain, Mourning Pull, Grounded Wail | Keep moving; shoot it while it wails to ground it | Bow, cover |
| Phantom | S1 | Hunter of the sleepless | Look-up duel from the dark sky | Humanoid duelist (wide) | 3.4 (6.8) | **Sky Ambush**: vanishes into the sky, dives from a marked shadow | Shadow Dive, Swoop Pass, Night Echo (copies), Perch | Watch the shadow; knock it from the air | Bow, overhead cover |
| Enderman | S1 | Seer that cannot look away | Gaze duel with teleports and terrain theft | Humanoid duelist | 3.5 (1.21) | **The Gaze**: your stare tethers you; break line of sight | Staring Tether, Blink Strike, Pillar Take, Rift Step | Break the stare with cover/water | Water bucket, blocks, shield |
| Endermite | S1 | Pearl debt collector | Close-quarters portal chase | Humanoid duelist (small) | 3.4 (11.33) | **Pearl Gates**: pearls are its blink anchors; break them to close its exits | Gate Rush, Burrow Bite, Orbit Spin, Debt Mark | Destroy the pearls | Fast weapon, ranged |
| Vex | S1 | Summon never dismissed | Feels unfair until you learn the window | Humanoid duelist (small) | 3.4 (4.25) | **Untouchable**: intangible except mid-swing | Phase Slash, Latched Grudge, Cross Step, Wail | Strike only in its swing window | Shield, burst |
| Guardian | S1 | Watcher of the drowned hall | Eye-contact beam duel | Humanoid duelist (wide) | 3.6 (4.24) | **The Watchful Eye**: shell blocks hits; only the open eye takes damage | Eye Beam sweep, Spike Ring, Tail Sweep, Retreat | Hit the open eye, sidestep the beam | Positioning, shield |
| Elder Guardian | S1 | Oldest sentinel, never gave power back | Curse-and-pylon arena control | Giant (wide) | 4.8 (5.6) | **Curse Pylons**: curse lifts only when all prismarine pylons break | Hall Curse, Beam Cross, Tide Push, Phantom Charge | Break pylons to lift the curse | Milk/night vision, mobility |
| Drowned | S1 | Captain who kept his post | Grapple and return-shot duel | Humanoid duelist | 3.6 (1.85) | **Anchor Chain**: hauls you along a tether you can sever | Anchor Toss, Undertow Pull, Trident Return, Bilge Burst | Cut the anchor chain; shield the return | Shield, knockback |
| Blaze | S1 | First blaze to keep the Rift's fire | Lattice puzzle under fire | Humanoid duelist | 3.6 (2.00) | **Cinder Lattice**: plantable rods form fire lanes; smash a rod for a gap | Rod Lattice, Cinder Volley, Flare Step, Sunfall | Break rods; own the gaps | Fire resistance, shield |
| Bogged | S1 | Drowned archer held by roots | Keep-moving control fight | Humanoid duelist | 3.6 (1.81) | **Rootsnare**: roots coil only while you stand still | Root Arrows, Spore Bloom, Fen Rain, Drowning Shot | Move to snap roots | Shield, ranged |
| Breeze | S1 | Wind that replaced the body | Vertical push-and-land fight | Humanoid duelist | 3.6 (2.03) | **Wind Currents**: gusts launch you; where you land is marked | Updraft, Gale Push, Wind Wall, Downburst | Ride or avoid currents; punish between gusts | Feather Falling, ranged |
| Stray | S3 | Archer still holding a vanished post | Cold attrition at range | Humanoid duelist | 3.6 (1.81) | **Rime & Freeze**: attacks chill you; at full cold you freeze | Frost Shot, Ice Lance, Rime Field, Long Watch | Keep moving/break line of sight | Milk, bow, cover |
| Parched | S1 | Debt given a bow | Punishes greedy damage | Humanoid duelist | 3.6 (1.81) | **The Debt**: damage you deal is repaid as homing arrows | Debt Mark, Sun Sweep, Bone Shards, Mirage | Stop hitting during Debt; shield reflects arrows | Shield, cover |
| Vindicator | S2 | Last servant of a fallen house | Pure melee read-and-punish duel | Humanoid duelist | 3.5 (1.79) | **The List**: marks one player for an execution sequence | Verdict Cleave combo, Named Mark, Axe Throw, Executioner stance | Bait the held cut; punish recovery | Shield, blocks |
| Husk | S2 | Desert debt-collector | Attrition under a thirst clock | Humanoid duelist | 3.6 (1.85) | **Drought**: hits drain moisture; at zero you slow | Withering Grip, Sand Tomb, Dune Walk, Dry Cleave | Reset thirst in shade/water; don't trade | Water bucket, milk |
| Zombie (Hollow Lord) | S2 | First lord who stole from the Rift | Court duel with mirror copies | Large knight | 4.5 (2.31) | **Court of Echoes**: spectral courtiers mimic his next blow | Court Charge, Hollow Scepter, Soul Pull, Audience | Identify the true lord; hit after mimics commit | AoE, shield |
| Zombie Villager | S2 | Merchant still waiting for a customer | Risk-reward pickup gamble | Humanoid duelist | 3.6 (1.85) | **The Bad Trade**: emerald pickups cure or hex you | Emerald Toss, Rot Bargain, Lurch, Plague Cloud | Decide fast; refuse bad trades | Milk, distance |
| Skeleton (Bonewright) | S2 | Hunter who never put the bow down | Persistent-field arrow duel | Large knight | 4.5 (2.26) | **Endless Quiver**: missed arrows stick and fire again later | Stuck Arrow Volley, Bone Shot, Knockback Shot, Wheel | Break stuck arrows/use cover; close fast | Shield, cover |
| Wither Skeleton | S2 | Knight still holding a burned gate | Zone-denial swordsman | Large knight | 4.5 (1.88) | **Gate Oath**: plants a blighted line; fighting across it burns | Oath Line, Cinder Wave, Black Flame, Gate Slam | Knock him over his own line; range | Fire resistance, shield |
| Hoglin | S2 | Herd leader led astray | Momentum and shove control | Large brute | 4.5 (3.21) | **Herd Momentum**: builds speed; cannot turn tightly | Tusks Shove, Stampede Run, Gore, Toss | Bait turns into walls/trees | Blocks, knockback |
| Piglin | S2 | Vault warden who forgot who owed | Economy pickup fight | Humanoid duelist | 3.8 (1.95) | **The Toll**: gold pickups he reabsorbs to armor up | Coin Toll, Golden Lanes, Gilded Cage, Debt Chain | Deny coins by grabbing them yourself | Speed, shield |
| Piglin Brute (mini) | S2 | Crowned warden of an empty hall | Armor-break boss | Large brute | 4.5 (2.31) | **Gilded Crown**: golden crown blocks soak hits; knock it off | Axe Cyclone, Golden Rush, Crown Guard, Reforge | Break crown, then burst; flank | Shield, heavy hits |
| Zombified Piglin | S2 | Rage that stayed after the man | Don't-spam burst test | Large knight | 4.0 (2.05) | **Wrath Meter**: every hit builds its rage; full rage erupts | Reaping Arc, Wrath Unbound, Frenzy Leap, Grave Miasma | Burst windows; stop hitting before max | Shield, patience |
| Zoglin | S2 | Fearless thing that never stops | Baiting charges into walls | Large brute | 4.5 (3.21) | **Wall Runner**: unstoppable charge; wall impact dazes it | Fearless Charge, Wall Bounce, Tusks, Trample | Bait into walls, punish daze | Blocks, shields |
| Ravager (mini) | S2 | Unyoked beast that breaks roads | Terrain-destruction fight | Large brute | 4.5 (2.05) | **Shatterfloor**: stomps break floor tiles into hazard pits | Rampage Stomp, Gore, Roar, Leap | Keep to intact tiles; punish stomp | Mobility, blocks |
| Iron Golem (mini) | S2 | Warden of a dead village | Armor-stage tank with flank weakness | Giant | 7.5 (2.78) | **Ironhide**: plates fall off at health gates, changing moves | Plate Break, Fist Slam, Shield Wall, Vine Grasp | Flank the shield; strip plates | Mobility, poison/strong hits |
| Creaking (mini) | S2 | Heart taken by the Rift | Weeping-angel stalker | Giant | 7.0 (2.59) | **The Watcher**: only moves when you are not looking at it | Stillness Advance, Root Snare, Trunk Slam, Pale Grove | Look at it to freeze it, then strike the heart | Shield, positioning |
| Warden | — (unchanged) | What the silence hid | Original boss kept as-is | — | original | **Vibrations**: hears sprinting, attacks and blocks; sneak or distract | Sonic Boom, Sound Hunt, Tremor, Darkness | Sneak, stay still, throw decoys | Snowballs/arrows as decoys, wool/stealth |
| Spider | S3 | Web that kept every soul it caught | Vertical web-terrain fight | Large beast (wide) | 3.6 (4.00) | **Web Bridges**: strands connect anchors; cut them to drop her | Web Line, Web Snare, Pounce, Brood Sac | Cut webs, deny perches | Sword, fire, mobility |
| Cave Spider | S3 | Nest over the miners' bodies | Venom stacking and ceiling ambush | Humanoid duelist (wide) | 3.4 (6.8) | **Venom Brood**: stacks venom; egg sacs on the ceiling hatch | Venom Bite, Egg Sacs, Ceiling Drop, Venom Spray | Break sacs; cleanse venom | Milk, AoE |
| Silverfish | S3 | Whole nest in one will | Hide-and-seek in the walls | Humanoid duelist (small) | 3.4 (11.33) | **Stone Hide**: merges into blocks; break the block to flush it | Stone Merge, Crumble, Swarm, Mandible Dash | Break the hiding block | Pickaxe/AoE, awareness |
| Slime | S3 | Corpse-shape held together by the Rift | Growth-management brawl | Humanoid duelist (wide) | 3.6 (7.06) | **Devour**: absorbs dropped items/props and grows | Absorb Pull, Body Slam, Split, Mire | Deny pickups; burst small splits | Knockback, ranged |
| Magma Cube | S3 | Soul kept in fire | Temperamental hot/cold shell boss | Humanoid duelist (wide) | 3.6 (7.06) | **Crust & Core**: only vulnerable once its shell cools after landing | Bounce, Molten Core, Eruption, Lava Pool | Hit it in the crusted window | Fire resistance, water bucket |
| Creeper | S3 | Explosion that chose to wait | Escalating fuse management | Humanoid duelist | 3.6 (2.12) | **The Fuse**: hiss counts down; knockback resets it; blasts charge him | Fuse, Chain Blast, Shrapnel Bloom, Last Fuse | Reset fuse with knockback/kiting | Knockback, shield |
| Pillager | S3 | Captain of a raid that never ended | Wave escalation and horn focus | Humanoid duelist | 3.8 (1.95) | **The Horn**: calls raider waves; kill the horn bearer to stop the call | Horn Call, Raider's Mark, Barrage, Smoke Step | Climb to/kill horn bearers | Bow, shield, mobility |
| Wolf | S3 | Pack that never tires | Flank-and-circle arena fight | Humanoid duelist (quadruped) | 3.6 (4.24) | **Pack Circle**: wolves encircle; pounces when your back is turned | Circle, Alpha Howl, Pounce, Frenzy Run | Back to a wall; kill the alpha | Back-to-wall, AoE |
| Snow Golem | S3 | Watchman buried under centuries of snow | Vision-denial blizzard fight | Humanoid duelist | 3.6 (1.89) | **Whiteout**: blizzard blinds and drifts; decoys in the snow | Blizzard, Snowball Volley, Ice Lance, Powder Roll | Close in; use fire; read sound cues | Fire aspect, shield |
| Copper Golem | S3 | Clock that keeps hours for a dead city | Metronome timing boss | Humanoid duelist (small) | 3.6 (3.6) | **Clockwork Storm**: bell tolls set lightning phases; rods conduct | Bell Toll, Rod Grid, Arc Discharge, Magnet Pull | Pull/break rods, move on off-beats | Shield, positioning |
| Sniffer | S3 | Keeper of things older than the seal | Excavation and buried hazards | Giant beast | 6.5 (3.71) | **Buried Things**: digs up relics and hazards from the arena floor | Burrow Dig, Root Eruption, Ancient Stomp, Seed Pods | Read dig marks; punish slow turns | Mobility, range |
| Polar Bear (mini) | S3 | Winter that never ended | Freeze-clock ramp fight | Large beast | 4.5 (3.21) | **The Long Winter**: cold meter builds; phase 2 blizzard; hibernates to heal | Blizzard Aura, Ice Armor, Charge, Hibernate, Snow Quake | Interrupt hibernation; keep moving | Fire, milk, wool |
| Wither | — (unchanged) | Devourer of souls | Original boss kept as-is | — | original | **Devourer**: eats souls of the fallen to heal; destroy soul caches | Wither Barrage, Soul Drain, Soul Rend, Rebirth, Panic Rift | Starve its soul caches; burst openings | Milk, shield, bow |
| Ender Dragon | S3 | Keeper of the Rift | Final exam: crystals and sky control | Colossal | 12.0 (1.5) | **The Vigil**: crystals keep its guard; break them to wound it | Crystal Guard, Breath, Wing Gale, Skyfall, Turning Eye, The Yielding | Break crystals, hold center | Bow, water, blocks |

## Duplicate audit

- **Orbit band** (old 10-boss template) removed as a shared move; where retained at all it is
  retuned as a unique mechanic (Endermite's pearls are destructible gates, not a damage band).
- **Closing ring cage** removed; replaced per boss (Ironhide flank, Creaking stare, etc.).
- **Pillars rise and burst** removed as a generic shape; bosses get bespoke arena pieces.
- **Marching wall along a lane** removed; each ranged/brute boss gets its own line attack.
- **Lingering pulse zone** removed as a default; only where the fantasy demands it, with a
  unique counter (Witch's brew can be interrupted, etc.).
- **Generic "call 2–3 adds"** removed as a default; summons exist only where lore demands and
  have a function (Pillager horn bearer, Slime splits, Spider brood sacs, Wolf pack).
- **Dash + crash / leap onto a circle** allowed only with a distinct counter (Zoglin wall daze,
  Hoglin momentum, Creaking stillness, etc.) and never as the signature mechanic twice.
- **Volley of projectiles** is delivery, not a signature: the signature is what the player
  must *do* (deny rune, cut tether, interrupt brew...). Each boss's delivery differs (arcs,
  returns, sticking, echoes, homes, walls).
