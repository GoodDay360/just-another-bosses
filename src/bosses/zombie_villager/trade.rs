//! **The Bad Trade**: the Rotting Villager's emeralds on the ground.
//!
//! `Emerald Toss` drops a handful of emeralds around its target and hands them to the brain
//! through this small shared board (`Pending`, a list of trades waiting to be laid out). The
//! brain owns them from there: it spawns the emerald display, calls each trade **good** (bright
//! green, totem sparks, a chime) or **bad** (rotting moss-green, witch smoke, a low villager
//! grunt), watches for a player stepping onto it, and closes the trade when its time runs out.
//!
//! - A **good** trade: healing (instant health + regeneration) and a cure — Poison, Wither,
//!   Slowness and Hunger are lifted from the buyer.
//! - A **bad** trade: Poison and Slowness for a few seconds, and the rot feeds him (he heals a
//!   little).
//!
//! Both are plain data; the brain does every host call outside the lock.
use std::sync::{Arc, Mutex, MutexGuard};

use crate::common::cine::shape::P;

/// One emerald on the ground, waiting for a buyer.
#[derive(Clone, Copy, Debug)]
pub struct Trade {
    pub at: P,
    /// True: a good trade (heal + cure). False: a bad trade (hex + he feeds).
    pub good: bool,
    /// Ticks before the trade closes on its own.
    pub left: i32,
    /// Its full lifetime, for the closing ring.
    pub total: i32,
}

/// Trades an attack has tossed and the brain has yet to lay out.
pub type Pending = Arc<Mutex<Vec<Trade>>>;

pub fn new_pending() -> Pending {
    Arc::new(Mutex::new(Vec::new()))
}

pub fn lock(pending: &Pending) -> MutexGuard<'_, Vec<Trade>> {
    pending.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
