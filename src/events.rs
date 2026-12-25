//! Joining and leaving: the own messages instead of the server's, each once, and never one
//! that tells about a hidden player.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use soulshale_plugin::{
    Concurrent, Ctx, Load, OfflinePlayer, Owner, Player, Priority, Result, Text, Uuid, event,
    scheduler,
};

use crate::SoulAnnounce;
use crate::config::{JoinFile, Settings, Weighted};
use crate::core::{Core, lock};
use crate::game::commands::{self, Target};
use crate::game::visibility::{self, Seen};
use crate::game::{deliver, displays};
use crate::logic::rng::Rng;
use crate::render::Vars;

/// Ticks after a join until the others are told: by then vanish plugins have hidden the
/// player.
const BROADCAST_AFTER: u64 = 5;

/// A join or quit config that applies to a player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chosen {
    FirstJoin,
    Named(String),
}

impl Chosen {
    fn file<'a>(&self, settings: &'a Settings) -> Option<&'a JoinFile> {
        match self {
            Chosen::FirstJoin => Some(&settings.first_join),
            Chosen::Named(name) => settings.joins.get(name),
        }
    }
}

/// A join the others are not told about yet.
pub struct Pending {
    number: u64,
    name: String,
    chosen: Vec<Chosen>,
}

/// A leaving player as the others saw it.
pub struct Departure {
    seen: Seen,
}

/// The configs of a player: those of the random lists it has, then those it has the
/// permission for. `kind` is `join` or `quit`.
fn chosen(
    settings: &Settings,
    rng: &mut Rng,
    kind: &str,
    has: impl Fn(&str) -> bool,
) -> Vec<Chosen> {
    let lists = if kind == "join" {
        &settings.main.random_join_configs
    } else {
        &settings.main.random_quit_configs
    };
    let may = |name: &str| {
        settings.joins.contains_key(name) && has(&format!("soulannounce.{kind}.{name}"))
    };
    let mut out = Vec::new();
    for (list, entries) in lists {
        if !has(&format!("soulannounce.random{kind}.{list}")) {
            continue;
        }
        let weights: Vec<f64> = entries.iter().map(|e: &Weighted| e.weight).collect();
        let picked = rng.weighted(&weights).and_then(|at| entries.get(at));
        if let Some(entry) = picked.filter(|e| may(&e.config)) {
            out.push(Chosen::Named(entry.config.clone()));
        }
    }
    let named = settings.joins.keys().filter(|name| may(name));
    out.extend(named.map(|name| Chosen::Named(name.clone())));
    out
}

fn of_player(core: &Core, player: Uuid, kind: &str) -> Vec<Chosen> {
    let settings = core.settings();
    let has = |node: &str| Player::new(player).has_permission(node).unwrap_or(false);
    let mut rng = Rng::new(core.seed());
    chosen(&settings, &mut rng, kind, has)
}

/// What only the joining player gets.
fn welcome(core: &Arc<Core>, player: Uuid, name: &str, chosen: &[Chosen]) {
    let settings = core.settings();
    let vars = Vars::of(player, name, player);
    for file in chosen.iter().filter_map(|c| c.file(&settings)) {
        deliver::chat(&settings, player, &file.join.messages, &vars);
        deliver::elements(core, player, &file.join.elements(), &vars);
        deliver::sounds(core, player, &file.join.sounds, file.join.randomize_sounds);
    }
}

/// Whether this viewer may get the broadcasts of a config.
fn may_read(file: &JoinFile, viewer: Uuid) -> bool {
    let node = &file.visible_permission;
    node.is_empty() || Player::new(viewer).has_permission(node).unwrap_or(false)
}

fn announce_join(core: &Arc<Core>, ctx: &Ctx<'_>, player: Uuid, number: u64) -> Result<()> {
    let pending = {
        let mut all = lock(&core.pending);
        match all.get(&player.to_u128()) {
            Some(p) if p.number == number => all.remove(&player.to_u128()),
            _ => None,
        }
    };
    let Some(pending) = pending else {
        return Ok(());
    };
    let settings = core.settings();
    let seen = visibility::of(player)?;
    let target = Target {
        uuid: player,
        name: &pending.name,
    };
    for file in pending.chosen.iter().filter_map(|c| c.file(&settings)) {
        for &viewer in seen.by.iter().filter(|v| may_read(file, **v)) {
            let vars = Vars::of(player, &pending.name, viewer);
            deliver::chat(&settings, viewer, &file.join.broadcasts, &vars);
            let join = &file.join;
            deliver::sounds(
                core,
                viewer,
                &join.broadcast_sounds,
                join.randomize_broadcast_sounds,
            );
        }
        if !seen.hidden {
            commands::console(core, &file.join.commands, Some(target));
            commands::as_player(core, ctx, &file.join.as_player_commands, target);
        }
    }
    Ok(())
}

fn joined(core: &Arc<Core>, player: Uuid, name: String) -> Result<()> {
    let settings = core.settings();
    let first = settings.main.first_join_config_enabled
        && !OfflinePlayer::of(player)
            .play_times()?
            .is_some_and(|t| t.played_before);
    let chosen = if first {
        vec![Chosen::FirstJoin]
    } else {
        of_player(core, player, "join")
    };
    if chosen.is_empty() {
        return Ok(());
    }
    let number = core.joins.fetch_add(1, Ordering::Relaxed);
    let pending = Pending {
        number,
        name: name.clone(),
        chosen: chosen.clone(),
    };
    lock(&core.pending).insert(player.to_u128(), pending);
    let others = Arc::clone(core);
    scheduler::run_on(Owner::of_entity(player), BROADCAST_AFTER, move |ctx| {
        announce_join(&others, ctx, player, number)
    })?;
    let core = Arc::clone(core);
    scheduler::run_on(Owner::of_entity(player), 1, move |_| {
        welcome(&core, player, &name, &chosen);
        Ok(())
    })?;
    Ok(())
}

fn left(core: &Arc<Core>, player: Uuid, name: &str) -> Result<()> {
    let departure = lock(&core.departures).remove(&player.to_u128());
    // Gone before the others were told it had come: they are told neither.
    if lock(&core.pending).remove(&player.to_u128()).is_some() {
        return Ok(());
    }
    let Some(Departure { seen }) = departure else {
        return Ok(());
    };
    let settings = core.settings();
    let target = Target { uuid: player, name };
    let chosen = of_player(core, player, "quit");
    for file in chosen.iter().filter_map(|c| c.file(&settings)) {
        for &viewer in seen.by.iter().filter(|v| may_read(file, **v)) {
            let vars = Vars::of(player, name, viewer).leaving();
            deliver::chat(&settings, viewer, &file.quit.broadcasts, &vars);
            deliver::sounds(core, viewer, &file.quit.sounds, file.quit.randomize_sounds);
        }
        if !seen.hidden {
            commands::console(core, &file.quit.commands, Some(target));
        }
    }
    Ok(())
}

pub fn register(load: &mut Load<SoulAnnounce, Concurrent>) -> Result<()> {
    // Last, so that the server's message and other plugins' are replaced, not added to.
    load.on::<event::PlayerJoin>()
        .priority(Priority::HIGHEST)
        .handle(|this, _, e| {
            let player = e.player();
            lock(&this.core.departures).remove(&player.to_u128());
            if !this.core.settings().main.join_features {
                return Ok(());
            }
            e.set_message(&Text::plain(""));
            joined(&this.core, player, e.name().to_owned())
        })?;
    // First: a vanish plugin may show the player again while it leaves.
    load.on::<event::PlayerLeave>()
        .priority(Priority::LOWEST)
        .handle(|this, _, e| {
            let seen = visibility::of(e.player())?;
            lock(&this.core.departures).insert(e.player().to_u128(), Departure { seen });
            Ok(())
        })?;
    load.on::<event::PlayerLeave>()
        .priority(Priority::HIGHEST)
        .handle(|this, _, e| {
            let player = e.player();
            displays::clear(&this.core, Some(player));
            if !this.core.settings().main.quit_features {
                return Ok(());
            }
            e.set_message(&Text::plain(""));
            left(&this.core, player, e.name())
        })?;
    Ok(())
}

#[cfg(test)]
mod tests;
