use std::fs;
use std::path::PathBuf;

use super::{load, own_texts, write_defaults};

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("soulannounce-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_first_start_writes_a_usable_folder() {
    let dir = folder("first");
    let (settings, problems) = load(&dir).unwrap();
    assert_eq!(problems, Vec::<String>::new());
    assert_eq!(settings.messages.keys().collect::<Vec<_>>(), ["demo"]);
    assert_eq!(settings.joins.keys().collect::<Vec<_>>(), ["default"]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn changed_and_removed_files_stay_that_way() {
    let dir = folder("keep");
    write_defaults(&dir).unwrap();
    fs::write(dir.join("config.toml"), "join-features = false").unwrap();
    fs::rename(
        dir.join("message-configs/demo.toml"),
        dir.join("message-configs/news.toml"),
    )
    .unwrap();
    let (settings, _) = load(&dir).unwrap();
    assert!(!settings.main.join_features);
    assert_eq!(settings.messages.keys().collect::<Vec<_>>(), ["news"]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_broken_file_is_reported_and_left_out() {
    let dir = folder("broken");
    write_defaults(&dir).unwrap();
    fs::write(dir.join("message-configs/bad.toml"), "interval = 3").unwrap();
    fs::write(dir.join("join-quit-configs/Bad Name.toml"), "").unwrap();
    let (settings, problems) = load(&dir).unwrap();
    assert!(settings.messages.contains_key("demo"));
    assert_eq!(settings.messages.len(), 1);
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(
        problems[0].starts_with("message-configs/bad.toml: line 1"),
        "{problems:?}"
    );
    fs::write(dir.join("config.toml"), "join-features = 7").unwrap();
    assert!(load(&dir).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reads_the_operators_language_files() {
    let dir = folder("lang");
    assert!(own_texts(&dir).is_empty());
    fs::create_dir_all(dir.join("lang")).unwrap();
    fs::write(dir.join("lang/fr.json"), "{}").unwrap();
    fs::write(dir.join("lang/notes.txt"), "x").unwrap();
    assert_eq!(own_texts(&dir), [("fr".to_owned(), Ok("{}".to_owned()))]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_unreadable_first_join_file_is_told_apart_from_an_empty_one() {
    let dir = folder("first-join");
    write_defaults(&dir).unwrap();
    fs::write(dir.join("first-join.toml"), "[join").unwrap();
    let (settings, problems) = load(&dir).unwrap();
    assert_eq!(settings.first_join, None);
    assert!(settings.broken);
    assert!(
        problems[0].starts_with("first-join.toml: line 1"),
        "{problems:?}"
    );
    fs::write(dir.join("first-join.toml"), "").unwrap();
    let (settings, problems) = load(&dir).unwrap();
    assert_eq!(problems, Vec::<String>::new());
    assert!(settings.first_join.is_some());
    fs::remove_dir_all(dir).unwrap();
}
