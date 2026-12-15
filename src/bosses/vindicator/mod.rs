//! The Last Vindicator: a vindicator whose orders outlived the one who gave them. One phase.
//! It carves a lane with its thrown axe, sweeps its blade, drops sentence on marked spots,
//! splits the ground, and brings the household guard.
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

use crate::common::summoned::moves::{self, Burst, BurstDefaults, Style, Sweep, SweepDefaults};
use crate::common::summoned::specials::{self, Line, LineDefaults, Steps, StepsDefaults};

pub const KIND: &str = "minecraft:vindicator";
pub const NAME: &str = "vindicator";
pub const MARKER_TAG: &str = "just_another_bosses.vindicator";

const OWN_NAME: &str = "The Last Vindicator";
const REACH: f64 = 30.0;
/// 25 x a vindicator's 24 HP = 600 effective HP: a heavy hitter with a heavy body.
const FIGHT_SCALE: f64 = 25.0;

const AXE: &str = "minecraft:iron_axe";
const PLANKS: &str = "minecraft:dark_oak_planks";
const COBBLE: &str = "minecraft:cobblestone";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(PLANKS), Some(COBBLE), Some(PLANKS)],
    [Some(COBBLE), None, Some(COBBLE)],
    [Some(PLANKS), Some(COBBLE), Some(PLANKS)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The order is finished, and the last vindicator falls.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The house gave me an order before it fell. I am still carrying it out.",
    text_color: "dark_red",
    size: 1.35,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "vindicator",
    title: "The Last Vindicator",
    description: "End the order that outlived its house",
    icon: AXE,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &["Lay it flat on the ground", "Drop an iron axe at the center"],
        offering: Some((AXE, 1)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: AXE,
    count: 1,
    icon: AXE,
    glow: 0xA84030,
    sound: "minecraft:entity.vindicator.ambient",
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

const VERDICT: LineDefaults = LineDefaults {
    wind_up: 1.0,
    jitter: 0.35,
    lock: 0.35,
    width: 1.5,
    range: 30.0,
    damage: 14.0,
    travel: 0.25,
    scale: 2.4,
    blocks: true,
};

const SENTENCE: StepsDefaults = StepsDefaults {
    count: 3.0,
    interval: 0.65,
    wind_up: 0.8,
    jitter: 0.25,
    warn: 0.35,
    radius: 2.2,
    damage: 10.0,
    drop_height: 14.0,
    scale: 1.2,
};

const QUAKE: BurstDefaults = BurstDefaults {
    charge: 1.0,
    radius: 7.5,
    speed: 0.8,
    band: 0.8,
    height: 1.4,
    damage: 10.0,
};

const CLEAVE_CUE: Cue = &[
    cue::layer(0, "entity.vindicator.attack", 1.0, 1.8),
    cue::layer(0, "entity.player.attack.sweep", 0.8, 1.5),
    cue::layer(3, "block.wood.break", 0.6, 1.5),
];
const VERDICT_CUE: Cue = &[
    cue::layer(0, "entity.vindicator.celebrate", 0.8, 1.5),
    cue::layer(0, "item.trident.throw", 0.8, 1.6),
    cue::layer(5, "entity.vindicator.attack", 0.8, 1.7),
];
const SENTENCE_CUE: Cue = &[
    cue::layer(0, "block.anvil.place", 0.7, 1.5),
    cue::layer(0, "entity.vindicator.ambient", 0.8, 1.6),
    cue::layer(6, "block.wood.break", 0.8, 1.2),
];
const QUAKE_CUE: Cue = &[
    cue::layer(0, "entity.vindicator.ambient", 1.0, 2.0),
    cue::layer(0, "block.stone.break", 0.7, 1.8),
    cue::layer(5, "entity.generic.explode", 0.7, 1.5),
];
const GUARD_CUE: Cue = &[
    cue::layer(0, "entity.vindicator.ambient", 1.1, 2.0),
    cue::layer(0, "entity.pillager.ambient", 0.6, 1.8),
    cue::layer(3, "entity.vindicator.celebrate", 0.7, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 8.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 35,
    recovery_seconds: 1.2,
    base_armor: 15.0,
    base_toughness: 4.0,
    melee_damage: 14.0,
    knockback: 0.4,
    fire_resistance: false,
    icon: AXE,
    glow: 0xA84030,
    transition_sound: "minecraft:entity.vindicator.ambient",
    death_sound: "minecraft:entity.vindicator.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Verdict::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Last Vindicator, a vindicator still carrying out an order nobody survives to recall.\n\
         # Saved changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&moves::sweep_config("cleave", &CLEAVE));
    text.push_str(&specials::line_config("verdict", &VERDICT));
    text.push_str(&specials::steps_config("sentence", &SENTENCE));
    text.push_str(&moves::burst_config("quake", &QUAKE));
    text.push_str(
        "\n[guard]\n\
         # How many of the household guard answer it.\n\
         count = 2\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many iron axes the altar's offering needs.\n\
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

pub struct Verdict {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Verdict {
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

impl Brain for Verdict {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:iron_helmet", EquipmentSlot::Head, "Household Helm"),
            ("minecraft:iron_chestplate", EquipmentSlot::Chest, "Household Plate"),
            ("minecraft:iron_leggings", EquipmentSlot::Legs, "Household Greaves"),
            ("minecraft:iron_boots", EquipmentSlot::Feet, "Household Boots"),
            (AXE, EquipmentSlot::MainHand, "The Verdict"),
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
        let verdict = Style {
            cue: VERDICT_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.vindicator.attack",
            kind,
            icon: AXE,
            glow: 0xB8B8B8,
        };
        let sentence = Style {
            cue: SENTENCE_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.wood.break",
            kind,
            icon: AXE,
            glow: 0xB8B8B8,
        };
        let quake = Style {
            cue: QUAKE_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.stone.break",
            kind,
            icon: "minecraft:anvil",
            glow: 0xA84030,
        };
        let guard = Style {
            cue: GUARD_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.vindicator.ambient",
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
                Line::start(cx, rng, target.id(), NAME, "verdict", &VERDICT, verdict)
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
        } else if roll < 0.44 {
            Line::start(cx, rng, target.id(), NAME, "verdict", &VERDICT, verdict)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.62 {
            Steps::start(cx, rng, target.id(), NAME, "sentence", &SENTENCE, sentence)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.82 {
            Burst::start(cx, NAME, "quake", &QUAKE, quake)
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
                fx::points(cx.host, cx.level, particles.smoke, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.vindicator.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.0; 3], 0.05, 30);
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
