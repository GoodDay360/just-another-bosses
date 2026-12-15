//! The Cinder Knight: a wither skeleton that swore to hold a gate long after the gate burned.
//! One phase. It sweeps its blade, looses a wave of black fire down a lane, calls the flame down
//! on its mark, and does not tire.
use mod_api::{EquipmentSlot, Host, ServerHost};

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

use crate::common::summoned::moves::{self, Burst, BurstDefaults, Ring, RingDefaults, Style, Sweep, SweepDefaults};
use crate::common::summoned::specials::{self, Line, LineDefaults};

pub const KIND: &str = "minecraft:wither_skeleton";
pub const NAME: &str = "wither_skeleton";
pub const MARKER_TAG: &str = "just_another_bosses.wither_skeleton";

const OWN_NAME: &str = "The Cinder Knight";
const REACH: f64 = 30.0;
/// 25 x a wither skeleton's 20 HP = 500 effective HP.
const FIGHT_SCALE: f64 = 25.0;

const SWORD: &str = "minecraft:stone_sword";
const SKULL: &str = "minecraft:wither_skeleton_skull";
const SOUL_SAND: &str = "minecraft:soul_sand";
const BLACKSTONE: &str = "minecraft:blackstone";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(SOUL_SAND), Some(BLACKSTONE), Some(SOUL_SAND)],
    [Some(BLACKSTONE), None, Some(BLACKSTONE)],
    [Some(SOUL_SAND), Some(BLACKSTONE), Some(SOUL_SAND)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The oath is kept, and the knight can finally rest.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I swore to hold this gate, and death has not released me.",
    text_color: "gray",
    size: 1.25,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "wither_skeleton",
    title: "The Cinder Knight",
    description: "Release the knight from its oath",
    icon: SKULL,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop a wither skeleton skull at the center",
        ],
        offering: Some((SKULL, 1)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: SKULL,
    count: 1,
    icon: SKULL,
    glow: 0x606060,
    sound: "minecraft:entity.wither_skeleton.ambient",
};

const CLEAVE: SweepDefaults = SweepDefaults {
    hits: 3.0,
    radius: 4.0,
    damage: 10.0,
    ground: 2.0,
    wind_up: 0.6,
    gap: 0.35,
    warn: 0.3,
};

const CINDER: LineDefaults = LineDefaults {
    wind_up: 1.0,
    jitter: 0.35,
    lock: 0.35,
    width: 2.0,
    range: 26.0,
    damage: 10.0,
    travel: 0.35,
    scale: 2.2,
    blocks: false,
};

const FLAME: RingDefaults = RingDefaults {
    wind_up: 1.0,
    jitter: 0.4,
    warn: 0.5,
    radius: 3.5,
    damage: 8.0,
    ground: 1.2,
    height: 1.2,
    scale: 1.0,
};

const ROAR: BurstDefaults = BurstDefaults {
    charge: 1.0,
    radius: 7.0,
    speed: 0.8,
    band: 0.8,
    height: 1.4,
    damage: 8.0,
};

const CLEAVE_CUE: Cue = &[
    cue::layer(0, "entity.wither_skeleton.ambient", 1.0, 1.8),
    cue::layer(0, "entity.player.attack.sweep", 0.8, 1.5),
    cue::layer(3, "block.bone_block.break", 0.6, 1.5),
];
const CINDER_CUE: Cue = &[
    cue::layer(0, "entity.blaze.shoot", 0.9, 1.4),
    cue::layer(0, "entity.wither_skeleton.step", 0.7, 1.5),
    cue::layer(5, "entity.wither_skeleton.ambient", 0.9, 1.8),
];
const FLAME_CUE: Cue = &[
    cue::layer(0, "entity.wither_skeleton.ambient", 1.0, 2.0),
    cue::layer(0, "block.soul_sand.break", 0.7, 1.8),
    cue::layer(5, "block.fire.ambient", 0.8, 1.5),
];
const ROAR_CUE: Cue = &[
    cue::layer(0, "entity.wither_skeleton.ambient", 1.2, 2.0),
    cue::layer(0, "entity.wither.shoot", 0.7, 1.8),
    cue::layer(5, "entity.generic.explode", 0.6, 1.5),
];
const GUARD_CUE: Cue = &[
    cue::layer(0, "entity.wither_skeleton.ambient", 1.1, 2.0),
    cue::layer(0, "block.soul_sand.place", 0.7, 1.8),
    cue::layer(3, "entity.wither_skeleton.step", 0.7, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 2.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 35,
    recovery_seconds: 1.2,
    base_armor: 12.0,
    base_toughness: 3.0,
    melee_damage: 12.0,
    knockback: 0.35,
    fire_resistance: true,
    icon: SKULL,
    glow: 0x606060,
    transition_sound: "minecraft:entity.wither_skeleton.ambient",
    death_sound: "minecraft:entity.wither_skeleton.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Oath::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Cinder Knight, a wither skeleton that kept a burned gate. Saved changes apply within\n\
         # a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&moves::sweep_config("cleave", &CLEAVE));
    text.push_str(&specials::line_config("cinder_wave", &CINDER));
    text.push_str(&moves::ring_config("flame", &FLAME));
    text.push_str(&moves::burst_config("roar", &ROAR));
    text.push_str(
        "\n[guard]\n\
         # How many of the burned watch answer it.\n\
         count = 2\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many wither skeleton skulls the altar's offering needs.\n\
         offering_count = 1\n",
    );
    text
}

struct Settings {
    guard: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            guard: values.count("guard.count", 2, 0, 8),
        }
    }
}

pub struct Oath {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Oath {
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
        if settings.guard == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.guard, 3.0);
        self.summon_in = 300;
        if let Some(eyes) = cx.eyes() {
            let mut cue = cue::Playing::new(style.cue);
            while cue.tick(cx.host, cx.level, eyes) {}
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 3.0, 0.7);
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.0; 3], 0.05, 30);
            }
        }
        None
    }
}

impl Brain for Oath {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:chainmail_helmet", EquipmentSlot::Head, "Blighted Helm"),
            ("minecraft:chainmail_chestplate", EquipmentSlot::Chest, "Blighted Hauberk"),
            ("minecraft:chainmail_leggings", EquipmentSlot::Legs, "Blighted Greaves"),
            ("minecraft:chainmail_boots", EquipmentSlot::Feet, "Blighted Boots"),
            (SWORD, EquipmentSlot::MainHand, "The Blight"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let cleave = Style {
            cue: CLEAVE_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.player.attack.sweep",
            kind,
            icon: "",
            glow: 0,
        };
        let cinder = Style {
            cue: CINDER_CUE,
            ground: particles.soul_fire_flame,
            warn: particles.flame,
            air: particles.soul_fire_flame,
            impact_sound: "minecraft:entity.wither.shoot",
            kind: Kind::Soul,
            icon: SKULL,
            glow: 0x606060,
        };
        let flame = Style {
            cue: FLAME_CUE,
            ground: particles.soul_fire_flame,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.soul_sand.break",
            kind: Kind::Soul,
            icon: "minecraft:soul_campfire",
            glow: 0x606060,
        };
        let roar = Style {
            cue: ROAR_CUE,
            ground: particles.soul_fire_flame,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.wither_skeleton.ambient",
            kind: Kind::Soul,
            icon: "minecraft:blaze_powder",
            glow: 0x606060,
        };
        let guard = Style {
            cue: GUARD_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.wither_skeleton.ambient",
            kind,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.45 {
                Sweep::start(cx, NAME, "cleave", &CLEAVE, cleave)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.80 {
                Line::start(cx, rng, target.id(), NAME, "cinder_wave", &CINDER, cinder)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                self.adds.retain(|id| Self::alive(cx, *id));
                if self.adds.is_empty() {
                    self.call(cx, guard)
                } else {
                    Sweep::start(cx, NAME, "cleave", &CLEAVE, cleave)
                        .map(|move_| Box::new(move_) as Box<dyn Attack>)
                }
            }
        } else if roll < 0.22 {
            Sweep::start(cx, NAME, "cleave", &CLEAVE, cleave)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.42 {
            Line::start(cx, rng, target.id(), NAME, "cinder_wave", &CINDER, cinder)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.62 {
            let aim = cx.aim_at(Some(target.id()), REACH)?;
            Ring::start(cx, rng, aim, NAME, "flame", &FLAME, flame)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.82 {
            Burst::start(cx, NAME, "roar", &ROAR, roar)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, guard)
            } else {
                Burst::start(cx, NAME, "roar", &ROAR, roar)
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
                let ring = fx::ring([at[0], at[1] + 0.1, at[2]], 1.1, 8, 0.0);
                fx::points(cx.host, cx.level, particles.soul_fire_flame, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.wither_skeleton.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.0; 3], 0.05, 30);
            fx::burst(cx.host, cx.level, particles.soul_fire_flame, eyes, [0.7; 3], 0.05, 20);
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
                particles.large_smoke,
                [at[0], at[1] + 0.6, at[2]],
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
