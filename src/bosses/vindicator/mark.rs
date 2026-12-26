//! Named Mark: the Last Vindicator writes one player's name on the List.
//!
//! He raises the phantom axe and holds it over his shoulder toward one player while a crimson
//! ring closes on their feet (pale gold, locked, for the last ticks). When it closes the name is
//! branded: a glowing name-tag hangs over them and a red ring follows their feet until the
//! execution is carried out — the next Verdict Cleave is the execution sequence, aimed at them.
//! No damage of its own: the danger is what follows.
use std::sync::{Arc, Mutex};

use mod_api::text::TextStyle;
use mod_api::{ServerHost, Text};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::rng::Rng;
use crate::common::speech;

use super::brain::List;
use super::shared::{self, GLOW, LOCK};
use super::{AXE, NAME};

pub const CONFIG: &str = "\
[named_mark]
# The List: seconds a name stays written (until the execution resolves, or it lapses).
list_seconds = 14.0
";

const CUE: Score = &[
    hit(0, "entity.vindicator.celebrate", 0.6, 3.5),
    hit(0, "item.book.page_turn", 0.5, 2.0),
    hit(4, "block.bell.resonate", 0.55, 3.5),
    roll(8, "item.armor.equip_iron", 0.7, 1.2, 2, 6, 0.05),
];
const BRAND: Score = &[
    hit(0, "block.bell.use", 0.5, 4.0),
    hit(0, "entity.vindicator.ambient", 0.55, 3.5),
    roll(3, "block.amethyst_block.chime", 0.7, 2.0, 3, 4, 0.08),
];

pub struct NamedMark {
    list: Arc<Mutex<List>>,
    target: u32,
    left: i32,
    k: f64,
    list_ticks: i32,
    prop: Option<Prop>,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl NamedMark {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        target: u32,
        list: Arc<Mutex<List>>,
    ) -> Option<Self> {
        let me = cx.position()?;
        let entity = cx.host.entity(target)?;
        entity.position(&*cx.host)?;
        let values = config::current(NAME);
        let k = shared::bulk(cx);
        let seconds = values.ranged("named_mark.list_seconds", 14.0, 3.0, 60.0);
        let wind = tell::windup(rng, 18, 6, 0.25);
        let pose = Pose::sized(0.9 * k as f32).turned(shape::quat([0.0, 1.0, 0.0], 0.7));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item(AXE),
            shape::up(me, 2.0 * k),
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(3),
        );
        let mut mark = Self {
            list,
            target,
            left: wind,
            k,
            list_ticks: (seconds * 20.0).round() as i32,
            prop,
            sound: Vec::new(),
            tick: 0,
        };
        mark.sound.push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(mark)
    }

    fn finish(&mut self, cx: &mut Ctx<'_>) {
        // The name is written.
        {
            let mut list = self.list.lock().unwrap_or_else(|p| p.into_inner());
            list.target = Some((self.target, self.list_ticks));
        }
        if let Some(entity) = cx.host.entity(self.target)
            && let Some(at) = entity.position(&*cx.host)
        {
            let chest = shape::up(at, 1.0);
            impact::flash(cx.host, cx.level, chest, 0xB01818, Tier::Show);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Crit).spread(0.5, 0.8, 0.5).speed(0.08).count(14),
                chest,
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Soul).spread(0.3, 0.6, 0.3).speed(0.02).count(10),
                chest,
                Tier::Show,
            );
            self.sound.push((at, Playing::new(BRAND)));
            speech::tell(cx.host, entity, "Your name is on the List.", "dark_red");
            let players = cx.level.online_players(&*cx.host).unwrap_or_default();
            for player in players {
                if player.entity().id() == self.target {
                    let mut style = TextStyle::default();
                    style.color = Some("dark_red".to_owned());
                    style.bold = Some(true);
                    style.italic = Some(false);
                    let _ = player.action_bar(
                        cx.host,
                        Text::literal("On the List - the execution is coming.")
                            .with_style(style),
                    );
                }
            }
        }
        if let Some(prop) = self.prop.take() {
            prop.remove(cx.host);
        }
    }
}

impl Attack for NamedMark {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(target_entity) = cx.host.entity(self.target) else {
            return Progress::Done;
        };
        let alive = cx
            .host
            .living(target_entity)
            .and_then(|living| living.health(&*cx.host))
            .is_some_and(|health| health > 0.0);
        let Some(tp) = target_entity.position(&*cx.host) else {
            return Progress::Done;
        };
        if !alive {
            return Progress::Done;
        }
        let me = match cx.position() {
            Some(me) => me,
            None => return Progress::Done,
        };
        let k = self.k;
        let locked = self.left <= LOCK;
        // The ring closes on the marked player's feet.
        let ground = cx.ground_below(shape::up(tp, 0.6), 2.0, 6.0).unwrap_or(tp);
        let ground = shape::up(ground, 0.12);
        let n = ((1.5 * 10.0) as usize).max(12);
        let mut pts = shape::ring(ground, 1.5, n, 0.0);
        pts.extend(shape::ring(ground, 0.35, 6, self.tick as f64 * 0.2));
        shared::danger(cx, &pts, locked);
        // The axe leans toward them.
        if let Some(prop) = &self.prop {
            let dir = shape::flat_dir(me, tp);
            let yaw = shape::yaw_of(dir);
            let at = shape::up(me, 2.0 * k + (self.tick as f64 * 0.08).sin() * 0.08);
            prop.glide(cx.host, at, Some([yaw, 55.0]));
        }
        if self.left == LOCK {
            sound::play(
                cx.host,
                cx.level,
                "block.amethyst_block.chime",
                ground,
                2.0,
                0.6,
                Tier::Danger,
            );
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.left <= 1 {
            self.finish(cx);
            return Progress::Done;
        }
        self.left -= 1;
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}

/// The ring the brand draws on the ground around its name (shared with the brain's tick).
#[allow(dead_code)]
pub fn brand_ring(at: P, phase: f64) -> Vec<P> {
    shape::ring(shape::up(at, 0.12), 1.5, 16, phase)
}

/// The action bar's colour for the brand.
#[allow(dead_code)]
pub fn brand_style() -> TextStyle {
    let mut style = TextStyle::default();
    style.color = Some("dark_red".to_owned());
    style.bold = Some(true);
    style.italic = Some(false);
    style
}
