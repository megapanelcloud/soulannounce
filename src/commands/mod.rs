//! `/soulannounce` and its permission nodes.

mod admin;
mod configs;
mod send;

use std::collections::HashSet;

use soulshale_plugin::{
    ArgType, Command, Concurrent, Load, PermissionDefault, Player, Result, SuggestRequest, Uuid,
    World,
};

use crate::SoulAnnounce;

type Node = Command<SoulAnnounce, Concurrent>;
type Loader = Load<SoulAnnounce, Concurrent>;

/// The names the command answers to.
const NAMES: &[&str] = &["soulannounce", "announce", "announcer", "ap"];

/// The kinds of `parse`, `send` and `broadcast`.
const KINDS: &[&str] = &["chat", "toast", "title", "actionbar", "bossbar"];

/// The permission nodes of the commands, all for operators.
fn nodes() -> Vec<String> {
    let mut nodes: Vec<String> = ["help", "about", "reload", "list", "messageconfig"]
        .map(str::to_owned)
        .into();
    nodes.push("parse.animation".to_owned());
    for prefix in send::PREFIXES {
        nodes.extend(KINDS.iter().map(|kind| format!("{prefix}.{kind}")));
    }
    nodes
}

fn literal(name: &str, permission: &str) -> Node {
    Command::literal(name).requires(&format!("soulannounce.command.{permission}"))
}

fn argument(name: &str, ty: ArgType) -> Node {
    Command::argument(name, ty)
}

/// The entries that begin with what was typed.
fn matching(all: impl IntoIterator<Item = String>, request: &SuggestRequest<'_>) -> Vec<String> {
    let typed = request.remaining().to_ascii_lowercase();
    all.into_iter()
        .filter(|entry| entry.to_ascii_lowercase().starts_with(&typed))
        .take(100)
        .collect()
}

/// How many of `players` the sender may see: the only number a command tells.
fn visible(sender: Option<Uuid>, players: &[Uuid]) -> Result<usize> {
    let hidden: HashSet<u128> = match sender {
        Some(viewer) => Player::new(viewer)
            .hidden()?
            .into_iter()
            .map(Uuid::to_u128)
            .collect(),
        None => HashSet::new(),
    };
    Ok(players
        .iter()
        .filter(|p| !hidden.contains(&p.to_u128()))
        .count())
}

/// `all` and the dimensions, as `broadcast` takes them.
fn worlds() -> Result<Vec<String>> {
    let mut names = vec!["all".to_owned()];
    for world in World::all()? {
        names.push(world.dimension()?);
    }
    Ok(names)
}

pub fn register(load: &mut Loader) -> Result<()> {
    for node in nodes() {
        load.permission(
            &format!("soulannounce.command.{node}"),
            PermissionDefault::Op,
        )?;
    }
    for name in NAMES {
        // No requirement here: it would hide every subcommand from a player who has only the
        // permission for that one. The help lists what the player may use.
        let mut root = Command::literal(name).executes(admin::help);
        root = admin::add(root);
        root = configs::add(root);
        root = send::add(root);
        load.command(root)?;
    }
    Ok(())
}
