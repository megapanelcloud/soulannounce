//! Values that parse but name nothing. Each is reported with its file and key, and the
//! documented default is used.

use soulshale_plugin::TextColor;

use super::{BossBar, JoinFile, Look, Settings};
use crate::logic::animation;

/// The colours a boss bar has.
const BAR_COLOURS: [&str; 7] = ["pink", "blue", "red", "green", "yellow", "purple", "white"];
/// Frames of an animated colour looked at.
const FRAMES: u64 = 200;

fn is_bar_colour(name: &str) -> bool {
    BAR_COLOURS
        .iter()
        .any(|c| name.trim().eq_ignore_ascii_case(c))
}

/// Checks a boss bar's colour. A fixed one that is unknown is replaced; an animated one is
/// reported by its first unknown frame. One with placeholders is only known when shown.
fn bar(at: &str, bar: Option<&mut BossBar>, out: &mut Vec<String>) {
    let Some(bar) = bar else {
        return;
    };
    let colour = bar.color.clone();
    let unknown = if animation::animated(&colour) {
        (1..=FRAMES)
            .map(|n| animation::frame(&colour, n, 0))
            .find(|shown| !shown.contains(['{', '%']) && !is_bar_colour(shown))
    } else if colour.contains(['{', '%']) || is_bar_colour(&colour) {
        None
    } else {
        bar.color = BossBar::default().color;
        Some(colour.clone())
    };
    if let Some(unknown) = unknown {
        out.push(format!(
            "{at}: boss-bar color '{colour}': '{unknown}' is no boss bar colour; yellow is used"
        ));
    }
}

impl Settings {
    /// Puts defaults where a value names nothing and says where.
    pub fn check(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        let colour = &self.main.look.color;
        if TextColor::parse(colour).is_none() {
            let fallback = Look::default().color;
            out.push(format!(
                "config.toml: [look] color '{colour}' is no colour; {fallback} is used"
            ));
            self.main.look.color = fallback;
        }
        let lists = [
            ("random-join-configs", &self.main.random_join_configs),
            ("random-quit-configs", &self.main.random_quit_configs),
        ];
        for (key, lists) in lists {
            for (list, entries) in lists {
                for entry in entries {
                    if !self.joins.contains_key(&entry.config) {
                        out.push(format!(
                            "config.toml: [{key}] {list}: there is no join-quit-configs/{}.toml; \
                             it is left out of the list",
                            entry.config
                        ));
                    }
                }
            }
        }
        let join = |at: &str, file: &mut JoinFile, out: &mut Vec<String>| {
            bar(at, file.join.boss_bar.as_mut(), out);
        };
        if let Some(file) = &mut self.first_join {
            join("first-join.toml [join]", file, &mut out);
        }
        for (name, file) in &mut self.joins {
            let at = format!("join-quit-configs/{name}.toml [join]");
            join(&at, file, &mut out);
        }
        for (name, file) in &mut self.messages {
            for (number, message) in file.messages.iter_mut().enumerate() {
                let at = format!("message-configs/{name}.toml, message {}", number + 1);
                bar(&at, message.boss_bar.as_mut(), &mut out);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::config::{BossBar, Message, MessageFile, Settings, Weighted};

    fn coloured(colour: &str) -> Message {
        Message {
            boss_bar: Some(BossBar {
                color: colour.to_owned(),
                ..BossBar::default()
            }),
            ..Message::default()
        }
    }

    #[test]
    fn names_the_file_and_key_and_uses_the_default() {
        let mut settings = Settings::default();
        settings.main.look.color = "#zz".to_owned();
        let entry = Weighted {
            config: "snwy".to_owned(),
            weight: 1.0,
        };
        settings
            .main
            .random_quit_configs
            .insert("season".to_owned(), vec![entry]);
        let file = MessageFile {
            messages: ["Purple", "purpel", "{animate:flash:red:gold:5}", "%a_b%"]
                .map(coloured)
                .into(),
            ..MessageFile::default()
        };
        settings.messages.insert("news".to_owned(), file);
        let found = settings.check();
        assert_eq!(found.len(), 4, "{found:?}");
        assert!(found[0].contains("[look] color '#zz'"), "{found:?}");
        assert!(
            found[1].contains("random-quit-configs] season"),
            "{found:?}"
        );
        assert!(found[2].contains("news.toml, message 2"), "{found:?}");
        assert!(found[3].contains("'gold'"), "{found:?}");
        assert_eq!(settings.main.look.color, "#ffb347");
        let second = settings.messages["news"].messages[1].boss_bar.clone();
        assert_eq!(second.unwrap().color, "yellow");
    }
}
