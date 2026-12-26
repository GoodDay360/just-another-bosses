//! The Raid Captain, the pillager that leads a raid it never intends to end. Two phases.
//!
//! Its fight is wave escalation and horn focus. Raider Volley rains bolts on marks around the
//! target; Raider's Mark locks a reticle and stabs a javelin through it (sometimes held to
//! catch an early dodge); Barrage cranks a stream of single bolts down narrow lanes; Smoke
//! Step throws it behind you in a cloud; and below half health Powder Kegs burn the ground.
//!
//! Its signature is **The Horn** (`horn`): the captain raises its great horn and a horn bearer
//! (two below half health) sounds the call. Kill every bearer before the ring closes to break
//! the call — otherwise the raid answers and more raiders enter the fight.
mod aim;
mod barrage;
mod horn;
mod keg;
mod mark;
mod second_wind;
mod smoke;
mod volley;
mod rite;

use mod_api::{EquipmentSlot, Host, ItemStack, Identifier, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::altar::{Altar, Trigger};
use crate::common::boss::{Attack, Boss, Ctx};
use crate::common::cine::budget::Tier as ShowTier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave};
use crate::common::config;
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;
use crate::common::rite::RiteSpec;
use crate::common::summoned::moves;
use crate::common::variant::{self, Brain, Variant, VariantSpec};

use aim::AddList;

pub const KIND: &str = "minecraft:pillager";
pub const NAME: &str = "pillager";
pub const MARKER_TAG: &str = "just_another_bosses.pillager";

const OWN_NAME: &str = "The Raid Captain";
const REACH: f64 = 44.0;
/// 21 x a pillager's 24 HP = 504 effective HP for one player, the baseline.
const FIGHT_SCALE: f64 = 21.0;

const CROSSBOW: &str = "minecraft:crossbow";
const ARROW: &str = "minecraft:arrow";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["..L..", ".C.C.", "L.@.L", ".C.C.", "..L.."],
    key: &[('L', "minecraft:dark_oak_log"), ('C', "minecraft:cobblestone")],
    trigger: Trigger::Offering("minecraft:goat_horn", 1),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The captain falls, and the horn has not stopped.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "You have walked into a raid that never ended.",
        text_color: "dark_red",
        size: 1.64,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Raid Unending",
        bar_color: "yellow",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The raid is over, and the horn will call no one else.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Raid Unending",
        rise_line: "The Rift answers the horn, and the raid does not end.",
        text_color: "dark_red",
        size: 1.64,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "pillager",
    title: "The Raid Captain",
    description: "Break the captain who leads the raid",
    icon: CROSSBOW,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: CROSSBOW,
    glow: 0x9B2D2D,
    sound: "minecraft:event.raid.horn",
    show: Some(rite::raid_answers),
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 3.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 35,
    recovery_seconds: 1.25,
    base_armor: 11.0,
    base_toughness: 4.0,
    melee_damage: 11.0,
    knockback: 0.4,
    fire_resistance: false,
    icon: CROSSBOW,
    glow: 0x9B2D2D,
    transition_sound: "minecraft:event.raid.horn",
    death_sound: "minecraft:entity.pillager.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Pillager::new(id)))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Raid Captain, the pillager that leads the raid. Saved changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(volley::CONFIG);
    text.push_str(mark::CONFIG);
    text.push_str(barrage::CONFIG);
    text.push_str(keg::CONFIG);
    text.push_str(smoke::CONFIG);
    text.push_str(horn::CONFIG);
    text.push_str(
        "\n[rite]\n\
         # How many goat horns the altar's offering needs.\n\
         offerings = 1\n",
    );
    text
}

const ARRIVE: Score = &[
    hit(0, "entity.pillager.ambient", 0.5, 4.5),
    hit(0, "event.raid.horn", 0.55, 4.0),
    hit(6, "item.mace.smash_ground", 0.55, 4.0),
    roll(8, "block.wood.break", 0.6, 3.0, 4, 4, 0.06),
    hit(18, "item.goat_horn.sound.1", 0.5, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.pillager.death", 0.5, 5.0),
    hit(0, "event.raid.horn", 0.7, 4.0),
    roll(2, "block.wood.break", 0.55, 4.0, 5, 3, -0.03),
    hit(20, "item.goat_horn.sound.6", 0.6, 4.0),
];

const RAID_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:entity.generic.explode",
};

pub struct Pillager {
    last: Option<u32>,
    adds: AddList,
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    enraged: bool,
    second_wind: bool,
    horn_in: i32,
    intro_sound: Option<sound::Playing>,
}

impl Pillager {
    fn new(_id: u32) -> Self {
        Self {
            last: None,
            adds: AddList::default(),
            pieces: Vec::new(),
            spin: 0.0,
            tick: 0,
            enraged: false,
            second_wind: false,
            horn_in: 0,
            intro_sound: None,
        }
    }

    fn alive(cx: &Ctx<'_>, id: u32) -> bool {
        cx.host
            .entity(id)
            .and_then(|entity| cx.host.living(entity))
            .and_then(|living| living.health(&*cx.host))
            .is_some_and(|health| health > 0.0)
    }

    fn prune_adds(&mut self, cx: &Ctx<'_>) {
        let ids: Vec<u32> = match self.adds.lock() {
            Ok(list) => list.clone(),
            Err(_) => return,
        };
        let keep: Vec<u32> = ids.into_iter().filter(|id| Self::alive(cx, *id)).collect();
        if let Ok(mut list) = self.adds.lock() {
            *list = keep;
        }
    }

    fn alive_adds(&self, cx: &Ctx<'_>) -> usize {
        let ids: Vec<u32> = match self.adds.lock() {
            Ok(list) => list.clone(),
            Err(_) => return 0,
        };
        ids.into_iter().filter(|id| Self::alive(cx, *id)).count()
    }

    fn ensure_pieces(&mut self, cx: &mut Ctx<'_>) {
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        for i in 0..3 {
            let pose = aim::arrow_pose(1.7)
                .turned(shape::quat([0.0, 0.0, 1.0], 0.5))
                .turned(shape::quat([0.0, 1.0, 0.0], i as f32 * 2.1));
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:arrow"),
                eyes,
                [0.0, 0.0],
                pose,
                Style::glowing(aim::AIM as i32).glide(3),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place_pieces(&mut self, cx: &mut Ctx<'_>) {
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.6, 2.0]);
        let radius = width * 0.85;
        let lift = height * 0.66;
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.13) + i as f64 * 1.5).sin() * 0.1;
            prop.glide(
                cx.host,
                [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()],
                Some([(a.to_degrees() as f32) + 90.0, 0.0]),
            );
        }
    }

    fn horn_cooldown() -> i32 {
        (config::current(NAME).ranged("horn_call.cooldown_seconds", 16.0, 4.0, 120.0) * 20.0).round() as i32
    }

    fn start_move(&self, choice: u8, cx: &mut Ctx<'_>, rng: &mut Rng, target: u32, low: bool) -> Option<Box<dyn Attack>> {
        match choice {
            0 => volley::Volley::start(cx, rng, Some(target), low).map(|a| Box::new(a) as Box<dyn Attack>),
            1 => mark::RaiderMark::start(cx, rng, Some(target), low).map(|a| Box::new(a) as Box<dyn Attack>),
            2 => barrage::Barrage::start(cx, rng, Some(target), low).map(|a| Box::new(a) as Box<dyn Attack>),
            3 => keg::PowderKeg::start(cx, rng, Some(target), low).map(|a| Box::new(a) as Box<dyn Attack>),
            4 => smoke::Smoke::start(cx, rng, target, low).map(|a| Box::new(a) as Box<dyn Attack>),
            5 => horn::HornCall::start(cx, rng, low, self.adds.clone()).map(|a| Box::new(a) as Box<dyn Attack>),
            _ => None,
        }
    }
}

impl Brain for Pillager {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rite::RaidUnending::new()))
    }

    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:leather_helmet", EquipmentSlot::Head, "Red Hood"),
            ("minecraft:leather_chestplate", EquipmentSlot::Chest, "Raider's Coat"),
            ("minecraft:leather_boots", EquipmentSlot::Feet, "Raider's Boots"),
            (CROSSBOW, EquipmentSlot::MainHand, "The Long Toll"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
        // A quiver in the off hand: the display only, so the raids never run dry.
        if let Some(quiver) = quiver(cx.host) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::OffHand, Some(quiver));
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        if self.second_wind
            && let Some(attack) = second_wind::SecondWind::start(cx, rng)
        {
            self.second_wind = false;
            return Some(Box::new(attack));
        }
        let target = cx.pick_target(rng, REACH, self.last)?;
        let target_id = target.id();
        self.last = Some(target_id);
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        let roll = rng.unit();
        let mut choice: u8 = if phase == 0 {
            // Phase 1: only the crossbow and the horn — the raid's opening beat.
            if roll < 0.36 {
                0
            } else if roll < 0.72 {
                1
            } else {
                5
            }
        } else if !low {
            if roll < 0.28 {
                0
            } else if roll < 0.50 {
                1
            } else if roll < 0.75 {
                2
            } else if roll < 0.88 {
                4
            } else {
                5
            }
        } else if roll < 0.18 {
            0
        } else if roll < 0.36 {
            1
        } else if roll < 0.56 {
            2
        } else if roll < 0.73 {
            3
        } else if roll < 0.85 {
            4
        } else {
            5
        };
        let max_adds = config::current(NAME).count("horn_call.max_adds", 4, 0, 12);
        let horn_ready = self.horn_in <= 0 && self.alive_adds(cx) < max_adds;
        if choice == 5 && !horn_ready {
            choice = if low { 3 } else if phase == 0 { 1 } else { 2 };
        }
        if choice == 3 && !low {
            choice = 2;
        }
        if let Some(attack) = self.start_move(choice, cx, rng, target_id, low) {
            if choice == 5 {
                self.horn_in = Self::horn_cooldown();
            }
            return Some(attack);
        }
        for fallback in [2u8, 0, 1, 4] {
            if fallback == choice {
                continue;
            }
            if let Some(attack) = self.start_move(fallback, cx, rng, target_id, low) {
                return Some(attack);
            }
        }
        None
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, phase: usize) {
        self.tick += 1;
        if self.horn_in > 0 {
            self.horn_in -= 1;
        }
        self.prune_adds(cx);
        if !self.enraged && phase > 0 {
            self.enraged = true;
            self.second_wind = true;
        }
        self.ensure_pieces(cx);
        self.spin += if self.enraged { 0.22 } else { 0.12 };
        if self.tick % 2 == 0 {
            self.place_pieces(cx);
        }
        if let Some(playing) = &mut self.intro_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.intro_sound = None;
        }
        if self.tick % 3 == 0
            && let (Some(at), Some(eyes)) = (cx.position(), cx.eyes())
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Smoke).spread(0.5, 0.8, 0.5).speed(0.02).count(2),
                eyes,
                ShowTier::Ambient,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(aim::AIM, 1.1).spread(0.8, 0.08, 0.8).count(3),
                shape::up(at, 0.15),
                ShowTier::Ambient,
            );
        }
        if self.enraged
            && self.tick % 5 == 0
            && let Some(eyes) = cx.eyes()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(aim::LOCKED, 1.3).spread(0.6, 0.9, 0.6).count(4),
                eyes,
                ShowTier::Ambient,
            );
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(ground, 7.0, 14, Look::dust(aim::AIM, 1.5)).trail(Look::of(Pt::Poof)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(ground, 8.0, 0.7, 8, 10, Look::dust(aim::LOCKED, 1.3).spread(0.2, 0.4, 0.2).count(3)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Rain { center: shape::up(ground, 0.0), radius: 6.0, height: 6.0, rate: 4, ticks: 40, look: Look::of(Pt::LargeSmoke).count(2), t: 0 },
            );
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 1.0), &RAID_BLAST, ShowTier::Show);
        }
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.75
        } else if health > 0.5 {
            1.0
        } else {
            1.35
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        let mut rng = Rng::new(self.tick as u64 + 11);
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.drain(..).enumerate() {
            if let Some(from) = prop.position(&*cx.host) {
                let a = i as f64 / n * std::f64::consts::TAU;
                Debris::fling(
                    cx.host,
                    cx.dimension,
                    "minecraft:red_wool",
                    from,
                    [a.cos() * 0.1, 0.25, a.sin() * 0.1],
                    ground[1],
                    0.2,
                    &mut rng,
                );
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 1.0), DEATH));
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(ground, 7.0, 14, Look::dust(aim::AIM, 1.4)).trail(Look::of(Pt::Poof)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(ground, 12.0, 0.6, 10, 16, Look::of(Pt::LargeSmoke).spread(0.25, 0.4, 0.25).count(2)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Rain { center: shape::up(ground, 0.0), radius: 7.0, height: 8.0, rate: 5, ticks: 60, look: Look::of(Pt::LargeSmoke).count(2), t: 0 },
        );
        impact::blast(cx.host, cx.level, None, shape::up(ground, 1.0), &RAID_BLAST, ShowTier::Show);
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
        let mut ids: Vec<u32> = match self.adds.lock() {
            Ok(mut list) => std::mem::take(&mut *list),
            Err(_) => Vec::new(),
        };
        moves::discard(host, &mut ids);
    }
}

/// The off-hand quiver: a bundle of arrows, shown, never spent.
fn quiver(host: &mut dyn ServerHost) -> Option<ItemStack> {
    let id = Identifier::parse(ARROW).ok()?;
    let mut stack = ItemStack::of(host.item_key(&id)?);
    let _ = stack.set_count(16);
    Some(stack)
}
