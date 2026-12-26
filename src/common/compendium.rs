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
//!
//! ## Opened a few slots at a time
//! Every menu item with a name and lore costs host calls (item lookup, text to NBT), and a page
//! of 28 of them is too much of a single WASM hook call: run inside the command hook, the
//! call ran past its per-call time budget and the mod's whole group was stopped. So `/boss`
//! and a click only queue the page; [`tick`], called once per server tick, builds it a few
//! items at a time and opens the menu when it is ready. A page already built is kept in
//! [`CACHE`] and opens on the next tick without being built again.
use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};

use mod_api::text::TextStyle;
use mod_api::{
    Command, CommandInvocation, CommandSource, Compound, Host, Identifier, ItemStack,
    MenuClickedEvent, MenuClosedEvent, MenuReplace, RegisterCommandsEvent, ServerHost, Tag, Text,
};

use crate::common::advancements::{self, BossAdvancement, Encounter};
use crate::common::souls_power;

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
/// The bottom-centre slot of the list: the player's total Souls Power.
const SUMMARY_SLOT: usize = 49;
const SUMMARY_ICON: &str = "minecraft:experience_bottle";
/// The item that frames a menu.
const FRAME_ITEM: &str = "minecraft:black_stained_glass_pane";
/// A fallback, should a boss's icon ever be unavailable.
const FALLBACK_ICON: &str = "minecraft:paper";
/// The rite page's way back to the list.
const BACK_ICON: &str = "minecraft:arrow";
const BACK_SLOT: usize = 49;
/// The rite page's note: how to stand the pattern up, and what to place last.
const NOTE_ICON: &str = "minecraft:book";
const NOTE_SLOT: usize = 0;
/// A normal click (`ClickType.PICKUP`). Shift-clicks, drags and throws do nothing.
const PICKUP: i32 = 0;
/// The command the compendium answers to.
const COMMAND: &str = "boss";
/// How many menu items are built per server tick. A list page of 28 takes five ticks, a rite
/// page two; a page already built takes none.
const FILLS_PER_TICK: usize = 6;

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

/// One slot to fill: the item, its count, and the name and lore it shows.
struct Fill {
    slot: usize,
    id: String,
    /// An unknown id falls back to [`FALLBACK_ICON`] (a boss's icon).
    fallback: bool,
    count: Option<u32>,
    /// Hide the "When on Head" tooltip section a wearable item adds.
    hide_tooltip: bool,
    /// The enchanted shine: a boss this player has already defeated.
    glint: bool,
    display: Option<(Text, Vec<Text>)>,
}

/// A finished page: its title and its 54 slots.
struct Rendered {
    title: Text,
    slots: Vec<Option<ItemStack>>,
}

/// A page asked for by `/boss` or a click, waiting to be built (or taken from the cache).
struct Pending {
    uuid: u128,
    page: Page,
    replace: MenuReplace,
}

/// A page being built a few slots per tick. Its fills are already planned, with every text
/// made (pure Rust); only the items themselves wait for the host.
struct Job {
    uuid: u128,
    page: Page,
    replace: MenuReplace,
    title: Text,
    slots: Option<Vec<Option<ItemStack>>>,
    fills: VecDeque<Fill>,
    /// The player's defeated bosses when the page was planned, for the cache key.
    wins: Vec<bool>,
}

/// What the server tick is doing with the compendium.
enum State {
    /// Nothing queued or being built.
    Idle,
    /// A page is planned and being filled across ticks.
    Building(Job),
}

struct Book {
    idle: State,
    queue: VecDeque<Pending>,
}

static BOOK: Mutex<Book> = Mutex::new(Book {
    idle: State::Idle,
    queue: VecDeque::new(),
});

fn book() -> MutexGuard<'static, Book> {
    BOOK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A built page is only good for the set of bosses the player had defeated when it was built.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CacheKey {
    page: Page,
    wins: Vec<bool>,
}

/// Pages already built, so visiting one again needs no item work.
static CACHE: Mutex<Vec<(CacheKey, Rendered)>> = Mutex::new(Vec::new());

fn cache() -> MutexGuard<'static, Vec<(CacheKey, Rendered)>> {
    CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Adds `/boss` to the server's command tree.
pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.push(Command::new(COMMAND));
}

/// Whether `command` is the compendium's.
pub fn is_command(command: &CommandInvocation) -> bool {
    command.literals.first().is_some_and(|word| word == COMMAND)
}

/// Runs `/boss`: asks for the list page of a player. The console has no screen to open.
/// The page is queued, never built here (see the module docs).
pub fn run(host: &mut dyn ServerHost, source: &CommandSource, _bosses: &[BossAdvancement]) {
    match source {
        CommandSource::Player { player, .. } => {
            enqueue(player.uuid(), Page::List(0), MenuReplace::CloseFirst);
        }
        _ => {
            let _ = host
                .commands()
                .feedback(Text::literal("Only a player can open the boss compendium"));
        }
    }
}

/// A click in one of the mod's menus: turn a boss entry or the back button into a page.
pub fn clicked(_host: &mut dyn ServerHost, event: &MenuClickedEvent, bosses: &[BossAdvancement]) {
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
                enqueue(event.uuid, Page::List(page - 1), MenuReplace::InPlace);
                return;
            }
            if slot == NEXT_SLOT && start + PER_PAGE < bosses.len() {
                enqueue(event.uuid, Page::List(page + 1), MenuReplace::InPlace);
                return;
            }
            let Some(index) = slots.iter().position(|entry| *entry == slot) else {
                return;
            };
            let Some(boss) = bosses.get(start + index) else {
                return;
            };
            if boss.encounter.has_rite() {
                enqueue(event.uuid, Page::Rite(start + index), MenuReplace::InPlace);
            }
        }
        Page::Rite(index) if slot == BACK_SLOT => {
            enqueue(event.uuid, Page::List(index / PER_PAGE), MenuReplace::InPlace);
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
    let mut book = book();
    book.idle = State::Idle;
    book.queue.clear();
    drop(book);
    cache().clear();
}

/// Queues `page` for `uuid`; a newer request for the same player replaces an older one not yet
/// built, and a page in the cache opens on the next tick.
fn enqueue(uuid: u128, page: Page, replace: MenuReplace) {
    let mut book = book();
    book.queue.retain(|pending| pending.uuid != uuid);
    book.queue.push_back(Pending {
        uuid,
        page,
        replace,
    });
}

/// Once a server tick: build the queued page a few items, and open it when it is ready.
/// Keeps every lock away from host calls: the job is taken out, worked on and put back.
pub fn tick(host: &mut dyn ServerHost, bosses: &[BossAdvancement]) {
    let Some(mut job) = next_job(host, bosses) else {
        return;
    };
    if job.slots.is_none() {
        job.slots = Some(match job.page {
            Page::List(_) => blank(&*host),
            Page::Rite(_) => board_blank(&*host),
        });
    }
    let mut built = 0;
    while built < FILLS_PER_TICK {
        let Some(fill) = job.fills.pop_front() else {
            break;
        };
        if let Some(slots) = job.slots.as_mut() {
            render(&*host, &fill, slots);
        }
        built += 1;
    }
    if job.fills.is_empty() {
        let Some(slots) = job.slots.take() else {
            return;
        };
        let rendered = Rendered {
            title: job.title.clone(),
            slots,
        };
        {
            let mut cache = cache();
            let key = CacheKey {
                page: job.page,
                wins: job.wins.clone(),
            };
            if !cache.iter().any(|(existing, _)| *existing == key) {
                cache.push((
                    key,
                    Rendered {
                        title: rendered.title.clone(),
                        slots: rendered.slots.clone(),
                    },
                ));
            }
        }
        open_rendered(host, job.uuid, job.page, &rendered, job.replace);
        return;
    }
    book().idle = State::Building(job);
}

/// The job to work on this tick: the one being built, or the next queued page (or none when
/// that page was already built and opened from the cache).
fn next_job(host: &mut dyn ServerHost, bosses: &[BossAdvancement]) -> Option<Job> {
    let pending = {
        let mut book = book();
        if !matches!(book.idle, State::Idle) {
            return match std::mem::replace(&mut book.idle, State::Idle) {
                State::Building(job) => Some(job),
                State::Idle => None,
            };
        }
        book.queue.pop_front()
    }?;
    let data = player_data(host, pending.uuid);
    let wins = defeated(&data, bosses);
    let key = CacheKey {
        page: pending.page,
        wins: wins.clone(),
    };
    let cached = cache()
        .iter()
        .find(|(existing, _)| *existing == key)
        .map(|(_, rendered)| Rendered {
            title: rendered.title.clone(),
            slots: rendered.slots.clone(),
        });
    if let Some(rendered) = cached {
        open_rendered(host, pending.uuid, pending.page, &rendered, pending.replace);
        return None;
    }
    let (title, fills) = plan(pending.page, bosses, &data, &wins);
    Some(Job {
        uuid: pending.uuid,
        page: pending.page,
        replace: pending.replace,
        title,
        slots: None,
        fills: fills.into(),
        wins,
    })
}

/// The player's persistent data (what they have beaten); empty if they cannot be found.
fn player_data(host: &dyn ServerHost, uuid: u128) -> Compound {
    host.player(uuid)
        .and_then(|player| player.persistent_data(host))
        .unwrap_or_default()
}

/// Which bosses `data` records as beaten, one per entry in `bosses`.
fn defeated(data: &Compound, bosses: &[BossAdvancement]) -> Vec<bool> {
    bosses
        .iter()
        .map(|boss| advancements::recorded(data, boss.key))
        .collect()
}

/// Opens a built page for `uuid` and remembers the window the game gave it.
fn open_rendered(
    host: &mut dyn ServerHost,
    uuid: u128,
    page: Page,
    rendered: &Rendered,
    replace: MenuReplace,
) {
    let window = match host.open_menu(
        uuid,
        ROWS,
        rendered.title.clone(),
        rendered.slots.clone(),
        replace,
    ) {
        Ok(window) => window,
        Err(_) => None,
    };
    let mut open = states();
    open.retain(|(player, _)| *player != uuid);
    if let Some(window) = window {
        open.push((uuid, Open { window, page }));
    }
}

/// The title and the fills of `page`, planned without any host call.
fn plan(
    page: Page,
    bosses: &[BossAdvancement],
    data: &Compound,
    wins: &[bool],
) -> (Text, Vec<Fill>) {
    match page {
        Page::List(page) => list(bosses, page, data, wins),
        Page::Rite(index) => match bosses.get(index) {
            Some(boss) => rite(boss, wins.get(index).copied().unwrap_or(false)),
            None => list(bosses, 0, data, wins),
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

/// The title and fills of the list page `page`: every boss in its slot, arrows when there are
/// more pages, and the player's total Souls Power in the bottom centre.
fn list(
    bosses: &[BossAdvancement],
    page: usize,
    data: &Compound,
    wins: &[bool],
) -> (Text, Vec<Fill>) {
    let (start, shown) = page_bounds(bosses.len(), page);
    let entries = entry_slots(shown);
    let mut fills = Vec::with_capacity(shown + 3);
    for (offset, (slot, boss)) in entries.into_iter().zip(&bosses[start..start + shown]).enumerate()
    {
        let index = start + offset;
        let won = wins.get(index).copied().unwrap_or(false);
        let name = styled(boss.title, "red", true);
        let mut lore = match boss.encounter {
            Encounter::Lingering(hint) | Encounter::Summoned(hint) => vec![
                styled(boss.description, "gray", false),
                Text::literal(""),
                styled(hint, "dark_purple", false),
            ],
            Encounter::Rite { .. } | Encounter::Altar(_) => vec![
                styled(boss.description, "gray", false),
                styled("A rite calls it — click", "gold", false),
            ],
        };
        lore.push(Text::literal(""));
        if won {
            lore.push(styled("Defeated", "green", false));
        }
        lore.push(styled(&advancements::bonus_line(boss.tier), "light_purple", false));
        fills.push(Fill {
            slot,
            id: boss.head.unwrap_or(boss.icon).to_owned(),
            fallback: true,
            count: None,
            hide_tooltip: true,
            glint: won,
            display: Some((name, lore)),
        });
    }
    let pages = page_count(bosses.len());
    if page > 0 {
        fills.push(arrow_fill(PREV_SLOT, PREV_ICON, "Previous", page, pages));
    }
    if start + PER_PAGE < bosses.len() {
        fills.push(arrow_fill(NEXT_SLOT, NEXT_ICON, "Next", page + 2, pages));
    }
    fills.push(summary_fill(bosses, data, wins));
    let title = if pages > 1 {
        format!("The Corrupted ({}/{})", page + 1, pages)
    } else {
        "The Corrupted".to_owned()
    };
    (styled(&title, "dark_red", true), fills)
}

/// The bottom-centre slot of the list: the player's total Souls Power and what it does.
fn summary_fill(bosses: &[BossAdvancement], data: &Compound, wins: &[bool]) -> Fill {
    let count = wins.iter().filter(|won| **won).count();
    let power = souls_power::power_of(data, bosses) as f64;
    let toughness = souls_power::toughness_of(data, bosses);
    let percent = percent_text(power);
    let mut lore = vec![
        styled(
            &format!("Bosses defeated: {count} / {}", bosses.len()),
            "gray",
            false,
        ),
        Text::literal(""),
        styled(&format!("Souls Power: +{percent}"), "light_purple", false),
        styled(&format!("Damage: +{percent}"), "gray", false),
        styled(&format!("Armor Toughness: +{toughness}"), "gray", false),
    ];
    if count == 0 {
        lore.push(styled(
            "Defeat bosses to gain Souls Power",
            "dark_gray",
            false,
        ));
    }
    Fill {
        slot: SUMMARY_SLOT,
        id: SUMMARY_ICON.to_owned(),
        fallback: false,
        count: None,
        hide_tooltip: true,
        glint: count > 0,
        display: Some((styled("Souls Power", "gold", true), lore)),
    }
}

/// `power` (a share, e.g. 0.10) as a percentage without needless decimals: `10`, `4.5`.
fn percent_text(power: f64) -> String {
    let percent = (power * 100.0 * 10.0).round() / 10.0;
    if (percent - percent.round()).abs() < 1e-9 {
        format!("{}", percent.round() as i64)
    } else {
        format!("{percent:.1}")
    }
}

/// One page arrow, with its page in the lore.
fn arrow_fill(slot: usize, icon: &str, name: &str, page: usize, pages: usize) -> Fill {
    Fill {
        slot,
        id: icon.to_owned(),
        fallback: false,
        count: None,
        hide_tooltip: true,
        glint: false,
        display: Some((
            styled(name, "white", true),
            vec![styled(&format!("Page {page} of {pages}"), "gray", false)],
        )),
    }
}

/// How a rite summons `boss`: its 3x3 wall, laid out in the middle of a frame, and a way back.
/// `won`: this player has already defeated it, so its icon is enchanted.
fn rite(boss: &BossAdvancement, won: bool) -> (Text, Vec<Fill>) {
    let mut fills = Vec::new();
    // The boss's own icon in the top-right corner: enchanted once it has been defeated.
    fills.push(Fill {
        slot: 8,
        id: boss.head.unwrap_or(boss.icon).to_owned(),
        fallback: true,
        count: None,
        hide_tooltip: true,
        glint: won,
        display: Some((
            styled(boss.title, "red", true),
            vec![if won {
                styled("Defeated", "green", false)
            } else {
                styled("Not yet defeated", "gray", false)
            }],
        )),
    });
    let mut board: [[Option<&'static str>; 5]; 5] = [[None; 5]; 5];
    let (note, offering) = match boss.encounter {
        Encounter::Rite { grid, note, offering } => {
            for (row, cells) in grid.iter().enumerate() {
                for (col, id) in cells.iter().enumerate() {
                    board[row + 1][col + 1] = *id;
                }
            }
            (note, offering)
        }
        Encounter::Altar(altar) => {
            board = altar.board();
            if let Some(keystone) = altar.keystone() {
                fills.push(Fill {
                    slot: rite_slot(2, 2),
                    id: keystone.to_owned(),
                    fallback: false,
                    count: None,
                    hide_tooltip: false,
                    glint: false,
                    display: Some((
                        styled("The Keystone", "gold", true),
                        vec![
                            block_name(keystone, "white"),
                            styled("Placed in the middle last", "gray", false),
                        ],
                    )),
                });
                board[2][2] = None;
            }
            (altar.note(), altar.offering())
        }
        _ => return (styled(boss.title, "dark_red", true), fills),
    };
    for (row, cells) in board.iter().enumerate() {
        for (col, id) in cells.iter().enumerate() {
            if let Some(id) = id {
                fills.push(Fill {
                    slot: rite_slot(row, col),
                    id: (*id).to_owned(),
                    fallback: false,
                    count: None,
                    hide_tooltip: true,
                    glint: false,
                    display: None,
                });
            }
        }
    }
    if let Some((id, count)) = offering {
        fills.push(Fill {
            slot: rite_slot(2, 2),
            id: id.to_owned(),
            fallback: false,
            count: Some(count),
            hide_tooltip: true,
            glint: false,
            display: None,
        });
    }
    fills.push(Fill {
        slot: NOTE_SLOT,
        id: NOTE_ICON.to_owned(),
        fallback: false,
        count: None,
        hide_tooltip: true,
        glint: false,
        display: Some((
            styled("The Rite", "gold", true),
            note.iter().map(|line| styled(line, "gray", false)).collect(),
        )),
    });
    fills.push(Fill {
        slot: BACK_SLOT,
        id: BACK_ICON.to_owned(),
        fallback: false,
        count: None,
        hide_tooltip: true,
        glint: false,
        display: Some((
            styled("Back", "white", true),
            vec![styled("Return to the list", "gray", false)],
        )),
    });
    (styled(boss.title, "dark_red", true), fills)
}

/// Builds one fill into `slots`: the item, its count and its display.
fn render(host: &dyn Host, fill: &Fill, slots: &mut [Option<ItemStack>]) {
    let Some(mut item) =
        stack(host, &fill.id).or_else(|| fill.fallback.then(|| stack(host, FALLBACK_ICON)).flatten())
    else {
        return;
    };
    // One component patch for everything: `set_components` replaces the whole patch, so the
    // tooltip hiding and the enchantment must go in together.
    let mut patch: Vec<(&str, Tag)> = Vec::new();
    if fill.hide_tooltip {
        patch.push((
            "minecraft:tooltip_display",
            Tag::compound([(
                "hidden_components",
                Tag::List(vec![
                    Tag::String("minecraft:attribute_modifiers".into()),
                    Tag::String("minecraft:equippable".into()),
                ]),
            )]),
        ));
    }
    if fill.glint {
        // A real enchantment plus the glint override: a defeated boss's item is unmistakably
        // enchanted, even on items that cannot normally be enchanted.
        patch.push(("minecraft:enchantment_glint_override", Tag::Byte(1)));
        patch.push((
            "minecraft:enchantments",
            Tag::compound([("minecraft:unbreaking", Tag::Int(1))]),
        ));
    }
    if !patch.is_empty() {
        let Tag::Compound(compound) = Tag::compound(patch) else {
            unreachable!()
        };
        let _ = item.set_components(compound);
    }
    if let Some(count) = fill.count {
        let _ = item.set_count(count);
    }
    if let Some((name, lore)) = &fill.display {
        let _ = item.set_display(host, Some(name), lore);
    }
    if let Some(slot) = slots.get_mut(fill.slot) {
        *slot = Some(item);
    }
}

/// The slot of cell `(row, col)` of the 5x5 rite board, laid at rows 0-4 and columns 2-6.
fn rite_slot(row: usize, col: usize) -> usize {
    row * 9 + 2 + col
}

/// A rite page: framed, with the 5x5 board open.
fn board_blank(host: &dyn Host) -> Vec<Option<ItemStack>> {
    let frame = stack(host, FRAME_ITEM);
    let mut slots: Vec<Option<ItemStack>> = (0..SLOTS).map(|_| frame.clone()).collect();
    for row in 0..5 {
        for col in 0..5 {
            slots[rite_slot(row, col)] = None;
        }
    }
    slots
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

/// The vanilla name of the block `id`, in the player's own language.
fn block_name(id: &str, color: &str) -> Text {
    let key = format!("block.{}", id.replace(':', "."));
    Text::translate(key, Vec::new()).with_style(plain(color, false))
}

/// A text component in `color`, with the custom-name italic turned off.
fn styled(words: &str, color: &str, bold: bool) -> Text {
    Text::literal(words).with_style(plain(color, bold))
}

/// A style in `color`, with the custom-name italic turned off.
fn plain(color: &str, bold: bool) -> TextStyle {
    let mut style = TextStyle::default();
    style.color = Some(color.to_owned());
    style.bold = Some(bold);
    style.italic = Some(false);
    style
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
        assert_eq!(rite_slot(0, 0), 2);
        assert_eq!(rite_slot(2, 2), 22);
        assert_eq!(rite_slot(4, 4), 42);
        assert_ne!(rite_slot(4, 2), BACK_SLOT);
        assert!(!(0..5).any(|r| (0..5).any(|c| rite_slot(r, c) == NOTE_SLOT)));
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

    #[test]
    fn every_list_page_plans_distinct_slots_inside_the_menu() {
        let bosses = crate::bosses::ADVANCEMENTS;
        let data = Compound::new();
        let wins = defeated(&data, bosses);
        let pages = page_count(bosses.len());
        for page in 0..pages {
            let (_, fills) = plan(Page::List(page), bosses, &data, &wins);
            let (start, shown) = page_bounds(bosses.len(), page);
            let arrows = usize::from(page > 0)
                + usize::from(start + PER_PAGE < bosses.len());
            assert_eq!(fills.len(), shown + arrows + 1, "page {page}");
            assert!(fills.iter().any(|fill| fill.slot == SUMMARY_SLOT), "page {page}");
            let mut seen = std::collections::HashSet::new();
            for fill in &fills {
                assert!(fill.slot < SLOTS, "page {page}: slot {}", fill.slot);
                assert!(seen.insert(fill.slot), "page {page}: slot {} twice", fill.slot);
            }
        }
        for (index, boss) in bosses.iter().enumerate() {
            let (_, fills) = plan(Page::Rite(index), bosses, &data, &wins);
            if boss.encounter.has_rite() {
                assert!(fills.len() >= 3, "rite {index}");
            }
            let mut seen = std::collections::HashSet::new();
            for fill in &fills {
                assert!(seen.insert(fill.slot), "rite {index}: slot {} twice", fill.slot);
            }
        }
    }

    #[test]
    fn a_defeated_boss_shines_and_its_tooltip_shows_its_bonus() {
        use mod_api::text::TextContent;

        let bosses = crate::bosses::ADVANCEMENTS;
        let data = advancements::sample(&[bosses[0].key]);
        let wins = defeated(&data, bosses);
        let (_, fills) = plan(Page::List(0), bosses, &data, &wins);
        fn literal(text: &Text) -> Option<&str> {
            match &text.content {
                TextContent::Literal(words) => Some(words.as_str()),
                _ => None,
            }
        }
        let entry = fills
            .iter()
            .find(|fill| fill.slot == entry_slots(bosses.len().min(PER_PAGE))[0])
            .expect("first entry");
        assert!(entry.glint);
        let (_, lore) = entry.display.as_ref().expect("display");
        assert!(lore.iter().any(|line| literal(line) == Some("Defeated")));
        assert_eq!(
            lore.last().and_then(|line| literal(line)),
            Some(advancements::bonus_line(bosses[0].tier).as_str())
        );
        let summary = fills
            .iter()
            .find(|fill| fill.slot == SUMMARY_SLOT)
            .expect("summary");
        assert!(summary.glint);
        let (_, lore) = summary.display.as_ref().expect("display");
        let expected = format!(
            "Souls Power: +{}",
            percent_text(bosses[0].tier.bonus())
        );
        assert!(lore.iter().any(|line| literal(line) == Some(expected.as_str())));
        // The second boss is undefeated: no shine, but its bonus is still listed.
        let second = fills
            .iter()
            .find(|fill| fill.slot == entry_slots(bosses.len().min(PER_PAGE))[1])
            .expect("second entry");
        assert!(!second.glint);
        let (_, lore) = second.display.as_ref().expect("display");
        assert_eq!(
            lore.last().and_then(|line| literal(line)),
            Some(advancements::bonus_line(bosses[1].tier).as_str())
        );
    }
}
