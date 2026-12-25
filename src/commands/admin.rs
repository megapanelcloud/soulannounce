//! `help`, `about`, `reload` and `list`.

use std::sync::Arc;

use soulshale_plugin::{
    ClickEvent, Component, Ctx, HoverEvent, Invocation, Player, Result, TextColor, scheduler,
};

use super::{Node, literal};
use crate::SoulAnnounce;
use crate::core::{Core, register_permissions};
use crate::logic::duration;
use crate::messages::{self, accent, player_of};
use crate::storage;

const ORIGINAL: &str = "https://github.com/jpenilla/AnnouncerPlus";
/// The most problems of a reload shown in chat.
const SHOWN: usize = 5;

/// The lines of the help: the permission, the usage, what clicking writes, the text.
const HELP: &[(&str, &str, &str, &str)] = &[
    (
        "list",
        "/soulannounce list",
        "soulannounce list",
        "help.list",
    ),
    (
        "messageconfig",
        "/soulannounce messageconfig <config>",
        "soulannounce messageconfig ",
        "help.messageconfig",
    ),
    (
        "parse.chat",
        "/soulannounce parse… <text>",
        "soulannounce parse ",
        "help.parse",
    ),
    (
        "send.chat",
        "/soulannounce send… <players> <text>",
        "soulannounce send ",
        "help.send",
    ),
    (
        "broadcast.chat",
        "/soulannounce broadcast… <world> <text>",
        "soulannounce broadcast all ",
        "help.broadcast",
    ),
    (
        "reload",
        "/soulannounce reload",
        "soulannounce reload",
        "help.reload",
    ),
    (
        "about",
        "/soulannounce about",
        "soulannounce about",
        "help.about",
    ),
];

pub fn help(this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let look = this.core.settings().main.look.clone();
    let to = player_of(inv);
    let may = |node: &str| match to {
        Some(p) => Player::new(p)
            .has_permission(&format!("soulannounce.command.{node}"))
            .unwrap_or(false),
        None => true,
    };
    let lines: Vec<_> = HELP.iter().filter(|line| may(line.0)).collect();
    if lines.is_empty() {
        messages::send(&look, to, "error.no-permission", &[]);
        return Ok(0);
    }
    messages::send(&look, to, "help.header", &[]);
    for (_, usage, start, key) in lines {
        messages::help_line(&look, to, usage, start, key);
    }
    Ok(1)
}

fn about(this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let look = this.core.settings().main.look.clone();
    let to = player_of(inv);
    let version = env!("CARGO_PKG_VERSION");
    messages::send(&look, to, "about.version", &[version]);
    let link = Component::text("AnnouncerPlus")
        .color(accent(&look))
        .click(ClickEvent::OpenUrl(ORIGINAL.to_owned()))
        .hover(HoverEvent::text(
            Component::text(ORIGINAL).color(TextColor::GRAY),
        ));
    let line = messages::line("about.original", &[]).args([link]);
    messages::show(
        to,
        line,
        &format!("Rebuilt after AnnouncerPlus by jmp: {ORIGINAL}"),
    );
    Ok(1)
}

/// Reads the files again; on any problem the running settings stay.
fn apply(core: &Core) -> std::result::Result<(), Vec<String>> {
    let (mut settings, mut problems) = storage::load(&core.dir).map_err(|e| vec![e])?;
    for (locale, text) in storage::own_texts(&core.dir) {
        problems.extend(text.err().map(|e| format!("lang/{locale}.json: {e}")));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    register_permissions(&settings).map_err(|e| vec![e.to_string()])?;
    for warning in settings.check() {
        soulshale_plugin::warn!("{warning}");
    }
    core.replace(settings);
    messages::load_texts(&core.dir).map_err(|e| vec![e.to_string()])
}

fn reload(this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let to = player_of(inv);
    let core = Arc::clone(&this.core);
    // Files are read off the tick.
    scheduler::run_async(move || {
        let result = apply(&core);
        let settings = core.settings();
        let look = &settings.main.look;
        match result {
            Ok(()) => {
                let messages = settings.messages.len().to_string();
                let joins = settings.joins.len().to_string();
                messages::send(look, to, "reload.done", &[&messages, &joins]);
            }
            Err(problems) => {
                messages::send(look, to, "error.reload", &[]);
                for problem in problems.iter().take(SHOWN) {
                    let line = Component::text(format!("  {problem}")).color(TextColor::GRAY);
                    messages::show(to, line, &format!("  {problem}"));
                    if to.is_some() {
                        soulshale_plugin::warn!("{problem}");
                    }
                }
            }
        }
    })?;
    Ok(1)
}

fn list(this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
    let settings = this.core.settings();
    let look = &settings.main.look;
    let to = player_of(inv);
    messages::send(look, to, "list.messages", &[]);
    for (name, file) in &settings.messages {
        let command = format!("/soulannounce messageconfig {name}");
        let entry = messages::button(name, accent(look), command, true);
        let count = file.messages.len().to_string();
        let interval = duration::human(file.interval);
        let detail = messages::line("list.entry", &[&count, &interval]);
        let line = Component::text(" ")
            .append(entry)
            .append(Component::text(" "))
            .append(detail);
        messages::show(
            to,
            line,
            &format!(" {name}: messages: {count}, every {interval}"),
        );
    }
    let joins: Vec<&str> = settings.joins.keys().map(String::as_str).collect();
    messages::send(look, to, "list.joins", &[&joins.join(", ")]);
    Ok(1)
}

pub fn add(root: Node) -> Node {
    root.then(literal("help", "help").executes(help))
        .then(literal("about", "about").executes(about))
        .then(literal("reload", "reload").executes(reload))
        .then(literal("list", "list").executes(list))
}
