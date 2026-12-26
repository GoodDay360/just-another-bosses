//! The Greedy Villager builds like a player: it places **real blocks** in the world (every one
//! recorded and put back when the fight ends — in `Brain::clean`, so on death, phase change,
//! unload or server stop, nothing it built is left behind).
//!
//! Two builds, picked by the dice:
//! - **Tower:** it stacks planks under itself and hops up, one block at a time, like a player
//!   towering up out of reach;
//! - **Wall:** it throws up a three-wide, two-high plank wall between itself and its prey for
//!   cover from arrows and charges. Cells that aren't free, or that a player stands in, are
//!   left alone (nobody gets walled in).
use std::sync::{Arc, Mutex};

use mod_api::{BlockState, BlockUpdateFlags, HostBlockStates, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::fx;
use crate::common::rng::Rng;

use super::REACH;

const PLANK: &str = "minecraft:oak_planks";
/// How tall the tower goes and how far ahead the wall stands.
const TOWER: i32 = 3;
const WALL_AHEAD: f64 = 2.6;

fn flags() -> BlockUpdateFlags {
    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS
}

/// One block the Villager placed, and the state it replaced (and the dimension it lives in).
pub struct Placed {
    dimension: String,
    pos: [i32; 3],
    old: BlockState,
    new: BlockState,
}

/// Every block the Villager has placed this fight; shared with its brain so the brain can put
/// the world back on cleanup.
pub type Plan = Arc<Mutex<Vec<Placed>>>;

pub fn new_plan() -> Plan {
    Arc::new(Mutex::new(Vec::new()))
}

/// Puts every block the Villager placed back the way it found it (only where its own block is
/// still standing). Call from the brain's `clean`.
pub fn restore_all(host: &mut dyn ServerHost, plan: &Plan) {
    let placed = {
        let mut guard = plan.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *guard)
    };
    for p in placed {
        let Some(level) = host.level(&p.dimension) else {
            continue;
        };
        if level.block_state(&*host, p.pos) == Some(p.new) {
            let _ = level.set_block(host, p.pos, p.old, flags());
        }
    }
}

enum Mode {
    Tower { placed: i32, wait: i32 },
    Wall { cells: Vec<[i32; 3]>, next: usize, wait: i32 },
    Settle { left: i32 },
}

pub struct BuildUp {
    plan: Plan,
    mode: Mode,
    tick: i32,
}

impl BuildUp {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        plan: Plan,
        tower: bool,
    ) -> Option<Self> {
        cx.position()?;
        if tower {
            let mode = Mode::Tower { placed: 0, wait: 4 };
            return Some(Self { plan, mode, tick: 0 });
        }
        // Wall: three wide, two high, perpendicular to the line to the prey.
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH).unwrap_or(me);
        let dir = shape_flat_dir(me, aim);
        let perp = [-dir[1], dir[0]];
        let base = [
            (me[0] + dir[0] * WALL_AHEAD).floor() as i32,
            (me[1] + 0.05).floor() as i32,
            (me[2] + dir[1] * WALL_AHEAD).floor() as i32,
        ];
        let _ = rng;
        let mut cells = Vec::new();
        for row in 0..2 {
            for col in -1..=1 {
                cells.push([
                    base[0] + (perp[0] * col as f64).round() as i32,
                    base[1] + row,
                    base[2] + (perp[1] * col as f64).round() as i32,
                ]);
            }
        }
        Some(Self {
            plan,
            mode: Mode::Wall {
                cells,
                next: 0,
                wait: 2,
            },
            tick: 0,
        })
    }

    /// Places one plank at `pos` if it's free and no player stands there. Returns true when a
    /// block was placed (or the cell was intentionally skipped).
    fn place(&mut self, cx: &mut Ctx<'_>, pos: [i32; 3], skip_bodies: bool) -> bool {
        let Some(old) = cx.level.block_state(&*cx.host, pos) else {
            return false;
        };
        if cx.host.block_states().replaceable(old) != Some(true) {
            return false;
        }
        if skip_bodies {
            for player in cx.fighter_entities(REACH) {
                if let Some(at) = player.position(&*cx.host) {
                    let half = 0.4;
                    let (px, py, pz) = (at[0], at[1], at[2]);
                    let inside = f64::from(pos[0]) + 1.0 > px - half
                        && f64::from(pos[0]) < px + half
                        && f64::from(pos[2]) + 1.0 > pz - half
                        && f64::from(pos[2]) < pz + half
                        && f64::from(pos[1]) + 1.0 > py
                        && f64::from(pos[1]) < py + 1.8;
                    if inside {
                        return true;
                    }
                }
            }
        }
        let Some(new) = cx.host.block_state_id(PLANK) else {
            return false;
        };
        if cx.level.set_block(cx.host, pos, new, flags()).is_err() {
            return false;
        }
        {
            let mut guard = self
                .plan
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.push(Placed {
                dimension: cx.dimension.to_owned(),
                pos,
                old,
                new,
            });
        }
        let at = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 0.5,
            f64::from(pos[2]) + 0.5,
        ];
        fx::sound(cx.host, cx.level, "minecraft:block.wood.place", at, 1.6, 1.0);
        look::puff(
            cx.host,
            cx.level,
            &Look::block(PLANK).spread(0.35, 0.35, 0.35).speed(0.06).count(5),
            at,
            Tier::Show,
        );
        true
    }
}

fn shape_flat_dir(a: [f64; 3], b: [f64; 3]) -> [f64; 2] {
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let len = (dx * dx + dz * dz).sqrt();
    if len < 1e-6 {
        [1.0, 0.0]
    } else {
        [dx / len, dz / len]
    }
}

impl Attack for BuildUp {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mode = std::mem::replace(&mut self.mode, Mode::Settle { left: 0 });
        self.mode = match mode {
            Mode::Tower { placed, wait } => {
                if placed >= TOWER {
                    Mode::Settle { left: 6 }
                } else if wait > 1 {
                    Mode::Tower {
                        placed,
                        wait: wait - 1,
                    }
                } else {
                    let Some(at) = cx.position() else {
                        return Progress::Done;
                    };
                    let cell = [
                        at[0].floor() as i32,
                        at[1].floor() as i32,
                        at[2].floor() as i32,
                    ];
                    if self.place(cx, cell, false) {
                        cx.entity.teleport_to(cx.host, [at[0], at[1] + 1.0, at[2]], None);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::block(PLANK).spread(0.3, 0.2, 0.3).speed(0.04).count(4),
                            [at[0], at[1] + 0.1, at[2]],
                            Tier::Show,
                        );
                        Mode::Tower {
                            placed: placed + 1,
                            wait: 5,
                        }
                    } else {
                        Mode::Settle { left: 4 }
                    }
                }
            }
            Mode::Wall {
                cells,
                mut next,
                wait,
            } => {
                if next >= cells.len() {
                    Mode::Settle { left: 6 }
                } else if wait > 1 {
                    Mode::Wall {
                        cells,
                        next,
                        wait: wait - 1,
                    }
                } else {
                    while next < cells.len() {
                        let pos = cells[next];
                        next += 1;
                        if self.place(cx, pos, true) {
                            break;
                        }
                    }
                    Mode::Wall {
                        cells,
                        next,
                        wait: 3,
                    }
                }
            }
            Mode::Settle { left } => {
                if left <= 1 {
                    return Progress::Done;
                }
                Mode::Settle { left: left - 1 }
            }
        };
        let _ = self.tick;
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
