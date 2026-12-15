//! The Raid Captain, the pillager that leads a raid it never intends to end. A one-phase boss:
//! fewer bolts above half health, the whole rain below it.
use mod_api::{EquipmentSlot, Host, ServerHost, ItemStack, Identifier};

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

use crate::common::summoned::moves::{self, Rain, RainDefaults, Ring, RingDefaults, Style};
use crate::common::summoned::specials::{self, Steps, StepsDefaults, Zone, ZoneDefaults};

mod smoke;

pub const KIND: &str = "minecraft:pillager";
pub const NAME: &str = "pillager";
pub const MARKER_TAG: &str = "just_another_bosses.pillager";

const OWN_NAME: &str = "The Raid Captain";
const REACH: f64 = 44.0;
/// 21 x a pillager's 24 HP = 504 effective HP for one player, the Hollow's baseline.
const FIGHT_SCALE: f64 = 21.0;

const COBBLESTONE: &str = "minecraft:cobblestone";
const DARK_OAK: &str = "minecraft:dark_oak_log";
const CROSSBOW: &str = "minecraft:crossbow";
const ARROW: &str = "minecraft:arrow";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(COBBLESTONE), Some(DARK_OAK), Some(COBBLESTONE)],
    [Some(DARK_OAK), None, Some(DARK_OAK)],
    [Some(COBBLESTONE), Some(DARK_OAK), Some(COBBLESTONE)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The raid is over, and the horn will call no one else.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "You have walked into a raid that never ended.",
    text_color: "dark_red",
    size: 1.25,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "pillager",
    title: "The Raid Captain",
    description: "Break the captain who leads the raid",
    icon: CROSSBOW,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop a crossbow at the center",
        ],
        offering: Some((CROSSBOW, 1)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: CROSSBOW,
    count: 1,
    icon: CROSSBOW,
    glow: 0x9B2D2D,
    sound: "minecraft:event.raid.horn",
};

const VOLLEY: RainDefaults = RainDefaults {
    waves: 3.0,
    per_wave: 1.0,
    spread: 4.0,
    interval: 0.8,
    fall: 1.0,
    warn: 0.4,
    radius: 2.0,
    damage: 6.0,
    height: 22.0,
    scale: 1.0,
    range: 40.0,
};

const BARRAGE: StepsDefaults = StepsDefaults {
    count: 5.0,
    interval: 0.35,
    wind_up: 0.75,
    jitter: 0.25,
    warn: 0.35,
    radius: 2.2,
    damage: 5.0,
    drop_height: 20.0,
    scale: 1.0,
};

const MARK: RingDefaults = RingDefaults {
    wind_up: 1.8,
    jitter: 0.4,
    warn: 0.5,
    radius: 2.5,
    damage: 12.0,
    ground: 1.5,
    height: 24.0,
    scale: 1.2,
};

const FIREBOMB: ZoneDefaults = ZoneDefaults {
    wind_up: 1.3,
    jitter: 0.4,
    warn: 0.45,
    radius: 4.0,
    duration: 4.0,
    pulse: 0.8,
    damage: 5.0,
    scale: 1.0,
};

const VOLLEY_CUE: Cue = &[
    cue::layer(0, "item.crossbow.shoot", 1.0, 2.0),
    cue::layer(0, "entity.pillager.ambient", 0.7, 1.5),
    cue::layer(3, "item.crossbow.loading_end", 0.8, 1.5),
];
const BARRAGE_CUE: Cue = &[
    cue::layer(0, "item.crossbow.loading_middle", 0.7, 1.5),
    cue::layer(0, "entity.pillager.celebrate", 0.6, 1.4),
    cue::layer(5, "entity.arrow.shoot", 0.7, 1.9),
];
const MARK_CUE: Cue = &[
    cue::layer(0, "item.crossbow.loading_end", 0.5, 2.0),
    cue::layer(0, "entity.pillager.ambient", 0.6, 1.2),
    cue::layer(8, "item.crossbow.shoot", 1.0, 2.0),
];
const FIRE_CUE: Cue = &[
    cue::layer(0, "item.firecharge.use", 0.8, 1.7),
    cue::layer(0, "block.fire.ambient", 0.6, 1.2),
    cue::layer(6, "entity.blaze.shoot", 0.7, 1.4),
];
const CALL_CUE: Cue = &[
    cue::layer(0, "event.raid.horn", 0.6, 2.5),
    cue::layer(0, "entity.pillager.celebrate", 0.8, 2.0),
    cue::layer(5, "entity.pillager.ambient", 0.7, 1.5),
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
    first_cooldown: 50,
    recovery_seconds: 1.8,
    base_armor: 10.0,
    base_toughness: 3.0,
    melee_damage: 8.0,
    knockback: 0.4,
    fire_resistance: false,
    icon: CROSSBOW,
    glow: 0x9B2D2D,
    transition_sound: "minecraft:event.raid.horn",
    death_sound: "minecraft:entity.pillager.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Pillager::new(id)))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Raid Captain, the pillager that leads the raid. Saved changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&moves::rain_config("volley", &VOLLEY));
    text.push_str(&moves::ring_config("raiders_mark", &MARK));
    text.push_str(&specials::steps_config("barrage", &BARRAGE));
    text.push_str(&specials::zone_config("firebomb", &FIREBOMB));
    text.push_str(
        "\n[smoke_step]\n\
         # How far back it steps, and how long the puff lasts.\n\
         distance = 10\n\
         seconds = 0.5\n",
    );
    text.push_str(
        "\n[reinforcements]\n\
         # How many pillagers answer the horn.\n\
         count = 2\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many crossbows the altar's offering needs.\n\
         offering_count = 1\n",
    );
    text
}

struct Settings {
    reinforcements: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            reinforcements: values.count("reinforcements.count", 2, 0, 6),
        }
    }
}

pub struct Pillager {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Pillager {
    fn new(_id: u32) -> Self {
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
        if settings.reinforcements == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.reinforcements, 4.0);
        self.summon_in = 400;
        if let Some(eyes) = cx.eyes() {
            let mut cue = cue::Playing::new(style.cue);
            while cue.tick(cx.host, cx.level, eyes) {}
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 4.0, 0.7);
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.5; 3], 0.05, 30);
            }
        }
        None
    }
}

impl Brain for Pillager {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:leather_helmet", EquipmentSlot::Head, "Red Hood"),
            ("minecraft:leather_chestplate", EquipmentSlot::Chest, "Raider's Coat"),
            ("minecraft:leather_boots", EquipmentSlot::Feet, "Raider's Boots"),
            (CROSSBOW, EquipmentSlot::MainHand, "The Long Toll"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
        // A quiver in the off hand: the display only, so the raids never run dry.
        if let Some(quiver) = quiver(cx.host) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::OffHand, Some(quiver));
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let volley = Style {
            cue: VOLLEY_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.arrow.hit",
            kind,
            icon: ARROW,
            glow: 0xA0A0A0,
        };
        let barrage = Style {
            cue: BARRAGE_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.flame,
            impact_sound: "minecraft:entity.arrow.hit_player",
            kind,
            icon: ARROW,
            glow: 0xA0A0A0,
        };
        let mark = Style {
            cue: MARK_CUE,
            ground: particles.electric_spark,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.wood.break",
            kind,
            icon: ARROW,
            glow: 0xC04040,
        };
        let fire = Style {
            cue: FIRE_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.flame,
            impact_sound: "minecraft:block.fire.extinguish",
            kind,
            icon: "minecraft:fire_charge",
            glow: 0xFF7020,
        };
        let call = Style {
            cue: CALL_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:event.raid.horn",
            kind,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.40 {
                Rain::start_shielded(cx, rng, target.id(), NAME, "volley", &VOLLEY, volley)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.65 {
                let aim = target.position(&*cx.host)?;
                Ring::start(cx, rng, aim, NAME, "raiders_mark", &MARK, mark)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.85 {
                Steps::start(cx, rng, target.id(), NAME, "barrage", &BARRAGE, barrage)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                smoke::Smoke::start(cx, rng, target.id())
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            }
        } else if roll < 0.20 {
            Rain::start_shielded(cx, rng, target.id(), NAME, "volley", &VOLLEY, volley)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.38 {
            Steps::start(cx, rng, target.id(), NAME, "barrage", &BARRAGE, barrage)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.56 {
            let aim = target.position(&*cx.host)?;
            Zone::start(cx, rng, aim, NAME, "firebomb", &FIREBOMB, fire)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.74 {
            let aim = target.position(&*cx.host)?;
            Ring::start(cx, rng, aim, NAME, "raiders_mark", &MARK, mark)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.88 {
            smoke::Smoke::start(cx, rng, target.id())
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, call)
            } else {
                Rain::start_shielded(cx, rng, target.id(), NAME, "volley", &VOLLEY, volley)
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
            self.aura_in = 8;
            if let (Some(particles), Some(at)) = (fx::particles(), cx.position()) {
                let ring = fx::ring([at[0], at[1] + 0.2, at[2]], 1.8, 10, 0.0);
                fx::points(cx.host, cx.level, particles.smoke, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.pillager.ambient",
                eyes,
                3.5,
                0.6,
            );
            fx::burst(cx.host, cx.level, particles.smoke, eyes, [1.3; 3], 0.05, 30);
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.0; 3], 0.04, 20);
        }
    }

    fn rate(&self, _phase: usize, health: f32) -> f64 {
        if health > 0.5 { 1.0 } else { 1.35 }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                [at[0], at[1] + 1.2, at[2]],
                [1.5; 3],
                0.1,
                50,
            );
            fx::burst(cx.host, cx.level, particles.smoke, at, [1.5; 3], 0.08, 40);
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
    }
}

/// The off-hand quiver: a bundle of arrows, shown, never spent.
fn quiver(host: &mut dyn ServerHost) -> Option<ItemStack> {
    let id = Identifier::parse(ARROW).ok()?;
    let mut stack = ItemStack::of(host.item_key(&id)?);
    let _ = stack.set_count(16);
    Some(stack)
}
