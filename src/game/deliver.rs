//! Showing the parts of a message to one player.

use std::sync::Arc;

use soulshale_plugin::{ItemMeta, ItemStack, Player, Result, Uuid, abi};

use crate::config::{Elements, Frame as ToastFrame, Settings, Sound, Source, Toast};
use crate::core::{Core, lock};
use crate::game::displays;
use crate::render::{self, Frame, Vars};

/// Sends chat lines.
pub fn chat(settings: &Settings, player: Uuid, lines: &[String], vars: &Vars) {
    let player = Player::new(player);
    for line in lines {
        // A player who left gets nothing.
        if player
            .send(render::text(settings, line, vars, Frame::FIRST))
            .is_err()
        {
            return;
        }
    }
}

fn source(source: Source) -> u32 {
    use abi::players::sound_source as s;
    match source {
        Source::Master => s::MASTER,
        Source::Music => s::MUSIC,
        Source::Record => s::RECORD,
        Source::Weather => s::WEATHER,
        Source::Block => s::BLOCK,
        Source::Hostile => s::HOSTILE,
        Source::Neutral => s::NEUTRAL,
        Source::Player => s::PLAYER,
        Source::Ambient => s::AMBIENT,
        Source::Voice => s::VOICE,
        Source::Ui => s::UI,
    }
}

/// Plays all sounds, or one of them picked at random.
pub fn sounds(core: &Core, player: Uuid, sounds: &[Sound], randomize: bool) {
    if sounds.is_empty() {
        return;
    }
    let chosen = if randomize {
        let at = lock(&core.rng).below(sounds.len());
        sounds.get(at..=at).unwrap_or_default()
    } else {
        sounds
    };
    let player = Player::new(player);
    let Ok(at) = player.position() else {
        return;
    };
    for sound in chosen {
        let played = player.sound(
            &sound.key,
            source(sound.source),
            at.pos,
            sound.volume,
            sound.pitch,
        );
        if let Err(e) = played {
            core.warn_once(format!("sound '{}' is not played: {e}", sound.key));
        }
    }
}

fn icon(toast: &Toast) -> Result<ItemStack> {
    let mut meta = ItemMeta::new();
    if toast.icon_enchanted {
        meta = meta.glint(true);
    }
    if let Some(data) = toast.icon_custom_model_data {
        #[allow(clippy::cast_precision_loss)]
        let data = data as f32;
        meta = meta.custom_model_data(data);
    }
    if let Some(model) = &toast.icon_item_model {
        meta = meta.component(
            "item_model",
            format!("\"{}\"", model.replace(['\\', '"'], "")),
        );
    }
    ItemStack::of(&toast.icon, 1)?.with(&meta)
}

fn toast(core: &Core, player: Uuid, toast: &Toast, vars: &Vars) {
    let settings = core.settings();
    let frame = {
        use abi::advancements::advancement_frame as f;
        match toast.frame {
            ToastFrame::Task => f::TASK,
            ToastFrame::Challenge => f::CHALLENGE,
            ToastFrame::Goal => f::GOAL,
        }
    };
    let title = render::two_lines(&settings, &toast.header, &toast.footer, vars);
    let shown = icon(toast).and_then(|icon| Player::new(player).toast(&icon, &title, frame));
    if let Err(e) = shown {
        core.warn_once(format!(
            "toast with icon '{}' is not shown: {e}",
            toast.icon
        ));
    }
}

/// Shows the action bar, boss bar, title and toast of a message.
pub fn elements(core: &Arc<Core>, player: Uuid, elements: &Elements, vars: &Vars) {
    if let Some(it) = &elements.toast {
        toast(core, player, it, vars);
    }
    if let Some(it) = &elements.title {
        displays::title(core, player, it, vars);
    }
    if let Some(it) = &elements.action_bar {
        displays::action_bar(core, player, it, vars);
    }
    if let Some(it) = &elements.boss_bar {
        displays::boss_bar(core, player, it, vars);
    }
}
