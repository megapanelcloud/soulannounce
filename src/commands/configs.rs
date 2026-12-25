//! `messageconfig <config> [messages [number]]`: what a message config holds.

use soulshale_plugin::{
    ArgType, ClickEvent, Component, Ctx, HoverEvent, Invocation, Result, SuggestRequest, TextColor,
    Uuid,
};

use super::{Node, argument, literal, matching};
use crate::SoulAnnounce;
use crate::config::{Message, MessageFile, Settings};
use crate::core::lock;
use crate::logic::duration;
use crate::messages::{self, accent, player_of};
use crate::render::{self, Frame, Vars};

fn suggest(this: &SoulAnnounce, _: &Ctx<'_>, request: &SuggestRequest<'_>) -> Result<Vec<String>> {
    Ok(matching(
        this.core.settings().messages.keys().cloned(),
        request,
    ))
}

/// The config an argument names, or says that there is none.
fn found<'a>(settings: &'a Settings, inv: &Invocation<'_>) -> Option<(String, &'a MessageFile)> {
    let typed = inv.string("config").unwrap_or_default();
    match settings.messages.get(typed) {
        Some(file) => Some((typed.to_owned(), file)),
        None => {
            let look = &settings.main.look;
            messages::send(look, player_of(inv), "error.no-config", &[typed]);
            None
        }
    }
}

fn info(this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let settings = this.core.settings();
    let Some((name, file)) = found(&settings, inv) else {
        return Ok(0);
    };
    let look = &settings.main.look;
    let to = player_of(inv);
    messages::send(look, to, "config.header", &[&name]);
    let node = format!("soulannounce.messages.{name}");
    let copy = Component::text(node.as_str())
        .color(TextColor::WHITE)
        .click(ClickEvent::CopyToClipboard(node.clone()))
        .hover(HoverEvent::text(messages::line("hover.copy", &[])));
    let permission =
        Component::text("  ").append(messages::line("config.permission", &[]).args([copy]));
    messages::show(to, permission, &format!("  permission: {node}"));
    messages::field(to, "config.interval", &duration::human(file.interval));
    let next = lock(&this.core.timetable).next_in(Some(&name));
    if let Some(next) = next {
        messages::field(to, "config.next", &duration::human(next));
    }
    let count = file.messages.len().to_string();
    messages::field(to, "config.messages", &count);
    if to.is_some() && !file.messages.is_empty() {
        let command = format!("/soulannounce messageconfig {name} messages 1");
        let show = messages::line("config.show", &[]).args::<Component>([]);
        let button = show
            .color(accent(look))
            .click(ClickEvent::RunCommand(command));
        messages::show(to, Component::text("  ").append(button), "");
    }
    Ok(1)
}

/// What a message shows besides its chat lines, as words.
fn elements(to: Option<Uuid>, settings: &Settings, vars: &Vars, message: &Message) {
    let shown = message.elements();
    let words = |text: &str| render::plain(settings, text, vars);
    let time = |seconds: u32| duration::human(u64::from(seconds));
    if let Some(it) = &shown.action_bar {
        let value = format!("{} ({})", words(&it.text), time(it.duration_seconds));
        messages::field(to, "element.actionbar", &value);
    }
    if let Some(it) = &shown.boss_bar {
        let value = format!("{} ({})", words(&it.text), time(it.duration_seconds));
        messages::field(to, "element.bossbar", &value);
    }
    if let Some(it) = &shown.title {
        let value = format!("{} / {}", words(&it.title), words(&it.subtitle));
        messages::field(to, "element.title", &value);
    }
    if let Some(it) = &shown.toast {
        let value = format!("{} / {}", words(&it.header), words(&it.footer));
        messages::field(to, "element.toast", &value);
    }
    let sounds: Vec<&str> = message.sounds.iter().map(|s| s.key.as_str()).collect();
    if !sounds.is_empty() {
        messages::field(to, "element.sounds", &sounds.join(", "));
    }
    let commands = [
        ("element.commands", &message.commands),
        ("element.per-player-commands", &message.per_player_commands),
        ("element.as-player-commands", &message.as_player_commands),
    ];
    for (key, lines) in commands {
        for line in lines {
            messages::field(to, key, line);
        }
    }
}

/// `[‹] 2 / 5 [›]`.
fn pages(to: Option<Uuid>, settings: &Settings, name: &str, page: usize, pages: usize) {
    let color = accent(&settings.main.look);
    let button = |label: &str, target: usize, open: bool| {
        if open {
            let command = format!("/soulannounce messageconfig {name} messages {target}");
            messages::button(label, color, command, true)
        } else {
            Component::text(label).color(TextColor::DARK_GRAY)
        }
    };
    let line = Component::text("  ")
        .append(button("[‹]", page.saturating_sub(1), page > 1))
        .append(Component::text(format!(" {page} / {pages} ")).color(TextColor::GRAY))
        .append(button("[›]", page + 1, page < pages));
    messages::show(to, line, &format!("  message {page} of {pages}"));
}

fn show(this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let settings = this.core.settings();
    let Some((name, file)) = found(&settings, inv) else {
        return Ok(0);
    };
    let to = player_of(inv);
    let page = inv
        .int("number")
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(1);
    let count = file.messages.len();
    let Some(message) = page.checked_sub(1).and_then(|at| file.messages.get(at)) else {
        let look = &settings.main.look;
        messages::send(look, to, "error.no-message", &[&count.to_string()]);
        return Ok(0);
    };
    messages::send(&settings.main.look, to, "config.header", &[&name]);
    let vars = to.map_or_else(Vars::default, |p| {
        let name = soulshale_plugin::Player::new(p).name().unwrap_or_default();
        Vars::of(p, &name, p)
    });
    for line in &message.text {
        match to {
            Some(player) => {
                let text = render::text(&settings, line, &vars, Frame::FIRST);
                let _ = soulshale_plugin::Player::new(player).send(text);
            }
            None => soulshale_plugin::info!("  {line}"),
        }
    }
    elements(to, &settings, &vars, message);
    pages(to, &settings, &name, page, count);
    Ok(1)
}

pub fn add(root: Node) -> Node {
    let number = argument(
        "number",
        ArgType::Integer {
            min: Some(1),
            max: None,
        },
    )
    .executes(show);
    let list = literal("messages", "messageconfig")
        .executes(show)
        .then(number);
    let config = argument("config", ArgType::Word)
        .suggests(suggest)
        .executes(info)
        .then(list);
    root.then(literal("messageconfig", "messageconfig").then(config))
}
