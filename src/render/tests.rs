use serde_json::Value;

use super::{Frame, Vars, component, plain};
use crate::config::Settings;

fn vars(name: &str) -> Vars {
    let player = soulshale_plugin::Uuid::from_u128(1);
    let vars = Vars::of(player, name, player);
    vars.online.set(2).unwrap();
    vars.max.set(20).unwrap();
    vars
}

fn render(text: &str, name: &str) -> String {
    component(&Settings::default(), text, &vars(name), Frame::FIRST).to_string()
}

/// Every `key` found anywhere in the component.
fn all<'a>(value: &'a Value, key: &str, out: &mut Vec<&'a Value>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if k == key {
                    out.push(v);
                }
                all(v, key, out);
            }
        }
        Value::Array(list) => list.iter().for_each(|v| all(v, key, out)),
        _ => {}
    }
}

#[test]
fn a_name_cannot_add_formatting_or_clicks() {
    let evil = "<red><click:run_command:/stop>'x";
    let value: Value = serde_json::from_str(&render(
        "<hover:show_text:'{player}'><yellow>{player}</hover>",
        evil,
    ))
    .unwrap();
    let mut clicks = Vec::new();
    all(&value, "click_event", &mut clicks);
    assert!(clicks.is_empty(), "{value}");
    let mut colors = Vec::new();
    all(&value, "color", &mut colors);
    assert_eq!(colors, ["yellow"], "{value}");
    assert!(value.to_string().contains(evil), "{value}");
}

#[test]
fn a_gradient_runs_across_a_value() {
    let value: Value =
        serde_json::from_str(&render("<gradient:red:blue>{player}</gradient>", "abc")).unwrap();
    let mut colors = Vec::new();
    all(&value, "color", &mut colors);
    assert_eq!(colors.len(), 3, "{value}");
}

#[test]
fn own_placeholders_and_the_originals_name_work() {
    let out = render("{nick} %player_name% {online}/{max} {prefix1}", "Alex");
    assert!(out.contains("Alex Alex 2/20 "), "{out}");
    assert!(out.contains("\"color\":\"blue\""), "{out}");
}

#[test]
fn the_words_of_a_text_come_without_tags() {
    let text = plain(
        &Settings::default(),
        "<center><gold>Hi <bold>{player}</bold>!",
        &vars("Bo"),
    );
    assert_eq!(text, "Hi Bo!");
}

#[test]
fn centring_adds_spaces_in_front() {
    let out: Value = serde_json::from_str(&render("<center>hi", "x")).unwrap();
    assert_eq!(out["text"].as_str().unwrap().len(), 37);
}

#[test]
fn another_reader_keeps_what_is_known_about_the_player() {
    let mut vars = vars("Vic");
    let rank = Some("Builder".to_owned());
    vars.foreign
        .get_mut()
        .insert("rank_name".to_owned(), rank.clone());
    vars.read_by(soulshale_plugin::Uuid::from_u128(2));
    // Asked once for all readers; only the count depends on who reads.
    assert_eq!(vars.foreign.get_mut().get("rank_name"), Some(&rank));
    assert_eq!(vars.online.get(), None);
    assert_eq!(vars.max.get(), Some(&20));
}
