//! Running the command lines of the config files.

use std::sync::Arc;

use soulshale_plugin::{Ctx, Player, Sender, Uuid, World, run_console};

use crate::core::Core;
use crate::logic::console::{self, Subject};

/// A player a command is run for.
#[derive(Debug, Clone, Copy)]
pub struct Target<'a> {
    pub uuid: Uuid,
    pub name: &'a str,
}

fn prepared(core: &Core, command: &str, target: Option<Target<'_>>) -> Option<String> {
    let uuid = target
        .map(|t| console::uuid_text(t.uuid.to_u128()))
        .unwrap_or_default();
    let world = target
        .and_then(|t| Player::new(t.uuid).position().ok())
        .and_then(|p| World(p.world).dimension().ok())
        .unwrap_or_default();
    let subject = target.map(|t| Subject {
        name: t.name,
        uuid: &uuid,
        world: &world,
    });
    let settings = core.settings();
    let own = settings.main.placeholders.keys().map(String::as_str);
    match console::prepare(command, subject, own) {
        Ok(line) => Some(line),
        Err(why) => {
            core.warn_once(format!("command '{command}' is not run: {}", why.reason()));
            None
        }
    }
}

/// Runs lines as the console, for a player or once for nobody.
pub fn console<'a>(
    core: &Arc<Core>,
    commands: impl IntoIterator<Item = &'a String>,
    target: Option<Target<'_>>,
) {
    for command in commands {
        let Some(line) = prepared(core, command, target) else {
            continue;
        };
        if let Err(e) = run_console(&line) {
            soulshale_plugin::warn!("console command '{line}' failed: {e}");
        }
    }
}

/// Runs lines as the player, with its own rights. To be called on its owner.
pub fn as_player<'a>(
    core: &Arc<Core>,
    ctx: &Ctx<'_>,
    commands: impl IntoIterator<Item = &'a String>,
    target: Target<'_>,
) {
    let mut commands = commands.into_iter().peekable();
    if commands.peek().is_none() {
        return;
    }
    let Ok(at) = Player::new(target.uuid).position() else {
        return;
    };
    for command in commands {
        let Some(line) = prepared(core, command, Some(target)) else {
            continue;
        };
        let sender = Sender::Player(target.uuid);
        if let Err(e) = ctx.world(at.world).run_command(sender, &line) {
            soulshale_plugin::warn!("command '{line}' as {} failed: {e}", target.name);
        }
    }
}
