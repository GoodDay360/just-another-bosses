//! The Grey Alpha, a wolf who found the Rift's leak and brought its pack with it. A mini-boss
//! in two phases: its first shell (35% of the fight) is **The Grey Alpha**, its second (65%)
//! is **The Unending Hunt**.
//!
//! Its fight is the hunt: **Pack Circle**. The Alpha circles her prey with wolf-shadows and a
//! shadow lunges only from behind — if the prey's back is to it and no wall stands between
//! them. Turn to watch the shadows, or put your back to a wall, and they dissolve; step off a
//! lunging shadow's lane or face it to block. Around the circle: Savage Bite (a quick run of
//! fang arcs), Alpha Howl (a rolling shockwave ring that calls pack wolves and fires her up),
//! Pounce (a leap over the mark onto a landing circle beyond it) and, below half health,
//! Frenzy (a howling shockwave that sends her and the pack into a fast, hard-hitting frenzy
//! for a few seconds — kite or shield up until it lapses).
//!
//! Runs on the shared `common::neutral` brain (`Profile` + its own `common::kit::Kit`).
use mod_api::ServerHost;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::altar::{Altar, Trigger};
use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier as ShowTier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Vortex};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::neutral::profile::{Ability, Profile, Shape};
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;

mod alpha_howl;
mod aim;
mod frenzy;
mod pack_circle;
mod pounce;
mod savage_bite;
mod rite;
mod rise;

use aim::{AIM, LOCKED};

pub const KIND: &str = "minecraft:wolf";
pub const NAME: &str = "wolf";
pub const MARKER: &str = "just_another_bosses.grey_hunt";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["S.S.S", ".BBB.", "SB@BS", ".BBB.", "S.S.S"],
    key: &[('S', "minecraft:snow_block"), ('B', "minecraft:bone_block")],
    trigger: Trigger::Offering("minecraft:rabbit_foot", 2),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "wolf",
    title: "The Grey Alpha",
    description: "End the pack's endless hunt",
    icon: "minecraft:bone",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "The Grey Alpha",
        bar_color: "white",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The hunt is not over...",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "We found the Rift's power in the snow, and now we never tire.",
        text_color: "gray",
        size: 2.6,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Unending Hunt",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The pack can rest now, and the hunt is over.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Unending Hunt",
        rise_line: "The Rift opens, and the pack pours through it.",
        text_color: "gray",
        size: 2.6,
    },
];

// The Alpha's voice: growl, pant, the howl under everything, and the snap of jaws.
const CIRCLE_CUE: Cue = &[
    cue::layer(0, "entity.wolf.growl", 0.55, 2.6),
    cue::layer(2, "entity.wolf.step", 0.6, 2.2),
    cue::layer(10, "entity.wolf.howl", 0.75, 2.4),
    cue::layer(14, "entity.wolf.pant", 0.8, 2.2),
];
const BITE_CUE: Cue = &[
    cue::layer(0, "entity.wolf.growl", 0.6, 2.4),
    cue::layer(0, "entity.wolf.attack", 0.8, 2.2),
    cue::layer(3, "entity.wolf.pant", 0.9, 2.0),
    cue::layer(8, "entity.wolf.growl", 0.5, 2.4),
];
const HOWL_CUE: Cue = &[
    cue::layer(0, "entity.wolf.howl", 0.8, 2.8),
    cue::layer(0, "entity.wolf.growl", 0.6, 2.4),
    cue::layer(4, "entity.wolf.pant", 0.9, 2.0),
    cue::layer(14, "item.goat_horn.sound.4", 0.55, 2.4),
];
const POUNCE_CUE: Cue = &[
    cue::layer(0, "entity.wolf.growl", 0.6, 2.6),
    cue::layer(0, "entity.wolf.step", 0.55, 2.4),
    cue::layer(3, "entity.wolf.pant", 0.85, 2.2),
    cue::layer(10, "entity.wolf.howl", 0.7, 2.4),
];
const FRENZY_CUE: Cue = &[
    cue::layer(0, "entity.wolf.growl", 0.5, 2.6),
    cue::layer(0, "entity.wolf.step", 0.55, 2.4),
    cue::layer(6, "entity.wolf.attack", 0.85, 2.2),
    cue::layer(12, "entity.wolf.growl", 0.75, 2.4),
];

/// The brain's picker reads each move's weight and whether it is in the opening pool from
/// these entries; the moves themselves live in the kit below.
const ABILITIES: [Ability; 5] = [
    Ability {
        section: "pack_circle",
        shape: Shape::Gaze,
        cue: CIRCLE_CUE,
        item: "minecraft:bone",
        color: [0.62, 0.72, 0.85],
        damage: 12.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 6.5,
        count: 3,
        windup: 38,
        weight: 1.3,
        tease: true,
        early: true,
        sound: "minecraft:entity.wolf.growl",
        summon: None,
        effect: None,
    },
    Ability {
        section: "savage_bite",
        shape: Shape::Cleave,
        cue: BITE_CUE,
        item: "minecraft:bone",
        color: [0.99, 0.54, 0.23],
        damage: 14.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 5.25,
        count: 2,
        windup: 16,
        weight: 1.0,
        tease: true,
        early: true,
        sound: "minecraft:entity.wolf.attack",
        summon: None,
        effect: None,
    },
    Ability {
        section: "alpha_howl",
        shape: Shape::Nova,
        cue: HOWL_CUE,
        item: "minecraft:bone",
        color: [0.99, 0.54, 0.23],
        damage: 12.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 8.8,
        count: 2,
        windup: 24,
        weight: 0.9,
        tease: true,
        early: true,
        sound: "minecraft:entity.wolf.howl",
        summon: Some("minecraft:wolf"),
        effect: None,
    },
    Ability {
        section: "pounce",
        shape: Shape::Leap,
        cue: POUNCE_CUE,
        item: "minecraft:bone",
        color: [0.62, 0.72, 0.85],
        damage: 16.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.6,
        count: 1,
        windup: 22,
        weight: 1.1,
        tease: false,
        early: true,
        sound: "minecraft:entity.wolf.growl",
        summon: None,
        effect: None,
    },
    Ability {
        section: "frenzy",
        shape: Shape::Howl,
        cue: FRENZY_CUE,
        item: "minecraft:bone",
        color: [0.99, 0.54, 0.23],
        damage: 11.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 8.0,
        count: 1,
        windup: 25,
        weight: 1.0,
        tease: false,
        early: false,
        sound: "minecraft:entity.wolf.howl",
        summon: None,
        effect: None,
    },
];

pub struct WolfKit;
pub static KIT: WolfKit = WolfKit;

impl Kit for WolfKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rise::UnendingHunt::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(rite::pack_calls(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [
            pack_circle::CONFIG,
            savage_bite::CONFIG,
            alpha_howl::CONFIG,
            pounce::CONFIG,
            frenzy::CONFIG,
        ]
        .join("\n")
    }

    fn start(
        &self,
        index: usize,
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(pack_circle::PackCircle::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(savage_bite::SavageBite::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(alpha_howl::AlphaHowl::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(pounce::Pounce::start(cx, rng, focus)?)),
            4 => Some(Box::new(frenzy::Frenzy::start(cx, rng, focus, enraged)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Alpha::default())
    }
}

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Grey Alpha",
    marker: MARKER,
    reach: 40.0,
    first_cooldown: 46,
    fight_scale: 60.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 2.0,
    toughness: 0.0,
    knockback: 0.5,
    worn_below_half: false,
    advancement: &ADVANCEMENT,
    weapon: None,
    weapon_enchantments: &[],
    death_color: [0.78, 0.75, 0.66],
    death_item: "minecraft:bone",
    voice: "minecraft:entity.wolf.howl",
    cadence_rate_above: 1.0,
    cadence_rate_below: 1.35,
    kit: Some(&KIT),
};

// --- Presence: the Alpha's pack-light, its turn, its death --------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.wolf.howl", 0.55, 4.5),
    hit(0, "entity.wolf.growl", 0.6, 4.0),
    roll(4, "entity.wolf.step", 0.55, 3.0, 5, 3, 0.08),
    hit(14, "item.goat_horn.sound.5", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.wolf.hurt", 0.5, 5.0),
    hit(0, "entity.wolf.howl", 0.7, 4.5),
    roll(0, "entity.wolf.growl", 0.6, 3.5, 4, 4, 0.06),
    hit(18, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(22, "entity.generic.explode", 0.65, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.wolf.death", 0.5, 5.0),
    hit(0, "entity.wolf.howl", 0.7, 4.5),
    roll(2, "entity.wolf.whine", 0.7, 3.5, 3, 4, -0.06),
    hit(18, "item.goat_horn.sound.3", 0.6, 4.0),
];

const TURN_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:poof", 4), ("minecraft:crit", 3)],
    sound: "minecraft:entity.wolf.howl",
};
const DEATH_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:entity.wolf.death",
};

pub struct Alpha {
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    enraged: bool,
    turn_t: i32,
    turn_sound: Option<sound::Playing>,
    intro_sound: Option<sound::Playing>,
}

impl Default for Alpha {
    fn default() -> Self {
        Self {
            pieces: Vec::new(),
            spin: 0.0,
            tick: 0,
            enraged: false,
            turn_t: 0,
            turn_sound: None,
            intro_sound: None,
        }
    }
}

impl Alpha {
    fn ensure_pieces(&mut self, cx: &mut Ctx<'_>) {
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.6, 0.85]);
        for i in 0..3 {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            let at = [eyes[0] + width * 0.7 * a.cos(), eyes[1] + height * 0.4, eyes[2] + width * 0.7 * a.sin()];
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:bone"),
                at,
                [0.0, 0.0],
                Pose::sized(1.2),
                Style::glowing(if self.enraged { LOCKED as i32 } else { AIM as i32 }).glide(3),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place_pieces(&mut self, cx: &mut Ctx<'_>) {
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.6, 0.85]);
        let radius = width * 0.9;
        let lift = height * 0.6;
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.13) + i as f64 * 1.7).sin() * 0.08;
            let at = [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()];
            prop.glide(cx.host, at, Some([(a.to_degrees() as f32) + 90.0, 0.0]));
        }
    }
}

impl Presence for Alpha {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        self.ensure_pieces(cx);
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 6.5, 12, Look::dust(AIM, 1.4)).trail(Look::of(Pt::Poof)));
            stage::play(cx.host, cx.dimension, Column::new(ground, 8.0, 0.7, 8, 12, Look::dust(AIM, 1.2).spread(0.25, 0.4, 0.25).count(3)));
            stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 6.0, height: 6.0, rate: 4, ticks: 46, look: Look::of(Pt::Poof).count(2), t: 0 });
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.5), &DEATH_BLAST, ShowTier::Show);
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.tick += 1;
        self.ensure_pieces(cx);
        self.spin += if self.enraged { 0.22 } else { 0.11 };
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
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.1).spread(0.7, 0.1, 0.7).count(3), shape::up(at, 0.1), ShowTier::Ambient);
            look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.4, 0.4, 0.4).count(2), eyes, ShowTier::Ambient);
            if self.enraged {
                look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.3).spread(0.5, 0.6, 0.5).count(3), eyes, ShowTier::Ambient);
            }
        }
        if !self.enraged && mood.enraged {
            self.enraged = true;
            self.turn_t = 28;
            self.turn_sound = Some(sound::Playing::new(TURN));
            if let Some(at) = cx.position() {
                let ground = aim::ground(cx, at);
                stage::play(cx.host, cx.dimension, Vortex { center: shape::up(ground, 0.2), radius: 7.0, height: 4.0, ticks: 24, arms: 6, inward: true, look: Look::dust(LOCKED, 1.4).count(2), t: 0 });
            }
        }
        if let Some(playing) = &mut self.turn_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.turn_sound = None;
        }
        if self.turn_t > 0 {
            self.turn_t -= 1;
            if let Some(at) = cx.position() {
                let ground = aim::ground(cx, at);
                if self.turn_t % 3 == 0 {
                    let k = self.turn_t as f64 / 28.0;
                    let pts = shape::ring(shape::up(ground, 0.15), 6.5 * k + 0.6, 22, self.turn_t as f64 * 0.2);
                    look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.5), &pts, ShowTier::Danger);
                }
                if self.turn_t == 14 {
                    stage::play(cx.host, cx.dimension, Shockwave::new(ground, 7.0, 10, Look::dust(LOCKED, 1.5)).trail(Look::of(Pt::Poof)));
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.5), &TURN_BLAST, ShowTier::Show);
                }
            }
        }
    }

    fn enrage(&mut self, _cx: &mut Ctx<'_>, _t: i32, _rng: &mut Rng) {}

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.drain(..).enumerate() {
            if let Some(from) = prop.position(&*cx.host) {
                let a = i as f64 / n * std::f64::consts::TAU;
                Debris::fling(cx.host, cx.dimension, "minecraft:bone_block", from, [a.cos() * 0.1, 0.24, a.sin() * 0.1], ground[1], 0.24, rng);
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 0.8), DEATH));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 6.5, 12, Look::dust(AIM, 1.4)).trail(Look::of(Pt::Poof)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 10.0, 0.7, 10, 12, Look::dust(AIM, 1.3).spread(0.25, 0.4, 0.25).count(3)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 6.5, height: 7.0, rate: 5, ticks: 60, look: Look::of(Pt::Poof).count(2), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(ground, 0.5), &DEATH_BLAST, ShowTier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
        self.turn_sound = None;
        self.intro_sound = None;
    }
}
