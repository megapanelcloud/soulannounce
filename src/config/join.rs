//! A join and quit config (`join-quit-configs/<name>.toml`, `first-join.toml`).

use serde::Deserialize;

use super::{ActionBar, BossBar, Default_, Elements, Sound, Title, Toast};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct JoinSection {
    pub randomize_broadcast_sounds: bool,
    pub broadcast_sounds: Vec<Sound>,
    pub randomize_sounds: bool,
    pub sounds: Vec<Sound>,
    /// Chat lines for the joining player.
    pub messages: Vec<String>,
    /// Chat lines for everyone else.
    pub broadcasts: Vec<String>,
    pub commands: Vec<String>,
    pub as_player_commands: Vec<String>,
    pub action_bar: Option<ActionBar>,
    pub boss_bar: Option<BossBar>,
    pub title: Option<Title>,
    pub toast: Option<Toast>,
}

impl Default for JoinSection {
    fn default() -> Self {
        JoinSection {
            randomize_broadcast_sounds: true,
            broadcast_sounds: Vec::new(),
            randomize_sounds: true,
            sounds: Vec::new(),
            messages: Vec::new(),
            broadcasts: Vec::new(),
            commands: Vec::new(),
            as_player_commands: Vec::new(),
            action_bar: None,
            boss_bar: None,
            title: None,
            toast: None,
        }
    }
}

impl JoinSection {
    pub fn elements(&self) -> Elements {
        Elements::new(
            self.action_bar.clone(),
            self.boss_bar.clone(),
            self.title.clone(),
            self.toast.clone(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct QuitSection {
    pub randomize_sounds: bool,
    pub sounds: Vec<Sound>,
    pub broadcasts: Vec<String>,
    pub commands: Vec<String>,
}

impl Default for QuitSection {
    fn default() -> Self {
        QuitSection {
            randomize_sounds: true,
            sounds: Vec::new(),
            broadcasts: Vec::new(),
            commands: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct JoinFile {
    /// When not empty, only players with this permission see the broadcasts.
    pub visible_permission: String,
    pub permission_default: Default_,
    pub join: JoinSection,
    pub quit: QuitSection,
}
