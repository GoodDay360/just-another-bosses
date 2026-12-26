//! The Deep Stalker, a cave spider of an old mineshaft grown strong on the Rift's leak. A
//! mini-boss in two phases: its first shell (35% of the fight) is **The Deep Stalker**, its
//! second (65%) is **The Brood-Mother Below**.
//!
//! Its fight is venom: **Venom Brood**. Venom Bite (a quick fang arc), Venom Spray (a cone of
//! venom) and Ceiling Drop (a drop from a silk thread overhead) all bite venom into the player.
//! Venom charges show as a green halo and Weakness icon; at full charge they burst for a Soul
//! hit. Milk clears venom, and the charges fade with time. Below half health it hangs
//! **Egg Sacs** overhead on threads — break them before they hatch, or their venom falls on the
//! circle below and cave spiderlings crawl out — and lays a **Toxic Veil**, a lingering mist
//! that keeps biting whoever stands in it.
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

mod aim;
mod ceiling_drop;
mod egg_sacs;
mod toxic_veil;
mod venom;
mod venom_bite;
mod venom_spray;
mod rite;
mod rise;

use aim::{AIM, LOCKED};

pub const KIND: &str = "minecraft:cave_spider";
pub const NAME: &str = "cave_spider";
pub const MARKER: &str = "just_another_bosses.deep_brood";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["FPF", "...", ".@.", "...", "FPF"],
    key: &[('F', "minecraft:oak_fence"), ('P', "minecraft:oak_planks")],
    trigger: Trigger::Offering("minecraft:fermented_spider_eye", 3),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "cave_spider",
    title: "The Deep Stalker",
    description: "Silence the spider in the deep shaft",
    icon: "minecraft:fermented_spider_eye",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "The Deep Stalker",
        bar_color: "green",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "One stalker falls; the nest stirs.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The miners died down here, and my venom carries what they left behind.",
        text_color: "dark_green",
        size: 2.25,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Brood-Mother Below",
        bar_color: "yellow",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The mine is quiet again.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Brood-Mother Below",
        rise_line: "The Rift opens, and every egg in the shaft answers.",
        text_color: "dark_green",
        size: 2.25,
    },
];

// The Stalker's own voice: chitin on stone, the hiss under it, the wet click of fangs.
const BITE_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.ambient", 0.65, 2.4),
    cue::layer(0, "entity.spider.hiss", 1.0, 2.2),
    cue::layer(3, "entity.spider.step", 0.55, 2.0),
    cue::layer(8, "entity.player.attack.strong", 1.3, 1.8),
];
const SPRAY_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.ambient", 0.55, 2.6),
    cue::layer(0, "entity.spider.hiss", 0.9, 2.4),
    cue::layer(3, "block.cobweb.place", 0.8, 2.0),
    cue::layer(12, "item.goat_horn.sound.3", 0.55, 2.4),
];
const DROP_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.ambient", 0.55, 2.6),
    cue::layer(0, "entity.spider.step", 0.55, 2.2),
    cue::layer(2, "block.cobweb.place", 0.8, 2.0),
    cue::layer(10, "entity.spider.hiss", 0.85, 2.2),
];
const SACS_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.ambient", 0.6, 2.6),
    cue::layer(0, "block.cobweb.place", 0.6, 2.2),
    cue::layer(4, "block.tripwire.attach", 0.7, 2.0),
    cue::layer(16, "item.goat_horn.sound.6", 0.55, 2.4),
];
const VEIL_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.ambient", 0.55, 2.6),
    cue::layer(0, "entity.spider.hiss", 0.75, 2.4),
    cue::layer(4, "block.cobweb.place", 0.75, 2.0),
    cue::layer(14, "item.goat_horn.sound.5", 0.55, 2.4),
];

/// The brain's picker reads each move's weight and whether it is in the opening pool from
/// these entries; the moves themselves live in the kit below.
const ABILITIES: [Ability; 5] = [
    Ability {
        section: "venom_bite",
        shape: Shape::Cleave,
        cue: BITE_CUE,
        item: "minecraft:spider_eye",
        color: [0.25, 0.65, 0.63],
        damage: 15.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 5.75,
        count: 1,
        windup: 16,
        weight: 1.0,
        tease: true,
        early: true,
        sound: "minecraft:entity.cave_spider.ambient",
        summon: None,
        effect: Some("minecraft:poison"),
    },
    Ability {
        section: "venom_spray",
        shape: Shape::Cone,
        cue: SPRAY_CUE,
        item: "minecraft:spider_eye",
        color: [0.25, 0.65, 0.63],
        damage: 10.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 10.0,
        count: 1,
        windup: 23,
        weight: 1.1,
        tease: true,
        early: true,
        sound: "minecraft:entity.spider.hiss",
        summon: None,
        effect: Some("minecraft:poison"),
    },
    Ability {
        section: "ceiling_drop",
        shape: Shape::Ambush,
        cue: DROP_CUE,
        item: "minecraft:cobweb",
        color: [0.25, 0.65, 0.63],
        damage: 16.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 4.25,
        count: 1,
        windup: 24,
        weight: 1.0,
        tease: true,
        early: true,
        sound: "minecraft:entity.cave_spider.ambient",
        summon: None,
        effect: None,
    },
    Ability {
        section: "egg_sacs",
        shape: Shape::Drop,
        cue: SACS_CUE,
        item: "minecraft:spider_eye",
        color: [0.78, 0.95, 0.35],
        damage: 8.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 3.75,
        count: 3,
        windup: 50,
        weight: 1.1,
        tease: false,
        early: false,
        sound: "minecraft:entity.spider.death",
        summon: Some("minecraft:cave_spider"),
        effect: None,
    },
    Ability {
        section: "toxic_veil",
        shape: Shape::Hex,
        cue: VEIL_CUE,
        item: "minecraft:fermented_spider_eye",
        color: [0.25, 0.65, 0.63],
        damage: 9.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 5.25,
        count: 1,
        windup: 27,
        weight: 1.0,
        tease: false,
        early: false,
        sound: "minecraft:entity.spider.death",
        summon: None,
        effect: Some("minecraft:poison"),
    },
];

pub struct StalkerKit;
pub static KIT: StalkerKit = StalkerKit;

impl Kit for StalkerKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rise::BroodMother::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(rite::nest_wakes(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [
            venom_bite::CONFIG,
            venom_spray::CONFIG,
            ceiling_drop::CONFIG,
            egg_sacs::CONFIG,
            toxic_veil::CONFIG,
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
            0 => Some(Box::new(venom_bite::VenomBite::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(venom_spray::VenomSpray::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(ceiling_drop::CeilingDrop::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(egg_sacs::EggSacs::start(cx, rng, focus, enraged)?)),
            4 => Some(Box::new(toxic_veil::ToxicVeil::start(cx, rng, focus, enraged)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Stalker::default())
    }
}

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Deep Stalker",
    marker: MARKER,
    reach: 40.0,
    first_cooldown: 46,
    fight_scale: 40.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 4.0,
    toughness: 1.0,
    knockback: 0.1,
    worn_below_half: false,
    advancement: &ADVANCEMENT,
    weapon: None,
    weapon_enchantments: &[],
    death_color: [0.25, 0.65, 0.63],
    death_item: "minecraft:spider_eye",
    voice: "minecraft:entity.cave_spider.ambient",
    cadence_rate_above: 1.0,
    cadence_rate_below: 1.4,
    kit: Some(&KIT),
};

// --- Presence: the Stalker's venom glow, its turn, its death --------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.cave_spider.ambient", 0.5, 4.5),
    hit(0, "block.cobweb.place", 0.6, 3.5),
    roll(4, "entity.spider.step", 0.55, 3.0, 5, 3, 0.08),
    hit(14, "item.goat_horn.sound.1", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.cave_spider.hurt", 0.5, 5.0),
    hit(0, "entity.spider.hiss", 0.6, 4.5),
    roll(0, "block.cobweb.place", 0.6, 3.5, 5, 3, 0.08),
    hit(18, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(22, "entity.generic.explode", 0.65, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.cave_spider.death", 0.55, 5.0),
    hit(0, "entity.spider.death", 0.6, 4.5),
    roll(2, "entity.spider.step", 0.55, 3.5, 4, 3, -0.03),
    hit(18, "item.goat_horn.sound.3", 0.6, 4.0),
];

const TURN_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:poof", 4), ("minecraft:spore_blossom_air", 3)],
    sound: "minecraft:entity.spider.hiss",
};
const DEATH_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.cobweb.break",
};

pub struct Stalker {
    owner: Option<u32>,
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    enraged: bool,
    turn_t: i32,
    turn_sound: Option<sound::Playing>,
    intro_sound: Option<sound::Playing>,
}

impl Default for Stalker {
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
        }
    }
}

impl Stalker {
    fn ensure_pieces(&mut self, cx: &mut Ctx<'_>) {
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.7, 0.5]);
        for i in 0..2 {
            let a = i as f64 * std::f64::consts::PI;
            let at = [eyes[0] + width * 0.5 * a.cos(), eyes[1] + height * 0.4, eyes[2] + width * 0.5 * a.sin()];
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:spider_eye"),
                at,
                [0.0, 0.0],
                Pose::sized(1.1),
                Style::glowing(if self.enraged { LOCKED as i32 } else { AIM as i32 }).glide(3),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place_pieces(&mut self, cx: &mut Ctx<'_>) {
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.7, 0.5]);
        let radius = width * 0.62;
        let lift = height * 0.55;
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.13) + i as f64 * 1.6).sin() * 0.08;
            prop.glide(cx.host, [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()], None);
        }
    }
}

impl Presence for Stalker {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.owner = Some(cx.entity.id());
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        self.ensure_pieces(cx);
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 6.0, 12, Look::dust(AIM, 1.4)).trail(Look::of(Pt::Poof)));
            stage::play(cx.host, cx.dimension, Column::new(ground, 8.0, 0.7, 8, 12, Look::of(Pt::SporeAir).spread(0.25, 0.4, 0.25).count(3)));
            stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 6.0, height: 6.0, rate: 4, ticks: 46, look: Look::of(Pt::SporeAir).count(2), t: 0 });
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.6), &DEATH_BLAST, ShowTier::Show);
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        let owner = cx.entity.id();
        self.owner = Some(owner);
        self.tick += 1;
        // Venom Brood: the meters on the players this Stalker has bitten.
        venom::tick(cx, owner);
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
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.1).spread(0.7, 0.1, 0.7).count(3), shape::up(at, 0.15), ShowTier::Ambient);
            look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(0.4, 0.5, 0.4).count(2), eyes, ShowTier::Ambient);
            if self.enraged {
                look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.3).spread(0.5, 0.7, 0.5).count(3), eyes, ShowTier::Ambient);
            }
        }
        if !self.enraged && mood.enraged {
            self.enraged = true;
            self.turn_t = 28;
            self.turn_sound = Some(sound::Playing::new(TURN));
            if let Some(at) = cx.position() {
                let ground = aim::ground(cx, at);
                stage::play(cx.host, cx.dimension, Vortex { center: shape::up(ground, 0.2), radius: 7.0, height: 4.0, ticks: 24, arms: 6, inward: true, look: Look::of(Pt::SporeAir).count(2), t: 0 });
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
                    let pts = shape::ring(shape::up(ground, 0.2), 6.0 * k + 0.6, 22, self.turn_t as f64 * 0.2);
                    look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.5), &pts, ShowTier::Danger);
                }
                if self.turn_t == 14 {
                    stage::play(cx.host, cx.dimension, Shockwave::new(ground, 7.0, 10, Look::dust(LOCKED, 1.5)).trail(Look::of(Pt::SporeAir)));
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.6), &TURN_BLAST, ShowTier::Show);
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
                Debris::fling(cx.host, cx.dimension, "minecraft:cobweb", from, [a.cos() * 0.1, 0.24, a.sin() * 0.1], ground[1], 0.26, rng);
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 0.8), DEATH));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 6.5, 12, Look::dust(AIM, 1.4)).trail(Look::of(Pt::Poof)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 10.0, 0.7, 10, 12, Look::of(Pt::SporeAir).spread(0.25, 0.4, 0.25).count(3)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 7.0, height: 7.0, rate: 5, ticks: 60, look: Look::of(Pt::SporeAir).count(2), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(ground, 0.6), &DEATH_BLAST, ShowTier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
        if let Some(owner) = self.owner.take() {
            venom::clean(owner, host);
        }
        self.turn_sound = None;
        self.intro_sound = None;
    }
}
