//! The Sentence: once in each phase, at two-thirds health, the Last Vindicator halts and reads
//! the house's sentence from three hovering writs. Until every writ is struck down he cannot be
//! hurt; each writ is a paper seal with its own hitbox (`common::strikes`). Breaking all three
//! drops him into a long, open reel — the fight's biggest window.
//!
//! Fair by design: the writs glow crimson and hover at sword height around him, each ring draws
//! its own circle on the ground, and nothing here hurts the players. A sentence left standing
//! burns out on its own after a while so a fight can never stall.
use mod_api::{ActiveEffect, ServerHost, Tag};

use crate::FX_TAG;
use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::stage;
use crate::common::damage::Kind;
use crate::common::strike::Blow;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::fx;
use crate::common::magic;
use crate::common::rng::Rng;
use crate::common::strikes;

use super::shared;

const CRIMSON: u32 = 0xA84030;
const PALE: u32 = 0xFFE2C8;

const SEALS: usize = 3;
const RING: f64 = 4.3;
const HOVER: f64 = 1.35;
const HITBOX: (f32, f32) = (1.0, 1.0);
/// Longest a sentence holds before it burns out (16 s).
const MAX_CHANNEL: i32 = 320;
/// The open reel once the sentence is broken (or burns out).
const REEL: i32 = 64;
const REEL_BURNT: i32 = 30;

struct Writ {
    at: P,
    prop: Option<Prop>,
    hitbox: Option<u32>,
    broken: bool,
}

pub struct Sentence {
    writs: Vec<Writ>,
    reel: Option<i32>,
    frame: i32,
}

impl Sentence {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let boss = cx.position()?;
        let turn = rng.unit();
        let mut writs = Vec::new();
        for i in 0..SEALS {
            let a = turn + i as f64 / SEALS as f64 * std::f64::consts::TAU;
            let foot = [boss[0] + a.cos() * RING, boss[1], boss[2] + a.sin() * RING];
            let at = shape::up(foot, HOVER);
            let pose = Pose::sized(1.25).turned(shape::quat([0.0, 1.0, 0.0], a as f32));
            let prop = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:paper"),
                at,
                [0.0, 0.0],
                pose,
                Style::glowing(CRIMSON as i32).glide(4),
            );
            let hitbox = summon_hitbox(cx, [foot[0], foot[1] + HOVER, foot[2]]);
            writs.push(Writ {
                at,
                prop,
                hitbox,
                broken: false,
            });
        }
        if let Some(particles) = fx::particles() {
            for w in &writs {
                fx::burst(cx.host, cx.level, particles.crit, w.at, [0.3, 0.5, 0.3], 0.04, 10);
            }
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.bell.resonate",
            shape::up(boss, 1.6),
            4.0,
            0.6,
        );
        let style = magic::style("vindicator");
        let ground = magic::ground(boss, 0.06);
        crate::common::cine::stage::play(
            cx.host,
            cx.dimension,
            magic::MagicCircle::new(ground, style, 130).with_sound().sized(magic::radius("vindicator")),
        );
        crate::common::cine::stage::play(
            cx.host,
            cx.dimension,
            magic::Sigil::new(ground, style, 130, magic::radius("vindicator")),
        );
        Some(Self {
            writs,
            reel: None,
            frame: 0,
        })
    }

    fn intact(&self) -> bool {
        self.writs.iter().any(|w| !w.broken)
    }

    fn drop_writ(&mut self, host: &mut dyn ServerHost, index: usize) {
        let w = &mut self.writs[index];
        if let Some(prop) = w.prop.take() {
            prop.remove(host);
        }
        if let Some(id) = w.hitbox.take() {
            strikes::forget(id);
            fx::discard_helper(host, id);
        }
        w.broken = true;
    }

    fn clear_all(&mut self, host: &mut dyn ServerHost) {
        for index in 0..self.writs.len() {
            if !self.writs[index].broken {
                self.drop_writ(host, index);
            }
        }
    }
}

fn summon_hitbox(cx: &mut Ctx<'_>, at: P) -> Option<u32> {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("width", fx::float(HITBOX.0)),
        ("height", fx::float(HITBOX.1)),
        ("response", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(FX_TAG)])),
    ]) else {
        return None;
    };
    let foot = shape::up(at, -f64::from(HITBOX.1) / 2.0);
    let id = fx::summon_helper(cx.host, cx.dimension, "minecraft:interaction", foot, nbt)?;
    strikes::watch(id);
    Some(id)
}

impl Attack for Sentence {
    fn shields(&self) -> bool {
        self.reel.is_none() && self.intact()
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.frame += 1;
        if let Some(left) = self.reel {
            let left = left - 1;
            if left <= 0 {
                return Progress::Done;
            }
            self.reel = Some(left);
            if self.frame % 4 == 0
                && let Some(at) = cx.position()
            {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(PALE, 1.4).spread(0.7, 0.9, 0.7).speed(0.05).count(5),
                    shape::up(at, 1.8),
                    Tier::Show,
                );
            }
            return Progress::Running;
        }
        // Read the hits on the writs.
        let mut newly_broken = false;
        for index in 0..self.writs.len() {
            if self.writs[index].broken {
                continue;
            }
            let Some(id) = self.writs[index].hitbox else { continue };
            if !strikes::take(id) {
                continue;
            }
            let at = self.writs[index].at;
            self.drop_writ(cx.host, index);
            newly_broken = true;
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Crit).spread(0.7, 0.8, 0.7).speed(0.1).count(16),
                at,
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(PALE, 1.5).spread(0.7, 0.8, 0.7).count(14),
                at,
                Tier::Show,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.bell.resonate",
                at,
                3.5,
                1.25,
            );
        }
        if !self.intact() {
            // The sentence breaks: he reels, wide open.
            self.reel = Some(REEL);
            if let Some(at) = cx.position() {
                magic::cast_sound(cx.host, cx.dimension, at);
                fx::sound(cx.host, cx.level, "minecraft:block.anvil.land", shape::up(at, 1.4), 4.5, 0.55);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(CRIMSON, 1.6).spread(1.2, 1.4, 1.2).speed(0.1).count(26),
                    shape::up(at, 1.6),
                    Tier::Show,
                );
            }
            return Progress::Running;
        }
        // Left unbroken too long, the sentence is carried out: a soul blast throws back everyone
        // near him, the House's justice knits his wounds (12% health) and he hastens; no reel.
        if self.frame >= MAX_CHANNEL {
            self.clear_all(cx.host);
            self.reel = Some(REEL_BURNT / 2);
            if let Some(at) = cx.position() {
                let blow = Blow::new(9.0, Kind::Soul);
                let (landed, _blocked) = shared::disc_hit(cx, at, 8.0, 4.0, blow);
                let max = cx.living.max_health(&*cx.host).unwrap_or(20.0);
                cx.living.heal(cx.host, max * 0.12);
                if let Some(key) = cx.host.effect_key("minecraft:speed") {
                    cx.living.add_effect(
                        cx.host,
                        &ActiveEffect::new(key, 120, 1, true, true, true),
                    );
                }
                let burst = shape::up(at, 1.4);
                look::puff(cx.host, cx.level, &Look::of(Pt::Crit).spread(1.3, 1.3, 1.3).speed(0.16).count(36), burst, Tier::Show);
                look::puff(cx.host, cx.level, &Look::dust(PALE, 1.7).spread(1.4, 1.3, 1.4).count(32), burst, Tier::Show);
                look::puff(cx.host, cx.level, &Look::dust(CRIMSON, 1.6).spread(1.4, 1.3, 1.4).count(28), burst, Tier::Show);
                stage::play(cx.host, cx.dimension, stage::Shockwave::new(shape::up(at, 0.1), 8.0, 22, Look::dust(PALE, 1.5)));
                magic::cast_sound(cx.host, cx.dimension, at);
                fx::sound(cx.host, cx.level, "minecraft:entity.vindicator.celebrate", burst, 4.5, 0.7);
                if landed {
                    fx::sound(cx.host, cx.level, "minecraft:block.anvil.land", burst, 4.0, 0.6);
                }
            }
            return Progress::Running;
        }
        // Its last 30 ticks: the verdict ring warns that the sentence is closing.
        if self.frame + 30 >= MAX_CHANNEL && self.frame % 5 == 0
            && let Some(at) = cx.position()
        {
            let k = (MAX_CHANNEL - self.frame) as f64 / 30.0;
            let ring = shape::ring(shape::up(at, 0.12), 8.0 * k, 36, self.frame as f64 * 0.12);
            look::draw(cx.host, cx.level, &Look::dust(PALE, 1.5), &ring, Tier::Danger);
            fx::sound(cx.host, cx.level, "minecraft:block.bell.resonate", shape::up(at, 1.5), 3.0, 0.9);
        }
        // The writs hover and mark their ground under the verdict circle.
        let _ = newly_broken;
        if let Some(at) = cx.position() {
            let style = magic::style("vindicator");
            magic::draw(
                cx.host,
                cx.level,
                magic::ground(at, 0.06),
                style,
                magic::radius("vindicator"),
                self.frame,
                MAX_CHANNEL,
            );
        }
        for w in &self.writs {
            if w.broken {
                continue;
            }
            if self.frame % 2 == 0
                && let Some(prop) = &w.prop
            {
                let bob = (self.frame as f64 * 0.16 + w.at[0]).sin() * 0.08;
                prop.glide(cx.host, shape::up(w.at, bob), Some([self.frame as f32 * 8.0, 0.0]));
                let ring = shape::ring(shape::up(w.at, -HOVER + 0.12), 1.05, 16, self.frame as f64 * 0.06);
                look::draw(cx.host, cx.level, &Look::dust(CRIMSON, 1.3), &ring, Tier::Danger);
            }
        }
        if self.frame % 20 == 0 {
            let at = cx.position().unwrap_or([0.0; 3]);
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.bell.resonate",
                at,
                2.5,
                0.45,
            );
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.clear_all(host);
    }
}
