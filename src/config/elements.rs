//! What a message can show besides chat lines: action bar, boss bar, title, toast, sounds.

use serde::Deserialize;

/// The longest any display stays, in seconds.
const LONGEST: u32 = 3600;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct ActionBar {
    pub duration_seconds: u32,
    pub enable_fade_out: bool,
    pub text: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Overlay {
    #[default]
    Progress,
    #[serde(rename = "notched_6")]
    Notched6,
    #[serde(rename = "notched_10")]
    Notched10,
    #[serde(rename = "notched_12")]
    Notched12,
    #[serde(rename = "notched_20")]
    Notched20,
}

/// How the bar of a boss bar moves while it is shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FillMode {
    Fill,
    #[default]
    Drain,
    Full,
    Empty,
}

impl FillMode {
    /// The progress after `lived` of `life` ticks.
    pub fn progress(self, lived: u64, life: u64) -> f32 {
        #[allow(clippy::cast_precision_loss)]
        let share = (lived.min(life) as f32) / (life.max(1) as f32);
        match self {
            FillMode::Fill => share,
            FillMode::Drain => 1.0 - share,
            FillMode::Full => 1.0,
            FillMode::Empty => 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct BossBar {
    pub duration_seconds: u32,
    pub text: String,
    /// pink, blue, red, green, yellow, purple or white; may be animated.
    pub color: String,
    pub overlay: Overlay,
    pub fill_mode: FillMode,
}

impl Default for BossBar {
    fn default() -> Self {
        BossBar {
            duration_seconds: 12,
            text: String::new(),
            color: "yellow".to_owned(),
            overlay: Overlay::default(),
            fill_mode: FillMode::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Title {
    pub fade_in_seconds: u32,
    pub duration_seconds: u32,
    pub fade_out_seconds: u32,
    pub title: String,
    pub subtitle: String,
}

impl Default for Title {
    fn default() -> Self {
        Title {
            fade_in_seconds: 1,
            duration_seconds: 5,
            fade_out_seconds: 1,
            title: String::new(),
            subtitle: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Frame {
    Challenge,
    #[default]
    Goal,
    Task,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Toast {
    pub icon: String,
    pub icon_enchanted: bool,
    pub icon_custom_model_data: Option<i32>,
    pub icon_item_model: Option<String>,
    pub header: String,
    pub footer: String,
    pub frame: Frame,
}

impl Default for Toast {
    fn default() -> Self {
        Toast {
            icon: "minecraft:diamond".to_owned(),
            icon_enchanted: false,
            icon_custom_model_data: None,
            icon_item_model: None,
            header: String::new(),
            footer: String::new(),
            frame: Frame::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Master,
    Music,
    Record,
    Weather,
    Block,
    Hostile,
    Neutral,
    Player,
    Ambient,
    Voice,
    Ui,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Sound {
    pub key: String,
    pub source: Source,
    pub volume: f32,
    pub pitch: f32,
    pub seed: i64,
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            key: String::new(),
            source: Source::default(),
            volume: 1.0,
            pitch: 1.0,
            seed: 0,
        }
    }
}

/// The parts of a message besides its chat lines, those that show something.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Elements {
    pub action_bar: Option<ActionBar>,
    pub boss_bar: Option<BossBar>,
    pub title: Option<Title>,
    pub toast: Option<Toast>,
}

impl Elements {
    /// Drops what would show nothing and bounds the durations.
    pub fn new(
        action_bar: Option<ActionBar>,
        boss_bar: Option<BossBar>,
        title: Option<Title>,
        toast: Option<Toast>,
    ) -> Elements {
        let bounded = |seconds: u32| seconds.min(LONGEST);
        Elements {
            action_bar: action_bar
                .filter(|a| !a.text.is_empty() && a.duration_seconds > 0)
                .map(|a| ActionBar {
                    duration_seconds: bounded(a.duration_seconds),
                    ..a
                }),
            boss_bar: boss_bar
                .filter(|b| !b.text.is_empty() && b.duration_seconds > 0)
                .map(|b| BossBar {
                    duration_seconds: bounded(b.duration_seconds),
                    ..b
                }),
            title: title
                .filter(|t| !(t.title.is_empty() && t.subtitle.is_empty()))
                .filter(|t| t.fade_in_seconds + t.duration_seconds + t.fade_out_seconds > 0)
                .map(|t| Title {
                    fade_in_seconds: bounded(t.fade_in_seconds),
                    duration_seconds: bounded(t.duration_seconds),
                    fade_out_seconds: bounded(t.fade_out_seconds),
                    ..t
                }),
            toast: toast.filter(|t| !(t.header.is_empty() && t.footer.is_empty())),
        }
    }
}
