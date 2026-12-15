//! The Devouring Slime: a slime that has eaten too much and kept all of it. One phase.
//! It leaps, splits off brood, looses globs that circle before they drop, and leaves the ground
//! soft and burning wherever it pools.
use mod_api::{Compound, Host, ServerHost, Tag};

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

use crate::common::summoned::moves::{self, Burst, BurstDefaults, Leap, LeapDefaults, Style};
use crate::common::summoned::specials::{self, Orbit, OrbitDefaults, Zone, ZoneDefaults};

pub const KIND: &str = "minecraft:slime";
pub const NAME: &str = "slime";
pub const MARKER_TAG: &str = "just_another_bosses.slime";

const OWN_NAME: &str = "The Devouring Slime";
const REACH: f64 = 32.0;
/// 20 x a zombie's 20 HP = 400 effective HP. Its max health is set by `[slime] max_health`.
const FIGHT_SCALE: f64 = 20.0;
const MAX_HEALTH: f64 = 20.0;

const SLIME_BLOCK: &str = "minecraft:slime_block";
const MOSS: &str = "minecraft:moss_block";
const SLIME_BALL: &str = "minecraft:slime_ball";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(SLIME_BLOCK), Some(MOSS), Some(SLIME_BLOCK)],
    [Some(MOSS), None, Some(MOSS)],
    [Some(SLIME_BLOCK), Some(MOSS), Some(SLIME_BLOCK)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "green",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "What it swallowed is finally free.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "Everything that touches the ground is mine to keep.",
    text_color: "green",
    size: 3.4,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "slime",
    title: "The Devouring Slime",
    description: "Leave nothing of the slime behind",
    icon: SLIME_BALL,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop 8 slime balls at the center",
        ],
        offering: Some((SLIME_BALL, 8)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: SLIME_BALL,
    count: 8,
    icon: SLIME_BALL,
    glow: 0x6FA85F,
    sound: "minecraft:entity.slime.squish",
};

const QUAKE: LeapDefaults = LeapDefaults {
    wind_up: 0.9,
    jitter: 0.4,
    jump: 0.6,
    height: 6.0,
    radius: 5.0,
    damage: 14.0,
    ground: 1.5,
    range: 26.0,
};

const NOVA: BurstDefaults = BurstDefaults {
    charge: 1.0,
    radius: 8.0,
    speed: 0.8,
    band: 0.8,
    height: 1.4,
    damage: 9.0,
};

const GLOBS: OrbitDefaults = OrbitDefaults {
    shots: 4.0,
    wind_up: 0.5,
    interval: 0.5,
    fall: 0.65,
    warn: 0.35,
    radius: 2.4,
    damage: 6.0,
    scale: 1.6,
    range: 30.0,
    blocks: false,
};

const MIRE: ZoneDefaults = ZoneDefaults {
    wind_up: 1.0,
    jitter: 0.4,
    warn: 0.5,
    radius: 4.5,
    duration: 4.5,
    pulse: 0.9,
    damage: 4.0,
    scale: 1.0,
};

const QUAKE_CUE: Cue = &[
    cue::layer(0, "entity.slime.jump", 1.0, 1.8),
    cue::layer(0, "block.slime_block.break", 0.9, 1.5),
    cue::layer(3, "entity.slime.squish", 0.7, 1.5),
];
const NOVA_CUE: Cue = &[
    cue::layer(0, "entity.slime.squish", 1.2, 2.0),
    cue::layer(0, "block.slime_block.break", 0.8, 1.8),
    cue::layer(5, "entity.generic.explode", 0.7, 1.5),
];
const GLOBS_CUE: Cue = &[
    cue::layer(0, "entity.slime.attack", 0.9, 1.9),
    cue::layer(0, "block.slime_block.fall", 0.8, 1.4),
    cue::layer(4, "entity.slime.squish", 0.8, 1.5),
];
const MIRE_CUE: Cue = &[
    cue::layer(0, "entity.slime.squish", 0.9, 2.0),
    cue::layer(0, "block.slime_block.step", 0.7, 1.8),
    cue::layer(4, "entity.generic.splash", 0.7, 1.5),
];
const BROOD_CUE: Cue = &[
    cue::layer(0, "entity.slime.squish", 1.1, 2.0),
    cue::layer(0, "entity.slime.jump", 0.7, 1.5),
    cue::layer(3, "block.slime_block.break", 0.5, 1.5),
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
    recovery_seconds: 1.4,
    base_armor: 2.0,
    base_toughness: 1.0,
    melee_damage: 10.0,
    knockback: 0.3,
    fire_resistance: false,
    icon: SLIME_BALL,
    glow: 0x6FA85F,
    transition_sound: "minecraft:entity.slime.squish",
    death_sound: "minecraft:entity.slime.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Mire::new(id)))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Devouring Slime, a slime that kept everything it ate. Saved changes apply within\n\
         # a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(
        "\n[slime]\n\
         # Its real max health, kept low enough that a slime's death cannot split it.\n\
         max_health = 20.0\n",
    );
    text.push_str(&moves::leap_config("quake", &QUAKE));
    text.push_str(&moves::burst_config("nova", &NOVA));
    text.push_str(&specials::orbit_config("globs", &GLOBS));
    text.push_str(&specials::zone_config("mire", &MIRE));
    text.push_str(
        "\n[brood]\n\
         # How many small slimes it splits off at once.\n\
         count = 3\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many slime balls the altar's offering needs.\n\
         offering_count = 8\n",
    );
    text
}

struct Settings {
    brood: usize,
    max_health: f64,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            brood: values.count("brood.count", 3, 0, 8),
            max_health: values.ranged("slime.max_health", MAX_HEALTH, 1.0, 1024.0),
        }
    }
}

/// A size-1 slime never splits on death, and its model is scaled by the phase's size instead.
fn size_one() -> Compound {
    let Tag::Compound(nbt) = fx::compound(vec![("Size", Tag::Int(1))]) else {
        unreachable!()
    };
    nbt
}

pub struct Mire {
    id: u32,
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    reset_in: i32,
    aura_in: i32,
}

impl Mire {
    fn new(id: u32) -> Self {
        Self {
            id,
            last: None,
            adds: Vec::new(),
            summon_in: 0,
            reset_in: 0,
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

    fn fix_size(cx: &mut Ctx<'_>) {
        cx.entity.merge_nbt(cx.host, size_one());
        let settings = Settings::load();
        cx.living
            .set_attribute_base(cx.host, "minecraft:max_health", settings.max_health);
    }

    fn call(&mut self, cx: &mut Ctx<'_>, style: Style) -> Option<Box<dyn Attack>> {
        let settings = Settings::load();
        if settings.brood == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.brood, 3.0);
        for id in &self.adds {
            if let Some(entity) = cx.host.entity(*id) {
                entity.merge_nbt(cx.host, size_one());
            }
        }
        self.summon_in = 300;
        if let Some(eyes) = cx.eyes() {
            let mut cue = cue::Playing::new(style.cue);
            while cue.tick(cx.host, cx.level, eyes) {}
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 3.0, 0.6);
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.2; 3], 0.05, 30);
            }
        }
        None
    }
}

impl Brain for Mire {
    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let quake = Style {
            cue: QUAKE_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.smoke,
            impact_sound: "minecraft:block.slime_block.break",
            kind,
            icon: "",
            glow: 0,
        };
        let nova = Style {
            cue: NOVA_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.slime.squish",
            kind,
            icon: SLIME_BLOCK,
            glow: 0x6FA85F,
        };
        let globs = Style {
            cue: GLOBS_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.slime.attack",
            kind,
            icon: SLIME_BALL,
            glow: 0x6FA85F,
        };
        let mire = Style {
            cue: MIRE_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.smoke,
            impact_sound: "minecraft:block.slime_block.step",
            kind: Kind::Soul,
            icon: SLIME_BLOCK,
            glow: 0x6FA85F,
        };
        let brood = Style {
            cue: BROOD_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.smoke,
            impact_sound: "minecraft:entity.slime.squish",
            kind,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.6 {
                Leap::start(cx, rng, target.id(), NAME, "quake", &QUAKE, quake)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                self.adds.retain(|id| Self::alive(cx, *id));
                if self.adds.is_empty() {
                    self.call(cx, brood)
                } else {
                    Leap::start(cx, rng, target.id(), NAME, "quake", &QUAKE, quake)
                        .map(|move_| Box::new(move_) as Box<dyn Attack>)
                }
            }
        } else if roll < 0.22 {
            Leap::start(cx, rng, target.id(), NAME, "quake", &QUAKE, quake)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.38 {
            Burst::start(cx, NAME, "nova", &NOVA, nova)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.56 {
            Orbit::start(cx, rng, target.id(), NAME, "globs", &GLOBS, globs)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.74 {
            let aim = cx.aim_at(Some(target.id()), REACH)?;
            Zone::start(cx, rng, aim, NAME, "mire", &MIRE, mire)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, brood)
            } else {
                Burst::start(cx, NAME, "nova", &NOVA, nova)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            }
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, _phase: usize) {
        if self.summon_in > 0 {
            self.summon_in -= 1;
        }
        self.reset_in -= 1;
        if self.reset_in <= 0 {
            self.reset_in = 20;
            Self::fix_size(cx);
        }
        self.aura_in -= 1;
        if self.aura_in <= 0 {
            self.aura_in = 4;
            if let (Some(particles), Some(at)) = (fx::particles(), cx.position()) {
                let ring = fx::ring([at[0], at[1] + 0.1, at[2]], 1.6, 10, 0.0);
                fx::points(cx.host, cx.level, particles.large_smoke, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        Self::fix_size(cx);
        let settings = Settings::load();
        cx.living.set_health(cx.host, settings.max_health as f32);
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.slime.squish",
                eyes,
                3.0,
                0.6,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.4; 3], 0.05, 40);
        }
    }

    fn rate(&self, _phase: usize, health: f32) -> f64 {
        if health > 0.5 { 1.1 } else { 1.6 }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                [at[0], at[1] + 0.6, at[2]],
                [1.2; 3],
                0.1,
                40,
            );
            fx::burst(cx.host, cx.level, particles.explosion, at, [0.8; 3], 0.0, 2);
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
        // A size-1 slime's vanilla max health, so nothing outlives the fight.
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            living.set_attribute_base(host, "minecraft:max_health", 1.0);
        }
    }
}
