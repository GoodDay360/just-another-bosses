//! Golden Hook: the Gilded Warden plants his feet and lashes a golden chain out to a marked
//! circle at his target, then yanks everyone caught in it straight to his axe.
//!
//! The circle tracks the target until it locks; a thin chain of gold motes runs from him to it.
//! When it locks, everyone inside takes physical damage (a raised shield facing him turns it,
//! and the pull with it) and is dragged toward him — into reach of Axe Cyclone and Crown Guard.
//! Below half health, a second hook follows the first (sometimes). After it reels the chain in,
//! he takes a moment to recover: the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[golden_hook]
# Golden Hook: a chain lashes out to a marked circle and drags everyone in it toward the Warden.
# Physical, blockable: a shield facing him turns both the blow and the pull.
range = 32.0
damage = 11.0
radius = 2.6
wind_up_ticks = 16
wind_up_jitter = 4
# Chance the locked circle is held 10 to 20 more ticks before the chain lashes.
hold_chance = 0.35
# How hard caught players are dragged toward the Warden, and how much they are lifted.
pull = 1.3
lift = 0.2
# Below half health: chance a second hook follows the first.
second_chance = 0.45
";

struct Settings {
    damage: f32,
    radius: f64,
    wind: i32,
    jitter: i32,
    hold: f64,
    pull: f64,
    lift: f64,
    second: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("golden_hook.damage", 11.0, 0.0, 1000.0) as f32,
            radius: v.ranged("golden_hook.radius", 2.6, 0.8, 8.0),
            wind: v.ranged("golden_hook.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            jitter: v.ranged("golden_hook.wind_up_jitter", 4.0, 0.0, 100.0) as i32,
            hold: v.ranged("golden_hook.hold_chance", 0.35, 0.0, 1.0),
            pull: v.ranged("golden_hook.pull", 1.3, 0.0, 6.0),
            lift: v.ranged("golden_hook.lift", 0.2, 0.0, 2.0),
            second: v.ranged("golden_hook.second_chance", 0.45, 0.0, 1.0),
        }
    }
}

const AFTER: i32 = 6;

const CUE: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.55, 4.2),
    roll(1, "block.chain.place", 0.7, 3.0, 6, 4, 0.08),
    hit(10, "item.goat_horn.sound.5", 0.55, 4.0),
];
const YANK: Score = &[
    hit(0, "block.chain.break", 0.85, 3.5),
    hit(1, "item.trident.riptide_2", 0.6, 4.0),
];
const SNAP: Score = &[
    hit(0, "block.chain.break", 0.6, 4.0),
    hit(2, "item.shield.block", 0.8, 2.5),
];

const HOOK_BLAST: Blast = Blast {
    radius: 2.6,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:enchanted_hit", 3), ("minecraft:poof", 2), ("minecraft:large_smoke", 1)],
    sound: "minecraft:block.chain.break",
};

pub struct GoldenHook {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    at: P,
    left: i32,
    stopped: bool,
    done_second: bool,
    after: i32,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl GoldenHook {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let at = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let left = tell::windup(rng, settings.wind, settings.jitter, settings.hold).max(LOCK + 2);
        let mut hook = Self {
            settings,
            k,
            focus,
            enraged,
            at,
            left,
            stopped: false,
            done_second: false,
            after: 0,
            sound: Vec::new(),
            tick: 0,
        };
        hook.sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(hook)
    }

    fn radius(&self) -> f64 {
        self.settings.radius * self.k
    }

    fn telegraph(&self, cx: &mut Ctx<'_>, me: P, locked: bool) {
        let mut pts = hit::disc_points(self.at, self.radius());
        let chain = shape::line(shape::up(me, 0.25), shape::up(self.at, 0.2), 12);
        pts.extend(chain);
        hit::danger(cx, &pts, locked);
    }

    fn lash(&mut self, cx: &mut Ctx<'_>) {
        let Some(me) = cx.position() else { return };
        let k = self.k;
        let radius = self.radius();
        let height = 2.8 * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical);
        let mut caught = 0usize;
        for (entity, pos) in strike::within(cx, self.at, radius, height) {
            if strike::land(cx, entity, me, blow, None) {
                caught += 1;
                let dir = shape::flat_dir(pos, me);
                entity.push(
                    cx.host,
                    [dir[0] * self.settings.pull, self.settings.lift, dir[1] * self.settings.pull],
                );
                hit::hit_sparks(cx, pos);
            }
        }
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.at, 0.5), &HOOK_BLAST, Tier::Show);
        stage::play(cx.host, cx.dimension, Shockwave::new(self.at, radius + 2.0, 10, hit::AIM));
        look::puff(
            cx.host,
            cx.level,
            &look::Look::of(Pt::EnchantedHit).spread(radius * 0.5, 0.4, radius * 0.5).speed(0.1).count(14),
            shape::up(self.at, 0.6),
            Tier::Show,
        );
        self.sound
            .push((shape::up(self.at, 0.5), Playing::new(if caught > 0 { YANK } else { SNAP })));
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for GoldenHook {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        if self.after > 0 {
            self.after -= 1;
            if self.after % 4 == 0 {
                look::puff(
                    cx.host,
                    cx.level,
                    &look::Look::of(Pt::Smoke).spread(0.5, 0.25, 0.5).speed(0.02).count(3),
                    shape::up(me, 0.4),
                    Tier::Ambient,
                );
            }
            self.tick_sounds(cx);
            return if self.after == 0 { Progress::Done } else { Progress::Running };
        }
        let locked = self.left <= LOCK;
        if !locked
            && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
        {
            self.at = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        }
        self.telegraph(cx, me, locked);
        if !self.stopped && self.left == LOCK {
            self.stopped = true;
            sound::play(
                cx.host,
                cx.level,
                "block.anvil.place",
                shape::up(self.at, 0.8),
                1.8,
                0.6,
                Tier::Danger,
            );
        }
        self.left -= 1;
        if self.left <= 0 {
            self.lash(cx);
            if self.enraged && !self.done_second && rng.unit() < self.settings.second {
                self.done_second = true;
                if let Some(aim) = cx.aim_at(self.focus, REACH) {
                    self.at = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
                }
                self.left = tell::windup(rng, 9, 4, 0.15).max(LOCK + 2);
                self.stopped = false;
            } else {
                self.after = AFTER;
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
