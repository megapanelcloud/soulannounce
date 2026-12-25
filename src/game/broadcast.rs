//! Sending the timed broadcasts that are due.

use std::sync::Arc;

use soulshale_plugin::{Ctx, Owner, Player, Result, Uuid, scheduler};

use crate::config::{MessageFile, Settings};
use crate::core::{Core, lock};
use crate::game::commands::{self, Target};
use crate::game::deliver;
use crate::render::{Roster, Vars};

/// One message of one config, for one receiving player; on its owner.
fn to_player(
    core: &Arc<Core>,
    ctx: &Ctx<'_>,
    settings: &Settings,
    file: &MessageFile,
    index: usize,
    player: Uuid,
    online: &Roster,
) -> Result<()> {
    let Some(message) = file.messages.get(index) else {
        return Ok(());
    };
    let name = Player::new(player).name()?;
    let mut vars = Vars::of(player, &name, player);
    vars.among(online);
    deliver::chat(settings, player, &message.text, &vars);
    deliver::sounds(core, player, &message.sounds, message.randomize_sounds);
    deliver::elements(core, player, &message.elements(), &vars);
    let target = Target {
        uuid: player,
        name: &name,
    };
    let own = message.per_player_commands.iter();
    let every = file.every_broadcast_per_player_commands.iter();
    commands::console(core, own.chain(every), Some(target));
    let own = message.as_player_commands.iter();
    let every = file.every_broadcast_as_player_commands.iter();
    commands::as_player(core, ctx, own.chain(every), target);
    Ok(())
}

fn send(core: &Arc<Core>, config: &str, index: usize) -> Result<()> {
    let settings = core.settings();
    let Some(file) = settings.messages.get(config) else {
        return Ok(());
    };
    let node = format!("soulannounce.messages.{config}");
    let players = Player::online()?;
    let online = Roster::of(&players);
    for player in players {
        if !player.has_permission(&node).unwrap_or(false) {
            continue;
        }
        let uuid = player.uuid();
        let core = Arc::clone(core);
        let config = config.to_owned();
        let online = online.clone();
        scheduler::run_on(Owner::of_entity(uuid), 0, move |ctx| {
            let settings = core.settings();
            match settings.messages.get(&config) {
                Some(file) => to_player(&core, ctx, &settings, file, index, uuid, &online),
                None => Ok(()),
            }
        })?;
    }
    if let Some(message) = file.messages.get(index) {
        let own = message.commands.iter();
        commands::console(core, own.chain(&file.every_broadcast_commands), None);
    }
    Ok(())
}

/// One second of the timetable.
pub fn second(core: &Arc<Core>) {
    let due = {
        let mut table = lock(&core.timetable);
        let mut rng = lock(&core.rng);
        table.second(&mut rng)
    };
    for (config, index) in due {
        if let Err(e) = send(core, &config, index) {
            soulshale_plugin::warn!("broadcast of {config} failed: {e}");
        }
    }
}
