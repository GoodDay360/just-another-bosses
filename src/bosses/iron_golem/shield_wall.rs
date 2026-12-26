//! Shield Wall: the Iron Warden slams both forearms down around itself and holds them crossed
//! across its front.
//!
//! The ring the arms' slam reaches is marked around it (cold iron grey, pale steel locked);
//! when the arms come down everyone in that band is thrown outward (physical, blockable). Then
//! the wall holds for `guard_ticks`: the Warden **does not turn** while it holds, and every hit
//! that lands on it while no player stands behind it is swallowed (the presence sees it; a
//! steel clang and sparks, no damage). **Flank it**: strike from behind — or with an ally who
//! holds its front while you circle to its back — and the hit goes through. When the wall
//! drops it is open for a moment. (Shorter while exposed.)
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK};
use super::ironhide;
use super::REACH;

pub const WALL_CONFIG: &str = "\
[shield_wall]
# Shield Wall: an arms' ring burst (physical), then a held wall that swallows hits from the
# front (he cannot turn while it holds) and lets flank hits through. Shorter while exposed.
damage = 11.0
push = 1.6
lift = 0.3
radius = 2.75
band = 0.75
wind_up_ticks = 14
guard_ticks = 50
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    band: f64,
    wind: i32,
    guard: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("shield_wall.damage", 11.0, 0.0, 500.0) as f32,
            push: v.ranged("shield_wall.push", 1.6, 0.0, 10.0),
            lift: v.ranged("shield_wall.lift", 0.3, 0.0, 4.0),
            radius: v.ranged("shield_wall.radius", 2.75, 0.5, 8.0),
            band: v.ranged("shield_wall.band", 0.75, 0.1, 3.0),
            wind: v.ranged("shield_wall.wind_up_ticks", 14.0, 4.0, 100.0) as i32,
            guard: v.ranged("shield_wall.guard_ticks", 50.0, 10.0, 200.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.iron_golem.attack", 0.55, 4.0),
    hit(0, "block.iron_trapdoor.close", 0.6, 3.5),
    roll(3, "block.metal.place", 0.65, 3.0, 3, 4, 0.05),
];
const BURST: Score = &[
    hit(0, "item.shield.block", 1.0, 3.5),
    hit(0, "block.anvil.land", 0.55, 3.5),
    hit(1, "entity.iron_golem.step", 0.5, 3.5),
];
const DROP: Score = &[
    hit(0, "block.iron_trapdoor.close", 0.55, 3.0),
    hit(2, "block.metal.place", 0.7, 2.5),
];

enum Step {
    Wind {
        left: i32,
    },
    Hold {
        left: i32,
        yaw: f64,
    },
    Leave {
        left: i32,
    },
}

pub struct ShieldWall {
    settings: Settings,
    k: f64,
    me: P,
    boss: u32,
    exposed: bool,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl ShieldWall {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, exposed: bool) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, 3, 0.2).max(LOCK + 2);
        let boss = cx.entity.id();
        let mut wall = Self {
            settings,
            k,
            me,
            boss,
            exposed,
            step: Step::Wind { left: wind },
            sound: Vec::new(),
            tick: 0,
        };
        wall.sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(wall)
    }

    fn burst(&mut self, cx: &mut Ctx<'_>) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let band = self.settings.band * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        for (entity, at) in hit::around(cx, self.me, radius + band, 2.6 * k) {
            let d = shape::flat_distance(at, self.me);
            if (d - radius).abs() > band {
                continue;
            }
            if strike::land(cx, entity, self.me, blow, None) {
                hit::hit_sparks(cx, at);
            }
        }
        let center = shape::up(self.me, 0.8);
        impact::flash(cx.host, cx.level, center, 0xEEF2F7, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit).spread(radius * 0.7, 0.4, radius * 0.7).speed(0.06).count(16),
            center,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.3, radius * 0.5).speed(0.04).count(8),
            shape::up(self.me, 0.3),
            Tier::Show,
        );
        self.sound
            .push((shape::up(self.me, 1.4 * k), Playing::new(BURST)));
        let yaw = cx
            .entity
            .rotation(&*cx.host)
            .map_or(0.0, |r| r[0] as f64);
        ironhide::raise_shield(self.boss, yaw);
        let hold = if self.exposed {
            (self.settings.guard * 4 / 5).max(10)
        } else {
            self.settings.guard.max(10)
        };
        self.step = Step::Hold { left: hold, yaw };
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for ShieldWall {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let band = self.settings.band * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left } => {
                let locked = left <= LOCK;
                let pts = hit::ring_points(self.me, radius, band);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.chain.place",
                        shape::up(self.me, 1.2 * k),
                        2.0,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.burst(cx);
                } else {
                    self.step = Step::Wind { left: left - 1 };
                }
            }
            Step::Hold { left, yaw } => {
                // The wall across its front: a thick pale-steel arc turning in place.
                let rad = yaw.to_radians();
                let forward = [-rad.sin(), rad.cos()];
                let ground = shape::up(self.me, 0.16);
                let arc = shape::arc(ground, radius * 0.8, forward, 2.6, 16);
                look::draw(cx.host, cx.level, &hit::LOCKED, &arc, Tier::Danger);
                let near = shape::arc(ground, radius * 0.5, forward, 2.2, 10);
                look::draw(cx.host, cx.level, &hit::AIM, &near, Tier::Ambient);
                if self.tick % 5 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Glow).spread(radius * 0.4, 0.8 * k, radius * 0.4).speed(0.02).count(3),
                        shape::up(self.me, 1.4 * k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    ironhide::lower_shield(self.boss);
                    self.sound
                        .push((shape::up(self.me, 1.4 * k), Playing::new(DROP)));
                    self.step = Step::Leave { left: 8 };
                } else {
                    self.step = Step::Hold { left: left - 1, yaw };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    ironhide::lower_shield(self.boss);
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        ironhide::lower_shield(self.boss);
    }
}
