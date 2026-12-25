//! `config.toml`: what is switched on, the operator's placeholders and the random join and
//! quit configs.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weighted {
    /// The name of a join and quit config.
    pub config: String,
    /// Its share against the others of the list.
    pub weight: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    /// The word in front of the plugin's own messages; empty for none.
    pub prefix: String,
    pub color: String,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            prefix: "Announce".to_owned(),
            color: "#ffb347".to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct MainFile {
    pub enable_broadcasts: bool,
    pub join_features: bool,
    pub quit_features: bool,
    pub first_join_config_enabled: bool,
    pub placeholders: BTreeMap<String, String>,
    pub random_join_configs: BTreeMap<String, Vec<Weighted>>,
    pub random_quit_configs: BTreeMap<String, Vec<Weighted>>,
    pub look: Look,
}

impl Default for MainFile {
    fn default() -> Self {
        let own = [
            ("nick", "{player}"),
            ("user", "{player}"),
            ("prefix1", "<bold><blue>[<green>!</green>]</blue></bold>"),
            ("r", "<rainbow>"),
            ("rc", "</rainbow>"),
        ];
        MainFile {
            enable_broadcasts: true,
            join_features: true,
            quit_features: true,
            first_join_config_enabled: false,
            placeholders: own.map(|(k, v)| (k.to_owned(), v.to_owned())).into(),
            random_join_configs: BTreeMap::new(),
            random_quit_configs: BTreeMap::new(),
            look: Look::default(),
        }
    }
}
