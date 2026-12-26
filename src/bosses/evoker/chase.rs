//! Fang Chase: a line of bone fangs erupts out of the floor and runs after the Evoker's prey.
//! Each fang is placed ahead of the last along a path that turns toward where the prey stands —
//! but only so sharply each step, so sweeping sideways makes the trail curve behind you. Fangs
//! are physical: a shield raised toward the Evoker blocks one. Below half health the chase is
//! longer and quicker, and the first fang is held a beat to catch an early dodge.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::Spikes;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, mark_points, score, windup, NAME};

pub const CONFIG: &str = "\
[fang_chase]
# Fangs erupt one after another along a path that turns toward the prey at a limited rate:
# step sideways and the chase curls past you. Physical (a raised shield facing the Evoker blocks
# it). Below half health the chase is longer and quicker.
range = 30.0
damage = 11.0
radius = 2.1
fangs = 7
fangs_enraged = 10
step_blocks = 1.7
";

/// Ticks a placed fang is drawn before it erupts (its last `LOCK` in bone-white).
const FUSE: i32 = 12;
/// How far the path may turn toward the prey each step (radians).
const TURN: f64 = 0.40;

const OPEN: Score = &[
    hit(0, "entity.evoker.prepare_attack", 0.55, 4.0),
    roll(3, "block.bone_block.place", 0.75, 3.0, 4, 3, 0.07),
];
const ERUPT: Score = &[
    hit(0, "entity.evoker_fangs.attack", 0.5, 3.5),
    hit(0, "block.bone_block.break", 0.7, 2.5),
    hit(1, "block.stone.break", 0.85, 2.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    damage: f32,
    radius: f64,
    fangs: i32,
    step: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "fang_chase.fangs_enraged" } else { "fang_chase.fangs" };
        Self {
            range: v.ranged("fang_chase.range", 30.0, 6.0, 64.0),
            damage: v.ranged("fang_chase.damage", 11.0, 0.0, 1000.0) as f32,
            radius: v.ranged("fang_chase.radius", 2.1, 0.8, 6.0),
            fangs: v.ranged(key, if enraged { 10.0 } else { 7.0 }, 1.0, 24.0) as i32,
            step: v.ranged("fang_chase.step_blocks", 1.7, 0.8, 5.0),
        }
    }
}

struct Fang {
    at: P,
    left: i32,
}

pub struct FangChase {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    enraged: bool,
    head: P,
    dir: [f64; 2],
    placed: i32,
    next_in: i32,
    fangs: Vec<Fang>,
    sound: Vec<(P, Playing)>,
}

impl FangChase {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let from = cx.position()?;
        let aim = cx.aim_at(focus, settings.range * 1.5)?;
        let dir = shape::flat_dir(from, aim);
        let ahead = shape::ahead(from, dir, 1.2 * k);
        let head = cx.ground_below(shape::up(ahead, 1.5), 3.0, 6.0).unwrap_or(ahead);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            enraged,
            head,
            dir,
            placed: 0,
            // The first fang is sometimes held a beat to catch an early dodge.
            next_in: windup(rng, if enraged { 9 } else { 12 }, 8, 0.3),
            fangs: Vec::new(),
            sound,
        })
    }

    fn place(&mut self, cx: &mut Ctx<'_>) {
        // Turn the path toward where the prey stands now, at most `TURN` this step.
        if let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) {
            let want = shape::flat_dir(self.head, target);
            let dot = self.dir[0] * want[0] + self.dir[1] * want[1];
            let cross = self.dir[0] * want[1] - self.dir[1] * want[0];
            let angle = cross.atan2(dot);
            let limit = if self.enraged { TURN + 0.06 } else { TURN };
            self.dir = shape::turn(self.dir, angle.clamp(-limit, limit));
        }
        let ahead = shape::ahead(self.head, self.dir, self.settings.step * self.k);
        let at = cx
            .ground_below(shape::up(ahead, 1.5), 2.5, 6.0)
            .unwrap_or(ahead);
        self.head = at;
        self.fangs.push(Fang { at, left: FUSE });
        self.placed += 1;
        self.next_in = if self.enraged { 3 } else { 4 };
    }
}

impl Attack for FangChase {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.placed < self.settings.fangs {
            if self.next_in <= 0 {
                self.place(cx);
            } else {
                self.next_in -= 1;
            }
        }
        let radius = self.settings.radius * self.k;
        let mut i = 0;
        while i < self.fangs.len() {
            let at = self.fangs[i].at;
            let left = self.fangs[i].left;
            let points = mark_points(at, radius, left, FUSE);
            danger(cx, &points, left);
            if left <= 1 {
                self.fangs.remove(i);
                let from = cx.position().unwrap_or(at);
                let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.45, 0.55);
                let _ = hit_disc(cx, at, radius, 2.8 * self.k, from, blow, 0.6);
                Spikes::erupt(
                    cx.host,
                    cx.dimension,
                    "minecraft:bone_block",
                    &[at],
                    (2.4 * self.k) as f32,
                    (1.25 * self.k) as f32,
                    3,
                    8,
                    8,
                    rng,
                );
                impact::flash(cx.host, cx.level, shape::up(at, 0.5), 0xFFF2C2, Tier::Show);
                score(&mut self.sound, shape::up(at, 0.6), ERUPT);
            } else {
                self.fangs[i].left = left - 1;
                i += 1;
            }
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.placed >= self.settings.fangs && self.fangs.is_empty() {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
