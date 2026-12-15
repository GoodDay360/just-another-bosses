//! Rite altars: the blocks a player lays flat on the ground to call a boss, and what wakes
//! them. One description per boss ([`Altar`]), read by its brain's rite, the `/boss` page and
//! the tests, so the page shows exactly what the check wants.
//!
//! - **Any shape** up to 5x5: rows of characters, top row (north) first. `.` is any block, `@`
//!   is the middle, every other character is a block from the altar's `key`. The altar is
//!   accepted in any of its four turns.
//! - **Two ways to wake it** ([`Trigger`]): an *offering* dropped into the middle (the brain
//!   watches the item land), or a *keystone*, a block placed in the middle last (the
//!   `entity_place` hook, read on the next tick once the block is in the world).
//!
//! Every item and block must be obtainable in survival before the End (the Dragon's seal keeps
//! players out of it until every boss has fallen), and should take some finding: a structure,
//! a biome, a drop, a craft with a rare part. Never stacks of common junk.
use std::sync::Mutex;

use mod_api::{EntityPlaceEvent, EntityRef, Host, LevelRef, ServerHost};

/// What wakes an altar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// Items dropped into the middle: the item and how many.
    Offering(&'static str, u32),
    /// A block placed in the middle once the rest is laid.
    Keystone(&'static str),
}

/// One boss's altar.
#[derive(Debug, PartialEq, Eq)]
pub struct Altar {
    /// Rows, top (north) first; every row as long as the others, an odd count of each, at
    /// most 5. `.` any block, `@` the middle, other characters name blocks through `key`.
    pub rows: &'static [&'static str],
    pub key: &'static [(char, &'static str)],
    pub trigger: Trigger,
}

const OFFERING_NOTE: &[&str] = &["Lay it flat on the ground", "Drop the offering in the middle"];
const KEYSTONE_NOTE: &[&str] = &["Lay it flat on the ground", "Place the keystone in the middle last"];

impl Altar {
    /// The item dropped into the middle, if it is woken by an offering.
    pub const fn offering(&self) -> Option<(&'static str, u32)> {
        match self.trigger {
            Trigger::Offering(item, count) => Some((item, count)),
            Trigger::Keystone(_) => None,
        }
    }

    /// The block placed in the middle, if it is woken by a keystone.
    pub const fn keystone(&self) -> Option<&'static str> {
        match self.trigger {
            Trigger::Keystone(block) => Some(block),
            Trigger::Offering(..) => None,
        }
    }

    /// The rite page's note lines.
    pub const fn note(&self) -> &'static [&'static str] {
        match self.trigger {
            Trigger::Offering(..) => OFFERING_NOTE,
            Trigger::Keystone(_) => KEYSTONE_NOTE,
        }
    }

    fn block_for(&self, c: char) -> Option<&'static str> {
        self.key.iter().find(|(k, _)| *k == c).map(|(_, block)| *block)
    }

    /// Every block cell: its offset from the middle (east, south) and its block.
    pub fn cells(&self) -> Vec<(i32, i32, &'static str)> {
        let h = self.rows.len() as i32;
        let mut cells = Vec::new();
        for (row, line) in self.rows.iter().enumerate() {
            let w = line.chars().count() as i32;
            for (col, c) in line.chars().enumerate() {
                if c == '.' || c == '@' {
                    continue;
                }
                if let Some(block) = self.block_for(c) {
                    cells.push((col as i32 - w / 2, row as i32 - h / 2, block));
                }
            }
        }
        cells
    }

    /// The altar as the `/boss` page lays it out: a 5x5 board, the altar in its middle,
    /// `None` for any cell. The middle shows the keystone (the offering is drawn by the page).
    pub fn board(&self) -> [[Option<&'static str>; 5]; 5] {
        let mut board = [[None; 5]; 5];
        for (dx, dz, block) in self.cells() {
            board[(dz + 2) as usize][(dx + 2) as usize] = Some(block);
        }
        board[2][2] = self.keystone();
        board
    }

    /// The turn (0 to 3) in which the altar stands around `at` (the middle), if it does. A
    /// keystone altar also needs its keystone in the middle.
    pub fn found(&self, host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Option<u8> {
        if let Some(keystone) = self.keystone()
            && block_id(host, level, at).as_deref() != Some(keystone)
        {
            return None;
        }
        let cells = self.cells();
        (0..4u8).find(|&turn| {
            cells.iter().all(|&(dx, dz, block)| {
                let [x, z] = turned(dx, dz, turn);
                block_id(host, level, [at[0] + x, at[1], at[2] + z]).as_deref() == Some(block)
            })
        })
    }

    /// Takes the altar's blocks (and its keystone), as laid in `turn` around `at`.
    pub fn consume(&self, host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], turn: u8) {
        for (dx, dz, block) in self.cells() {
            let [x, z] = turned(dx, dz, turn);
            let pos = [at[0] + x, at[1], at[2] + z];
            if block_id(&*host, level, pos).as_deref() == Some(block) {
                level.remove_block(host, pos, false);
            }
        }
        if let Some(keystone) = self.keystone()
            && block_id(&*host, level, at).as_deref() == Some(keystone)
        {
            level.remove_block(host, at, false);
        }
    }
}

/// `(dx, dz)` turned a quarter `turn` times.
fn turned(dx: i32, dz: i32, turn: u8) -> [i32; 2] {
    match turn % 4 {
        0 => [dx, dz],
        1 => [-dz, dx],
        2 => [-dx, -dz],
        _ => [dz, -dx],
    }
}

fn block_id(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    level.block(host, pos).map(|block| block.id(host).as_str().to_owned())
}

/// The offering items resting in the middle of the altar at `at`, and how many they hold.
pub fn offering_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    item: &str,
    needed: u32,
) -> (u32, Vec<EntityRef>) {
    let min = [f64::from(at[0]) - 0.6, f64::from(at[1]) - 0.6, f64::from(at[2]) - 0.6];
    let max = [f64::from(at[0]) + 1.6, f64::from(at[1]) + 1.6, f64::from(at[2]) + 1.6];
    let mut total = 0;
    let mut items = Vec::new();
    for (scanned, entity) in level.entities_in(&*host, min, max).unwrap_or_default().into_iter().enumerate() {
        if scanned >= 32 || total >= needed {
            break;
        }
        let Some(stack) = host.item_entity(entity).and_then(|it| it.stack(&*host)) else {
            continue;
        };
        if stack.item().id(&*host).as_str() == item {
            total += stack.count();
            items.push(entity);
        }
    }
    (total, items)
}

// --- Keystones ------------------------------------------------------------------------------

/// A block a player just placed: who placed it and where. Its block and dimension are read on
/// the next tick, once it is in the world.
struct Placed {
    placer: u32,
    at: [i32; 3],
}

static PLACED: Mutex<Vec<Placed>> = Mutex::new(Vec::new());
/// How many placements wait for the next tick at most (a builder's burst can't pile up).
const MAX_PLACED: usize = 64;

/// A keystone that landed: its dimension, position and block.
pub struct Keystone {
    pub dimension: String,
    pub at: [i32; 3],
    pub block: String,
}

/// The `entity_place` hook: remember a player's placement for the next tick. No host calls.
pub fn on_place(event: &EntityPlaceEvent) {
    let Some(placer) = event.placer else { return };
    let mut placed = PLACED.lock().unwrap_or_else(|p| p.into_inner());
    if placed.len() < MAX_PLACED {
        placed.push(Placed { placer: placer.id(), at: [event.pos.x, event.pos.y, event.pos.z] });
    }
}

/// The placements since the last tick that are some altar's keystone, with their dimension
/// and block. `is_keystone` says whether a block id is one.
pub fn take_keystones(host: &mut dyn ServerHost, is_keystone: impl Fn(&str) -> bool) -> Vec<Keystone> {
    let placed = std::mem::take(&mut *PLACED.lock().unwrap_or_else(|p| p.into_inner()));
    let mut found = Vec::new();
    for p in placed {
        let Some(entity) = host.entity(p.placer) else { continue };
        let Some(uuid) = entity.uuid(host) else { continue };
        let Some(player) = host.player(uuid) else { continue };
        let Some(dimension) = player.dimension(&*host) else { continue };
        let dimension = dimension.to_string();
        let Some(level) = host.level(&dimension) else { continue };
        let Some(block) = block_id(&*host, level, p.at) else { continue };
        if is_keystone(&block) {
            found.push(Keystone { dimension, at: p.at, block });
        }
    }
    found
}

/// Forgets placements waiting for a tick (the server is stopping).
pub fn forget() {
    PLACED.lock().unwrap_or_else(|p| p.into_inner()).clear();
}

/// Checks an altar's description: the shape is valid and every character has a block.
#[cfg(test)]
pub fn check(name: &str, altar: &Altar) {
    let h = altar.rows.len();
    assert!(h % 2 == 1 && h <= 5, "{name}: {h} rows");
    let w = altar.rows[0].chars().count();
    assert!(w % 2 == 1 && w <= 5, "{name}: {w} wide");
    let mut middles = 0;
    for (r, row) in altar.rows.iter().enumerate() {
        assert_eq!(row.chars().count(), w, "{name}: row {r} length");
        for (c, ch) in row.chars().enumerate() {
            match ch {
                '@' => {
                    middles += 1;
                    assert!(r == h / 2 && c == w / 2, "{name}: middle off centre");
                }
                '.' => {}
                _ => assert!(altar.block_for(ch).is_some(), "{name}: '{ch}' has no block"),
            }
        }
    }
    assert_eq!(middles, 1, "{name}: one middle");
    assert!(altar.cells().len() >= 4, "{name}: too few blocks");
    for (_, block) in altar.key {
        assert!(block.starts_with("minecraft:"), "{name}: {block}");
    }
    match altar.trigger {
        Trigger::Offering(item, count) => {
            assert!(item.starts_with("minecraft:") && count >= 1, "{name}: offering");
        }
        Trigger::Keystone(block) => {
            assert!(block.starts_with("minecraft:"), "{name}: keystone");
            assert!(altar.key.iter().all(|(_, b)| *b != block), "{name}: keystone also in the altar");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RING: Altar = Altar {
        rows: &["A.B", ".@.", "B.A"],
        key: &[('A', "minecraft:stone"), ('B', "minecraft:dirt")],
        trigger: Trigger::Keystone("minecraft:bell"),
    };

    #[test]
    fn cells_turns_and_board() {
        check("ring", &RING);
        let cells = RING.cells();
        assert_eq!(cells.len(), 4);
        assert!(cells.contains(&(-1, -1, "minecraft:stone")));
        assert!(cells.contains(&(1, -1, "minecraft:dirt")));
        assert_eq!(turned(1, 0, 1), [0, 1]);
        assert_eq!(turned(1, 0, 2), [-1, 0]);
        assert_eq!(turned(1, 0, 3), [0, -1]);
        let board = RING.board();
        assert_eq!(board[1][1], Some("minecraft:stone"));
        assert_eq!(board[2][2], Some("minecraft:bell"));
        assert_eq!(RING.note(), KEYSTONE_NOTE);
    }
}
