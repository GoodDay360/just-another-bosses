//! Boss phases, for every boss: each phase has its own name, boss-bar colour and health, and
//! running out of health in any phase but the last brings the next one after a silence.
//!
//! - **Settings**: each phase is a `[phase_N]` section of the boss's config file
//!   ([`PhaseSpec::config`]): `name` (empty keeps the entity's own), `bar_color` (`none` for no
//!   bar of the mod's own), `health_percent` (its share of the boss's `health_scale`,
//!   `common::health`; [`load_all`] makes them add up to 100) and, after the first,
//!   `delay_seconds`.
//! - **The false end**: a boss with a next phase calls [`guard`] every tick. Its death is real
//!   (the vanilla animation, every bar gone) but `living_death` (in `src/lib.rs`) tells
//!   [`on_death`], so its loot and experience are cancelled ([`no_loot`]). Its tick sees
//!   [`take_died`] and [`schedule`]s the next phase at the spot it fell: after the delay,
//!   [`tick_pending`] (from `server_tick`) summons a fresh entity carrying the phase tag and
//!   [`RISING_TAG`], which plays the rise. Players think they've won. `/kill` and the void end
//!   the fight for real.
//! - **Quitting mid-silence**: the server stopping summons every waiting phase at once
//!   ([`flush_pending`]), so it's saved with the world and rises on the next load.
//! - **Saved phase**: each phase's entity carries its number in a tag (set by [`tick_pending`],
//!   read by [`saved_phase`]), so a reload mid-fight resumes it. The tag and the custom name are the
//!   boss's identity: they stay with it, unlike what `clean_up` must undo.
//! - **Boss bar**: [`Bar`] is a custom boss bar (vanilla's `/bossbar`: vanilla clients show it),
//!   shown to players near the boss. It's saved with the world, so it's removed in `clean_up`
//!   (and as soon as its phase dies), and the mod sweeps leftovers at start and stop
//!   ([`sweep_bars`]).
use std::collections::HashSet;
use std::sync::Mutex;

use mod_api::{
    AttributeModifier, AttributeOperation, BossBarColor, BossBarRef, EntityRef, Host,
    Identifier, LevelRef, LivingRef, ModifierLifetime, ServerHost, Tag, Text,
};

use crate::common::boss::{Ctx, distance};
use crate::common::config;

/// Revision of the phase text defaults (the boss name and its speech lines). A saved file
/// written before it has no `text_revision` key and takes those fields from the code's current
/// defaults, so a rewrite of names or lines reaches worlds that already have a config file.
/// The numbers and colours from the old file still apply.
pub const TEXT_REVISION: i32 = 2;

/// One phase's defaults; its config section overrides them.
pub struct PhaseSpec {
    /// Its config section, `phase_1`, `phase_2`...
    pub key: &'static str,
    /// Its name, on the entity and its bars; empty keeps the entity's own.
    pub name: &'static str,
    /// The colour of the mod's own bar: `pink`, `blue`, `red`, `green`, `yellow`, `purple`,
    /// `white`, or `none` for no bar of the mod's own.
    pub bar_color: &'static str,
    /// Its share of the whole fight's health, in percent (the boss's `health_scale`,
    /// `common::health`). A boss's phases should add up to 100.
    pub health_percent: f64,
    /// Seconds of silence between the previous phase's death and this one's rise; None for the
    /// first phase.
    pub delay_seconds: Option<f64>,
    /// What it says as it dies (`common::speech::say`: `big text|chat words`); empty for nothing.
    pub death_line: &'static str,
    /// The title (and subtitle) in the middle of the screen of the players near, a moment
    /// before it rises; empty for none. Phases after the first.
    pub rise_title: &'static str,
    pub rise_subtitle: &'static str,
    /// The colour of its words (`common::speech`): a chat colour name or `#RRGGBB`.
    pub text_color: &'static str,
    /// How big it is, in times vanilla (the `scale` attribute): its model and its hitbox.
    pub size: f64,
    /// What it says (`common::speech::say`) as it appears: the first phase once, when it's summoned (its
    /// greeting); later ones as they rise. Empty for nothing.
    pub rise_line: &'static str,
}

/// One phase's settings, as read from the boss's config file.
pub struct Phase {
    pub name: String,
    pub bar_color: Option<BossBarColor>,
    /// Its share of the whole fight's health, 0 to 1: from [`load_all`], the phases' shares add
    /// up to 1; from [`PhaseSpec::load`] alone, its percent as written.
    pub health_share: f64,
    /// Ticks from the previous phase's death to this one's rise.
    pub delay: i32,
    pub death_line: String,
    pub rise_title: String,
    pub rise_subtitle: String,
    pub rise_line: String,
    pub text_color: String,
    pub size: f64,
}

impl PhaseSpec {
    /// Its section of the boss's config file's default text.
    pub fn config(&self) -> String {
        let mut text = format!(
            "[{}]\n\
             # Revision of the name and speech defaults this file was written with. A file from\n\
             # an older version keeps its numbers but takes the current names and lines from\n\
             # the mod; delete the file to write the current defaults in.\n\
             text_revision = {}\n\
             # Its name, on the boss and its bars. \"\": the entity's own name.\n\
             name = \"{}\"\n\
             # Colour of the mod's own boss bar: pink, blue, red, green, yellow, purple, white,\n\
             # or none for no extra bar.\n\
             bar_color = \"{}\"\n\
             # Its share of the fight's health ([boss] health_scale), in percent. The phases\n\
             # should add up to 100 (if not, they're scaled to).\n\
             health_percent = {:.0}\n\
             # What it says to the players near (\"Big text|chat words\": the big text mid-screen, the words\n\
             # in chat) as it appears (the first phase: once,\n\
             # when it's summoned; later ones: as they start to come back), and as it dies. \"\" for nothing.\n\
             rise_line = \"{}\"\n\
             death_line = \"{}\"\n\
             # The colour of its words: dark_purple, light_purple, red, dark_red, gold, gray...\n\
             # (any chat colour) or \"#RRGGBB\".\n\
             text_color = \"{}\"\n",
            self.key,
            TEXT_REVISION,
            self.name,
            self.bar_color,
            self.health_percent,
            self.rise_line,
            self.death_line,
            self.text_color
        );
        if let Some(delay) = self.delay_seconds {
            text.push_str(&format!(
                "# Seconds of silence after the previous phase dies, before this one rises.\n\
                 delay_seconds = {delay:.0}\n\
                 # A title in the middle of the screen of the players near, a moment before it\n\
                 # rises, and the line under it. \"\" for none.\n\
                 rise_title = \"{}\"\n\
                 rise_subtitle = \"{}\"\n",
                self.rise_title, self.rise_subtitle
            ));
        }
        text
    }

    /// Its settings from boss `boss`'s config file.
    pub fn load(&self, boss: &str) -> Phase {
        let values = config::current(boss);
        let key = |name: &str| format!("{}.{name}", self.key);
        let bar = values.text(&key("bar_color"), self.bar_color);
        let bar_color = if bar.trim().eq_ignore_ascii_case("none") {
            None
        } else {
            color(&bar).or_else(|| color(self.bar_color))
        };
        let delay = values.ranged(
            &key("delay_seconds"),
            self.delay_seconds.unwrap_or(0.0),
            0.0,
            600.0,
        );
        // A file written before the current text revision keeps its old name and lines: take
        // the current defaults for those until the file is refreshed.
        let current_text = values.number(&key("text_revision"), 0.0) as i32 >= TEXT_REVISION;
        let words = |field: &str, default: &str| {
            if current_text {
                values.text(&key(field), default)
            } else {
                default.to_owned()
            }
        };
        Phase {
            name: words("name", self.name),
            bar_color,
            health_share: values.ranged(&key("health_percent"), self.health_percent, 0.0, 100.0)
                / 100.0,
            delay: (delay * 20.0).round() as i32,
            death_line: words("death_line", self.death_line),
            rise_title: words("rise_title", self.rise_title),
            rise_subtitle: words("rise_subtitle", self.rise_subtitle),
            rise_line: words("rise_line", self.rise_line),
            text_color: values.text(&key("text_color"), self.text_color),
            size: crate::common::sizes::scale_for(
                boss,
                self.key,
                values.ranged(&key("size"), self.size, 0.1, 10.0),
            ),
        }
    }
}

impl Phase {
    /// The name it speaks under: its own, or `own` (the entity's) when it keeps that.
    pub fn speaker<'a>(&'a self, own: &'a str) -> &'a str {
        if self.name.is_empty() {
            own
        } else {
            &self.name
        }
    }
}

/// Every phase's settings from boss `boss`'s config file, their health shares scaled to add up
/// to 1 (equal shares when they're all 0).
pub fn load_all(specs: &[PhaseSpec], boss: &str) -> Vec<Phase> {
    let mut phases: Vec<Phase> = specs.iter().map(|spec| spec.load(boss)).collect();
    let total: f64 = phases.iter().map(|phase| phase.health_share).sum();
    let count = phases.len() as f64;
    for phase in &mut phases {
        phase.health_share = if total > 0.0 {
            phase.health_share / total
        } else {
            1.0 / count
        };
        // A phase must have some health, or the scale would make it unkillable.
        phase.health_share = phase.health_share.max(0.01);
    }
    phases
}

fn color(name: &str) -> Option<BossBarColor> {
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "pink" => BossBarColor::Pink,
        "blue" => BossBarColor::Blue,
        "red" => BossBarColor::Red,
        "green" => BossBarColor::Green,
        "yellow" => BossBarColor::Yellow,
        "purple" => BossBarColor::Purple,
        "white" => BossBarColor::White,
        _ => return None,
    })
}

// The false end. Read by hooks that can run inside a boss's tick: never hold these across a
// host call.

/// Bosses whose death brings their next phase.
static GUARDED: Mutex<Option<HashSet<u32>>> = Mutex::new(None);
/// Bosses that died into their next phase, until their tick schedules it.
static DIED: Mutex<Option<HashSet<u32>>> = Mutex::new(None);
/// Dead phases whose loot and experience are cancelled, until they leave the world.
static NO_LOOT: Mutex<Option<HashSet<u32>>> = Mutex::new(None);
/// Bosses that died a fair death (anything but `/kill` and the void), any phase.
static FAIR: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

fn set(
    lock: &'static Mutex<Option<HashSet<u32>>>,
) -> std::sync::MutexGuard<'static, Option<HashSet<u32>>> {
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn insert(lock: &'static Mutex<Option<HashSet<u32>>>, id: u32) {
    set(lock).get_or_insert_with(HashSet::new).insert(id);
}

fn remove(lock: &'static Mutex<Option<HashSet<u32>>>, id: u32) -> bool {
    set(lock).as_mut().is_some_and(|ids| ids.remove(&id))
}

/// Damage types that end the fight outright, whatever phase it's in.
const FINAL: &[&str] = &["minecraft:generic_kill", "minecraft:out_of_world"];

/// Whether boss `id`'s death brings its next phase. Call every tick.
pub fn guard(id: u32, on: bool) {
    if on {
        insert(&GUARDED, id);
    } else {
        remove(&GUARDED, id);
    }
}

/// Entity `id` dies from `damage_type`. When it's a guarded boss, its next phase is due and its
/// loot is cancelled.
pub fn on_death(id: u32, damage_type: &str) {
    // Only a boss's death is remembered: this hook sees every mob and player, and an entry
    // nothing takes would stay in the set for the server's whole life.
    if crate::common::health::is_boss(id) && !FINAL.contains(&damage_type) {
        insert(&FAIR, id);
    }
    if !FINAL.contains(&damage_type) && remove(&GUARDED, id) {
        insert(&DIED, id);
        insert(&NO_LOOT, id);
    }
}

/// Whether entity `id`'s loot and experience are cancelled (a phase that isn't the last).
pub fn no_loot(id: u32) -> bool {
    set(&NO_LOOT).as_ref().is_some_and(|ids| ids.contains(&id))
}

/// Whether boss `id` just died into its next phase (once).
pub fn take_died(id: u32) -> bool {
    remove(&DIED, id)
}

/// Whether boss `id` died a fair death (beaten, not `/kill` or the void): for its
/// advancement. Once.
pub fn take_fair(id: u32) -> bool {
    remove(&FAIR, id)
}

/// Forget boss `id` (its `clean_up`: it left the world).
pub fn forget(id: u32) {
    remove(&GUARDED, id);
    remove(&DIED, id);
    remove(&NO_LOOT, id);
    remove(&FAIR, id);
}

// The rise.

/// On a phase summoned by [`tick_pending`]: it plays its rise on its first tick.
pub const RISING_TAG: &str = "just_another_bosses.rising";

/// An animation at a rising phase's spot, during the last ticks of its silence (the Wither
/// rebuilding itself). Its helpers go through `fx::summon_helper`, so they're refused on load
/// and swept at stop; `clean_up` removes them as the phase rises.
pub trait Prelude: Send {
    /// How many ticks it lasts, ending as the phase rises.
    fn ticks(&self) -> i32;
    /// Tick `t` of it, from 0.
    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        dimension: &str,
        level: LevelRef,
        at: [f64; 3],
        t: i32,
    );
    /// Removes its helpers.
    fn clean_up(&mut self, host: &mut dyn ServerHost);
}

/// A phase waiting to rise.
pub struct Rise {
    pub dimension: String,
    /// The entity kind to summon (`minecraft:wither`).
    pub kind: &'static str,
    pub at: [f64; 3],
    /// Its phase index.
    pub phase: usize,
    /// Ticks left. At least the prelude's length.
    pub delay: i32,
    /// Shown to the players within `reach` of the spot a moment before it rises
    /// (`common::speech::title`); empty for none.
    pub title: String,
    pub subtitle: String,
    /// The title's colour.
    pub color: String,
    pub reach: f64,
    /// The title was shown.
    pub titled: bool,
    /// Said to the players within `reach` (`common::speech::say`) as its prelude starts, or as
    /// it rises when it has none; empty for nothing.
    pub speaker: String,
    pub line: String,
    /// The line was said.
    pub spoke: bool,
    /// Played at the spot as the silence ends.
    pub prelude: Option<Box<dyn Prelude>>,
}

/// Ticks before a phase rises that its title shows.
const TITLE_LEAD: i32 = 50;

/// Phases waiting to rise. Never held across a host call: a summon fires `entity_join_level`
/// inside it, and a prelude makes host calls.
static PENDING: Mutex<Vec<Rise>> = Mutex::new(Vec::new());

fn pending() -> std::sync::MutexGuard<'static, Vec<Rise>> {
    PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Brings phase `rise.phase` back after its delay.
pub fn schedule(mut rise: Rise) {
    if let Some(prelude) = &rise.prelude {
        rise.delay = rise.delay.max(prelude.ticks());
    }
    pending().push(rise);
}

/// Counts the delays down, plays the preludes and raises the phases that are due. Call once per
/// server tick.
pub fn tick_pending(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *pending());
    if all.is_empty() {
        return;
    }
    let mut waiting = Vec::new();
    for mut rise in all {
        rise.delay -= 1;
        if !rise.titled && rise.delay <= TITLE_LEAD {
            rise.titled = true;
            if !rise.title.is_empty() || !rise.subtitle.is_empty() {
                let (reach, color) = (rise.reach, rise.color.clone());
                let (title, subtitle) = (rise.title.clone(), rise.subtitle.clone());
                crate::common::speech::at(host, &rise.dimension, rise.at, |host, speaker| {
                    crate::common::speech::title(host, speaker, reach, &title, &subtitle, &color);
                });
            }
        }
        let starting = match &rise.prelude {
            Some(prelude) => rise.delay < prelude.ticks(),
            None => rise.delay <= 0,
        };
        if starting && !rise.spoke {
            rise.spoke = true;
            if !rise.line.is_empty() {
                let (reach, color) = (rise.reach, rise.color.clone());
                let (speaker, line) = (rise.speaker.clone(), rise.line.clone());
                crate::common::speech::at(host, &rise.dimension, rise.at, |host, source| {
                    crate::common::speech::say(host, source, reach, &speaker, &line, &color);
                });
            }
        }
        if let Some(prelude) = &mut rise.prelude {
            let ticks = prelude.ticks();
            if rise.delay < ticks
                && let Some(level) = host.level(&rise.dimension)
            {
                prelude.tick(
                    host,
                    &rise.dimension,
                    level,
                    rise.at,
                    ticks - 1 - rise.delay,
                );
            }
        }
        if rise.delay > 0 {
            waiting.push(rise);
            continue;
        }
        if let Some(mut prelude) = rise.prelude.take() {
            prelude.clean_up(host);
        }
        if !raise(host, &rise) {
            // Its chunk isn't loaded (everyone walked away): try again in a second.
            waiting.push(Rise { delay: 20, ..rise });
        }
    }
    pending().extend(waiting);
}

/// The server is stopping: raises every waiting phase now, so it's saved with the world.
pub fn flush_pending(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *pending());
    for mut rise in all {
        if let Some(mut prelude) = rise.prelude.take() {
            prelude.clean_up(host);
        }
        raise(host, &rise);
    }
}

/// Summons a rising phase; false when the game refused it.
fn raise(host: &mut dyn ServerHost, rise: &Rise) -> bool {
    let tags = vec![
        Tag::String(format!("{PHASE_TAG}{}", rise.phase).as_str().into()),
        Tag::String(RISING_TAG.into()),
    ];
    // Persistent from the summon: the phase must not calm-dig (the Warden) or despawn before
    // its own first tick. A Warden summoned with NBT also skips the finalize that creates its
    // dig cooldown, so seed that brain memory too.
    let mut entries: Vec<(&str, Tag)> = vec![
        ("Tags", Tag::List(tags)),
        ("PersistenceRequired", Tag::Byte(1)),
    ];
    if rise.kind == "minecraft:warden" {
        entries.push(("Brain", crate::common::fx::warden_dig_cooldown()));
    }
    let Tag::Compound(nbt) = Tag::compound(entries) else {
        unreachable!()
    };
    host.summon(&rise.dimension, rise.kind, rise.at, nbt)
        .is_some()
}

/// Whether `entity` was just raised by [`tick_pending`]; clears the mark.
pub fn take_rising(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let rising = entity
        .tags(&*host)
        .is_some_and(|tags| tags.iter().any(|tag| tag == RISING_TAG));
    if rising {
        entity.remove_tag(host, RISING_TAG);
    }
    rising
}

// The saved phase.

const PHASE_TAG: &str = "just_another_bosses.phase_";

/// Whether `tag` is a phase identity tag (`just_another_bosses.phase_N`).
pub fn is_phase_tag(tag: &str) -> bool {
    tag.strip_prefix(PHASE_TAG)
        .is_some_and(|number| number.parse::<usize>().is_ok())
}

/// Whether entity `id` is a boss body: it carries `marker` (its rite put it on its first
/// body), or a phase tag (a later phase raised by the false end, which arrives without the
/// marker). Every boss's `is_marked` must read this, or a raised phase comes back as a plain
/// vanilla mob.
pub fn is_marked(host: &dyn Host, id: u32, marker: &str) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == marker || is_phase_tag(tag)))
}

/// The phase index saved on `entity`, if any.
pub fn saved_phase(host: &dyn ServerHost, entity: EntityRef) -> Option<usize> {
    entity
        .tags(host)?
        .iter()
        .find_map(|tag| tag.strip_prefix(PHASE_TAG)?.parse().ok())
}

/// Marks `entity` as being in phase `index` (the first phase, once it has greeted: a reload
/// then doesn't greet again). Later phases arrive with their tag.
pub fn mark_phase(host: &mut dyn ServerHost, entity: EntityRef, index: usize) {
    entity.add_tag(host, &format!("{PHASE_TAG}{index}"));
}

/// The id of the modifier that sets a phase's size.
const SIZE_MODIFIER: &str = "just_another_bosses:phase_size";

/// Gives `entity` phase `phase`'s size. A transient modifier: never saved with the entity, so
/// the boss sets it again after a load (call it every second or so) and nothing can leak.
pub fn apply_size(host: &mut dyn ServerHost, living: LivingRef, phase: &Phase) {
    let Ok(id) = Identifier::parse(SIZE_MODIFIER) else {
        return;
    };
    if (phase.size - 1.0).abs() < 1e-6 {
        living.remove_attribute_modifier(host, "minecraft:scale", &id);
        return;
    }
    let modifier =
        AttributeModifier::new(id, phase.size - 1.0, AttributeOperation::AddMultipliedBase);
    living.replace_attribute_modifier(
        host,
        "minecraft:scale",
        modifier,
        ModifierLifetime::Transient,
    );
}

/// Takes boss `id`'s phase size off (its `clean_up`); nothing when it's gone.
pub fn clear_size(host: &mut dyn ServerHost, id: u32) {
    let Ok(modifier) = Identifier::parse(SIZE_MODIFIER) else {
        return;
    };
    if let Some(living) = host.entity(id).and_then(|entity| host.living(entity)) {
        living.remove_attribute_modifier(host, "minecraft:scale", &modifier);
    }
}

/// Gives `entity` phase `phase`'s name, unless the phase keeps the entity's own.
pub fn apply_name(host: &mut dyn ServerHost, entity: EntityRef, phase: &Phase) {
    if !phase.name.is_empty() {
        let _ = entity.set_custom_name(host, Some(Text::literal(phase.name.clone())));
    }
}

// The boss bar.

/// The namespace of the mod's bars' ids: every bar under it is the mod's.
const BAR_PREFIX: &str = "just_another_bosses:boss_";
/// Players within this many blocks of the boss see its bar.
const BAR_RANGE: f64 = 64.0;
/// The bar's resolution: its value goes from 0 to this.
const BAR_MAX: i32 = 1000;

/// A boss's custom bar, while it has one.
#[derive(Default)]
pub struct Bar {
    bar: Option<BossBarRef>,
    /// What it shows now, so only changes are sent.
    shown: Option<(BossBarColor, String, i32)>,
    /// Ticks to the next update of who sees it.
    viewers_in: i32,
}

impl Bar {
    /// Shows the bar in `phase`'s colour and name, at the boss's health, to the players near it;
    /// removes it when the phase has no bar. Call every tick.
    pub fn tick(&mut self, cx: &mut Ctx<'_>, phase: &Phase) {
        let Some(color) = phase.bar_color else {
            self.remove(cx.host);
            return;
        };
        let id = format!("{BAR_PREFIX}{}", cx.entity.id());
        let bar = match self.bar {
            Some(bar) => bar,
            None => {
                let name = Text::literal(display_name(phase));
                let Some(bar) = cx
                    .host
                    .boss_bar(&id)
                    .or_else(|| cx.host.create_boss_bar(&id, name).ok().flatten())
                else {
                    return;
                };
                bar.set_max(cx.host, BAR_MAX);
                self.bar = Some(bar);
                bar
            }
        };
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        let max = cx.living.max_health(&*cx.host).unwrap_or(1.0).max(1.0);
        let value = ((health / max).clamp(0.0, 1.0) * BAR_MAX as f32) as i32;
        let name = display_name(phase);
        let (old_color, old_name, old_value) = match self.shown.take() {
            Some((c, n, v)) => (Some(c), Some(n), Some(v)),
            None => (None, None, None),
        };
        if old_color != Some(color) {
            bar.set_color(cx.host, color);
        }
        if old_name.as_deref() != Some(name.as_str()) {
            let _ = bar.set_name(cx.host, Text::literal(name.clone()));
        }
        if old_value != Some(value) {
            bar.set_value(cx.host, value);
        }
        self.shown = Some((color, name, value));
        self.viewers_in -= 1;
        if self.viewers_in <= 0 {
            self.viewers_in = 20;
            self.update_viewers(cx, bar);
        }
    }

    /// Shows the bar to the players near the boss, and only them.
    fn update_viewers(&self, cx: &mut Ctx<'_>, bar: BossBarRef) {
        let Some(from) = cx.position() else { return };
        let host = &*cx.host;
        let near: Vec<_> = cx
            .level
            .online_players(host)
            .unwrap_or_default()
            .into_iter()
            .filter(|player| {
                player
                    .entity()
                    .position(host)
                    .is_some_and(|at| distance(at, from) <= BAR_RANGE)
            })
            .collect();
        let seeing = bar.players(host).unwrap_or_default();
        for player in seeing.iter().filter(|player| !near.contains(player)) {
            bar.remove_player(cx.host, *player);
        }
        for player in near.iter().filter(|player| !seeing.contains(player)) {
            bar.add_player(cx.host, *player);
        }
    }

    /// Removes the bar from the world.
    pub fn remove(&mut self, host: &mut dyn ServerHost) {
        self.shown = None;
        self.viewers_in = 0;
        if let Some(bar) = self.bar.take() {
            bar.remove(host);
        }
    }
}

fn display_name(phase: &Phase) -> String {
    if phase.name.is_empty() {
        "Boss".to_owned()
    } else {
        phase.name.clone()
    }
}

/// Removes every bar of the mod's: leftovers of a crash, at the server's start. Live bosses
/// make theirs again on their next tick.
pub fn sweep_bars(host: &mut dyn ServerHost) {
    for bar in host.boss_bars() {
        if bar.id(&*host).is_some_and(|id| id.starts_with(BAR_PREFIX)) {
            bar.remove(host);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> PhaseSpec {
        PhaseSpec {
            key: "phase_9",
            name: "Thing: Test",
            bar_color: "blue",
            health_percent: 40.0,
            delay_seconds: Some(10.0),
            death_line: "Ow",
            rise_title: "Again",
            rise_subtitle: "",
            rise_line: "",
            text_color: "red",
            size: 1.0,
        }
    }

    #[test]
    fn default_text_reads_back_as_the_defaults() {
        config::load("phase_test", &spec().config());
        let phase = spec().load("phase_test");
        assert_eq!(phase.name, "Thing: Test");
        assert_eq!(phase.bar_color, Some(BossBarColor::Blue));
        assert_eq!(phase.health_share, 0.4);
        assert_eq!(phase.delay, 200);
        assert_eq!(phase.death_line, "Ow");
        assert_eq!(phase.rise_title, "Again");
        config::unload("phase_test");
    }

    #[test]
    fn an_old_config_file_takes_the_current_name_and_lines() {
        config::load(
            "phase_old",
            "[phase_9]\nname = \"Old: Name\"\nrise_line = \"Old line\"\ndeath_line = \"Old death\"\nhealth_percent = 40\n",
        );
        let phase = spec().load("phase_old");
        assert_eq!(phase.name, "Thing: Test");
        assert_eq!(phase.death_line, "Ow");
        assert_eq!(phase.rise_title, "Again");
        assert_eq!(phase.rise_line, "");
        assert_eq!(phase.health_share, 0.4);
        config::unload("phase_old");
    }

    #[test]
    fn none_turns_the_bar_off_and_junk_keeps_the_default() {
        config::load("phase_test_none", "[phase_9]\nbar_color = \"none\"\n");
        assert_eq!(spec().load("phase_test_none").bar_color, None);
        config::load("phase_test_junk", "[phase_9]\nbar_color = \"sparkly\"\n");
        assert_eq!(
            spec().load("phase_test_junk").bar_color,
            Some(BossBarColor::Blue)
        );
    }

    #[test]
    fn phase_shares_are_scaled_to_add_up_to_the_whole() {
        let specs = [
            PhaseSpec {
                key: "phase_1",
                name: "",
                bar_color: "none",
                health_percent: 25.0,
                delay_seconds: None,
                death_line: "",
                rise_title: "",
                rise_subtitle: "",
                rise_line: "",
                text_color: "red",
                size: 1.0,
            },
            PhaseSpec {
                key: "phase_2",
                name: "",
                bar_color: "none",
                health_percent: 75.0,
                delay_seconds: Some(1.0),
                death_line: "",
                rise_title: "",
                rise_subtitle: "",
                rise_line: "",
                text_color: "red",
                size: 1.0,
            },
        ];
        let shares = |boss| {
            load_all(&specs, boss)
                .iter()
                .map(|phase| phase.health_share)
                .collect::<Vec<_>>()
        };
        assert_eq!(shares("shares_default"), [0.25, 0.75]);
        // Not adding up to 100: scaled to.
        config::load(
            "shares_off",
            "[phase_1]\nhealth_percent = 10\n[phase_2]\nhealth_percent = 30\n",
        );
        let off = shares("shares_off");
        assert!(
            (off[0] - 0.25).abs() < 1e-9 && (off[1] - 0.75).abs() < 1e-9,
            "{off:?}"
        );
        config::load(
            "shares_zero",
            "[phase_1]\nhealth_percent = 0\n[phase_2]\nhealth_percent = 0\n",
        );
        assert_eq!(shares("shares_zero"), [0.5, 0.5]);
    }

    #[test]
    fn phase_tags_mark_a_raised_boss_without_its_rite_marker() {
        assert!(is_phase_tag("just_another_bosses.phase_0"));
        assert!(is_phase_tag("just_another_bosses.phase_12"));
        assert!(!is_phase_tag("just_another_bosses.phase_"));
        assert!(!is_phase_tag("just_another_bosses.phase_x"));
        assert!(!is_phase_tag("just_another_bosses.vindicator"));
    }

    #[test]
    fn a_guarded_death_brings_the_next_phase_once_and_kill_ends_it() {
        guard(77, true);
        on_death(77, "minecraft:generic_kill");
        assert!(!take_died(77) && !no_loot(77));
        on_death(77, "minecraft:player_attack");
        assert!(no_loot(77));
        assert!(take_died(77));
        assert!(!take_died(77));
        // The guard was used up: another death is the real end.
        on_death(77, "minecraft:player_attack");
        assert!(!take_died(77));
        forget(77);
        assert!(!no_loot(77));
    }
}
