//! The typed settings of `config.toml`, `first-join.toml`, `message-configs/*.toml` and
//! `join-quit-configs/*.toml`, read and checked from their text. Reading the files is the
//! storage's work.

mod check;
mod elements;
mod join;
mod main_file;
mod message;

pub use elements::{ActionBar, BossBar, Elements, Frame, Overlay, Sound, Source, Title, Toast};
pub use join::JoinFile;
pub use main_file::{Look, MainFile, Weighted};
pub use message::{Message, MessageFile};

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;

/// Who has a config's permission when no permission plugin decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(from = "Who")]
pub enum Default_ {
    Everyone,
    Operators,
    #[default]
    Nobody,
}

/// `true`, `false` or `"op"` as written.
#[derive(Deserialize)]
#[serde(untagged)]
enum Who {
    Flag(bool),
    Op(OpWord),
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum OpWord {
    Op,
}

impl From<Who> for Default_ {
    fn from(who: Who) -> Default_ {
        match who {
            Who::Flag(true) => Default_::Everyone,
            Who::Flag(false) => Default_::Nobody,
            Who::Op(OpWord::Op) => Default_::Operators,
        }
    }
}

/// Everything the plugin reads from its folder.
#[derive(Debug, Default)]
pub struct Settings {
    pub main: MainFile,
    /// `None` while `first-join.toml` cannot be read.
    pub first_join: Option<JoinFile>,
    pub messages: BTreeMap<String, MessageFile>,
    pub joins: BTreeMap<String, JoinFile>,
    /// A join and quit config could not be read.
    pub broken: bool,
}

/// Whether a file name can be the last part of a permission node.
pub fn usable_name(name: &str) -> bool {
    (1..=40).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// Reads a TOML text; the error names the line and the reason.
pub fn parse<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    toml::from_str(text).map_err(|e| {
        let line = e.span().map(|s| {
            let before = text.get(..s.start).unwrap_or_default();
            before.matches('\n').count() + 1
        });
        match line {
            Some(line) => format!("line {line}: {}", e.message()),
            None => e.message().to_owned(),
        }
    })
}

#[cfg(test)]
mod tests;
