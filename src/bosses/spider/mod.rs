//! The Silk Widow, a spider grown huge on souls caught in her web. A mini-boss in two phases:
//! its first shell (35% of the fight) is **The Silk Widow**, its second (65%) is **The
//! Soul-Weaver**.
//!
//! Her fight is the web: three silk anchors spun around her, strands between their tops, and
//! the bridges she climbs onto. **Web Bridges**: while she perches on the bridge between two
//! anchors, cut either supporting anchor (strike its hitbox at the base) and the bridge gives
//! way — she falls and is left stunned; leave it standing and she drops onto a marked circle.
//!
//! Around her web: Web Snare (a web patch that bursts, then tightens and roots), Silk Reel (a
//! wide silk lash in front of her that hooks and drags in whoever it catches; a shield facing
//! her turns it, and below half health she reels twice), Brood Sac (egg sacs that hatch cave
//! spiderlings below half health) and Web Burst (a close ring of silk that shoves away whoever
//! hugs her, below half health).
//!
//! Runs on the shared `common::neutral` brain (`Profile` + its own `common::kit::Kit`).
use mod_api::ServerHost;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::altar::{Altar, Trigger};
use crate::common::cue::{self, Cue};
use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier as ShowTier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Vortex};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::neutral::profile::{Ability, Profile, Shape};
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;

mod aim;
mod brood_sac;
mod pounce;
mod web;
mod web_burst;
mod web_line;
mod web_snare;
mod rite;
mod rise;

use aim::{AIM, LOCKED};

pub const KIND: &str = "minecraft:spider";
pub const NAME: &str = "spider";
pub const MARKER: &str = "just_another_bosses.the_widow";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["W...W", ".W.W.", "..@..", ".W.W.", "W...W"],
    key: &[('W', "minecraft:cobweb")],
    trigger: Trigger::Offering("minecraft:spider_eye", 4),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "spider",
    title: "The Silk Widow",
    description: "Free the souls caught in her web",
    icon: "minecraft:spider_eye",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "The Silk Widow",
        bar_color: "red",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "You cut one thread; the web holds.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The dead cannot pass on here, so I keep them in my web.",
        text_color: "dark_red",
        size: 3.44,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Soul-Weaver",
        bar_color: "purple",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The dead can finally leave my web.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Soul-Weaver",
        rise_line: "The Rift opens, and every soul in my web answers me.",
        text_color: "dark_purple",
        size: 3.44,
    },
];


// The Widow's own voice: silk pulled, thread snapped, chitin scraping, the hiss under it.
const WEB_LINE_CUE: Cue = &[
    cue::layer(0, "entity.spider.hiss", 0.55, 2.6),
    cue::layer(0, "block.cobweb.place", 0.65, 2.4),
    cue::layer(4, "entity.spider.step", 0.5, 2.4),
    cue::layer(10, "item.goat_horn.sound.2", 0.55, 2.4),
];
const SNARE_CUE: Cue = &[
    cue::layer(0, "entity.spider.hiss", 0.6, 2.4),
    cue::layer(2, "block.cobweb.place", 0.85, 2.2),
    cue::layer(8, "block.tripwire.click_on", 0.7, 2.0),
    cue::layer(14, "entity.spider.ambient", 0.65, 2.2),
];
const REEL_CUE: Cue = &[
    cue::layer(0, "entity.spider.step", 0.5, 2.6),
    cue::layer(2, "entity.spider.ambient", 0.55, 2.2),
    cue::layer(8, "entity.spider.hiss", 0.75, 2.2),
    cue::layer(14, "block.cobweb.place", 0.9, 1.8),
];
const BROOD_CUE: Cue = &[
    cue::layer(0, "entity.spider.death", 0.8, 2.4),
    cue::layer(3, "entity.spider.hiss", 0.9, 2.2),
    cue::layer(8, "block.cobweb.place", 0.8, 2.0),
    cue::layer(12, "item.goat_horn.sound.4", 0.55, 2.4),
];
const BURST_CUE: Cue = &[
    cue::layer(0, "entity.spider.hiss", 0.5, 2.6),
    cue::layer(0, "block.cobweb.place", 0.6, 2.4),
    cue::layer(6, "block.cobweb.break", 0.55, 2.4),
    cue::layer(14, "item.goat_horn.sound.1", 0.55, 2.4),
];

/// The brain's picker reads each move's weight and whether it is in the opening pool from
/// these entries; the moves themselves live in the kit below.
const ABILITIES: [Ability; 5] = [
    Ability {
        section: "web_line",
        shape: Shape::Spokes,
        cue: WEB_LINE_CUE,
        item: "minecraft:string",
        color: [0.81, 0.91, 0.86],
        damage: 18.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 5.4,
        count: 1,
        windup: 26,
        weight: 1.1,
        tease: true,
        early: true,
        sound: "minecraft:block.cobweb.place",
        summon: None,
        effect: None,
    },
    Ability {
        section: "web_snare",
        shape: Shape::Patch,
        cue: SNARE_CUE,
        item: "minecraft:cobweb",
        color: [0.81, 0.91, 0.86],
        damage: 10.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 5.8,
        count: 1,
        windup: 23,
        weight: 1.0,
        tease: true,
        early: true,
        sound: "minecraft:block.cobweb.place",
        summon: None,
        effect: Some("minecraft:slowness"),
    },
    Ability {
        section: "silk_reel",
        shape: Shape::Cross,
        cue: REEL_CUE,
        item: "minecraft:string",
        color: [0.81, 0.91, 0.86],
        damage: 16.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 5.4,
        count: 1,
        windup: 22,
        weight: 1.0,
        tease: true,
        early: true,
        sound: "minecraft:block.cobweb.place",
        summon: None,
        effect: None,
    },
    Ability {
        section: "brood_sac",
        shape: Shape::Swarm,
        cue: BROOD_CUE,
        item: "minecraft:fermented_spider_eye",
        color: [0.61, 1.0, 0.48],
        damage: 0.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 3.8,
        count: 3,
        windup: 26,
        weight: 1.1,
        tease: false,
        early: false,
        sound: "minecraft:entity.spider.hiss",
        summon: Some("minecraft:cave_spider"),
        effect: None,
    },
    Ability {
        section: "web_burst",
        shape: Shape::Nova,
        cue: BURST_CUE,
        item: "minecraft:string",
        color: [0.61, 1.0, 0.48],
        damage: 13.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 9.4,
        count: 1,
        windup: 20,
        weight: 1.1,
        tease: false,
        early: false,
        sound: "minecraft:block.cobweb.break",
        summon: None,
        effect: None,
    },
];

pub struct WidowKit;
pub static KIT: WidowKit = WidowKit;

impl Kit for WidowKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rise::SoulWeaver::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(rite::web_spins(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [
            web_line::CONFIG,
            web_snare::CONFIG,
            pounce::CONFIG,
            brood_sac::CONFIG,
            web_burst::CONFIG,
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
            0 => Some(Box::new(web_line::WebLine::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(web_snare::WebSnare::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(pounce::SilkReel::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(brood_sac::BroodSac::start(cx, rng, focus, enraged)?)),
            4 => Some(Box::new(web_burst::WebBurst::start(cx, rng, enraged)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Widow::default())
    }
}

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Silk Widow",
    marker: MARKER,
    reach: 42.0,
    first_cooldown: 46,
    fight_scale: 30.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 4.0,
    toughness: 1.0,
    knockback: 0.2,
    worn_below_half: false,
    advancement: &ADVANCEMENT,
    weapon: None,
    weapon_enchantments: &[],
    death_color: [0.81, 0.91, 0.86],
    death_item: "minecraft:string",
    voice: "minecraft:entity.spider.ambient",
    cadence_rate_above: 0.95,
    cadence_rate_below: 1.35,
    kit: Some(&KIT),
};

// --- Presence: the Widow's brood-light, its turn, its death ---------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.spider.ambient", 0.5, 4.5),
    hit(0, "block.cobweb.place", 0.55, 4.0),
    roll(4, "entity.spider.step", 0.5, 3.0, 5, 3, 0.08),
    hit(14, "item.goat_horn.sound.2", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.spider.hurt", 0.5, 5.0),
    hit(0, "entity.spider.death", 0.8, 4.0),
    roll(0, "block.cobweb.place", 0.55, 3.5, 6, 3, 0.08),
    hit(20, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(24, "entity.generic.explode", 0.6, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.spider.death", 0.5, 5.0),
    hit(0, "block.cobweb.break", 0.55, 4.5),
    roll(2, "entity.spider.step", 0.5, 3.5, 4, 3, -0.03),
    hit(20, "item.goat_horn.sound.3", 0.6, 4.0),
];

const TURN_BLAST: Blast = Blast {
    radius: 4.5,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:poof", 5), ("minecraft:cobweb", 2)],
    sound: "minecraft:entity.spider.hiss",
};
const DEATH_BLAST: Blast = Blast {
    radius: 3.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.cobweb.break",
};

pub struct Widow {
    owner: Option<u32>,
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    enraged: bool,
    turn_t: i32,
    turn_sound: Option<sound::Playing>,
    intro_sound: Option<sound::Playing>,
    voices: Voices,
}

impl Default for Widow {
    fn default() -> Self {
        Self {
            owner: None,
            pieces: Vec::new(),
            spin: 0.0,
            tick: 0,
            enraged: false,
            turn_t: 0,
            turn_sound: None,
            intro_sound: None,
            voices: Voices::default(),
        }
    }
}

impl Widow {
    fn ensure_pieces(&mut self, cx: &mut Ctx<'_>) {
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([1.4, 0.9]);
        for i in 0..3 {
            let r = width * 0.42;
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            let at = [eyes[0] + r * a.cos(), eyes[1] + height * 0.35, eyes[2] + r * a.sin()];
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:fermented_spider_eye"),
                at,
                [0.0, 0.0],
                Pose::sized(1.6),
                Style::glowing(if self.enraged { LOCKED as i32 } else { AIM as i32 }).glide(3),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place_pieces(&mut self, cx: &mut Ctx<'_>) {
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([1.4, 0.9]);
        let radius = width * 0.55;
        let lift = height * 0.6;
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.12) + i as f64 * 1.6).sin() * 0.12;
            prop.glide(cx.host, [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()], None);
        }
    }
}

impl Presence for Widow {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.owner = Some(cx.entity.id());
        web::ensure(cx);
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        self.ensure_pieces(cx);
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 8.0, 14, Look::dust(AIM, 1.4)).trail(Look::of(Pt::Poof)));
            stage::play(cx.host, cx.dimension, Column::new(ground, 9.0, 0.9, 8, 12, Look::dust(AIM, 1.2).spread(0.3, 0.4, 0.3).count(3)));
            stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 8.0, height: 7.0, rate: 4, ticks: 50, look: Look::of(Pt::Poof).count(2), t: 0 });
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.8), &DEATH_BLAST, ShowTier::Show);
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.owner = Some(cx.entity.id());
        self.tick += 1;
        web::ensure(cx);
        web::tick(cx, cx.entity.id(), self.tick);
        self.ensure_pieces(cx);
        self.spin += if self.enraged { 0.2 } else { 0.1 };
        if self.tick % 2 == 0 {
            self.place_pieces(cx);
        }
        if let Some(playing) = &mut self.intro_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.intro_sound = None;
        }
        self.voices.tick(cx.host, cx.level);
        // Its brood-glow and silk drift.
        if self.tick % 3 == 0
            && let (Some(at), Some(eyes)) = (cx.position(), cx.eyes())
        {
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.1).spread(0.9, 0.1, 0.9).count(3), shape::up(at, 0.15), ShowTier::Ambient);
            look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.5, 0.7, 0.5).count(2), eyes, ShowTier::Ambient);
            if self.enraged {
                look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.3).spread(0.6, 0.9, 0.6).count(3), eyes, ShowTier::Ambient);
            }
        }
        // Second wind at half health: the web flashes and she comes on faster.
        if !self.enraged && mood.enraged {
            self.enraged = true;
            self.turn_t = 28;
            self.turn_sound = Some(sound::Playing::new(TURN));
            if let Some(at) = cx.position() {
                let ground = aim::ground(cx, at);
                stage::play(cx.host, cx.dimension, Vortex { center: shape::up(ground, 0.2), radius: 8.0, height: 4.5, ticks: 26, arms: 6, inward: true, look: Look::dust(LOCKED, 1.4).count(2), t: 0 });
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
                    let pts = shape::ring(shape::up(ground, 0.2), 7.0 * k + 0.6, 24, self.turn_t as f64 * 0.2);
                    look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.5), &pts, ShowTier::Danger);
                }
                if self.turn_t == 14 {
                    stage::play(cx.host, cx.dimension, Shockwave::new(ground, 8.5, 12, Look::dust(LOCKED, 1.5)).trail(Look::of(Pt::Poof)));
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.8), &TURN_BLAST, ShowTier::Show);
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
                Debris::fling(cx.host, cx.dimension, "minecraft:cobweb", from, [a.cos() * 0.12, 0.24, a.sin() * 0.12], ground[1], 0.3, rng);
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 1.0), DEATH));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 8.0, 14, Look::dust(AIM, 1.4)).trail(Look::of(Pt::Poof)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 12.0, 0.9, 10, 14, Look::dust(AIM, 1.3).spread(0.3, 0.4, 0.3).count(3)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 8.0, height: 8.0, rate: 6, ticks: 70, look: Look::of(Pt::Poof).count(2), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(ground, 0.8), &DEATH_BLAST, ShowTier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
        if let Some(owner) = self.owner.take() {
            web::remove(owner, host);
        }
        self.turn_sound = None;
        self.intro_sound = None;
    }
}
