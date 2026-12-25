use super::{Chosen, chosen};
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
fn a_random_list_needs_its_own_permission_and_the_configs() {
    let settings = settings();
    let mut rng = Rng::new(1);
    let list = |node: &str| node == "soulannounce.randomjoin.season";
    assert!(chosen(&settings, &mut rng, "join", list).is_empty());
    let both = |node: &str| list(node) || node == "soulannounce.join.snow";
    // Picked by the list and, as in the original, also by its permission.
    assert_eq!(
        chosen(&settings, &mut rng, "join", both),
        named(&["snow", "snow"])
    );
}
