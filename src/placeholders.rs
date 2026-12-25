//! `%soulannounce_next%`, `%soulannounce_next_<config>%` and
//! `%soulannounce_count_<config>%`, from the plugin's own state.

use std::sync::Arc;

use soulshale_plugin::services::ServicePriority;
use soulshale_plugin::{Result, services};

use crate::config::Settings;
use crate::core::{Core, lock};
use crate::logic::timetable::Timetable;

/// The value of one placeholder; `None` for one that is not known.
fn value(params: &str, settings: &Settings, table: &Timetable) -> Option<String> {
    if params == "next" {
        return Some(table.next_in(None)?.to_string());
    }
    if let Some(config) = params.strip_prefix("next_") {
        return Some(table.next_in(Some(config))?.to_string());
    }
    let config = params.strip_prefix("count_")?;
    Some(settings.messages.get(config)?.messages.len().to_string())
}

pub fn register(core: &Arc<Core>) -> Result<()> {
    let core = Arc::clone(core);
    services::register_placeholders("soulannounce", ServicePriority::Normal, move |_, params| {
        let settings = core.settings();
        let table = lock(&core.timetable);
        value(params, &settings, &table)
    })
}

#[cfg(test)]
mod tests {
    use super::value;
    use crate::config::{Message, MessageFile, Settings};
    use crate::logic::timetable::{Plan, Timetable};

    #[test]
    fn answers_from_the_timetable_and_the_configs() {
        let mut settings = Settings::default();
        let file = MessageFile {
            messages: vec![Message::default(); 3],
            ..MessageFile::default()
        };
        settings.messages.insert("news".to_owned(), file);
        let table = Timetable::new([Plan {
            name: "news".to_owned(),
            interval: 60,
            startup_delay: 7,
            messages: 3,
            random: false,
        }]);
        let ask = |p| value(p, &settings, &table);
        assert_eq!(ask("next").as_deref(), Some("7"));
        assert_eq!(ask("next_news").as_deref(), Some("7"));
        assert_eq!(ask("count_news").as_deref(), Some("3"));
        assert_eq!(ask("next_other"), None);
        assert_eq!(ask("count_other"), None);
        assert_eq!(ask("x"), None);
    }
}
