//! SoulAnnounce: timed announcements and own join and leave messages for Soulshale, rebuilt
//! after `AnnouncerPlus`. This file only starts the plugin and registers it.

mod commands;
mod config;
mod core;
mod events;
mod game;
mod logic;
mod messages;
mod placeholders;
mod render;
mod storage;

use std::sync::Arc;

use soulshale_plugin::{
    Concurrent, ConcurrentPlugin, Ctx, Error, Load, Owner, Result, data_dir, scheduler,
    translations,
};

use crate::core::Core;

pub struct SoulAnnounce {
    core: Arc<Core>,
}

/// Puts the operator's texts over the ones of the package.
fn own_texts(folder: &std::path::Path) {
    for (locale, text) in storage::own_texts(folder) {
        let registered =
            text.and_then(|t| translations::register(&locale, &t).map_err(|e| e.to_string()));
        if let Err(e) = registered {
            soulshale_plugin::warn!("lang/{locale}.json is not used: {e}");
        }
    }
}

impl ConcurrentPlugin for SoulAnnounce {
    fn load(load: &mut Load<Self, Concurrent>) -> Result<Self> {
        let dir = data_dir()?;
        let (settings, problems) = storage::load(&dir).map_err(Error::msg)?;
        for problem in problems {
            soulshale_plugin::error!("{problem}; the file is left out");
        }
        own_texts(&dir);
        core::register_permissions(&settings)?;
        let core = Arc::new(Core::new(dir, settings));
        commands::register(load)?;
        events::register(load)?;
        placeholders::register(&core)?;
        Ok(SoulAnnounce { core })
    }

    /// Starts the broadcasts and the displays; both end with the plugin.
    fn enable(&self, _ctx: &Ctx<'_>) -> Result<()> {
        let core = Arc::clone(&self.core);
        scheduler::every(Owner::Global, 20, 20, move |_| {
            game::broadcast::second(&core);
            Ok(())
        })?;
        let core = Arc::clone(&self.core);
        scheduler::every(Owner::Global, 1, 1, move |_| {
            game::displays::tick(&core);
            Ok(())
        })?;
        Ok(())
    }

    fn disable(&self, _ctx: &Ctx<'_>) -> Result<()> {
        // Boss bars would stay on the screens of the players.
        game::displays::clear(&self.core, None);
        Ok(())
    }
}

soulshale_plugin::export_plugin!(concurrent SoulAnnounce);
