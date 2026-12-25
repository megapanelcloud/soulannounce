//! The plugin's own texts: one prefix, few colours, each player's language (`lang/`), and
//! English for the console.

use std::path::Path;

use soulshale_plugin::{
    ClickEvent, Component, HoverEvent, Invocation, Player, Result, Sender, TextColor, Uuid,
    translations,
};

use crate::config::Look;
use crate::storage;

/// The package's texts.
const PACKAGE: &[(&str, &str)] = &[
    ("en_us", include_str!("../lang/en_us.json")),
    ("de", include_str!("../lang/de.json")),
];

/// The operator's texts over the ones of the package. What was registered before is dropped
/// first, so that a removed key gets the package's text again.
pub fn load_texts(dir: &Path) -> Result<()> {
    translations::clear()?;
    for (locale, text) in PACKAGE {
        translations::register(locale, text)?;
    }
    for (locale, text) in storage::own_texts(dir) {
        let registered =
            text.and_then(|t| translations::register(&locale, &t).map_err(|e| e.to_string()));
        if let Err(e) = registered {
            soulshale_plugin::warn!("lang/{locale}.json is not used: {e}");
        }
    }
    Ok(())
}

/// Keys below this are shown as errors.
const ERRORS: &str = "error.";
const ERROR: &str = "#ff6b6b";

pub fn accent(look: &Look) -> TextColor {
    TextColor::parse(&look.color).unwrap_or(TextColor::GOLD)
}

/// Who ran a command; `None` for the console.
pub fn player_of(invocation: &Invocation<'_>) -> Option<Uuid> {
    match invocation.sender() {
        Sender::Player(player) => Some(player),
        _ => None,
    }
}

fn translatable(key: &str) -> Component {
    Component::translatable(format!("soulannounce.{key}"))
}

fn english(key: &str) -> String {
    let full = format!("soulannounce.{key}");
    translations::pattern(&full, "en_us").unwrap_or(full)
}

/// A translated text with values in white, without the prefix.
pub fn line(key: &str, args: &[&str]) -> Component {
    let color = if key.starts_with(ERRORS) {
        TextColor::parse(ERROR).unwrap_or(TextColor::RED)
    } else {
        TextColor::GRAY
    };
    let args = args
        .iter()
        .map(|a| Component::text(*a).color(TextColor::WHITE));
    translatable(key).color(color).args(args)
}

/// The word and arrow in front of a message.
pub fn prefix(look: &Look) -> Component {
    if look.prefix.is_empty() {
        return Component::empty();
    }
    Component::text("")
        .append(Component::text(look.prefix.as_str()).color(accent(look)))
        .append(Component::text(" › ").color(TextColor::DARK_GRAY))
}

/// `%s` filled in, for the console.
pub fn fill(pattern: &str, args: &[&str]) -> String {
    let mut out = pattern.to_owned();
    for arg in args {
        out = out.replacen("%s", arg, 1);
    }
    out.replace("%%", "%")
}

/// Sends a message to a player or, with `None`, writes it to the console.
pub fn send(look: &Look, to: Option<Uuid>, key: &str, args: &[&str]) {
    match to {
        Some(player) => {
            // A player who left gets nothing.
            let message = Component::empty()
                .append(prefix(look))
                .append(line(key, args));
            let _ = Player::new(player).send(message);
        }
        None => soulshale_plugin::info!("{}", fill(&english(key), args)),
    }
}

/// The server's answer for a player name nobody has, in its words and colour.
pub fn no_player_found(to: Option<Uuid>) {
    let unknown = Component::translatable("argument.entity.notfound.player");
    let message = Component::empty().append(unknown).color(TextColor::RED);
    show(to, message, "No player was found");
}

/// A further line without the prefix; `plain` is what the console reads.
pub fn show(to: Option<Uuid>, message: Component, plain: &str) {
    match to {
        Some(player) => {
            let _ = Player::new(player).send(message);
        }
        None => soulshale_plugin::info!("{plain}"),
    }
}

/// A label and its value on one line.
pub fn field(to: Option<Uuid>, key: &str, value: &str) {
    let label = translatable(key).color(TextColor::GRAY);
    let message = Component::text("  ")
        .append(label)
        .append(Component::text(": ").color(TextColor::DARK_GRAY))
        .append(Component::text(value).color(TextColor::WHITE));
    show(to, message, &format!("  {}: {value}", english(key)));
}

/// A translated word as a button that runs a command, or only writes it into the chat field.
pub fn button(label: &str, color: TextColor, command: String, run: bool) -> Component {
    let hover = translatable(if run { "hover.run" } else { "hover.type" })
        .color(TextColor::GRAY)
        .args([Component::text(command.as_str()).color(TextColor::WHITE)]);
    let click = if run {
        ClickEvent::RunCommand(command)
    } else {
        ClickEvent::SuggestCommand(command)
    };
    Component::text(label)
        .color(color)
        .click(click)
        .hover(HoverEvent::text(hover))
}

/// A line of the help: the command, clickable, and what it does.
pub fn help_line(look: &Look, to: Option<Uuid>, usage: &str, start: &str, key: &str) {
    let command = button(usage, accent(look), format!("/{start}"), false);
    let message = Component::text(" ")
        .append(command)
        .append(Component::text(" — ").color(TextColor::DARK_GRAY))
        .append(translatable(key).color(TextColor::GRAY));
    show(to, message, &format!(" {usage} - {}", english(key)));
}
