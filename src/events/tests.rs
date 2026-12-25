use super::{Chosen, chosen, finishes_first_join, replaces_message, runs_commands};
use crate::config::{JoinFile, Settings, Weighted};
use crate::logic::rng::Rng;

fn settings() -> Settings {
    let mut settings = Settings::default();
    for name in ["default", "vip", "snow"] {
        settings.joins.insert(name.to_owned(), JoinFile::default());
    }
    let entry = |config: &str, weight| Weighted {
        config: config.to_owned(),
        weight,
    };
    settings.main.random_join_configs.insert(
        "season".to_owned(),
        vec![entry("snow", 1.0), entry("gone", 0.0)],
    );
    settings
}

fn named(names: &[&str]) -> Vec<Chosen> {
    names
        .iter()
        .map(|n| Chosen::Named((*n).to_owned()))
        .collect()
}

#[test]
fn a_player_gets_the_configs_it_has_the_permission_for() {
    let settings = settings();
    let mut rng = Rng::new(1);
    let has = |node: &str| node == "soulannounce.join.default" || node == "soulannounce.join.vip";
    assert_eq!(
        chosen(&settings, &mut rng, "join", has),
        named(&["default", "vip"])
    );
    assert!(chosen(&settings, &mut rng, "quit", has).is_empty());
}

#[test]
fn a_random_list_gives_exactly_one_of_its_configs() {
    let mut settings = settings();
    let season = settings.main.random_join_configs.get_mut("season").unwrap();
    season.push(Weighted {
        config: "vip".to_owned(),
        weight: 0.0,
    });
    let mut rng = Rng::new(1);
    let list = |node: &str| node == "soulannounce.randomjoin.season";
    // No permission for the config is needed; the unknown name is never picked.
    assert_eq!(chosen(&settings, &mut rng, "join", list), named(&["snow"]));
    // With the permissions, the listed configs still come once or not at all.
    let all = |_: &str| true;
    assert_eq!(
        chosen(&settings, &mut rng, "join", all),
        named(&["snow", "default"])
    );
}

#[test]
fn a_broken_file_leaves_the_servers_message_when_no_own_one_comes() {
    assert!(replaces_message(false, false, false));
    assert!(replaces_message(true, true, false));
    assert!(replaces_message(true, false, true));
    assert!(!replaces_message(true, false, false));
}

#[test]
fn a_hidden_player_keeps_only_the_commands_of_the_first_join() {
    assert!(runs_commands(&Chosen::FirstJoin, true));
    assert!(runs_commands(&Chosen::FirstJoin, false));
    let named = Chosen::Named("vip".to_owned());
    assert!(!runs_commands(&named, true));
    assert!(runs_commands(&named, false));
}

#[test]
fn a_first_join_stays_due_while_its_file_cannot_be_read() {
    let mut settings = settings();
    assert!(!finishes_first_join(&settings, &[Chosen::FirstJoin]));
    // A readable file without any command finishes it too.
    settings.first_join = Some(JoinFile::default());
    assert!(finishes_first_join(&settings, &[Chosen::FirstJoin]));
    assert!(!finishes_first_join(&settings, &named(&["default"])));
}
