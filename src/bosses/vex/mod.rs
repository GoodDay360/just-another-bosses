//! The Unbidden Vex: a vex that was called once and never sent back. One phase.
//! Its blades circle it before diving, it flickers in to slash, screams, and brings the rest of
//! the summons with it.
use mod_api::{EquipmentSlot, Host, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Boss, Ctx, Progress, block, guarding_against};
use crate::common::config;
use crate::common::cue::{self, Cue, Playing};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain, Variant, VariantSpec};
use crate::common::rite::RiteSpec;

use crate::common::summoned::moves::{self, Burst, BurstDefaults, Ring, RingDefaults, Style};
use crate::common::summoned::specials::{self, Orbit, OrbitDefaults};

pub const KIND: &str = "minecraft:vex";
pub const NAME: &str = "vex";
pub const MARKER_TAG: &str = "just_another_bosses.vex";

const OWN_NAME: &str = "The Unbidden Vex";
const REACH: f64 = 32.0;
/// 26 x a vex's 14 HP = 364 effective HP: fast and small, but not a wall.
const FIGHT_SCALE: f64 = 26.0;

const SWORD: &str = "minecraft:iron_sword";
const CRYING: &str = "minecraft:crying_obsidian";
const LANTERN: &str = "minecraft:soul_lantern";
const EMERALD: &str = "minecraft:emerald";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(CRYING), Some(LANTERN), Some(CRYING)],
    [Some(LANTERN), None, Some(LANTERN)],
    [Some(CRYING), Some(LANTERN), Some(CRYING)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The summons is broken, and the vex is finally gone.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "An evoker summoned me and never dismissed me. I will not be sent back now.",
    text_color: "gray",
    size: 2.0,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "vex",
    title: "The Unbidden Vex",
    description: "Send it back where it came from",
    icon: SWORD,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop 8 emeralds at the center",
        ],
        offering: Some((EMERALD, 8)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: EMERALD,
    count: 8,
    icon: SWORD,
    glow: 0x8FA8D8,
    sound: "minecraft:entity.vex.ambient",
};

const BLADES: OrbitDefaults = OrbitDefaults {
    shots: 4.0,
    wind_up: 0.5,
    interval: 0.45,
    fall: 0.55,
    warn: 0.3,
    radius: 2.0,
    damage: 6.0,
    scale: 1.2,
    range: 34.0,
    blocks: true,
};

const IRE: RingDefaults = RingDefaults {
    wind_up: 1.0,
    jitter: 0.4,
    warn: 0.5,
    radius: 3.5,
    damage: 7.0,
    ground: 1.2,
    height: 1.0,
    scale: 1.0,
};

const WAIL: BurstDefaults = BurstDefaults {
    charge: 0.9,
    radius: 7.0,
    speed: 0.8,
    band: 0.8,
    height: 1.4,
    damage: 7.0,
};

const BLADES_CUE: Cue = &[
    cue::layer(0, "entity.vex.charge", 0.9, 1.7),
    cue::layer(0, "item.trident.throw", 0.7, 2.0),
    cue::layer(4, "entity.player.attack.sweep", 0.6, 1.8),
];
const FLICKER_CUE: Cue = &[
    cue::layer(0, "entity.vex.ambient", 0.9, 1.8),
    cue::layer(0, "entity.enderman.teleport", 0.7, 1.5),
    cue::layer(4, "entity.vex.charge", 0.6, 1.5),
];
const IRE_CUE: Cue = &[
    cue::layer(0, "entity.vex.ambient", 1.0, 2.0),
    cue::layer(0, "block.soul_sand.break", 0.7, 1.8),
    cue::layer(4, "entity.vex.charge", 0.7, 1.5),
];
const WAIL_CUE: Cue = &[
    cue::layer(0, "entity.vex.ambient", 1.2, 2.0),
    cue::layer(0, "entity.vex.charge", 0.9, 1.8),
    cue::layer(5, "entity.generic.explode", 0.5, 1.5),
];
const BROOD_CUE: Cue = &[
    cue::layer(0, "entity.vex.ambient", 1.1, 2.0),
    cue::layer(0, "entity.vex.charge", 0.8, 1.8),
    cue::layer(3, "entity.evoker.cast_spell", 0.6, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 3.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 40,
    recovery_seconds: 1.2,
    base_armor: 4.0,
    base_toughness: 1.0,
    melee_damage: 10.0,
    knockback: 0.1,
    fire_resistance: false,
    icon: SWORD,
    glow: 0x8FA8D8,
    transition_sound: "minecraft:entity.vex.ambient",
    death_sound: "minecraft:entity.vex.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Summons::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Unbidden Vex, a vex that was called once and never dismissed. Saved changes apply\n\
         # within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&specials::orbit_config("blades", &BLADES));
    text.push_str(
        "\n[flicker]\n\
         # Seconds it hangs in the air before the blink, and how far from its mark it appears.\n\
         seconds = 0.5\n\
         distance = 2.5\n\
         # The slash when it arrives: exactly its zone, and its damage.\n\
         radius = 2.5\n\
         damage = 6\n\
         ground_height = 1.2\n",
    );
    text.push_str(&moves::ring_config("ire", &IRE));
    text.push_str(&moves::burst_config("wail", &WAIL));
    text.push_str(
        "\n[brood]\n\
         # How many of the summons answer it.\n\
         count = 3\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many emeralds the altar's offering needs.\n\
         offering_count = 8\n",
    );
    text
}

struct Settings {
    brood: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            brood: values.count("brood.count", 3, 0, 8),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Flicker: a ring marks where it will appear, then it is there, sword first.

struct FlickerSettings {
    left: i32,
    distance: f64,
    radius: f64,
    damage: f32,
    ground: f64,
}

impl FlickerSettings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            left: ((values.ranged("flicker.seconds", 0.5, 0.05, 5.0) * 20.0).round() as i32).max(1),
            distance: values.ranged("flicker.distance", 2.5, 1.0, 12.0),
            radius: values.ranged("flicker.radius", 2.5, 0.5, 10.0),
            damage: values.ranged("flicker.damage", 6.0, 0.0, 100.0) as f32,
            ground: values.ranged("flicker.ground_height", 1.2, 0.0, 10.0),
        }
    }
}

struct Flicker {
    to: [f64; 3],
    left: i32,
    total: i32,
    tick: i32,
    settings: FlickerSettings,
    cue: Playing,
}

impl Flicker {
    fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, target: u32) -> Option<Self> {
        let settings = FlickerSettings::load();
        let from = cx.position()?;
        let aim = cx.aim_at(Some(target), 40.0)?;
        let dx = aim[0] - from[0];
        let dz = aim[2] - from[2];
        let len = (dx * dx + dz * dz).sqrt();
        if len < 0.5 {
            return None;
        }
        let spot = [
            aim[0] + dx / len * settings.distance,
            aim[1],
            aim[2] + dz / len * settings.distance,
        ];
        let to = cx.ground_below(spot, 4.0, 14.0).unwrap_or(spot);
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.vex.ambient",
                eyes,
                2.5,
                0.7,
            );
        }
        let total = settings.left;
        Some(Self {
            to,
            left: total,
            total: total.max(1),
            tick: 0,
            settings,
            cue: Playing::new(FLICKER_CUE),
        })
    }

    fn blow(&self, cx: &mut Ctx<'_>, at: [f64; 3]) {
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let horizontal = ((pos[0] - at[0]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
            if horizontal > self.settings.radius
                || pos[1] > at[1] + self.settings.ground
                || pos[1] < at[1] - 1.5
            {
                continue;
            }
            if let Some(slot) = guarding_against(&*cx.host, entity, at, Kind::Physical) {
                block(cx.host, cx.level, entity, slot, self.settings.damage);
                continue;
            }
            Kind::Physical.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.vex.attack",
            at,
            3.0,
            0.8,
        );
        if let Some(particles) = fx::particles() {
            let ring = fx::ring([at[0], at[1] + 0.4, at[2]], self.settings.radius, 20, 0.0);
            fx::points(cx.host, cx.level, particles.large_smoke, &ring);
            fx::burst(cx.host, cx.level, particles.smoke, at, [0.8; 3], 0.05, 25);
        }
    }
}

impl Attack for Flicker {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left <= 0 {
            return Progress::Done;
        }
        // The destination ring tightens as the blink nears.
        if let Some(particles) = fx::particles() {
            let left = (self.left as f64 / self.total as f64).max(0.0);
            let ring = fx::ring(
                [self.to[0], self.to[1] + 0.05, self.to[2]],
                self.settings.radius * (0.35 + left * 0.65),
                ((self.settings.radius * 4.0) as usize).clamp(10, 14),
                self.tick as f64 * 0.08,
            );
            moves::paint(
                cx.host,
                cx.level,
                if self.left <= 5 {
                    particles.flame
                } else {
                    particles.large_smoke
                },
                &ring,
                12,
                self.tick,
            );
        }
        self.tick += 1;
        self.left -= 1;
        if self.left <= 0 {
            if let (Some(from), Some(particles)) = (cx.position(), fx::particles()) {
                fx::burst(cx.host, cx.level, particles.large_smoke, from, [0.8; 3], 0.1, 30);
            }
            cx.entity.teleport_to(cx.host, self.to, None);
            if let Some(at) = cx.position() {
                self.blow(cx, at);
            }
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

pub struct Summons {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Summons {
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
        if settings.brood == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.brood, 3.0);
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

impl Brain for Summons {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [(SWORD, EquipmentSlot::MainHand, "The Grudge")];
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

        let blades = Style {
            cue: BLADES_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.vex.attack",
            kind,
            icon: SWORD,
            glow: 0x8FA8D8,
        };
        let ire = Style {
            cue: IRE_CUE,
            ground: particles.soul,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.soul_sand.break",
            kind: Kind::Soul,
            icon: "minecraft:soul_lantern",
            glow: 0x8FA8D8,
        };
        let wail = Style {
            cue: WAIL_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.vex.ambient",
            kind: Kind::Soul,
            icon: "minecraft:ghast_tear",
            glow: 0x8FA8D8,
        };
        let brood = Style {
            cue: BROOD_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.vex.ambient",
            kind,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.45 {
                Orbit::start(cx, rng, target.id(), NAME, "blades", &BLADES, blades)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.8 {
                Flicker::start(cx, rng, target.id())
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                self.adds.retain(|id| Self::alive(cx, *id));
                if self.adds.is_empty() {
                    self.call(cx, brood)
                } else {
                    Orbit::start(cx, rng, target.id(), NAME, "blades", &BLADES, blades)
                        .map(|move_| Box::new(move_) as Box<dyn Attack>)
                }
            }
        } else if roll < 0.24 {
            Orbit::start(cx, rng, target.id(), NAME, "blades", &BLADES, blades)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.46 {
            Flicker::start(cx, rng, target.id())
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.66 {
            let aim = cx.aim_at(Some(target.id()), REACH)?;
            Ring::start(cx, rng, aim, NAME, "ire", &IRE, ire)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.84 {
            Burst::start(cx, NAME, "wail", &WAIL, wail)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, brood)
            } else {
                Flicker::start(cx, rng, target.id())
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
                let ring = fx::ring([at[0], at[1] + 0.1, at[2]], 1.0, 8, 0.0);
                fx::points(cx.host, cx.level, particles.smoke, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.vex.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [0.9; 3], 0.05, 30);
        }
    }

    fn rate(&self, _phase: usize, health: f32) -> f64 {
        if health > 0.5 { 1.0 } else { 1.5 }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                at,
                [0.8; 3],
                0.1,
                40,
            );
            fx::burst(cx.host, cx.level, particles.explosion, at, [0.6; 3], 0.0, 2);
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
    }
}
