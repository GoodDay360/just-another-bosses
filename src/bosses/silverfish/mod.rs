//! The Infested Nest: a silverfish that is not one insect but a nest pretending to be. One phase.
//!
//! Its fight is hide-and-seek in the stone: **Stone Hide**. It merges into a cube of the local
//! stone and roots there, invisible, betraying itself only by crumbling grit, chitter and
//! tremors; break the block (or blast it out) to flush it and leave it dazed and open for a
//! long punish window. Around it: Skitter (a short cover-limited rush that any hit breaks to
//! daze it, a second one below half health), Crumble (the floor under the mark bursts, then
//! falls in a second time), Gnaw (three quick bites around it if you hug it) and, below half
//! health, Swarm (the brood answers out of the walls).
use mod_api::{Host, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::altar::{Altar, Trigger};
use crate::common::boss::{Attack, Boss, Ctx, Progress};
use crate::common::cine::budget::Tier as ShowTier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Spikes, Vortex};
use crate::common::cine::tell::Voices;
use crate::common::config;
use crate::common::phases::PhaseSpec;
use crate::common::rite::RiteSpec;
use crate::common::rng::Rng;
use crate::common::summoned::moves;
use crate::common::variant::{self, Brain, Variant, VariantSpec};

mod aim;
mod call;
mod crumble;
mod skitter;
mod gnaw;
mod stone_hide;
mod rite;

use aim::{AIM, LOCKED};

pub const KIND: &str = "minecraft:silverfish";
pub const NAME: &str = "silverfish";
pub const MARKER_TAG: &str = "just_another_bosses.silverfish";

const OWN_NAME: &str = "The Infested Nest";
const REACH: f64 = 32.0;
/// 50 x a silverfish's 8 HP = 400 effective HP: a small, quick boss, slightly lighter.
const FIGHT_SCALE: f64 = 50.0;

const INFESTED: &str = "minecraft:infested_stone_bricks";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["CMC", "M@M", "CMC"],
    key: &[('C', "minecraft:cracked_stone_bricks"), ('M', "minecraft:mossy_stone_bricks")],
    trigger: Trigger::Keystone("minecraft:chiseled_stone_bricks"),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "white",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The nest splits, and the stone begins to churn.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "This stone is full of silverfish, and they are all awake.",
        text_color: "dark_gray",
        size: 1.5,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Swarming Nest",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The nest is broken, and the stone is quiet again.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Swarming Nest",
        rise_line: "The Rift cracks the stone, and something answers from inside.",
        text_color: "dark_gray",
        size: 1.5,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "silverfish",
    title: "The Infested Nest",
    description: "Wake what the stone was hiding",
    icon: INFESTED,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: INFESTED,
    glow: 0x7A8070,
    sound: "minecraft:entity.silverfish.ambient",
    show: Some(rite::nest_stirs),
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 1.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 32,
    recovery_seconds: 1.0,
    base_armor: 6.0,
    base_toughness: 3.0,
    melee_damage: 13.0,
    knockback: 0.2,
    fire_resistance: false,
    icon: INFESTED,
    glow: 0x7A8070,
    transition_sound: "minecraft:entity.silverfish.ambient",
    death_sound: "minecraft:entity.silverfish.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Nest::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Infested Nest, a silverfish nest pretending to be one insect. Saved changes apply\n\
         # within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(stone_hide::CONFIG);
    text.push_str(crumble::CONFIG);
    text.push_str(skitter::CONFIG);
    text.push_str(gnaw::CONFIG);
    text.push_str(call::CONFIG);
    text
}

const ARRIVE: Score = &[
    hit(0, "entity.silverfish.ambient", 0.5, 4.5),
    hit(0, "block.stone.break", 0.55, 4.0),
    roll(4, "block.stone.place", 0.65, 3.0, 5, 3, 0.07),
    hit(14, "item.goat_horn.sound.1", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.silverfish.hurt", 0.5, 5.0),
    hit(0, "entity.silverfish.ambient", 0.45, 4.5),
    roll(0, "block.stone.hit", 0.6, 3.5, 6, 3, 0.08),
    hit(18, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(22, "entity.generic.explode", 0.65, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.silverfish.death", 0.5, 5.0),
    hit(0, "block.stone.break", 0.55, 4.5),
    roll(2, "block.gravel.break", 0.55, 3.5, 5, 3, -0.03),
    hit(18, "item.goat_horn.sound.3", 0.6, 4.0),
];

const TURN_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:poof", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.stone.break",
};
const DEATH_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.stone.break",
};

struct Settings {
    swarm: usize,
    swarm_cooldown: i32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            swarm: values.count("swarm.count", 5, 0, 10),
            swarm_cooldown: (values.ranged("swarm.cooldown_seconds", 15.0, 3.0, 120.0) * 20.0).round() as i32,
        }
    }
}

pub struct Nest {
    last: Option<u32>,
    adds: call::AddList,
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    enraged: bool,
    second_wind: bool,
    summon_in: i32,
    intro_sound: Option<sound::Playing>,
}

impl Nest {
    fn new() -> Self {
        Self {
            last: None,
            adds: call::AddList::default(),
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
            let pose = Pose::block_centred([0.2, 0.32, 0.2])
                .turned(shape::quat([0.0, 0.0, 1.0], 0.35))
                .turned(shape::quat([0.0, 1.0, 0.0], i as f32 * 2.1));
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:cobblestone"),
                eyes,
                [0.0, 0.0],
                pose,
                Style::glowing(if self.enraged { LOCKED as i32 } else { AIM as i32 }).glide(3),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place_pieces(&mut self, cx: &mut Ctx<'_>) {
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.4, 0.3]);
        let radius = width * 0.75;
        let lift = height * 0.55;
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.14) + i as f64 * 1.6).sin() * 0.07;
            prop.glide(cx.host, [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()], None);
        }
    }

    fn start_move(&self, choice: u8, cx: &mut Ctx<'_>, rng: &mut Rng, target: u32, low: bool) -> Option<Box<dyn Attack>> {
        match choice {
            0 => stone_hide::StoneHide::start(cx, rng).map(|a| Box::new(a) as Box<dyn Attack>),
            1 => crumble::Crumble::start(cx, rng, Some(target), low).map(|a| Box::new(a) as Box<dyn Attack>),
            2 => skitter::Skitter::start(cx, rng, Some(target), low).map(|a| Box::new(a) as Box<dyn Attack>),
            3 => gnaw::Gnaw::start(cx, rng, low).map(|a| Box::new(a) as Box<dyn Attack>),
            4 => {
                let settings = Settings::load();
                if settings.swarm == 0 {
                    return None;
                }
                call::Call::start(cx, rng, settings.swarm, self.adds.clone()).map(|a| Box::new(a) as Box<dyn Attack>)
            }
            _ => None,
        }
    }
}

impl Brain for Nest {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rite::StoneRemembers::new()))
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        if self.second_wind
            && let Some(attack) = SecondWind::start(cx, rng)
        {
            self.second_wind = false;
            return Some(Box::new(attack));
        }
        let target = cx.pick_target(rng, REACH, self.last)?;
        let target_id = target.id();
        self.last = Some(target_id);
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        let close = match (cx.position(), target.position(&*cx.host)) {
            (Some(me), Some(t)) => shape::flat_distance(me, t) <= aim::value("gnaw.radius", 3.4, 1.5, 8.0) + 1.5,
            _ => false,
        };
        let settings = Settings::load();
        let swarm_ready = phase > 0 && settings.swarm > 0 && self.summon_in <= 0 && !self.has_adds(cx);
        let roll = rng.unit();
        let mut choice: u8 = if phase == 0 {
            // Phase 1: hide, crumble and gnaw only.
            if roll < 0.36 {
                0
            } else if roll < 0.68 {
                1
            } else {
                3
            }
        } else if !low {
            if roll < 0.34 {
                0
            } else if roll < 0.60 {
                1
            } else if roll < 0.88 {
                2
            } else {
                3
            }
        } else if roll < 0.22 {
            0
        } else if roll < 0.42 {
            1
        } else if roll < 0.62 {
            2
        } else if roll < 0.76 {
            3
        } else {
            4
        };
        if choice == 3 && !close {
            choice = if low && swarm_ready { 4 } else if phase > 0 { 2 } else { 1 };
        }
        if choice == 4 && !swarm_ready {
            choice = 1;
        }
        if choice == 4 {
            self.summon_in = settings.swarm_cooldown;
        }
        if let Some(attack) = self.start_move(choice, cx, rng, target_id, low) {
            return Some(attack);
        }
        let fallbacks: &[u8] = if phase == 0 { &[1, 0, 3] } else { &[2, 1, 0, 3] };
        for &fallback in fallbacks {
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
        if self.summon_in > 0 {
            self.summon_in -= 1;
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
            look::puff(cx.host, cx.level, &Look::block("minecraft:stone").spread(0.4, 0.1, 0.4).count(2), shape::up(at, 0.1), ShowTier::Ambient);
            look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.3, 0.4, 0.3).count(2), eyes, ShowTier::Ambient);
            if self.enraged {
                look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.2).spread(0.4, 0.5, 0.4).count(3), eyes, ShowTier::Ambient);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 5.5, 12, Look::block("minecraft:stone")).trail(Look::of(Pt::Poof)));
            stage::play(cx.host, cx.dimension, Column::new(ground, 7.0, 0.6, 8, 10, Look::block("minecraft:stone").spread(0.25, 0.4, 0.25).count(3)));
            stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 5.0, height: 5.0, rate: 4, ticks: 40, look: Look::block("minecraft:stone").count(2), t: 0 });
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.4), &DEATH_BLAST, ShowTier::Show);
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
        let mut rng = Rng::new(self.tick as u64 + 13);
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.drain(..).enumerate() {
            if let Some(from) = prop.position(&*cx.host) {
                let a = i as f64 / n * std::f64::consts::TAU;
                Debris::fling(cx.host, cx.dimension, "minecraft:cobblestone", from, [a.cos() * 0.1, 0.24, a.sin() * 0.1], ground[1], 0.22, &mut rng);
            }
            prop.remove(cx.host);
        }
        Debris::burst(cx.host, cx.dimension, "minecraft:stone", shape::up(ground, 0.4), 8, 0.55, 0.28, &mut rng);
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 0.6), DEATH));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 5.5, 12, Look::block("minecraft:stone")).trail(Look::of(Pt::Poof)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 9.0, 0.6, 10, 12, Look::block("minecraft:stone").spread(0.25, 0.4, 0.25).count(3)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 6.0, height: 6.0, rate: 5, ticks: 60, look: Look::block("minecraft:stone").count(2), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(ground, 0.4), &DEATH_BLAST, ShowTier::Show);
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

/// The Nest's second wind: the stone cracks and it comes on faster. No damage.
struct SecondWind {
    at: P,
    t: i32,
    voices: Voices,
}

impl SecondWind {
    fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let at = aim::ground(cx, cx.position()?);
        let mut voices = Voices::default();
        voices.play(shape::up(at, 0.6), TURN);
        let _ = rng;
        Some(Self { at, t: 0, voices })
    }
}

impl Attack for SecondWind {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.t += 1;
        if let Some(me) = cx.position() {
            self.at = aim::ground(cx, me);
        }
        let at = self.at;
        if self.t == 1 {
            stage::play(cx.host, cx.dimension, Vortex { center: shape::up(at, 0.15), radius: 6.0, height: 3.0, ticks: 24, arms: 6, inward: true, look: Look::block("minecraft:stone").count(2), t: 0 });
        }
        if self.t < 24 && self.t % 3 == 0 {
            let k = self.t as f64 / 24.0;
            let pts = shape::ring(shape::up(at, 0.14), 5.5 * (1.0 - k) + 0.5, 20, self.t as f64 * 0.2);
            look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.5), &pts, ShowTier::Danger);
        }
        if self.t == 25 {
            let ring = shape::ring(shape::up(at, 0.0), 2.6, 8, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:cobblestone", &ring, 1.8, 0.6, 2, 18, 8, rng);
            Debris::burst(cx.host, cx.dimension, "minecraft:stone", shape::up(at, 0.4), 8, 0.6, 0.3, rng);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 6.5, 10, Look::block("minecraft:stone")).trail(Look::of(Pt::Poof)));
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.4), &TURN_BLAST, ShowTier::Show);
        }
        self.voices.tick(cx.host, cx.level);
        if self.t >= 44 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
