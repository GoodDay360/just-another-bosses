//! Display props: block, item and text displays a boss builds its shows from, animated by
//! keyframes the client plays smoothly.
//!
//! A prop moves two ways, both interpolated by the client, so one call animates many ticks:
//! - [`Prop::pose`]: a new transformation (turn, size, offset around its spot) reached over
//!   `ticks`. It runs vanilla `/data merge entity @s {...}` as the display itself (Horizon's
//!   `merge_nbt` won't reload displays; the command does, as in vanilla), with
//!   `start_interpolation:0`. Paid for from the tick's command pool.
//! - [`Prop::glide`]: a teleport to a new spot and facing, eased over the display's
//!   `teleport_duration` (set at spawn).
//!
//! Props are helpers: spawned through `fx::summon_helper` (tagged `FX_TAG`, swept if a crash
//! saves one), removed with [`Prop::remove`]. An attack keeps its props and removes them in its
//! `clean_up`.
use mod_api::{Compound, PermissionLevel, ServerHost, Tag};

use super::budget::{self, Tier};
use super::shape::P;
use crate::FX_TAG;
use crate::common::fx;

/// What a prop shows.
#[derive(Clone, Copy, Debug)]
pub enum Body {
    /// A block (`minecraft:magma_block`, or with properties).
    Block(&'static str),
    /// An item model (`minecraft:trident`).
    Item(&'static str),
}

/// A prop's transformation around its spot: turned by `rot` (a quaternion), stretched by
/// `scale` per axis, then moved by `offset`; `spin` turns it again after the stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub rot: [f32; 4],
    pub scale: [f32; 3],
    pub offset: [f32; 3],
    pub spin: [f32; 4],
}

const NO_TURN: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

impl Pose {
    /// Unturned, at `scale`, unmoved (an item display's model is centred on its spot).
    pub const fn sized(scale: f32) -> Self {
        Self {
            rot: NO_TURN,
            scale: [scale; 3],
            offset: [0.0; 3],
            spin: NO_TURN,
        }
    }

    /// A block of `size` sitting centred on its spot (a block display's model grows from its
    /// corner), its base on the spot.
    pub const fn block(size: [f32; 3]) -> Self {
        Self {
            rot: NO_TURN,
            scale: size,
            offset: [-size[0] / 2.0, 0.0, -size[2] / 2.0],
            spin: NO_TURN,
        }
    }

    /// A block of `size` centred on its spot every way (for one that tumbles).
    pub const fn block_centred(size: [f32; 3]) -> Self {
        Self {
            rot: NO_TURN,
            scale: size,
            offset: [-size[0] / 2.0, -size[1] / 2.0, -size[2] / 2.0],
            spin: NO_TURN,
        }
    }

    pub const fn turned(self, rot: [f32; 4]) -> Self {
        Self { rot, ..self }
    }

    pub const fn spun(self, spin: [f32; 4]) -> Self {
        Self { spin, ..self }
    }

    pub const fn moved(self, offset: [f32; 3]) -> Self {
        Self { offset, ..self }
    }

    /// The `transformation` compound, for spawning.
    fn tag(&self) -> Tag {
        fx::compound(vec![
            ("left_rotation", fx::floats(&self.rot)),
            ("right_rotation", fx::floats(&self.spin)),
            ("translation", fx::floats(&self.offset)),
            ("scale", fx::floats(&self.scale)),
        ])
    }

    /// The same as SNBT, for `/data merge`.
    fn snbt(&self) -> String {
        format!(
            "{{left_rotation:{},right_rotation:{},translation:{},scale:{}}}",
            floats(&self.rot),
            floats(&self.spin),
            floats(&self.offset),
            floats(&self.scale),
        )
    }
}

fn floats(v: &[f32]) -> String {
    let parts: Vec<String> = v.iter().map(|f| format!("{:.4}f", f)).collect();
    format!("[{}]", parts.join(","))
}

/// How a prop is lit and outlined.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// An outline in this colour (0xRRGGBB), seen through nothing else.
    pub glow: Option<i32>,
    /// Always fully lit (a thing of light or fire), or lit by the world.
    pub lit: bool,
    /// Ticks a [`Prop::glide`] is eased over (0 to 59).
    pub glide_ticks: i32,
    /// How far it's seen (1.0 is 64 blocks).
    pub view_range: f32,
}

impl Style {
    pub const fn plain() -> Self {
        Self {
            glow: None,
            lit: false,
            glide_ticks: 2,
            view_range: 2.0,
        }
    }

    pub const fn lit() -> Self {
        Self {
            lit: true,
            ..Self::plain()
        }
    }

    pub const fn glowing(rgb: i32) -> Self {
        Self {
            glow: Some(rgb),
            lit: true,
            ..Self::plain()
        }
    }

    pub const fn glide(self, ticks: i32) -> Self {
        Self {
            glide_ticks: ticks,
            ..self
        }
    }
}

/// A display prop in the world.
#[derive(Debug)]
pub struct Prop {
    id: u32,
    /// Its last pose, so an unchanged one isn't sent again.
    pose: Pose,
}

impl Prop {
    /// Spawns `body` at `at` facing `facing` (`[yaw, pitch]`), in `pose`. None when the game
    /// refused it.
    pub fn spawn(
        host: &mut dyn ServerHost,
        dimension: &str,
        body: Body,
        at: P,
        facing: [f32; 2],
        pose: Pose,
        style: Style,
    ) -> Option<Self> {
        let (kind, mut nbt) = match body {
            Body::Block(block) => ("minecraft:block_display", block_nbt(block)),
            Body::Item(item) => (
                "minecraft:item_display",
                compound(vec![(
                    "item",
                    fx::compound(vec![("id", fx::string(item)), ("count", Tag::Int(1))]),
                )]),
            ),
        };
        nbt.insert("transformation".into(), pose.tag());
        nbt.insert("teleport_duration".into(), Tag::Int(style.glide_ticks.clamp(0, 59)));
        nbt.insert("interpolation_duration".into(), Tag::Int(0));
        nbt.insert("view_range".into(), fx::float(style.view_range));
        nbt.insert("Rotation".into(), fx::floats(&facing));
        if style.lit {
            nbt.insert(
                "brightness".into(),
                fx::compound(vec![("sky", Tag::Int(15)), ("block", Tag::Int(15))]),
            );
        }
        if let Some(glow) = style.glow {
            nbt.insert("Glowing".into(), Tag::Byte(1));
            nbt.insert("glow_color_override".into(), Tag::Int(glow));
        }
        nbt.insert("Tags".into(), Tag::List(vec![fx::string(FX_TAG)]));
        let id = fx::summon_helper(host, dimension, kind, at, nbt)?;
        Some(Self { id, pose })
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// Eases into `pose` over `ticks` (1 to 59; 0 snaps). False when this tick's command pool
    /// is dry (try again next tick) or the prop is gone.
    pub fn pose(&mut self, host: &mut dyn ServerHost, pose: Pose, ticks: i32, tier: Tier) -> bool {
        if pose == self.pose {
            return true;
        }
        let Some(entity) = host.entity(self.id) else {
            return false;
        };
        if !budget::spend_command(tier) {
            return false;
        }
        let line = format!(
            "data merge entity @s {{start_interpolation:0,interpolation_duration:{},transformation:{}}}",
            ticks.clamp(0, 59),
            pose.snbt()
        );
        let ok = entity.run_command(host, &line, PermissionLevel::Gamemasters);
        if ok {
            self.pose = pose;
        }
        ok
    }

    /// Moves to `at` (and turns to `facing`), eased over its style's glide ticks.
    pub fn glide(&self, host: &mut dyn ServerHost, at: P, facing: Option<[f32; 2]>) {
        if let Some(entity) = host.entity(self.id) {
            entity.teleport_to(host, at, facing);
        }
    }

    /// Where it is now.
    pub fn position(&self, host: &dyn ServerHost) -> Option<P> {
        host.entity(self.id)?.position(host)
    }

    /// Changes the block it shows (one command).
    pub fn set_block(&self, host: &mut dyn ServerHost, block: &str, tier: Tier) -> bool {
        let Some(entity) = host.entity(self.id) else {
            return false;
        };
        if !budget::spend_command(tier) {
            return false;
        }
        let (name, props) = split_state(block);
        let line = if props.is_empty() {
            format!("data merge entity @s {{block_state:{{Name:\"{name}\"}}}}")
        } else {
            format!("data merge entity @s {{block_state:{{Name:\"{name}\",Properties:{{{props}}}}}}}")
        };
        entity.run_command(host, &line, PermissionLevel::Gamemasters)
    }

    /// Removes it.
    pub fn remove(&self, host: &mut dyn ServerHost) {
        fx::discard_helper(host, self.id);
    }
}

/// Removes every prop in `props` and empties it.
pub fn remove_all(host: &mut dyn ServerHost, props: &mut Vec<Prop>) {
    for prop in props.drain(..) {
        prop.remove(host);
    }
}

fn compound(entries: Vec<(&str, Tag)>) -> Compound {
    let Tag::Compound(nbt) = fx::compound(entries) else {
        unreachable!()
    };
    nbt
}

/// `minecraft:oak_log[axis=x]` as its name and SNBT properties (`axis:"x"`).
fn split_state(block: &str) -> (&str, String) {
    match block.split_once('[') {
        Some((name, rest)) => {
            let props = rest.trim_end_matches(']');
            let snbt: Vec<String> = props
                .split(',')
                .filter_map(|kv| kv.split_once('='))
                .map(|(k, v)| format!("{k}:\"{v}\""))
                .collect();
            (name, snbt.join(","))
        }
        None => (block, String::new()),
    }
}

fn block_nbt(block: &str) -> Compound {
    let (name, _) = split_state(block);
    let mut state = Compound::new();
    state.insert("Name".into(), fx::string(name));
    if let Some((_, rest)) = block.split_once('[') {
        let mut props = Compound::new();
        for (k, v) in rest.trim_end_matches(']').split(',').filter_map(|kv| kv.split_once('=')) {
            props.insert(k.into(), fx::string(v));
        }
        state.insert("Properties".into(), Tag::Compound(props));
    }
    let mut nbt = Compound::new();
    nbt.insert("block_state".into(), Tag::Compound(state));
    nbt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pose_writes_valid_snbt() {
        let pose = Pose::block([2.0, 1.0, 2.0]);
        assert_eq!(
            pose.snbt(),
            "{left_rotation:[0.0000f,0.0000f,0.0000f,1.0000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f],translation:[-1.0000f,0.0000f,-1.0000f],scale:[2.0000f,1.0000f,2.0000f]}"
        );
    }

    #[test]
    fn block_states_split_into_name_and_properties() {
        assert_eq!(split_state("minecraft:stone"), ("minecraft:stone", String::new()));
        assert_eq!(
            split_state("minecraft:oak_log[axis=x,foo=bar]"),
            ("minecraft:oak_log", "axis:\"x\",foo:\"bar\"".to_owned())
        );
    }
}
