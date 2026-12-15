//! The Fearless Zoglin: a zoglin that came back from the Rift without the sense to be afraid.
//! Mini-boss, two phases: the first is a beast, the second is what the beast becomes.
use mod_api::{Host, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Boss, Ctx};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain, Variant, VariantSpec};
use crate::common::rite::RiteSpec;

use crate::common::summoned::moves::{
    self, Burst, BurstDefaults, Charge, ChargeDefaults, Leap, LeapDefaults, Style, Sweep,
    SweepDefaults,
};
use crate::common::summoned::specials::{self, Steps, StepsDefaults};

pub const KIND: &str = "minecraft:zoglin";
pub const NAME: &str = "zoglin";
pub const MARKER_TAG: &str = "just_another_bosses.zoglin";

const OWN_NAME: &str = "The Fearless Zoglin";
const REACH: f64 = 30.0;
/// 18 x a zoglin's 40 HP = 720 effective HP across both phases: a mini-boss wall.
const FIGHT_SCALE: f64 = 18.0;

const CRIMSON: &str = "minecraft:crimson_stem";
const NETHERRACK: &str = "minecraft:netherrack";
const FUNGUS: &str = "minecraft:crimson_fungus";
const FLESH: &str = "minecraft:rotten_flesh";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(CRIMSON), Some(NETHERRACK), Some(CRIMSON)],
    [Some(NETHERRACK), None, Some(NETHERRACK)],
    [Some(CRIMSON), Some(NETHERRACK), Some(CRIMSON)],
];

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "It fell, but the Rift did not let it stay down.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I do not fear you, and I will not stop fighting.",
        text_color: "red",
        size: 1.2,
    },
    PhaseSpec {
        key: "phase_2",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(2.0),
        death_line: "It is dead for good, and it will not rise again.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "Still not afraid|The Rift brought me back once, and I am not done yet.",
        text_color: "red",
        size: 1.45,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "zoglin",
    title: "The Fearless Zoglin",
    description: "Put down what the Rift left unafraid",
    icon: FUNGUS,
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop 8 rotten flesh at the center",
        ],
        offering: Some((FLESH, 8)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: FLESH,
    count: 8,
    icon: FUNGUS,
    glow: 0x9A3040,
    sound: "minecraft:entity.zoglin.ambient",
};

const GORE: ChargeDefaults = ChargeDefaults {
    wind_up: 0.8,
    jitter: 0.4,
    lock: 0.3,
    lunge: 0.3,
    path_half: 1.4,
    crash_radius: 3.0,
    damage: 14.0,
    crash_damage: 12.0,
    crash_edge_damage: 6.0,
    max_lunge: 16.0,
    range: 28.0,
};

const LEAPGORE: LeapDefaults = LeapDefaults {
    wind_up: 0.8,
    jitter: 0.4,
    jump: 0.55,
    height: 5.0,
    radius: 4.5,
    damage: 14.0,
    ground: 1.5,
    range: 24.0,
};

const STAMPEDE: StepsDefaults = StepsDefaults {
    count: 4.0,
    interval: 0.4,
    wind_up: 0.7,
    jitter: 0.25,
    warn: 0.3,
    radius: 2.8,
    damage: 10.0,
    drop_height: 12.0,
    scale: 1.0,
};

const FRENZY: SweepDefaults = SweepDefaults {
    hits: 3.0,
    radius: 3.8,
    damage: 10.0,
    ground: 2.0,
    wind_up: 0.5,
    gap: 0.3,
    warn: 0.25,
};

const BELLOW: BurstDefaults = BurstDefaults {
    charge: 1.0,
    radius: 8.0,
    speed: 0.8,
    band: 0.8,
    height: 1.5,
    damage: 10.0,
};

const GORE_CUE: Cue = &[
    cue::layer(0, "entity.zoglin.angry", 1.0, 1.8),
    cue::layer(0, "entity.zoglin.attack", 0.9, 1.6),
    cue::layer(3, "entity.zoglin.step", 0.7, 1.5),
];
const LEAPGORE_CUE: Cue = &[
    cue::layer(0, "entity.zoglin.ambient", 0.9, 2.0),
    cue::layer(0, "entity.zoglin.angry", 0.8, 1.8),
    cue::layer(4, "entity.hoglin.retreat", 0.6, 1.5),
];
const STAMPEDE_CUE: Cue = &[
    cue::layer(0, "block.nylium.break", 0.8, 1.4),
    cue::layer(0, "entity.zoglin.step", 0.9, 1.2),
    cue::layer(4, "entity.zoglin.angry", 0.8, 1.7),
];
const FRENZY_CUE: Cue = &[
    cue::layer(0, "entity.zoglin.attack", 1.1, 1.8),
    cue::layer(0, "entity.zoglin.step", 0.8, 1.6),
    cue::layer(3, "entity.zoglin.angry", 0.7, 1.5),
];
const BELLOW_CUE: Cue = &[
    cue::layer(0, "entity.zoglin.ambient", 1.2, 2.2),
    cue::layer(0, "entity.zoglin.angry", 0.9, 1.8),
    cue::layer(5, "entity.generic.explode", 0.5, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 6.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 30,
    recovery_seconds: 1.4,
    base_armor: 10.0,
    base_toughness: 4.0,
    melee_damage: 12.0,
    knockback: 0.5,
    fire_resistance: true,
    icon: FUNGUS,
    glow: 0x9A3040,
    transition_sound: "minecraft:entity.zoglin.angry",
    death_sound: "minecraft:entity.zoglin.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Frenzied::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Fearless Zoglin, a zoglin that came back without the sense to be afraid. Saved changes\n\
         # apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&moves::charge_config("gore", &GORE));
    text.push_str(&moves::leap_config("leapgore", &LEAPGORE));
    text.push_str(&specials::steps_config("stampede", &STAMPEDE));
    text.push_str(&moves::sweep_config("frenzy", &FRENZY));
    text.push_str(&moves::burst_config("bellow", &BELLOW));
    text.push_str(
        "\n[rite]\n\
         # How much rotten flesh the altar's offering needs.\n\
         offering_count = 8\n",
    );
    text
}

pub struct Frenzied {
    last: Option<u32>,
    aura_in: i32,
}

impl Frenzied {
    fn new() -> Self {
        Self {
            last: None,
            aura_in: 0,
        }
    }
}

impl Brain for Frenzied {
    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let gore = Style {
            cue: GORE_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.zoglin.attack",
            kind,
            icon: "",
            glow: 0,
        };
        let leap = Style {
            cue: LEAPGORE_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.smoke,
            impact_sound: "minecraft:entity.zoglin.attack",
            kind,
            icon: "",
            glow: 0,
        };
        let stampede = Style {
            cue: STAMPEDE_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.nylium.break",
            kind,
            icon: NETHERRACK,
            glow: 0x9A3040,
        };
        let frenzy = Style {
            cue: FRENZY_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.zoglin.attack",
            kind,
            icon: "",
            glow: 0,
        };
        let bellow = Style {
            cue: BELLOW_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.zoglin.ambient",
            kind,
            icon: FLESH,
            glow: 0x9A3040,
        };

        if phase == 0 {
            // The beast still fights like a beast: mostly its own teeth, one gore.
            if rng.unit() < 0.4 {
                return Charge::start(cx, rng, target.id(), NAME, "gore", &GORE, gore)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>);
            }
            return None;
        }

        let roll = rng.unit();
        if roll < 0.22 {
            Charge::start(cx, rng, target.id(), NAME, "gore", &GORE, gore)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.42 {
            Leap::start(cx, rng, target.id(), NAME, "leapgore", &LEAPGORE, leap)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.62 {
            Steps::start(cx, rng, target.id(), NAME, "stampede", &STAMPEDE, stampede)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.82 {
            Sweep::start(cx, NAME, "frenzy", &FRENZY, frenzy)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            Burst::start(cx, NAME, "bellow", &BELLOW, bellow)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, _phase: usize) {
        self.aura_in -= 1;
        if self.aura_in <= 0 {
            self.aura_in = 6;
            if let (Some(particles), Some(at)) = (fx::particles(), cx.position()) {
                let ring = fx::ring([at[0], at[1] + 0.1, at[2]], 1.2, 8, 0.0);
                fx::points(cx.host, cx.level, particles.smoke, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.zoglin.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.2; 3], 0.05, 30);
        }
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            1.0
        } else if health > 0.75 {
            1.1
        } else {
            1.6
        }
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

    fn clean(&mut self, _host: &mut dyn ServerHost) {}
}
