//! Joining and leaving: the own messages instead of the server's, each once, and never one
//! that tells about a hidden player.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use soulshale_plugin::{
    Concurrent, Ctx, DataHolder, Load, OfflinePlayer, Owner, Player, Priority, Result, Text, Uuid,
    event, scheduler,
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

/// Persistent data of a player whose first join was not announced yet.
const FIRST_JOIN_DUE: &str = "first_join_due";

/// A join or quit config that applies to a player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chosen {
    FirstJoin,
    Named(String),
}

impl Chosen {
    fn file<'a>(&self, settings: &'a Settings) -> Option<&'a JoinFile> {
        match self {
            Chosen::FirstJoin => settings.first_join.as_ref(),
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

/// A leaving player as the others saw it, with its configs: a permission plugin may drop
/// its permissions before the leave is announced.
pub struct Departure {
    seen: Seen,
    chosen: Vec<Chosen>,
}

/// The configs of a player: one of each random list it has, then those it has the
/// permission for and no such list names. `kind` is `join` or `quit`.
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
    let mut picked: Vec<&str> = Vec::new();
    let mut listed = HashSet::new();
    for (list, entries) in lists {
        if !has(&format!("soulannounce.random{kind}.{list}")) {
            continue;
        }
        let known: Vec<&Weighted> = entries
            .iter()
            .filter(|e| settings.joins.contains_key(&e.config))
            .collect();
        let weights: Vec<f64> = known.iter().map(|e| e.weight).collect();
        if let Some(entry) = rng.weighted(&weights).and_then(|at| known.get(at)) {
            listed.extend(known.iter().map(|e| e.config.as_str()));
            if !picked.contains(&entry.config.as_str()) {
                picked.push(&entry.config);
            }
        }
    }
    let named = settings.joins.keys().map(String::as_str);
    let named = named.filter(|name| may(name) && !listed.contains(name));
    picked
        .into_iter()
        .chain(named)
        .map(|name| Chosen::Named(name.to_owned()))
        .collect()
}

fn of_player(core: &Core, player: Uuid, kind: &str) -> Vec<Chosen> {
    let settings = core.settings();
    let has = |node: &str| Player::new(player).has_permission(node).unwrap_or(false);
    let mut rng = Rng::new(core.seed());
    chosen(&settings, &mut rng, kind, has)
}

/// Whether one of these configs tells the others about a join or a leave.
fn tells(settings: &Settings, chosen: &[Chosen], kind: &str) -> bool {
    chosen.iter().filter_map(|c| c.file(settings)).any(|f| {
        if kind == "join" {
            !f.join.broadcasts.is_empty()
        } else {
            !f.quit.broadcasts.is_empty()
        }
    })
}

/// Whether the server's message is taken out. With a broken config file it stays when no own
/// one comes, unless somebody may not see the player.
fn replaces_message(broken: bool, tells: bool, hidden: bool) -> bool {
    !broken || tells || hidden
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
    let mut vars = Vars::of(player, &pending.name, player);
    let configs = pending.chosen.iter();
    for (chosen, file) in configs.filter_map(|c| Some((c, c.file(&settings)?))) {
        for &viewer in seen.by.iter().filter(|v| may_read(file, **v)) {
            vars.read_by(viewer);
            deliver::chat(&settings, viewer, &file.join.broadcasts, &vars);
            let join = &file.join;
            deliver::sounds(
                core,
                viewer,
                &join.broadcast_sounds,
                join.randomize_broadcast_sounds,
            );
        }
        if runs_commands(chosen, seen.hidden) {
            commands::console(core, &file.join.commands, Some(target));
            commands::as_player(core, ctx, &file.join.as_player_commands, target);
        }
    }
    if finishes_first_join(&settings, &pending.chosen) {
        first_join_done(ctx, player)?;
    }
    Ok(())
}

/// Whether a join config runs its commands. Those of a first join come once in a player's
/// life, so also for a player somebody cannot see: any viewer can hide any player.
fn runs_commands(chosen: &Chosen, hidden: bool) -> bool {
    *chosen == Chosen::FirstJoin || !hidden
}

/// Whether a join with these configs was the first one for good. Not while `first-join.toml`
/// cannot be read: nothing of it ran, so it stays due.
fn finishes_first_join(settings: &Settings, chosen: &[Chosen]) -> bool {
    chosen.contains(&Chosen::FirstJoin) && Chosen::FirstJoin.file(settings).is_some()
}

/// Notes that the first join is over, only after its commands ran: until then the next join
/// counts as the first one.
fn first_join_done(ctx: &Ctx<'_>, player: Uuid) -> Result<()> {
    if ctx.entity(player).remove_data(FIRST_JOIN_DUE).is_ok() {
        return Ok(());
    }
    // A command moved the player to another owner: taken off there.
    scheduler::run_on(Owner::of_entity(player), 0, move |ctx| {
        ctx.entity(player).remove_data(FIRST_JOIN_DUE)
    })?;
    Ok(())
}

/// Whether this join counts as the first one: also a later one when the first was over
/// before the others were told and its commands run.
fn first_join(ctx: &Ctx<'_>, player: Uuid) -> Result<bool> {
    let entity = ctx.entity(player);
    let first = entity.has_data(FIRST_JOIN_DUE)?
        || !OfflinePlayer::of(player)
            .play_times()?
            .is_some_and(|t| t.played_before);
    if first {
        entity.put_data(FIRST_JOIN_DUE, true)?;
    }
    Ok(first)
}

/// Welcomes a player and tells the others a little later; returns its configs.
fn joined(core: &Arc<Core>, ctx: &Ctx<'_>, player: Uuid, name: String) -> Result<Vec<Chosen>> {
    let settings = core.settings();
    let first = settings.main.first_join_config_enabled && first_join(ctx, player)?;
    let chosen = if first {
        vec![Chosen::FirstJoin]
    } else {
        of_player(core, player, "join")
    };
    if chosen.is_empty() {
        return Ok(chosen);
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
    let welcomed = chosen.clone();
    scheduler::run_on(Owner::of_entity(player), 1, move |_| {
        welcome(&core, player, &name, &welcomed);
        Ok(())
    })?;
    Ok(chosen)
}

fn left(core: &Arc<Core>, player: Uuid, name: &str, departure: Departure) -> Result<()> {
    let Departure { seen, chosen } = departure;
    let settings = core.settings();
    let target = Target { uuid: player, name };
    let mut vars = Vars::of(player, name, player).leaving();
    for file in chosen.iter().filter_map(|c| c.file(&settings)) {
        for &viewer in seen.by.iter().filter(|v| may_read(file, **v)) {
            vars.read_by(viewer);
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
        .handle(|this, ctx, e| {
            let player = e.player();
            lock(&this.core.departures).remove(&player.to_u128());
            let settings = this.core.settings();
            if !settings.main.join_features {
                return Ok(());
            }
            if !settings.broken {
                e.set_message(&Text::plain(""));
            }
            let chosen = joined(&this.core, ctx, player, e.name().to_owned())?;
            if settings.broken {
                let tells = tells(&settings, &chosen, "join");
                if replaces_message(true, tells, visibility::of(player)?.hidden) {
                    e.set_message(&Text::plain(""));
                }
            }
            Ok(())
        })?;
    // First: a vanish plugin may show the player again while it leaves, and a permission
    // plugin drops its permissions.
    load.on::<event::PlayerLeave>()
        .priority(Priority::LOWEST)
        .handle(|this, _, e| {
            let player = e.player();
            let departure = Departure {
                seen: visibility::of(player)?,
                chosen: of_player(&this.core, player, "quit"),
            };
            lock(&this.core.departures).insert(player.to_u128(), departure);
            Ok(())
        })?;
    load.on::<event::PlayerLeave>()
        .priority(Priority::HIGHEST)
        .handle(|this, _, e| {
            let player = e.player();
            displays::clear(&this.core, Some(player));
            let departure = lock(&this.core.departures).remove(&player.to_u128());
            // Gone before the others were told it had come: they are told neither.
            let unannounced = lock(&this.core.pending).remove(&player.to_u128()).is_some();
            let settings = this.core.settings();
            if !settings.main.quit_features {
                return Ok(());
            }
            let (tells, hidden) = departure.as_ref().map_or((false, false), |d| {
                (tells(&settings, &d.chosen, "quit"), d.seen.hidden)
            });
            if replaces_message(settings.broken, tells, hidden) {
                e.set_message(&Text::plain(""));
            }
            match departure {
                Some(departure) if !unannounced => left(&this.core, player, e.name(), departure),
                _ => Ok(()),
            }
        })?;
    Ok(())
}

#[cfg(test)]
mod tests;
