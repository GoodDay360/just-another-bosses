//! The Unyoked, a ravager that tore its own reins and kept the raid: a two-phase mini-boss.
//! Phase 1 is the beast with one gore charge; phase 2 adds leaps, a quake, a bellow and its
//! pillager escort.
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

use super::moves::{self, Burst, BurstDefaults, Charge, ChargeDefaults, Leap, LeapDefaults, Ring,
    RingDefaults, Style, Sweep, SweepDefaults};

pub const KIND: &str = "minecraft:ravager";
pub const NAME: &str = "ravager";
pub const MARKER_TAG: &str = "just_another_bosses.ravager";

const OWN_NAME: &str = "The Unyoked";
const REACH: f64 = 44.0;
/// 8.5 x a ravager's 100 HP = 850 effective HP for one player: a mini-boss, not a wall.
const FIGHT_SCALE: f64 = 8.5;

const HAY: &str = "minecraft:hay_block";
const DARK_OAK: &str = "minecraft:dark_oak_log";
const SADDLE: &str = "minecraft:saddle";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(HAY), Some(DARK_OAK), Some(HAY)],
    [Some(DARK_OAK), None, Some(DARK_OAK)],
    [Some(HAY), Some(DARK_OAK), Some(HAY)],
];

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The yoke was all it knew.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "You smell of the road it broke.",
        text_color: "dark_red",
        size: 1.15,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Unyoked, Sire of the Raid",
        bar_color: "purple",
        health_percent: 75.0,
        delay_seconds: Some(6.0),
        death_line: "The road is quiet now.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The road is mine|It has trampled every hand that held the reins.",
        text_color: "dark_red",
        size: 1.35,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "ravager",
    title: "The Unyoked",
    description: "Break the beast that broke its chains",
    icon: SADDLE,
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop a saddle at the center",
        ],
        offering: Some((SADDLE, 1)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: SADDLE,
    count: 1,
    icon: SADDLE,
    glow: 0x6B4A2E,
    sound: "minecraft:entity.ravager.roar",
};

const CHARGE: ChargeDefaults = ChargeDefaults {
    wind_up: 1.4,
    jitter: 0.5,
    lock: 0.4,
    lunge: 0.5,
    speed: 2.4,
    path_half: 2.0,
    crash_radius: 4.0,
    damage: 16.0,
    crash_damage: 16.0,
    crash_edge_damage: 8.0,
    max_lunge: 24.0,
    range: 40.0,
};

const LEAP: LeapDefaults = LeapDefaults {
    wind_up: 1.0,
    jitter: 0.4,
    jump: 0.7,
    height: 8.0,
    radius: 6.0,
    damage: 14.0,
    ground: 1.5,
    range: 28.0,
};

const QUAKE: RingDefaults = RingDefaults {
    wind_up: 1.7,
    jitter: 0.5,
    warn: 0.5,
    radius: 9.0,
    damage: 16.0,
    ground: 1.2,
    height: 0.0,
    scale: 1.0,
};

const BELLOW: BurstDefaults = BurstDefaults {
    charge: 1.2,
    radius: 12.0,
    speed: 0.75,
    band: 0.8,
    height: 1.2,
    damage: 8.0,
};

const FRENZY: SweepDefaults = SweepDefaults {
    hits: 3.0,
    radius: 6.0,
    damage: 12.0,
    ground: 2.4,
    wind_up: 0.7,
    gap: 0.35,
    warn: 0.3,
};

const CHARGE_CUE: Cue = &[
    cue::layer(0, "entity.ravager.roar", 0.7, 3.0),
    cue::layer(0, "entity.ravager.step", 0.6, 1.5),
    cue::layer(4, "block.anvil.land", 0.6, 1.2),
];
const LEAP_CUE: Cue = &[
    cue::layer(0, "entity.ravager.roar", 0.6, 2.5),
    cue::layer(0, "entity.ravager.attack", 1.0, 1.5),
    cue::layer(5, "block.anvil.land", 0.7, 1.0),
];
const QUAKE_CUE: Cue = &[
    cue::layer(0, "entity.ravager.step", 0.5, 2.5),
    cue::layer(0, "block.anvil.land", 0.5, 2.5),
    cue::layer(6, "entity.generic.explode", 0.7, 1.5),
];
const BELLOW_CUE: Cue = &[
    cue::layer(0, "entity.ravager.roar", 0.7, 3.0),
    cue::layer(0, "event.raid.horn", 0.8, 3.0),
    cue::layer(5, "block.bell.resonate", 0.7, 0.8),
];
const FRENZY_CUE: Cue = &[
    cue::layer(0, "entity.ravager.attack", 1.0, 2.0),
    cue::layer(0, "entity.player.attack.sweep", 0.6, 2.0),
    cue::layer(3, "entity.ravager.roar", 0.7, 1.5),
];
const ESCORT_CUE: Cue = &[
    cue::layer(0, "event.raid.horn", 0.7, 3.0),
    cue::layer(0, "entity.pillager.celebrate", 0.8, 2.0),
    cue::layer(5, "entity.ravager.roar", 0.7, 2.0),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 12.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 60,
    recovery_seconds: 2.0,
    base_armor: 12.0,
    base_toughness: 5.0,
    melee_damage: 18.0,
    knockback: 1.0,
    fire_resistance: false,
    icon: SADDLE,
    glow: 0x6B4A2E,
    transition_sound: "minecraft:entity.ravager.roar",
    death_sound: "minecraft:entity.ravager.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Ravager::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Unyoked, a ravager that kept the raid. Saved changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&moves::charge_config("gore_charge", &CHARGE));
    text.push_str(&moves::leap_config("leap", &LEAP));
    text.push_str(&moves::ring_config("quake", &QUAKE));
    text.push_str(&moves::burst_config("bellow", &BELLOW));
    text.push_str(&moves::sweep_config("tusk_frenzy", &FRENZY));
    text.push_str(
        "\n[escort]\n\
         # How many pillagers ride out with it.\n\
         count = 2\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many saddles the altar's offering needs.\n\
         offering_count = 1\n",
    );
    text
}

struct Settings {
    escort: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            escort: values.count("escort.count", 2, 0, 6),
        }
    }
}

pub struct Ravager {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Ravager {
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

    fn escort(&mut self, cx: &mut Ctx<'_>, style: Style) -> Option<Box<dyn Attack>> {
        let settings = Settings::load();
        if settings.escort == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, "minecraft:pillager", settings.escort, 5.0);
        self.summon_in = 400;
        if let Some(eyes) = cx.eyes() {
            let mut cue = cue::Playing::new(style.cue);
            while cue.tick(cx.host, cx.level, eyes) {}
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 4.0, 0.6);
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.6; 3], 0.05, 30);
            }
        }
        None
    }
}

impl Brain for Ravager {
    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let charge = Style {
            cue: CHARGE_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.ravager.attack",
            kind,
            icon: "",
            glow: 0,
        };
        let leap = Style {
            cue: LEAP_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.ravager.attack",
            kind,
            icon: "",
            glow: 0,
        };
        let quake = Style {
            cue: QUAKE_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.explosion,
            impact_sound: "minecraft:entity.ravager.step",
            kind,
            icon: "",
            glow: 0,
        };
        let bellow = Style {
            cue: BELLOW_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.soul,
            impact_sound: "minecraft:entity.ravager.roar",
            kind,
            icon: "",
            glow: 0,
        };
        let frenzy = Style {
            cue: FRENZY_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.ravager.attack",
            kind,
            icon: "",
            glow: 0,
        };
        let escort = Style {
            cue: ESCORT_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:event.raid.horn",
            kind,
            icon: "",
            glow: 0,
        };

        if phase == 0 {
            if rng.unit() < 0.35 {
                return Charge::start(cx, rng, target.id(), NAME, "gore_charge", &CHARGE, charge)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>);
            }
            return None;
        }

        let low = cx.health_fraction() <= 0.5;
        if !low {
            return if rng.unit() < 0.5 {
                Charge::start(cx, rng, target.id(), NAME, "gore_charge", &CHARGE, charge)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                Leap::start(cx, rng, target.id(), NAME, "leap", &LEAP, leap)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            };
        }
        let roll = rng.unit();
        if roll < 0.18 {
            Charge::start(cx, rng, target.id(), NAME, "gore_charge", &CHARGE, charge)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.36 {
            Leap::start(cx, rng, target.id(), NAME, "leap", &LEAP, leap)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.54 {
            let spot = cx.position()?;
            Ring::start(cx, rng, spot, NAME, "quake", &QUAKE, quake)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.70 {
            Burst::start(cx, NAME, "bellow", &BELLOW, bellow)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.86 {
            Sweep::start(cx, NAME, "tusk_frenzy", &FRENZY, frenzy)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.escort(cx, escort)
            } else {
                Charge::start(cx, rng, target.id(), NAME, "gore_charge", &CHARGE, charge)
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
            self.aura_in = 6;
            if let (Some(particles), Some(at)) = (fx::particles(), cx.position()) {
                let ring = fx::ring([at[0], at[1] + 0.25, at[2]], 2.8, 12, 0.0);
                fx::points(cx.host, cx.level, particles.large_smoke, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ravager.roar",
                eyes,
                4.5,
                0.6,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.8; 3], 0.06, 45);
            fx::burst(cx.host, cx.level, particles.explosion, eyes, [1.0; 3], 0.0, 2);
        }
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.6
        } else if health > 0.5 {
            1.0
        } else {
            1.3
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                [at[0], at[1] + 1.5, at[2]],
                [1.8; 3],
                0.1,
                60,
            );
            fx::burst(cx.host, cx.level, particles.explosion, at, [1.0; 3], 0.0, 2);
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
    }
}
