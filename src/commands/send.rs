//! `parse`, `send` and `broadcast`, each for chat lines, toasts, titles, action bars and boss
//! bars: try a message on yourself, send it to players, or to a world.

use std::sync::Arc;

use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::{Error as ValueError, StrDeserializer};
use soulshale_plugin::{
    ArgType, Ctx, Invocation, Owner, Player, Result, SuggestRequest, Uuid, World, scheduler,
};

use super::{KINDS, Node, argument, literal, matching, visible, worlds};
use crate::SoulAnnounce;
use crate::config::{ActionBar, BossBar, Elements, Title, Toast};
use crate::core::Core;
use crate::game::deliver;
use crate::logic::answer::{Answer, answer};
use crate::logic::roster;
use crate::messages::{self, player_of};
use crate::render::Vars;

pub const PREFIXES: &[&str] = &["parse", "send", "broadcast"];

/// What a command shows.
#[derive(Clone)]
enum Content {
    Chat(String),
    Elements(Box<Elements>),
}

/// One of the words of a setting, as the config files write it.
fn keyword<'de, T: Deserialize<'de>>(word: &'de str) -> Option<T> {
    let word: StrDeserializer<'de, ValueError> = word.into_deserializer();
    T::deserialize(word).ok()
}

fn seconds(inv: &Invocation<'_>, name: &str) -> u32 {
    inv.int(name)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

fn text(inv: &Invocation<'_>, name: &str) -> String {
    inv.string(name).unwrap_or_default().to_owned()
}

fn toast_content(inv: &Invocation<'_>, enchanted: bool) -> Option<Content> {
    let toast = Toast {
        icon: text(inv, "icon"),
        icon_enchanted: enchanted,
        frame: keyword(&text(inv, "frame").to_ascii_lowercase())?,
        header: text(inv, "header"),
        footer: text(inv, "body"),
        ..Toast::default()
    };
    Some(Content::Elements(Box::new(Elements::new(
        None,
        None,
        None,
        Some(toast),
    ))))
}

fn title_content(inv: &Invocation<'_>) -> Option<Content> {
    let title = Title {
        fade_in_seconds: seconds(inv, "fade_in"),
        duration_seconds: seconds(inv, "stay"),
        fade_out_seconds: seconds(inv, "fade_out"),
        title: text(inv, "title"),
        subtitle: text(inv, "subtitle"),
    };
    Some(Content::Elements(Box::new(Elements::new(
        None,
        None,
        Some(title),
        None,
    ))))
}

fn action_bar_content(inv: &Invocation<'_>) -> Option<Content> {
    let bar = ActionBar {
        duration_seconds: seconds(inv, "seconds"),
        enable_fade_out: false,
        text: text(inv, "text"),
    };
    Some(Content::Elements(Box::new(Elements::new(
        Some(bar),
        None,
        None,
        None,
    ))))
}

fn boss_bar_content(inv: &Invocation<'_>) -> Option<Content> {
    let bar = BossBar {
        duration_seconds: seconds(inv, "seconds"),
        overlay: keyword(&text(inv, "overlay").to_ascii_lowercase())?,
        fill_mode: keyword(&text(inv, "fillmode").to_ascii_lowercase())?,
        color: text(inv, "color"),
        text: text(inv, "text"),
    };
    Some(Content::Elements(Box::new(Elements::new(
        None,
        Some(bar),
        None,
        None,
    ))))
}

/// Who a command reaches, those the sender cannot see included; `None` when there is no
/// world of the typed name.
fn targets(prefix: &str, inv: &Invocation<'_>) -> Result<Option<Vec<Uuid>>> {
    match prefix {
        "parse" => Ok(Some(player_of(inv).into_iter().collect())),
        "send" => Ok(Some(inv.players("players"))),
        _ => {
            let typed = text(inv, "world");
            let everyone = Player::online()?.into_iter().map(|p| p.uuid());
            let short = typed.strip_prefix("minecraft:").unwrap_or(&typed);
            if short == "all" {
                return Ok(Some(everyone.collect()));
            }
            let Ok(world) = World::find(&typed).or_else(|_| World::find(short)) else {
                return Ok(None);
            };
            let there = (world.0.index, world.0.generation);
            Ok(Some(roster::in_world(everyone, &there, |player| {
                let at = Player::new(player).position().ok()?.world;
                Some((at.index, at.generation))
            })))
        }
    }
}

/// Shows the content to one player, on its owner.
fn show(core: &Arc<Core>, player: Uuid, content: &Content) -> Result<()> {
    let name = Player::new(player).name()?;
    let vars = Vars::of(player, &name, player);
    match content {
        Content::Chat(line) => {
            deliver::chat(&core.settings(), player, std::slice::from_ref(line), &vars);
        }
        Content::Elements(elements) => deliver::elements(core, player, elements, &vars),
    }
    Ok(())
}

fn run(
    this: &SoulAnnounce,
    inv: &Invocation<'_>,
    prefix: &'static str,
    content: Option<Content>,
) -> Result<i32> {
    let look = this.core.settings().main.look.clone();
    let sender = player_of(inv);
    if prefix == "parse" && sender.is_none() {
        messages::send(&look, sender, "error.players-only", &[]);
        return Ok(0);
    }
    let Some(targets) = targets(prefix, inv)? else {
        messages::send(&look, sender, "error.no-world", &[&text(inv, "world")]);
        return Ok(0);
    };
    let seen = visible(sender, &targets)?;
    if let Some(content) = &content {
        for &player in &targets {
            let core = Arc::clone(&this.core);
            let content = content.clone();
            scheduler::run_on(Owner::of_entity(player), 0, move |_| {
                show(&core, player, &content)
            })?;
        }
    }
    let answer = answer(prefix, content.is_some(), seen);
    match answer {
        Answer::UnknownPlayer => messages::no_player_found(sender),
        Answer::BadArgument => messages::send(&look, sender, "error.argument", &[]),
        Answer::Nobody => messages::send(&look, sender, "error.no-players", &[]),
        Answer::Sent => messages::send(&look, sender, "sent", &[&seen.to_string()]),
        Answer::Shown => {}
    }
    Ok(match answer {
        Answer::Sent | Answer::Shown => i32::try_from(seen).unwrap_or(i32::MAX),
        _ => 0,
    })
}

fn words(
    all: &'static [&'static str],
) -> impl Fn(&SoulAnnounce, &Ctx<'_>, &SuggestRequest<'_>) -> Result<Vec<String>> + Send + Sync + 'static
{
    move |_, _, request| Ok(matching(all.iter().map(|w| (*w).to_owned()), request))
}

const FRAMES: &[&str] = &["goal", "task", "challenge"];
const OVERLAYS: &[&str] = &[
    "progress",
    "notched_6",
    "notched_10",
    "notched_12",
    "notched_20",
];
const FILL_MODES: &[&str] = &["drain", "fill", "full", "empty"];
const COLORS: &[&str] = &["pink", "blue", "red", "green", "yellow", "purple", "white"];

fn number(name: &str, min: i32) -> Node {
    argument(
        name,
        ArgType::Integer {
            min: Some(min),
            max: Some(3600),
        },
    )
}

fn toast_arguments(prefix: &'static str) -> Node {
    let done = move |this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>| {
        run(this, inv, prefix, toast_content(inv, false))
    };
    let enchanted = literal("enchanted", &format!("{prefix}.toast")).executes(
        move |this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>| {
            run(this, inv, prefix, toast_content(inv, true))
        },
    );
    let body = argument("body", ArgType::String)
        .executes(done)
        .then(enchanted);
    let header = argument("header", ArgType::String).then(body);
    let frame = argument("frame", ArgType::Word)
        .suggests(words(FRAMES))
        .then(header);
    argument("icon", ArgType::Resource("minecraft:item")).then(frame)
}

fn title_arguments(prefix: &'static str) -> Node {
    let subtitle = argument("subtitle", ArgType::String).executes(
        move |this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>| {
            run(this, inv, prefix, title_content(inv))
        },
    );
    let title = argument("title", ArgType::String).then(subtitle);
    let fade_out = number("fade_out", 0).then(title);
    let stay = number("stay", 0).then(fade_out);
    number("fade_in", 0).then(stay)
}

fn action_bar_arguments(prefix: &'static str) -> Node {
    let text = argument("text", ArgType::GreedyString).executes(
        move |this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>| {
            run(this, inv, prefix, action_bar_content(inv))
        },
    );
    number("seconds", 1).then(text)
}

fn boss_bar_arguments(prefix: &'static str) -> Node {
    let text = argument("text", ArgType::GreedyString).executes(
        move |this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>| {
            run(this, inv, prefix, boss_bar_content(inv))
        },
    );
    let color = argument("color", ArgType::String)
        .suggests(words(COLORS))
        .then(text);
    let fill = argument("fillmode", ArgType::Word)
        .suggests(words(FILL_MODES))
        .then(color);
    let overlay = argument("overlay", ArgType::Word)
        .suggests(words(OVERLAYS))
        .then(fill);
    number("seconds", 1).then(overlay)
}

fn arguments(prefix: &'static str, kind: &str) -> Node {
    match kind {
        "toast" => toast_arguments(prefix),
        "title" => title_arguments(prefix),
        "actionbar" => action_bar_arguments(prefix),
        "bossbar" => boss_bar_arguments(prefix),
        _ => argument("message", ArgType::GreedyString).executes(
            move |this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>| {
                run(this, inv, prefix, Some(Content::Chat(text(inv, "message"))))
            },
        ),
    }
}

/// `parseanimation <seconds> <text>`: the text as a title and an action bar.
fn animation() -> Node {
    let message = argument("message", ArgType::GreedyString).executes(
        |this: &SoulAnnounce, _: &Ctx<'_>, inv: &Invocation<'_>| {
            let line = text(inv, "message");
            let title = Title {
                fade_in_seconds: 0,
                duration_seconds: seconds(inv, "seconds"),
                fade_out_seconds: 0,
                title: line.clone(),
                subtitle: line.clone(),
            };
            let bar = ActionBar {
                duration_seconds: seconds(inv, "seconds"),
                enable_fade_out: false,
                text: line,
            };
            let elements = Elements::new(Some(bar), None, Some(title), None);
            run(
                this,
                inv,
                "parse",
                Some(Content::Elements(Box::new(elements))),
            )
        },
    );
    literal("parseanimation", "parse.animation").then(number("seconds", 1).then(message))
}

/// The argument that says who is reached, with what follows it.
fn addressed(prefix: &'static str, rest: Node) -> Node {
    match prefix {
        "send" => argument("players", ArgType::Players).then(rest),
        _ => argument("world", ArgType::Identifier)
            .suggests(|_, _, request| Ok(matching(worlds()?, request)))
            .then(rest),
    }
}

pub fn add(mut root: Node) -> Node {
    for &prefix in PREFIXES {
        for &kind in KINDS {
            let name = match kind {
                "chat" => prefix.to_owned(),
                other => format!("{prefix}{other}"),
            };
            let node = literal(&name, &format!("{prefix}.{kind}"));
            let rest = arguments(prefix, kind);
            root = root.then(if prefix == "parse" {
                node.then(rest)
            } else {
                node.then(addressed(prefix, rest))
            });
        }
    }
    root.then(animation())
}
