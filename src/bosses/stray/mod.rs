//! The Rimebound Archer: a stray that kept its post long after the cold took it. Two phases.
//!
//! Its fight is cold attrition at range. Frost Shot looses a frozen arrow down a lane; Ice
//! Bloom buries a bolt in a marked circle and bursts ice lances out in a star; a Rime Field bursts under the mark and
//! then lingers, feeding the cold; Long Watch calls the rest of the old watch. Below half
//! health it comes on faster, snaps a ring of ice at anyone hugging it, and every frost attack
//! can string a second one behind the first.
//!
//! Its signature is **Rime & Freeze** (`cold`): every frost blow lays rime charges on the player
//! (a snowflake halo and a Slowness icon). At full charge the player freezes solid. Keep moving,
//! stay near a fire, break its line of sight, or drink milk to shed the cold.
mod aim;
mod cold;
mod frost_shot;
mod guard_call;
mod ice_lance;
mod rime_field;
mod second_wind;
mod snap;
mod rite;

use mod_api::{EquipmentSlot, Host, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Boss, Ctx};
use crate::common::cine::budget::Tier as ShowTier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave};
use crate::common::config;
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;
use crate::common::rite::RiteSpec;
use crate::common::variant::{self, Brain, Variant, VariantSpec};

use crate::common::altar::{Altar, Trigger};
use crate::common::summoned::moves;

use aim::AddList;
use cold::{Frost, Queue};

pub const KIND: &str = "minecraft:stray";
pub const NAME: &str = "stray";
pub const MARKER_TAG: &str = "just_another_bosses.stray";

const OWN_NAME: &str = "The Rimebound Archer";
const REACH: f64 = 40.0;
/// 20 x a skeleton's 20 HP = 400 effective HP. Its bow does the work; its body does not.
const FIGHT_SCALE: f64 = 20.0;

const BOW: &str = "minecraft:bow";
const ARROW: &str = "minecraft:tipped_arrow";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["SSS", "P.P", "P@P", "P.P", "SSS"],
    key: &[('S', "minecraft:snow_block"), ('P', "minecraft:packed_ice")],
    trigger: Trigger::Keystone("minecraft:blue_ice"),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "blue",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The cold takes the archer, and still the bow is raised.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I was ordered to hold this post, and no one has released me.",
        text_color: "aqua",
        size: 1.51,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Rimebound Sentinel",
        bar_color: "white",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The watch is over, and the archer is finally free.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Rimebound Sentinel",
        rise_line: "The Rift thaws the frost for a breath, and the watch will not end.",
        text_color: "aqua",
        size: 1.51,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "stray",
    title: "The Rimebound Archer",
    description: "Release the archer from its watch",
    icon: ARROW,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: ARROW,
    glow: 0x9FD4E8,
    sound: "minecraft:entity.stray.ambient",
    show: Some(rite::long_watch),
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 2.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 35,
    recovery_seconds: 1.1,
    base_armor: 9.0,
    base_toughness: 3.0,
    melee_damage: 11.0,
    knockback: 0.2,
    fire_resistance: false,
    icon: ARROW,
    glow: 0x9FD4E8,
    transition_sound: "minecraft:entity.stray.ambient",
    death_sound: "minecraft:entity.stray.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Watch::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Rimebound Archer, a stray still keeping a post nobody remembers giving it. Saved changes\n\
         # apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(
        "\n[chill]\n\
         # Rime & Freeze: frost blows lay charges; at full charge the target freezes solid.\n\
         max_charges = 4\n\
         # Seconds a charge lasts standing still, moving, and beside fire (the fastest melt).\n\
         decay_seconds = 1.7\n\
         moving_decay_seconds = 0.7\n\
         heat_decay_seconds = 0.3\n\
         # Seconds a player is frozen at full rime.\n\
         freeze_seconds = 1.4\n\
         # Seconds standing in a lingering rime field before it adds a charge.\n\
         field_gain_seconds = 0.9\n",
    );
    text.push_str(frost_shot::CONFIG);
    text.push_str(ice_lance::CONFIG);
    text.push_str(rime_field::CONFIG);
    text.push_str(snap::CONFIG);
    text.push_str(
        "\n[guard]\n\
         # Long Watch: how many of the old watch answer a call, and the rest before it calls again.\n\
         count = 2\n\
         cooldown_seconds = 15\n",
    );
    text
}

struct Settings {
    guard: usize,
    guard_cooldown: i32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            guard: values.count("guard.count", 2, 0, 8),
            guard_cooldown: (values.ranged("guard.cooldown_seconds", 15.0, 3.0, 120.0) * 20.0).round() as i32,
        }
    }
}

const ARRIVE: Score = &[
    hit(0, "entity.stray.ambient", 0.5, 4.5),
    hit(0, "block.snow.place", 0.5, 3.0),
    roll(4, "block.powder_snow.step", 0.9, 2.5, 6, 3, 0.08),
    hit(12, "item.goat_horn.sound.2", 0.55, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.stray.death", 0.5, 5.0),
    hit(0, "block.glass.break", 0.55, 4.5),
    roll(2, "block.snow.break", 0.55, 3.5, 6, 3, -0.03),
    hit(22, "item.goat_horn.sound.3", 0.6, 4.0),
];

const SNOW_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:snowflake", 4), ("minecraft:large_smoke", 1)],
    sound: "minecraft:block.snow.break",
};

pub struct Watch {
    last: Option<u32>,
    adds: AddList,
    queue: Queue,
    frost: Frost,
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    enraged: bool,
    second_wind: bool,
    summon_in: i32,
    intro_sound: Option<sound::Playing>,
}

impl Watch {
    fn new() -> Self {
        Self {
            last: None,
            adds: AddList::default(),
            queue: cold::new_queue(),
            frost: Frost::new(),
            pieces: Vec::new(),
            spin: 0.0,
            tick: 0,
            enraged: false,
            second_wind: false,
            summon_in: 0,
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

    fn has_adds(&self, cx: &Ctx<'_>) -> bool {
        let ids: Vec<u32> = match self.adds.lock() {
            Ok(list) => list.clone(),
            Err(_) => return false,
        };
        ids.iter().any(|id| Self::alive(cx, *id))
    }

    fn ensure_pieces(&mut self, cx: &mut Ctx<'_>) {
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        for i in 0..3 {
            let pose = Pose::block_centred([0.14, 0.62, 0.14])
                .turned(shape::quat([0.0, 0.0, 1.0], 0.32))
                .turned(shape::quat([0.0, 1.0, 0.0], i as f32 * 2.1));
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:packed_ice"),
                eyes,
                [0.0, 0.0],
                pose,
                Style::glowing(aim::LOCKED as i32).glide(3),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place_pieces(&mut self, cx: &mut Ctx<'_>) {
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.9, 2.0]);
        let radius = width * 0.62;
        let lift = height * 0.72;
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.11) + i as f64 * 1.7).sin() * 0.08;
            prop.glide(
                cx.host,
                [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()],
                None,
            );
        }
    }

    fn start_move(&self, choice: u8, cx: &mut Ctx<'_>, rng: &mut Rng, target: u32, low: bool) -> Option<Box<dyn Attack>> {
        match choice {
            0 => frost_shot::FrostShot::start(cx, rng, Some(target), low)
                .map(|a| Box::new(a.with_queue(self.queue.clone())) as Box<dyn Attack>),
            1 => ice_lance::IceBloom::start(cx, rng, Some(target), low, self.queue.clone())
                .map(|a| Box::new(a) as Box<dyn Attack>),
            2 => rime_field::RimeField::start(cx, rng, Some(target), low, self.queue.clone())
                .map(|a| Box::new(a) as Box<dyn Attack>),
            3 => snap::GlacialSnap::start(cx, rng, self.queue.clone())
                .map(|a| Box::new(a) as Box<dyn Attack>),
            4 => {
                let settings = Settings::load();
                if settings.guard == 0 {
                    return None;
                }
                guard_call::LongWatch::start(cx, rng, settings.guard, self.adds.clone(), self.queue.clone())
                    .map(|a| Box::new(a) as Box<dyn Attack>)
            }
            _ => None,
        }
    }
}

impl Brain for Watch {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rite::RimeboundSentinel::new()))
    }

    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:leather_helmet", EquipmentSlot::Head, "Rimebound Hood"),
            ("minecraft:leather_chestplate", EquipmentSlot::Chest, "Rimebound Coat"),
            ("minecraft:leather_leggings", EquipmentSlot::Legs, "Rimebound Wraps"),
            ("minecraft:leather_boots", EquipmentSlot::Feet, "Rimebound Boots"),
            (BOW, EquipmentSlot::MainHand, "The Long Watch"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
        // A quiver in the off hand: the display only, so the watch never runs dry.
        if let Some(quiver) = variant::gear(cx.host, ARROW, "Frosted Quiver", false) {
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
        let Some(target_at) = target.position(&*cx.host) else {
            return None;
        };
        let can_see = cx
            .eyes()
            .is_some_and(|eyes| aim::sight(cx, eyes, shape::up(target_at, 1.2)));
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        let roll = rng.unit();
        let mut choice: u8 = if phase == 0 {
            // Phase 1: Frost Shot, Ice Bloom and Rime Field only.
            if roll < 0.42 {
                0
            } else if roll < 0.74 {
                1
            } else {
                2
            }
        } else if !low {
            if roll < 0.38 {
                0
            } else if roll < 0.66 {
                1
            } else if roll < 0.92 {
                2
            } else {
                4
            }
        } else if roll < 0.24 {
            0
        } else if roll < 0.44 {
            1
        } else if roll < 0.64 {
            2
        } else if roll < 0.84 {
            3
        } else {
            4
        };
        let settings = Settings::load();
        let guard_ready = phase > 0 && settings.guard > 0 && self.summon_in <= 0 && !self.has_adds(cx);
        if choice == 4 && !guard_ready {
            choice = 2;
        }
        if (choice == 0 || choice == 1) && !can_see {
            // It cannot see through cover: it falls back to freezing the ground under them.
            choice = 2;
        }
        if choice == 3 {
            let close = cx.position().is_some_and(|me| {
                shape::flat_distance(me, target_at) <= aim::value("snap.radius", 8.0, 2.0, 12.0) + 1.5
            });
            if !close {
                choice = 2;
            }
        }
        if let Some(attack) = self.start_move(choice, cx, rng, target_id, low) {
            if choice == 4 {
                self.summon_in = settings.guard_cooldown;
            }
            return Some(attack);
        }
        if choice != 2
            && let Some(attack) = self.start_move(2, cx, rng, target_id, low)
        {
            return Some(attack);
        }
        None
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) {
        self.tick += 1;
        if self.summon_in > 0 {
            self.summon_in -= 1;
        }
        self.prune_adds(cx);
        self.frost.tick(cx, rng, &self.queue);

        // Second wind at half of the last phase: one dramatic turn, then the faster rhythm.
        if !self.enraged && phase > 0 {
            self.enraged = true;
            self.second_wind = true;
        }
        self.ensure_pieces(cx);
        self.spin += if self.enraged { 0.2 } else { 0.11 };
        if self.tick % 2 == 0 {
            self.place_pieces(cx);
        }
        if let Some(playing) = &mut self.intro_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.intro_sound = None;
        }
        // Its cold: frost drifting off the body, rime gathering at its feet.
        if self.tick % 3 == 0
            && let (Some(at), Some(eyes)) = (cx.position(), cx.eyes())
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Snowflake).spread(0.5, 0.8, 0.5).speed(0.02).count(3),
                eyes,
                ShowTier::Ambient,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(aim::AIM, 1.1).spread(0.9, 0.08, 0.9).count(3),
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
                Shockwave::new(ground, 7.0, 14, Look::of(Pt::Snowflake).count(3))
                    .trail(Look::dust(aim::AIM, 1.3)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(ground, 8.0, 0.7, 8, 12, Look::of(Pt::Snowflake).spread(0.2, 0.4, 0.2).count(3)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Rain { center: shape::up(ground, 0.0), radius: 6.0, height: 6.0, rate: 4, ticks: 50, look: Look::of(Pt::Snowflake).count(2), t: 0 },
            );
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 1.0), &SNOW_BLAST, ShowTier::Show);
        }
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.75
        } else if health > 0.5 {
            1.0
        } else {
            1.4
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        let mut rng = Rng::new(self.tick as u64 + 7);
        // Its ice crown shatters and falls as shards.
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.drain(..).enumerate() {
            if let Some(from) = prop.position(&*cx.host) {
                let a = i as f64 / n * std::f64::consts::TAU;
                Debris::fling(
                    cx.host,
                    cx.dimension,
                    "minecraft:packed_ice",
                    from,
                    [a.cos() * 0.1, 0.24, a.sin() * 0.1],
                    ground[1],
                    0.22,
                    &mut rng,
                );
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 1.0), DEATH));
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(ground, 7.0, 14, Look::of(Pt::Snowflake).count(3))
                .trail(Look::dust(aim::AIM, 1.2)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(ground, 12.0, 0.6, 10, 16, Look::of(Pt::Snowflake).spread(0.25, 0.4, 0.25).count(3)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Rain { center: shape::up(ground, 0.0), radius: 7.0, height: 8.0, rate: 6, ticks: 70, look: Look::of(Pt::Snowflake).count(2), t: 0 },
        );
        impact::blast(cx.host, cx.level, None, shape::up(ground, 1.0), &SNOW_BLAST, ShowTier::Show);
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
        self.frost.clean(host);
        let mut ids: Vec<u32> = match self.adds.lock() {
            Ok(mut list) => std::mem::take(&mut *list),
            Err(_) => Vec::new(),
        };
        moves::discard(host, &mut ids);
    }
}
