//! What events, commands, tasks and providers share. No lock here is held across a call into
//! the server.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use soulshale_plugin::{Result, raw};

use crate::config::{Default_, Settings};
use crate::events::{Departure, Pending};
use crate::game::displays::Displays;
use crate::logic::rng::Rng;
use crate::logic::timetable::{Plan, Timetable};

/// The most problems remembered, so that each is reported once.
const REMEMBERED: usize = 256;

pub struct Core {
    pub dir: PathBuf,
    settings: RwLock<Arc<Settings>>,
    pub timetable: Mutex<Timetable>,
    pub rng: Mutex<Rng>,
    pub displays: Mutex<Displays>,
    /// Joins whose broadcast is still to be sent.
    pub pending: Mutex<HashMap<u128, Pending>>,
    /// Who could see a leaving player, noted before other plugins handle the leave.
    pub departures: Mutex<HashMap<u128, Departure>>,
    /// Problems already reported.
    warned: Mutex<HashSet<String>>,
    /// The number of the last join, to tell a rejoin apart.
    pub joins: AtomicU64,
}

/// Takes a lock; a panic elsewhere must not stop the plugin.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn timetable(settings: &Settings) -> Timetable {
    if !settings.main.enable_broadcasts {
        return Timetable::default();
    }
    Timetable::new(settings.messages.iter().map(|(name, file)| Plan {
        name: name.clone(),
        interval: file.interval,
        startup_delay: file.startup_delay,
        messages: file.messages.len(),
        random: file.random_message_order,
    }))
}

impl Core {
    pub fn new(dir: PathBuf, settings: Settings) -> Core {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(0));
        Core {
            dir,
            timetable: Mutex::new(timetable(&settings)),
            settings: RwLock::new(Arc::new(settings)),
            rng: Mutex::new(Rng::new(seed)),
            displays: Mutex::default(),
            pending: Mutex::default(),
            departures: Mutex::default(),
            warned: Mutex::default(),
            joins: AtomicU64::new(0),
        }
    }

    pub fn settings(&self) -> Arc<Settings> {
        Arc::clone(&self.settings.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Takes over settings read again; the broadcasts start anew.
    pub fn replace(&self, settings: Settings) {
        let fresh = timetable(&settings);
        *self
            .settings
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Arc::new(settings);
        *lock(&self.timetable) = fresh;
    }

    /// Writes a warning the first time it happens.
    pub fn warn_once(&self, problem: String) {
        let mut warned = lock(&self.warned);
        let fresh = warned.len() < REMEMBERED && warned.insert(problem.clone());
        drop(warned);
        if fresh {
            soulshale_plugin::warn!("{problem}");
        }
    }

    pub fn seed(&self) -> u64 {
        lock(&self.rng).next()
    }
}

/// Registers the permission nodes of the config files. Without this a node nobody registered
/// would belong to every operator.
pub fn register_permissions(settings: &Settings) -> Result<()> {
    let node = |node: String, default: Default_| {
        use soulshale_plugin::abi::commands::permission_default as raw_default;
        let fallback = match default {
            Default_::Everyone => raw_default::TRUE,
            Default_::Operators => raw_default::OP,
            Default_::Nobody => raw_default::FALSE,
        };
        raw::commands::register_permission(&node, fallback)
    };
    for (name, file) in &settings.messages {
        node(
            format!("soulannounce.messages.{name}"),
            file.permission_default,
        )?;
    }
    for (name, file) in &settings.joins {
        node(format!("soulannounce.join.{name}"), file.permission_default)?;
        node(format!("soulannounce.quit.{name}"), file.permission_default)?;
    }
    for name in settings.main.random_join_configs.keys() {
        node(format!("soulannounce.randomjoin.{name}"), Default_::Nobody)?;
    }
    for name in settings.main.random_quit_configs.keys() {
        node(format!("soulannounce.randomquit.{name}"), Default_::Nobody)?;
    }
    Ok(())
}
