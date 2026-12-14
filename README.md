# Just Another Bosses

Beneath the world lies the **Rift**, where the dead are meant to rest. The **Ender Dragon** holds
it shut, and as long as the Dragon lives, the dead never stay dead. In the cracks of its seal,
the **Corrupted** grew: bosses you thought you knew, swollen with stolen souls. Bring them down,
take back their power, and only then can the Dragon bleed.

*The full story is in [LORE.md](LORE.md).*

---

## The Corrupted

*Each one has fed on the Rift. Each one fights like it.*

- [x] **The Wither**, *Devourer of Souls*.
  Built from soul sand and skulls, it is made of the dead, and it hungers for more.
- [x] **The Hollow** (zombie), *Undead Lord*.
  The Rift will not let him rest while the Dragon holds it shut. Lay his altar, and get 64
  rotten flesh into its center — one stack, or one at a time.
- [x] **The Bonewright** (skeleton), *The Last Archer*.
  A bowman who never put the bow down. Its rite is still to come; for now, only a summon reaches it.
- [ ] **The Elder Guardian**, *Tyrant of the Deep*.
- [x] **The Warden**, *What the Silence Hid*.
- [x] **The Gilded** (piglin), *The Gilded Debt*.
  The bastion emptied; the piglin kept counting. It still takes what it is owed.
- [x] **The Unquiet** (zombified piglin), *What Wrath Leaves*.
  It was killed once. The anger came back without it.
- [x] **The Long Cold** (polar bear), *The Long Cold*.
  It walked out of a winter that has not ended since.
- [x] **The Snowbound Sentinel** (snow golem), *The Buried Crown*.
  It keeps a door the snow closed long ago.
- [x] **The Hourkeeper** (copper golem), *The Last Stroke*.
  The city is gone. It still keeps the hour.
- [x] **The First Root** (sniffer), *The First Root*.
  It remembers the ground before anything stood on it.

*More are stirring. Not every Corrupted wears a face you know: new terrors of the mod's own are on
their way.*

The final fight:

- [ ] **The Ender Dragon**, *The Last Flight*.
  Keeper of the Rift. The reason death is gone.

Every boss you defeat is recorded in the **Just Another Bosses** advancement tab. Defeat them
all, and the Dragon can finally bleed.

Run `/boss` at any time to open the compendium: every Corrupted, and for those a rite calls, how
to wake them.

## Souls Power

Every Corrupted you defeat for the first time leaves part of its strength in you: a permanent
**Souls Power** bonus. Souls Power is **one stat with two parts — damage and armor toughness** —
and each unique boss grows it once; killing that boss again adds nothing.

| Boss tier | Souls Power damage | Souls Power toughness |
|---|---|---|
| A mob's boss version | +1.5% | +1 |
| A mini-boss | +3% | +2 |
| A major boss | +5% | +3 |
| The final boss | +5% | +3 |

- **Damage:** Souls Power raises every blow you cause — melee, arrows, thrown weapons,
  potions — by its share.
- **Toughness:** the same stat also grants armor toughness, up to **+15** in total. It only
  matters while you wear armor, where it keeps the armor holding against big hits.
- The bonuses are recorded on your player, so a reload and a death keep them; a repeat kill adds nothing.
- Each boss's advancement shows its own share under its description; the **Souls Power** entry
  in the tab explains the system.
- When a boss falls, every player who just earned its share, however far away, gets a purple
  chat line
  (e.g. **+5% Souls Power from Devourer of Souls**).

---

## Server-side only

Install it on the server, or in single player, and anyone can join with a **plain vanilla
client**: nothing to download. Every effect is built from vanilla particles, sounds, explosions,
effects and display entities.

A [Horizon](https://gitlab.com/horizon-rust/horizon) mod, built for WebAssembly: it runs
sandboxed and needs no `--trust-native-code`.

## Configuration

Server owners can tune each boss on its own, in `config/just_another_bosses/<boss>.toml`
(`wither.toml`, ...): its health, how much tougher it gets for each extra player, and its
attacks. The files are created on first run, and a world's own `serverconfig/` copy takes
priority. Saved changes apply without a restart. Every boss's default health, armor, size and
abilities are listed in [docs/BOSSES.md](docs/BOSSES.md).

## Building

Requires `cargo-horizon-mod` built from the pinned Horizon commit (`Cargo.toml`,
`[package.metadata.horizon] sdk`) and Rust 1.99.1 with the `wasm32-unknown-unknown` target.

```sh
./build.sh   # build mod.wasm, pack the .hmod, install it into the "Just Another Bosses Dev" instance
./play.sh    # start that instance (extra arguments go to `easy-horizon play`)
```

## The knowledge graph

The code, docs and lore are mapped into a [graphify](https://graphify.com) knowledge graph, committed
under [`graphify-out/`](graphify-out/). Open
[`graphify-out/graph.html`](graphify-out/graph.html) in a browser to explore it, or read
[`graphify-out/GRAPH_REPORT.md`](graphify-out/GRAPH_REPORT.md) for the summary. Every release also
attaches the graph rebuilt from that exact commit as `just_another_bosses-graph.tar.gz`
(`graph.html`, `graph.json` and `GRAPH_REPORT.md`).

To rebuild or query the graph yourself, install [graphify](https://pypi.org/project/graphifyy/)
(Python 3.11+) and run it in the project folder:

```sh
uv tool install graphifyy    # or: pipx install graphifyy
graphify update .            # refresh the graph from the code (no API key needed)
graphify query "how does a boss choose its next attack?"
```

---

> *Defeat the Corrupted. Break the Dragon. Let death return.*
