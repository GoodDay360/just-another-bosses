//! The Hoardkeeper's own kit: **The Toll** (`toll`) laid out and watched here, its orbiting gold,
//! its arrival, its turn below half health and its death.
//!
//! The presence owns everything on the ground: it lays out the coins attacks drop, watches them
//! drift to the Hoardkeeper or get snatched by a player, stacks the golden armor he gains from
//! the coins he reabsorbs (a transient `minecraft:armor` modifier, removed in `clean_up`), and
//! shows those stacks as a ring of gold ingots over his head.
use mod_api::{
    ActiveEffect, AttributeModifier, AttributeOperation, EntityRef, Identifier, ModifierLifetime,
    ServerHost,
};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave, Vortex};
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::rng::Rng;

use super::hit::{GLOW, GOLD};
use super::toll::{self, Settings};
use super::{chain, coin_toll, lanes, cage};

pub struct PiglinKit;

pub static KIT: PiglinKit = PiglinKit;

impl Kit for PiglinKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::GildedSovereign::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::hoard_opens(at))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        [
            toll::CONFIG,
            coin_toll::CONFIG,
            lanes::CONFIG,
            cage::CONFIG,
            chain::CONFIG,
        ]
        .join("\n")
    }

    fn start(
        &self,
        index: usize,
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        _enraged: bool,
    ) -> Option<Box<dyn Attack>> {
        match index {
            0 => coin_toll::CoinToll::start(cx, rng, focus).map(|m| Box::new(m) as Box<dyn Attack>),
            1 => lanes::GoldenLanes::start(cx, rng, focus).map(|m| Box::new(m) as Box<dyn Attack>),
            2 => cage::GildedCage::start(cx, rng).map(|m| Box::new(m) as Box<dyn Attack>),
            3 => chain::DebtChain::start(cx, rng, focus).map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Hoard::default())
    }
}

/// The gold blast of the Hoardkeeper's heavier beats.
pub const GOLD_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:enchanted_hit", 3), ("minecraft:poof", 2)],
    sound: "minecraft:entity.piglin.celebrate",
};

const ARMOR_ID: &str = "just_another_bosses:toll_armor";
const ARMOR_ATTR: &str = "minecraft:armor";

const ARRIVE: Score = &[
    hit(0, "entity.piglin.celebrate", 0.55, 4.0),
    hit(0, "block.bell.resonate", 0.6, 4.0),
    roll(3, "block.amethyst_block.chime", 0.65, 2.5, 4, 4, 0.06),
    hit(14, "item.goat_horn.sound.7", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.piglin.angry", 0.5, 4.0),
    hit(0, "item.goat_horn.sound.7", 0.55, 4.5),
    roll(3, "item.armor.equip_gold", 0.6, 2.5, 4, 4, 0.05),
    hit(38, "block.anvil.land", 0.55, 3.5),
];
const DEATH: Score = &[
    hit(0, "entity.piglin.death", 0.55, 4.0),
    hit(0, "block.netherite_block.break", 0.55, 3.5),
    roll(4, "item.armor.equip_gold", 0.6, 2.0, 4, 5, -0.05),
    hit(18, "block.bell.resonate", 0.55, 3.0),
];

struct Coin {
    at: P,
    left: i32,
    delay: i32,
    prop: Option<Prop>,
}

struct Stack {
    left: i32,
    prop: Option<Prop>,
}

#[derive(Default)]
struct Hoard {
    pieces: Vec<Prop>,
    coins: Vec<Coin>,
    stacks: Vec<Stack>,
    boss: Option<u32>,
    last_health: f32,
    spin: f64,
    tick: i32,
    k: f64,
    started: bool,
    turn_sound: Option<Playing>,
    armor_applied: f64,
    flash: i32,
}

impl Hoard {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.started {
            self.started = true;
            self.boss = Some(cx.entity.id());
            self.last_health = cx.living.health(&*cx.host).unwrap_or(0.0);
            self.k = super::hit::bulk(cx);
        }
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let k = self.k.max(0.5);
        for i in 0..3 {
            let pose = Pose::sized(0.6 * k as f32)
                .turned(shape::quat([0.2, 1.0, 0.1], i as f32 * 1.1));
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:gold_ingot"),
                shape::up(feet, 1.3 * k),
                [0.0, 0.0],
                pose,
                Style::glowing(GLOW).glide(2),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.16) + i as f64).sin() * 0.07;
            prop.glide(
                cx.host,
                [feet[0] + radius * a.cos(), feet[1] + lift + bob, feet[2] + radius * a.sin()],
                None,
            );
        }
    }

    fn place_stacks(&mut self, cx: &mut Ctx<'_>, k: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.stacks.len().max(1) as f64;
        for (i, stack) in self.stacks.iter().enumerate() {
            let a = self.spin * 1.4 + i as f64 / n * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.2) + i as f64 * 1.7).sin() * 0.08;
            let at = [
                feet[0] + 0.85 * k * a.cos(),
                feet[1] + 2.35 * k + bob,
                feet[2] + 0.85 * k * a.sin(),
            ];
            if let Some(prop) = &stack.prop {
                prop.glide(cx.host, at, None);
            }
        }
    }

    fn apply_armor(&mut self, host: &mut dyn ServerHost, amount: f64) {
        if (self.armor_applied - amount).abs() < 1e-6 {
            return;
        }
        self.armor_applied = amount;
        let Some(living) = self.boss.and_then(|id| host.entity(id)).and_then(|e| host.living(e)) else {
            return;
        };
        if amount <= 0.0 {
            if let Ok(id) = Identifier::parse(ARMOR_ID) {
                living.remove_attribute_modifier(host, ARMOR_ATTR, &id);
            }
            return;
        }
        if let Ok(id) = Identifier::parse(ARMOR_ID) {
            let modifier = AttributeModifier::new(id, amount, AttributeOperation::AddValue);
            living.replace_attribute_modifier(host, ARMOR_ATTR, modifier, ModifierLifetime::Transient);
        }
    }

    fn absorb(&mut self, cx: &mut Ctx<'_>, settings: &Settings) {
        let Some(boss) = self.boss else { return };
        if self.stacks.len() >= settings.max_stacks.max(1) {
            // At the cap: the oldest stack is refreshed.
            if let Some(first) = self.stacks.first_mut() {
                first.left = settings.armor_ticks.max(1);
            }
        } else {
            let k = self.k.max(0.5);
            let pose = Pose::sized(0.45 * k as f32);
            let at = cx.position().map(|p| shape::up(p, 2.35 * k)).unwrap_or([0.0; 3]);
            let prop = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:gold_ingot"),
                at,
                [0.0, 0.0],
                pose,
                Style::glowing(GLOW).glide(2),
            );
            if self.stacks.len() >= 6 {
                // Only six rings are drawn; the rest is armor alone.
                self.stacks.push(Stack { left: settings.armor_ticks.max(1), prop: None });
            } else {
                self.stacks.push(Stack { left: settings.armor_ticks.max(1), prop });
            }
        }
        if let Some(feet) = cx.position() {
            let center = shape::up(feet, 1.6 * self.k);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Glow).spread(0.6, 0.6, 0.6).speed(0.05).count(10),
                center,
                Tier::Show,
            );
            sound::play(cx.host, cx.level, "entity.piglin.celebrate", center, 1.6, 0.8, Tier::Show);
            sound::play(cx.host, cx.level, "block.amethyst_block.chime", center, 1.4, 0.9, Tier::Show);
        }
        self.flash = 8;
        let _ = boss;
    }
}

impl Presence for Hoard {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let k = self.k.max(0.5);
        let chest = shape::up(feet, 1.4 * k);
        stage::play(cx.host, cx.dimension, stage::Sound::new(chest, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(feet, 7.0, 14, super::hit::AIM));
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(feet, 6.0, 0.7 * k, 8, 10, Look::of(Pt::Glow).spread(0.2, 0.3, 0.2)),
        );
        impact::blast(cx.host, cx.level, Some(cx.entity), chest, &GOLD_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:gold_block", feet, 6, 0.5, 0.3, rng);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        let k = self.k.max(0.5);
        let settings = Settings::load();
        // A hit landed on him? That is the Toll's cue for coins? No: the Toll is all in his moves.
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        self.last_health = health;
        // Orbiting gold.
        self.spin += if mood.enraged { 0.2 } else { 0.1 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 1.35 } else { 1.15 }) * mood.size.max(0.5);
            self.place(cx, radius, 1.35 * mood.size.max(0.5));
            self.place_stacks(cx, k);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &GOLD,
                shape::up(feet, 1.2 * k),
                Tier::Ambient,
            );
        }
        if self.flash > 0 {
            self.flash -= 1;
        } else if self.armor_applied > 0.0 && self.tick % 10 == 0 {
            if let Some(feet) = cx.position() {
                let ring = shape::ring(shape::up(feet, 0.15), 1.3 * k, 12, self.tick as f64 * 0.2);
                look::draw(cx.host, cx.level, &Look::dust(0xF2C230, 1.1), &ring, Tier::Ambient);
            }
        }
        // Lay out the coins the moves dropped.
        if let Some(boss) = self.boss {
            let drops = toll::take_drops(boss);
            for at in drops {
                let pose = Pose::sized(0.7 * k as f32);
                let prop = Prop::spawn(
                    cx.host,
                    cx.dimension,
                    Body::Item("minecraft:gold_ingot"),
                    shape::up(at, 0.55),
                    [0.0, 0.0],
                    pose,
                    Style::glowing(GLOW).glide(2),
                );
                sound::play(cx.host, cx.level, "entity.experience_orb.pickup", at, 1.0, 1.3, Tier::Show);
                look::puff(
                    cx.host,
                    cx.level,
                    &GOLD.spread(0.2, 0.15, 0.2).count(4),
                    shape::up(at, 0.4),
                    Tier::Show,
                );
                self.coins.push(Coin {
                    at,
                    left: settings.coin_ticks,
                    delay: settings.magnet_delay,
                    prop,
                });
            }
        }
        // The coins: lie still, then drift to him; players can snatch them first.
        let boss_pos = cx.position();
        let fighters = cx.fighter_entities(super::REACH);
        let mut i = 0;
        while i < self.coins.len() {
            let mut coin = Coin {
                at: self.coins[i].at,
                left: self.coins[i].left,
                delay: self.coins[i].delay,
                prop: None,
            };
            let prop = self.coins[i].prop.take();
            coin.left -= 1;
            coin.delay -= 1;
            let dx = boss_pos.map(|b| shape::flat_distance(coin.at, b)).unwrap_or(99.0);
            // A player steps on it.
            let mut grabbed: Option<EntityRef> = None;
            for entity in &fighters {
                if let Some(pos) = entity.position(&*cx.host)
                    && shape::flat_distance(pos, coin.at) <= settings.pickup_radius
                    && (pos[1] - coin.at[1]).abs() <= 2.0
                {
                    grabbed = Some(*entity);
                    break;
                }
            }
            if let Some(entity) = grabbed {
                if let Some(p) = prop {
                    p.remove(cx.host);
                }
                if let Some(key) = cx.host.effect_key("minecraft:speed")
                    && let Some(living) = cx.host.living(entity)
                {
                    living.add_effect(
                        cx.host,
                        &ActiveEffect::new(key, settings.speed_ticks.max(1), 0, false, true, true),
                    );
                }
                if let Some(at) = entity.position(&*cx.host) {
                    let chest = shape::up(at, 1.0);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::EnchantedHit).spread(0.3, 0.4, 0.3).count(8),
                        chest,
                        Tier::Show,
                    );
                    sound::play(cx.host, cx.level, "entity.experience_orb.pickup", chest, 1.4, 1.5, Tier::Show);
                    sound::play(cx.host, cx.level, "block.amethyst_block.chime", chest, 1.2, 1.2, Tier::Show);
                }
                self.coins.remove(i);
                continue;
            }
            // Reabsorbed: near him, or expired.
            if dx <= settings.absorb_radius || coin.left <= 0 {
                if let Some(p) = prop {
                    p.remove(cx.host);
                }
                if coin.left > 0 {
                    self.absorb(cx, &settings);
                }
                self.coins.remove(i);
                continue;
            }
            // Drift toward him once the delay is over.
            if coin.delay <= 0
                && let Some(b) = boss_pos
            {
                let step = settings.magnet_speed;
                let to = shape::flat_dir(coin.at, b);
                coin.at[0] += to[0] * step;
                coin.at[2] += to[1] * step;
                coin.at[1] += (b[1] - coin.at[1]).clamp(-0.1, 0.1);
            }
            if let Some(p) = prop {
                let bob = (self.tick as f64 * 0.2 + i as f64).sin() * 0.08;
                p.glide(cx.host, shape::up(coin.at, 0.55 + bob), None);
                if self.tick % 4 == 0 && i % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &GOLD.spread(0.08, 0.08, 0.08).count(1),
                        shape::up(coin.at, 0.6),
                        Tier::Ambient,
                    );
                }
                self.coins[i].prop = Some(p);
            }
            self.coins[i].at = coin.at;
            self.coins[i].left = coin.left;
            self.coins[i].delay = coin.delay;
            i += 1;
        }
        // The golden armor stacks tick down.
        let mut changed = false;
        let mut j = 0;
        while j < self.stacks.len() {
            self.stacks[j].left -= 1;
            if self.stacks[j].left <= 0 {
                if let Some(prop) = self.stacks[j].prop.take() {
                    prop.remove(cx.host);
                }
                self.stacks.remove(j);
                changed = true;
            } else {
                j += 1;
            }
        }
        let want = self.stacks.len() as f64 * settings.armor_per_coin;
        if changed || (self.armor_applied - want).abs() > 1e-6 {
            self.apply_armor(cx.host, want);
        }
        if let Some(feet) = cx.position() {
            self.place_stacks(cx, k);
            let _ = feet;
        }
    }

    fn enrage_ticks(&self) -> i32 {
        52
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let k = self.k.max(0.5);
        let chest = shape::up(feet, 1.4 * k);
        if t == 0 {
            self.turn_sound = Some(Playing::new(TURN));
            stage::play(
                cx.host,
                cx.dimension,
                Vortex {
                    center: chest,
                    radius: 6.0,
                    height: 3.5,
                    ticks: 38,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::Glow),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, chest)
        {
            self.turn_sound = None;
        }
        self.spin += 0.3;
        self.tick += 1;
        if t % 2 == 0 {
            self.place(cx, (1.15 + 0.3 * ((t as f64 * 0.2).sin().abs())) * k, 1.35);
        }
        if t % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &GOLD.spread(0.9, 0.7, 0.9).speed(0.04).count(10),
                shape::up(feet, 1.4),
                Tier::Show,
            );
        }
        if t == 38 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.5), 0xFFF4C2, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.2),
                &Blast { radius: 5.0, centre: "minecraft:explosion_emitter", ..GOLD_BLAST },
                Tier::Show,
            );
            stage::play(cx.host, cx.dimension, Shockwave::new(feet, 10.0, 16, super::hit::AIM));
            Debris::burst(cx.host, cx.dimension, "minecraft:gold_block", feet, 8, 0.6, 0.3, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else {
            self.clean_all(cx.host);
            return;
        };
        let k = self.k.max(0.5);
        let chest = shape::up(feet, 1.3 * k);
        for coin in self.coins.drain(..) {
            if let Some(prop) = coin.prop {
                prop.remove(cx.host);
            }
        }
        for stack in self.stacks.drain(..) {
            if let Some(prop) = stack.prop {
                prop.remove(cx.host);
            }
        }
        self.apply_armor(cx.host, 0.0);
        for prop in self.pieces.drain(..) {
            if let Some(at) = prop.position(&*cx.host) {
                Debris::fling(
                    cx.host,
                    cx.dimension,
                    "minecraft:gold_block",
                    at,
                    [rng.range(-0.15, 0.15), 0.22, rng.range(-0.15, 0.15)],
                    feet[1],
                    0.25,
                    rng,
                );
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(chest, DEATH));
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(feet, 13.0, 0.7, 24, 34, Look::of(Pt::SignalSmoke).spread(0.2, 0.4, 0.2).speed(0.02)),
        );
        impact::blast(cx.host, cx.level, None, chest, &GOLD_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:gold_block", feet, 10, 0.7, 0.3, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.clean_all(host);
    }
}

impl Hoard {
    fn clean_all(&mut self, host: &mut dyn ServerHost) {
        for coin in self.coins.drain(..) {
            if let Some(prop) = coin.prop {
                prop.remove(host);
            }
        }
        for stack in self.stacks.drain(..) {
            if let Some(prop) = stack.prop {
                prop.remove(host);
            }
        }
        self.apply_armor(host, 0.0);
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
        if let Some(boss) = self.boss {
            toll::clear(boss);
        }
    }
}
