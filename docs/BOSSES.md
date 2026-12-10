# Bosses: every ability

> **Spoilers.** This page explains every boss's moveset. If you'd rather learn them the hard
> way, close it now.

Numbers are the defaults. Server owners can change all of them in
`config/just_another_bosses/<boss>.toml`.

## Wither

A two-phase fight. Between its signature attacks it still does everything a vanilla Wither
does (skull volleys, its armored half).

### The fight
- **Health:** 3× a vanilla Wither, shared by both phases.
  - Phase 1 has 25% of it, phase 2 has 75%.
  - Each extra player nearby adds 30%, counting up to 6 players.
- **Rhythm:** no fixed beat.
  - The gap between attacks is 1.5–6 s.
  - About 1 in 3 times it follows up almost at once, at most twice in a row.
- **Sounds:** every ability opens with its own sound (a horn, a roar, ringing steel...), so
  you can tell what's coming without looking.
- **Openings:** after each attack it stops for 1.8–3 s, that's your window to hit it.
  After a meteor barrage only briefly (about 1 s), and after Soul Rend not at all.
- **Soul drain:** every time it hurts something, souls tear out of the victim and fly into
  it. When it heals, souls fly in from around it and are absorbed.
- **Soul feast:** when its own blow kills a player, it drinks back a quarter of its health
  (souls stream in). Killing a mob gives it nothing extra.
- **Armor:** below 50% health, in both phases, it puts on armor (a heavy clank) and takes
  less damage. It sheds the armor if it heals back above 50%.

### Phase 1: Wither
- **Greeting:** it speaks once when summoned.
- **Soul Meteor Barrage**, its only attack:
  - Rings of soul fire mark spots on the ground around every player.
  - Power over souls has its price: it pays 0.5% of its health for each barrage, torn out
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
  - It pays 0.5% of its health in souls to cast it; they flare out around it. Each target
    it hurts gives that back.
  - It rears back while a soul-fire path on the ground shows the lunge, with a ring where
    it lands.
  - The path follows you, then turns orange and locks half a second before it dashes.
  - It dashes along the path, up to 22 blocks, and hits anything on it hard.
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

## Advancements
- The **Just Another Bosses** tab lists every boss, each locked until you beat it.
- Beating a boss for good (its last phase) awards its advancement to every player who
  fought it nearby.
  - Wither: **Devourer of Souls**.
  - Elder Guardian: **Tyrant of the Deep** (coming later).
  - Warden: **What the Silence Hid** (coming later).
  - Ender Dragon: **The Last Flight** (coming later).

## The Ender Dragon's seal
- Until you hold every boss advancement in the tab (the dragon's own aside), nothing you do
  can hurt the Ender Dragon: blades, arrows, tridents, explosions, crystals.
  - The bosses still to come already count, so for now the dragon can't be hurt at all.
  - Refused blows do nothing, and a line in chat tells you you're not worthy (at most
    every 10 s).
  - Damage no player causes (a bed's blast) counts if a player who holds them all is online.
- `/kill` and the void always work.

## Coming later
- Ender Dragon
- Elder Guardian
- Warden
