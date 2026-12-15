//! The Infested Nest: a silverfish that is not one insect but a nest pretending to be. One phase.
//! It burrows, calls its brood, drops the ceiling on its prey, and bites faster than anything its
//! size should.
use mod_api::{Host, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Boss, Ctx};
use crate::common::config;
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain, Variant, VariantSpec};
use crate::common::rite::RiteSpec;

use crate::common::summoned::moves::{self, Charge, ChargeDefaults, Style, Sweep, SweepDefaults};
use crate::common::summoned::specials::{self, Steps, StepsDefaults};

mod burrow;

pub const KIND: &str = "minecraft:silverfish";
pub const NAME: &str = "silverfish";
pub const MARKER_TAG: &str = "just_another_bosses.silverfish";

const OWN_NAME: &str = "The Infested Nest";
const REACH: f64 = 32.0;
/// 50 x a silverfish's 8 HP = 400 effective HP: a small, quick boss, slightly lighter.
const FIGHT_SCALE: f64 = 50.0;

const STONE_BRICKS: &str = "minecraft:stone_bricks";
const INFESTED: &str = "minecraft:infested_stone_bricks";
const MOSSY: &str = "minecraft:mossy_stone_bricks";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(STONE_BRICKS), Some(MOSSY), Some(STONE_BRICKS)],
    [Some(MOSSY), None, Some(MOSSY)],
    [Some(STONE_BRICKS), Some(MOSSY), Some(STONE_BRICKS)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The nest is broken, and the stone is quiet again.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "This stone is full of silverfish, and they are all awake.",
    text_color: "dark_gray",
    size: 1.8,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "silverfish",
    title: "The Infested Nest",
    description: "Wake what the stone was hiding",
    icon: INFESTED,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop 8 stone bricks at the center",
        ],
        offering: Some((STONE_BRICKS, 8)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: STONE_BRICKS,
    count: 8,
    icon: INFESTED,
    glow: 0x7A8070,
    sound: "minecraft:entity.silverfish.ambient",
};

const CRAWL: ChargeDefaults = ChargeDefaults {
    wind_up: 0.7,
    jitter: 0.4,
    lock: 0.25,
    lunge: 0.25,
    path_half: 1.2,
    crash_radius: 2.5,
    damage: 10.0,
    crash_damage: 10.0,
    crash_edge_damage: 5.0,
    max_lunge: 14.0,
    range: 28.0,
};

const STONEFALL: StepsDefaults = StepsDefaults {
    count: 4.0,
    interval: 0.45,
    wind_up: 0.75,
    jitter: 0.25,
    warn: 0.3,
    radius: 2.2,
    damage: 8.0,
    drop_height: 12.0,
    scale: 1.0,
};

const GNAW: SweepDefaults = SweepDefaults {
    hits: 3.0,
    radius: 3.5,
    damage: 6.0,
    ground: 2.0,
    wind_up: 0.5,
    gap: 0.3,
    warn: 0.25,
};

const SWARM_CUE: Cue = &[
    cue::layer(0, "entity.silverfish.ambient", 1.2, 2.0),
    cue::layer(0, "block.stone.break", 0.7, 2.0),
    cue::layer(3, "entity.silverfish.step", 0.8, 2.0),
];
const CRAWL_CUE: Cue = &[
    cue::layer(0, "entity.silverfish.ambient", 0.9, 1.8),
    cue::layer(0, "entity.silverfish.step", 0.7, 1.5),
    cue::layer(3, "block.stone.break", 0.6, 1.5),
];
const STONEFALL_CUE: Cue = &[
    cue::layer(0, "block.stone.hit", 0.7, 1.8),
    cue::layer(0, "entity.silverfish.step", 0.8, 2.0),
    cue::layer(4, "block.stone.place", 0.9, 1.4),
];
const GNAW_CUE: Cue = &[
    cue::layer(0, "entity.silverfish.ambient", 1.1, 1.8),
    cue::layer(0, "entity.player.attack.sweep", 0.7, 1.5),
    cue::layer(2, "block.stone.hit", 0.6, 1.5),
];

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
    first_cooldown: 40,
    recovery_seconds: 1.2,
    base_armor: 4.0,
    base_toughness: 2.0,
    melee_damage: 10.0,
    knockback: 0.2,
    fire_resistance: false,
    icon: INFESTED,
    glow: 0x7A8070,
    transition_sound: "minecraft:entity.silverfish.ambient",
    death_sound: "minecraft:entity.silverfish.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Swarm::new()))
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
    text.push_str(
        "\n[burrow]\n\
         # Seconds out of sight, and its jitter and its orange warning.\n\
         dig_seconds = 1.3\n\
         jitter_seconds = 0.4\n\
         warn_seconds = 0.4\n\
         # The ring it comes up in, exactly its zone, and its damage.\n\
         radius = 3\n\
         damage = 12\n\
         ground_height = 1.5\n",
    );
    text.push_str(&moves::charge_config("crawl", &CRAWL));
    text.push_str(&moves::sweep_config("gnaw", &GNAW));
    text.push_str(&specials::steps_config("stonefall", &STONEFALL));
    text.push_str(
        "\n[swarm]\n\
         # How many of the brood answer.\n\
         count = 5\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many stone bricks the altar's offering needs.\n\
         offering_count = 8\n",
    );
    text
}

struct Settings {
    swarm: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            swarm: values.count("swarm.count", 5, 0, 8),
        }
    }
}

pub struct Swarm {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Swarm {
    fn new() -> Self {
        Self {
            last: None,
            adds: Vec::new(),
            summon_in: 0,
            aura_in: 0,
        }
    }

    fn alive(cx: &Ctx<'_>, id: u32) -> bool {
        cx.host
            .entity(id)
            .and_then(|entity| cx.host.living(entity))
            .and_then(|living| living.health(&*cx.host))
            .is_some_and(|health| health > 0.0)
    }

    fn call(&mut self, cx: &mut Ctx<'_>, style: Style) -> Option<Box<dyn Attack>> {
        let settings = Settings::load();
        if settings.swarm == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.swarm, 3.5);
        self.summon_in = 300;
        if let Some(eyes) = cx.eyes() {
            let mut cue = cue::Playing::new(style.cue);
            while cue.tick(cx.host, cx.level, eyes) {}
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 3.0, 0.7);
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.4; 3], 0.05, 30);
            }
        }
        None
    }
}

impl Brain for Swarm {
    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let crawl = Style {
            cue: CRAWL_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.silverfish.hurt",
            kind,
            icon: "",
            glow: 0,
        };
        let stonefall = Style {
            cue: STONEFALL_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.stone.break",
            kind,
            icon: STONE_BRICKS,
            glow: 0x8A8F8A,
        };
        let gnaw = Style {
            cue: GNAW_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.smoke,
            impact_sound: "minecraft:entity.silverfish.ambient",
            kind,
            icon: "",
            glow: 0,
        };
        let call = Style {
            cue: SWARM_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.silverfish.ambient",
            kind,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.5 {
                burrow::Burrow::start(cx, rng, target.id())
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                Charge::start(cx, rng, target.id(), NAME, "crawl", &CRAWL, crawl)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            }
        } else if roll < 0.24 {
            burrow::Burrow::start(cx, rng, target.id())
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.46 {
            Charge::start(cx, rng, target.id(), NAME, "crawl", &CRAWL, crawl)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.62 {
            Sweep::start(cx, NAME, "gnaw", &GNAW, gnaw)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.82 {
            Steps::start(cx, rng, target.id(), NAME, "stonefall", &STONEFALL, stonefall)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, call)
            } else {
                Charge::start(cx, rng, target.id(), NAME, "crawl", &CRAWL, crawl)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            }
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, _phase: usize) {
        if self.summon_in > 0 {
            self.summon_in -= 1;
        }
        self.aura_in -= 1;
        if self.aura_in <= 0 {
            self.aura_in = 5;
            if let (Some(particles), Some(at)) = (fx::particles(), cx.position()) {
                let ring = fx::ring([at[0], at[1] + 0.2, at[2]], 1.2, 8, 0.0);
                fx::points(cx.host, cx.level, particles.smoke, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.silverfish.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.smoke, eyes, [1.0; 3], 0.05, 30);
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [0.8; 3], 0.04, 20);
        }
    }

    fn rate(&self, _phase: usize, health: f32) -> f64 {
        if health > 0.5 { 1.1 } else { 1.5 }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.smoke,
                [at[0], at[1] + 0.5, at[2]],
                [1.0; 3],
                0.1,
                40,
            );
            fx::burst(cx.host, cx.level, particles.explosion, at, [0.7; 3], 0.0, 2);
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
    }
}
