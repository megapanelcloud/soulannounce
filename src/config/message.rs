//! A config of timed broadcasts (`message-configs/<name>.toml`).

use serde::Deserialize;
use serde::de::Error as _;

use super::{ActionBar, BossBar, Default_, Elements, Sound, Title, Toast};
use crate::logic::duration;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Message {
    pub text: Vec<String>,
    pub action_bar: Option<ActionBar>,
    pub boss_bar: Option<BossBar>,
    pub title: Option<Title>,
    pub toast: Option<Toast>,
    pub sounds: Vec<Sound>,
    pub randomize_sounds: bool,
    pub commands: Vec<String>,
    pub per_player_commands: Vec<String>,
    pub as_player_commands: Vec<String>,
}

impl Default for Message {
    fn default() -> Self {
        Message {
            text: Vec::new(),
            action_bar: None,
            boss_bar: None,
            title: None,
            toast: None,
            sounds: Vec::new(),
            randomize_sounds: true,
            commands: Vec::new(),
            per_player_commands: Vec::new(),
            as_player_commands: Vec::new(),
        }
    }
}

impl Message {
    pub fn elements(&self) -> Elements {
        Elements::new(
            self.action_bar.clone(),
            self.boss_bar.clone(),
            self.title.clone(),
            self.toast.clone(),
        )
    }
}

/// A duration in seconds.
fn duration<'de, D: serde::Deserializer<'de>>(from: D) -> Result<u64, D::Error> {
    let text = String::deserialize(from)?;
    duration::seconds(&text).ok_or_else(|| {
        D::Error::custom(format!(
            "'{text}' is no duration; write it like '30 seconds', '3 minutes' or '2 hours'"
        ))
    })
}

fn interval<'de, D: serde::Deserializer<'de>>(from: D) -> Result<u64, D::Error> {
    match duration(from)? {
        0 => Err(D::Error::custom("the interval must be at least 1 second")),
        seconds => Ok(seconds),
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct MessageFile {
    #[serde(deserialize_with = "interval")]
    pub interval: u64,
    #[serde(deserialize_with = "duration")]
    pub startup_delay: u64,
    pub random_message_order: bool,
    pub permission_default: Default_,
    pub every_broadcast_commands: Vec<String>,
    pub every_broadcast_per_player_commands: Vec<String>,
    pub every_broadcast_as_player_commands: Vec<String>,
    pub messages: Vec<Message>,
}

impl Default for MessageFile {
    fn default() -> Self {
        MessageFile {
            interval: 180,
            startup_delay: 0,
            random_message_order: false,
            permission_default: Default_::Nobody,
            every_broadcast_commands: Vec::new(),
            every_broadcast_per_player_commands: Vec::new(),
            every_broadcast_as_player_commands: Vec::new(),
            messages: Vec::new(),
        }
    }
}
