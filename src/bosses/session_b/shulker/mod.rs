//! The Shulker Choir: a shulker grown into a small End fortress. It keeps its distance, sends
//! shells circling before loosing them one by one, and opens a field that lifts what stands in it.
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

use super::moves::{self, Burst, BurstDefaults, Style, Sweep, SweepDefaults};
use super::specials::{self, Orbit, OrbitDefaults};

mod field;
mod warp;

pub const KIND: &str = "minecraft:shulker";
pub const NAME: &str = "shulker";
pub const MARKER_TAG: &str = "just_another_bosses.shulker";

const OWN_NAME: &str = "The Shulker Choir";
const REACH: f64 = 44.0;
/// 17 x a shulker's 30 HP = 510 effective HP for one player.
const FIGHT_SCALE: f64 = 17.0;

const DEEPSLATE: &str = "minecraft:deepslate_tiles";
const AMETHYST: &str = "minecraft:amethyst_block";
const PEARL: &str = "minecraft:ender_pearl";
const SHELL: &str = "minecraft:shulker_shell";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(DEEPSLATE), Some(AMETHYST), Some(DEEPSLATE)],
    [Some(AMETHYST), None, Some(AMETHYST)],
    [Some(DEEPSLATE), Some(AMETHYST), Some(DEEPSLATE)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "purple",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The shell is empty, and the End is quiet again.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The End is quiet, and this shell will keep it that way.",
    text_color: "dark_purple",
    size: 1.4,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "shulker",
    title: "The Shulker Choir",
    description: "Open the shell the End left shut",
    icon: SHELL,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop 2 ender pearls at the center",
        ],
        offering: Some((PEARL, 2)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: PEARL,
    count: 2,
    icon: PEARL,
    glow: 0x9A4DBB,
    sound: "minecraft:entity.shulker.open",
};

const CHOIR: OrbitDefaults = OrbitDefaults {
    shots: 4.0,
    wind_up: 0.6,
    interval: 0.55,
    fall: 0.75,
    warn: 0.35,
    radius: 2.4,
    damage: 7.0,
    scale: 1.1,
    range: 46.0,
    blocks: true,
};

const BLOOM: BurstDefaults = BurstDefaults {
    charge: 1.3,
    radius: 10.0,
    speed: 0.8,
    band: 0.8,
    height: 1.6,
    damage: 7.0,
};

const SHARDS: SweepDefaults = SweepDefaults {
    hits: 2.0,
    radius: 7.0,
    damage: 9.0,
    ground: 3.0,
    wind_up: 0.9,
    gap: 0.4,
    warn: 0.35,
};

const CHOIR_CUE: Cue = &[
    cue::layer(0, "block.amethyst_block.chime", 0.8, 1.6),
    cue::layer(0, "entity.shulker.ambient", 0.7, 1.6),
    cue::layer(5, "entity.shulker.shoot", 0.8, 1.9),
];
const BLOOM_CUE: Cue = &[
    cue::layer(0, "entity.shulker.open", 0.6, 2.5),
    cue::layer(0, "entity.shulker.ambient", 0.6, 1.8),
    cue::layer(6, "entity.shulker_bullet.hit", 0.8, 1.2),
];
const SHARDS_CUE: Cue = &[
    cue::layer(0, "entity.shulker.shoot", 0.9, 2.0),
    cue::layer(0, "entity.shulker.close", 0.6, 2.0),
    cue::layer(3, "entity.shulker_bullet.hit", 0.9, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 0.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 60,
    recovery_seconds: 1.8,
    base_armor: 14.0,
    base_toughness: 4.0,
    melee_damage: 6.0,
    knockback: 0.4,
    fire_resistance: false,
    icon: SHELL,
    glow: 0x9A4DBB,
    transition_sound: "minecraft:entity.shulker.open",
    death_sound: "minecraft:entity.shulker.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Choir::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Shulker Choir, a shulker grown into a small End fortress. Saved changes apply\n\
         # within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&specials::orbit_config("choir", &CHOIR));
    text.push_str(&moves::burst_config("shell_bloom", &BLOOM));
    text.push_str(&moves::sweep_config("shell_shards", &SHARDS));
    text.push_str(
        "\n[levitation_field]\n\
         # Seconds the field is drawn, its jitter and its orange warning.\n\
         wind_up_seconds = 1.6\n\
         jitter_seconds = 0.4\n\
         warn_seconds = 0.5\n\
         # The ring, exactly its zone.\n\
         radius = 5\n\
         # Soul damage inside, and how long it lifts a target (amplifier 1 = Levitation II).\n\
         damage = 6\n\
         levitation_seconds = 3\n\
         amplifier = 1\n\
         ground_height = 2\n",
    );
    text.push_str(
        "\n[shell_warp]\n\
         # How far from its mark it reopens, and how long the shell stays shut.\n\
         distance = 7\n\
         seconds = 0.4\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many ender pearls the altar's offering needs.\n\
         offering_count = 2\n",
    );
    text
}

pub struct Choir {
    last: Option<u32>,
    aura_in: i32,
}

impl Choir {
    fn new() -> Self {
        Self {
            last: None,
            aura_in: 0,
        }
    }
}

impl Brain for Choir {
    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let choir = Style {
            cue: CHOIR_CUE,
            ground: particles.reverse_portal,
            warn: particles.flame,
            air: particles.reverse_portal,
            impact_sound: "minecraft:entity.shulker_bullet.hit",
            kind,
            icon: SHELL,
            glow: 0x9A4DBB,
        };
        let bloom = Style {
            cue: BLOOM_CUE,
            ground: particles.sculk_soul,
            warn: particles.flame,
            air: particles.reverse_portal,
            impact_sound: "minecraft:entity.shulker.open",
            kind,
            icon: SHELL,
            glow: 0x9A4DBB,
        };
        let shards = Style {
            cue: SHARDS_CUE,
            ground: particles.reverse_portal,
            warn: particles.flame,
            air: particles.soul,
            impact_sound: "minecraft:entity.shulker.shoot",
            kind,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.45 {
                Orbit::start(cx, rng, target.id(), NAME, "choir", &CHOIR, choir)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.72 {
                Burst::start(cx, NAME, "shell_bloom", &BLOOM, bloom)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                warp::Warp::start(cx, rng, target.id())
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            }
        } else if roll < 0.28 {
            Orbit::start(cx, rng, target.id(), NAME, "choir", &CHOIR, choir)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.46 {
            Burst::start(cx, NAME, "shell_bloom", &BLOOM, bloom)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.64 {
            let aim = target.position(&*cx.host)?;
            field::Field::start(cx, rng, aim)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.82 {
            Sweep::start(cx, NAME, "shell_shards", &SHARDS, shards)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            warp::Warp::start(cx, rng, target.id())
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, _phase: usize) {
        self.aura_in -= 1;
        if self.aura_in <= 0 {
            self.aura_in = 8;
            if let (Some(particles), Some(at)) = (fx::particles(), cx.position()) {
                let ring = fx::ring([at[0], at[1] + 1.5, at[2]], 1.8, 12, 0.0);
                fx::points(cx.host, cx.level, particles.reverse_portal, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.shulker.open",
                eyes,
                4.0,
                0.6,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.reverse_portal,
                eyes,
                [1.4; 3],
                0.06,
                50,
            );
        }
    }

    fn rate(&self, _phase: usize, health: f32) -> f64 {
        if health > 0.5 { 1.0 } else { 1.3 }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.reverse_portal,
                [at[0], at[1] + 1.0, at[2]],
                [1.6; 3],
                0.1,
                60,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [1.4; 3], 0.08, 40);
        }
    }

    fn clean(&mut self, _host: &mut dyn ServerHost) {}
}
