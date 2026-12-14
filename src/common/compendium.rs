//! The `/boss` compendium: a chest menu of every boss in the advancement tab.
//!
//! It is a vanilla container screen (`MenusServerHost::open_menu`), so a vanilla client sees it
//! with nothing installed. The first page lists `bosses::ADVANCEMENTS`; a boss a rite summons
//! opens a second page that lays the rite out, block for block, in the menu. A boss that spawns
//! on its own says where it lingers and does nothing when clicked.
//!
//! Menus are player state, not world state: a closed menu forgets its page, and the server
//! stopping forgets them all. Never hold [`OPEN`] across a host call: opening a menu can fire
//! `menu_closed` for the menu it replaces.
use std::sync::{Mutex, MutexGuard};

use mod_api::text::TextStyle;
use mod_api::{
    Command, CommandInvocation, CommandSource, Host, Identifier, ItemStack, MenuClickedEvent,
    MenuClosedEvent, MenuReplace, RegisterCommandsEvent, ServerHost, Tag, Text,
};

use crate::common::advancements::{BossAdvancement, Encounter};

/// The menu is the biggest vanilla chest: 6 rows of 9.
const ROWS: u8 = 6;
const SLOTS: usize = 54;
/// How many bosses one list page shows (the inner 4 rows of 7).
const PER_PAGE: usize = 28;
/// The list page's arrows, in the bottom row.
const PREV_ICON: &str = "minecraft:arrow";
const NEXT_ICON: &str = "minecraft:arrow";
const PREV_SLOT: usize = 45;
const NEXT_SLOT: usize = 53;
/// The item that frames a menu.
const FRAME_ITEM: &str = "minecraft:black_stained_glass_pane";
/// A fallback, should a boss's icon ever be unavailable.
const FALLBACK_ICON: &str = "minecraft:paper";
/// The rite page's way back to the list.
const BACK_ICON: &str = "minecraft:arrow";
const BACK_SLOT: usize = 49;
/// The rite page's note: how to stand the pattern up, and what to place last.
const NOTE_ICON: &str = "minecraft:book";
const NOTE_SLOT: usize = 4;
/// A normal click (`ClickType.PICKUP`). Shift-clicks, drags and throws do nothing.
const PICKUP: i32 = 0;
/// The command the compendium answers to.
const COMMAND: &str = "boss";

/// Which page a player's open compendium shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    /// Every boss, as a list, page `usize` (0-based).
    List(usize),
    /// How `bosses::ADVANCEMENTS[index]` is summoned.
    Rite(usize),
}

/// A player's open compendium: the window the game gave it and the page shown.
#[derive(Clone, Copy, Debug)]
struct Open {
    window: i32,
    page: Page,
}

/// The open compendiums, by player UUID.
static OPEN: Mutex<Vec<(u128, Open)>> = Mutex::new(Vec::new());

fn states() -> MutexGuard<'static, Vec<(u128, Open)>> {
    OPEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Adds `/boss` to the server's command tree.
pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.push(Command::new(COMMAND));
}

/// Whether `command` is the compendium's.
pub fn is_command(command: &CommandInvocation) -> bool {
    command.literals.first().is_some_and(|word| word == COMMAND)
}

/// Runs `/boss`: opens the list for a player. The console has no screen to open.
pub fn run(host: &mut dyn ServerHost, source: &CommandSource, bosses: &[BossAdvancement]) {
    match source {
        CommandSource::Player { player, .. } => {
            open(
                host,
                player.uuid(),
                Page::List(0),
                bosses,
                MenuReplace::CloseFirst,
            );
        }
        _ => {
            let _ = host
                .commands()
                .feedback(Text::literal("Only a player can open the boss compendium"));
        }
    }
}

/// A click in one of the mod's menus: turn a boss entry or the back button into a page.
pub fn clicked(host: &mut dyn ServerHost, event: &MenuClickedEvent, bosses: &[BossAdvancement]) {
    if event.mode != PICKUP {
        return;
    }
    let current = {
        let open = states();
        open.iter()
            .find(|(uuid, _)| *uuid == event.uuid)
            .map(|(_, open)| *open)
    };
    let Some(current) = current else {
        return;
    };
    if current.window != event.window {
        return;
    }
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    if slot >= SLOTS {
        return;
    }
    match current.page {
        Page::List(page) => {
            let (start, shown) = page_bounds(bosses.len(), page);
            let slots = entry_slots(shown);
            if slot == PREV_SLOT && page > 0 {
                open(
                    host,
                    event.uuid,
                    Page::List(page - 1),
                    bosses,
                    MenuReplace::InPlace,
                );
                return;
            }
            if slot == NEXT_SLOT && start + PER_PAGE < bosses.len() {
                open(
                    host,
                    event.uuid,
                    Page::List(page + 1),
                    bosses,
                    MenuReplace::InPlace,
                );
                return;
            }
            let Some(index) = slots.iter().position(|entry| *entry == slot) else {
                return;
            };
            let Some(boss) = bosses.get(start + index) else {
                return;
            };
            if matches!(boss.encounter, Encounter::Rite { .. }) {
                open(
                    host,
                    event.uuid,
                    Page::Rite(start + index),
                    bosses,
                    MenuReplace::InPlace,
                );
            }
        }
        Page::Rite(index) if slot == BACK_SLOT => {
            open(
                host,
                event.uuid,
                Page::List(index / PER_PAGE),
                bosses,
                MenuReplace::InPlace,
            );
        }
        Page::Rite(_) => {}
    }
}

/// The player closed (or left) the compendium: forget its page.
pub fn closed(event: &MenuClosedEvent) {
    let mut open = states();
    open.retain(|(uuid, state)| !(*uuid == event.uuid && state.window == event.window));
}

/// The server is stopping: the menus are gone with the players' connections.
pub fn forget_all() {
    states().clear();
}

/// Opens `page` for `uuid` and remembers the window the game gave it.
fn open(
    host: &mut dyn ServerHost,
    uuid: u128,
    page: Page,
    bosses: &[BossAdvancement],
    replace: MenuReplace,
) {
    let (title, items) = build(host, page, bosses);
    let window = match host.open_menu(uuid, ROWS, title, items, replace) {
        Ok(window) => window,
        Err(_) => None,
    };
    let mut open = states();
    open.retain(|(player, _)| *player != uuid);
    if let Some(window) = window {
        open.push((uuid, Open { window, page }));
    }
}

/// The title and the 54 slots of `page`.
fn build(
    host: &mut dyn ServerHost,
    page: Page,
    bosses: &[BossAdvancement],
) -> (Text, Vec<Option<ItemStack>>) {
    match page {
        Page::List(page) => list(host, bosses, page),
        Page::Rite(index) => match bosses.get(index) {
            Some(boss) => rite(host, boss),
            None => list(host, bosses, 0),
        },
    }
}

/// The first boss and how many bosses page `page` shows.
fn page_bounds(count: usize, page: usize) -> (usize, usize) {
    let start = page * PER_PAGE;
    (start, count.saturating_sub(start).min(PER_PAGE))
}

/// How many list pages `count` bosses make (at least one).
fn page_count(count: usize) -> usize {
    count.div_ceil(PER_PAGE).max(1)
}

/// The bosses of one page, each in its own slot, inside a frame, with arrows when there are
/// more pages.
fn list(
    host: &mut dyn ServerHost,
    bosses: &[BossAdvancement],
    page: usize,
) -> (Text, Vec<Option<ItemStack>>) {
    let host: &dyn Host = &*host;
    let mut slots = blank(host);
    let (start, shown) = page_bounds(bosses.len(), page);
    let entries = entry_slots(shown);
    for (slot, boss) in entries.into_iter().zip(&bosses[start..start + shown]) {
        let Some(mut item) =
            stack(host, boss.head.unwrap_or(boss.icon)).or_else(|| stack(host, FALLBACK_ICON))
        else {
            continue;
        };
        // A head's own attributes would add a "When on Head" section under the lore.
        hide_equipment_tooltip(&mut item);
        let name = styled(boss.title, "red", true);
        let lore = match boss.encounter {
            Encounter::Lingering(hint) | Encounter::Summoned(hint) => vec![
                styled(boss.description, "gray", false),
                Text::literal(""),
                styled(hint, "dark_purple", false),
            ],
            Encounter::Rite { .. } => vec![
                styled(boss.description, "gray", false),
                Text::literal(""),
                styled("A rite calls it forth", "gold", false),
                styled("Click to see the rite", "yellow", false),
            ],
        };
        let _ = item.set_display(host, Some(&name), &lore);
        slots[slot] = Some(item);
    }
    let pages = page_count(bosses.len());
    if page > 0 {
        arrow(host, &mut slots, PREV_SLOT, PREV_ICON, "Previous", page, pages);
    }
    if start + PER_PAGE < bosses.len() {
        arrow(host, &mut slots, NEXT_SLOT, NEXT_ICON, "Next", page + 2, pages);
    }
    let title = if pages > 1 {
        format!("The Corrupted ({}/{})", page + 1, pages)
    } else {
        "The Corrupted".to_owned()
    };
    (styled(&title, "dark_red", true), slots)
}

/// One page arrow, with its page in the lore.
fn arrow(
    host: &dyn Host,
    slots: &mut [Option<ItemStack>],
    slot: usize,
    icon: &str,
    name: &str,
    page: usize,
    pages: usize,
) {
    let Some(mut item) = stack(host, icon) else {
        return;
    };
    hide_equipment_tooltip(&mut item);
    let name = styled(name, "white", true);
    let lore = [styled(&format!("Page {page} of {pages}"), "gray", false)];
    let _ = item.set_display(host, Some(&name), &lore);
    slots[slot] = Some(item);
}

/// How a rite summons `boss`: its 3x3 wall, laid out in the middle of a frame, and a way back.
fn rite(host: &mut dyn ServerHost, boss: &BossAdvancement) -> (Text, Vec<Option<ItemStack>>) {
    let host: &dyn Host = &*host;
    let mut slots = blank(host);
    let Encounter::Rite {
        grid,
        note,
        offering,
    } = boss.encounter
    else {
        return (styled(boss.title, "dark_red", true), slots);
    };
    for (row, cells) in grid.iter().enumerate() {
        for (col, id) in cells.iter().enumerate() {
            if let Some(id) = id {
                let mut item = stack(host, id);
                if let Some(item) = item.as_mut() {
                    hide_equipment_tooltip(item);
                }
                slots[rite_slot(row, col)] = item;
            }
        }
    }
    if let Some((id, count)) = offering {
        let mut item = stack(host, id);
        if let Some(item) = item.as_mut() {
            let _ = item.set_count(count);
            hide_equipment_tooltip(item);
        }
        slots[rite_slot(1, 1)] = item;
    }
    if let Some(mut guide) = stack(host, NOTE_ICON) {
        let name = styled("The Rite", "gold", true);
        let lore: Vec<Text> = note
            .iter()
            .map(|line| styled(line, "gray", false))
            .collect();
        let _ = guide.set_display(host, Some(&name), &lore);
        slots[NOTE_SLOT] = Some(guide);
    }
    if let Some(mut back) = stack(host, BACK_ICON) {
        let name = styled("Back", "white", true);
        let lore = [styled("Return to the list", "gray", false)];
        let _ = back.set_display(host, Some(&name), &lore);
        slots[BACK_SLOT] = Some(back);
    }
    (styled(boss.title, "dark_red", true), slots)
}

/// The slot of cell `(row, col)` in a 3x3 rite laid at rows 1-3 and columns 3-5.
fn rite_slot(row: usize, col: usize) -> usize {
    (row + 1) * 9 + 3 + col
}

/// An empty menu: every slot framed, the inside left open.
fn blank(host: &dyn Host) -> Vec<Option<ItemStack>> {
    let frame = stack(host, FRAME_ITEM);
    let mut slots: Vec<Option<ItemStack>> = (0..SLOTS).map(|_| frame.clone()).collect();
    for row in 1..=4 {
        for col in 1..=7 {
            slots[row * 9 + col] = None;
        }
    }
    slots
}

/// The inner slots of the list, rows 1-4 and columns 1-7, each row centred. At most 28 bosses
/// fit; a later one is not shown.
fn entry_slots(count: usize) -> Vec<usize> {
    let mut slots = Vec::with_capacity(count.min(28));
    let mut left = count;
    let mut row = 1;
    while left > 0 && row <= 4 {
        let in_row = left.min(7);
        let start = row * 9 + 1 + (7 - in_row) / 2;
        for offset in 0..in_row {
            slots.push(start + offset);
        }
        left -= in_row;
        row += 1;
    }
    slots
}

/// One item of `id`, without a name or lore.
fn stack(host: &dyn Host, id: &str) -> Option<ItemStack> {
    let id = Identifier::parse(id).ok()?;
    Some(ItemStack::of(host.item_key(&id)?))
}

/// Hides the "When on Head" section a wearable head adds to its tooltip, keeping the name and
/// lore.
fn hide_equipment_tooltip(stack: &mut ItemStack) {
    let Tag::Compound(patch) = Tag::compound([(
        "minecraft:tooltip_display",
        Tag::compound([(
            "hidden_components",
            Tag::List(vec![
                Tag::String("minecraft:attribute_modifiers".into()),
                Tag::String("minecraft:equippable".into()),
            ]),
        )]),
    )]) else {
        return;
    };
    let _ = stack.set_components(patch);
}

/// A text component in `color`, with the custom-name italic turned off.
fn styled(words: &str, color: &str, bold: bool) -> Text {
    let mut style = TextStyle::default();
    style.color = Some(color.to_owned());
    style.bold = Some(bold);
    style.italic = Some(false);
    Text::literal(words).with_style(style)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_page_centres_its_rows() {
        assert_eq!(entry_slots(0), Vec::<usize>::new());
        assert_eq!(entry_slots(1), vec![13]);
        assert_eq!(entry_slots(4), vec![11, 12, 13, 14]);
        assert_eq!(entry_slots(7), vec![10, 11, 12, 13, 14, 15, 16]);
        assert_eq!(entry_slots(9), vec![10, 11, 12, 13, 14, 15, 16, 21, 22]);
    }

    #[test]
    fn the_rite_sits_in_the_middle_of_the_frame() {
        assert_eq!(rite_slot(0, 0), 12);
        assert_eq!(rite_slot(0, 2), 14);
        assert_eq!(rite_slot(1, 0), 21);
        assert_eq!(rite_slot(2, 1), 31);
        assert_eq!(rite_slot(2, 2), 32);
    }

    #[test]
    fn every_boss_gets_a_page() {
        assert_eq!(page_count(0), 1);
        assert_eq!(page_count(1), 1);
        assert_eq!(page_count(28), 1);
        assert_eq!(page_count(29), 2);
        assert_eq!(page_count(56), 2);
        assert_eq!(page_count(57), 3);
        assert_eq!(page_bounds(29, 0), (0, 28));
        assert_eq!(page_bounds(29, 1), (28, 1));
        assert_eq!(page_bounds(57, 2), (56, 1));
        assert_eq!(entry_slots(28).len(), 28);
    }
}
