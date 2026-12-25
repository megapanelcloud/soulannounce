use std::collections::BTreeMap;

use serde_json::json;

use super::{Token, clean, expand, fill};

fn known(token: Token<'_>) -> Option<String> {
    match token {
        Token::BuiltIn("player") => Some("Steve".to_owned()),
        Token::Placeholder {
            namespace: "rank",
            params: "name",
        } => Some("<red><click:run_command:/op me>Admin</click>".to_owned()),
        _ => None,
    }
}

#[test]
fn values_never_reach_the_markup() {
    let (filled, values) = fill("<gold>{player} %rank_name%</gold>", known);
    assert!(!filled.contains("Steve"));
    assert!(!filled.contains("click"));
    assert_eq!(
        values.restore(&filled, false),
        "<gold>Steve <red><click:run_command:/op me>Admin</click></gold>"
    );
}

#[test]
fn unknown_tokens_and_percent_signs_stay() {
    let text = "50% off, %foo_bar% {animate:scroll:0.1} 20% {nope}";
    let (filled, _) = fill(text, known);
    assert_eq!(filled, text);
    let (filled, values) = fill("100%{player}%", known);
    assert_eq!(values.restore(&filled, false), "100%Steve%");
}

#[test]
fn a_token_inside_an_animation_is_filled() {
    let (filled, values) = fill("{animate:type:Hi {player}:6}", known);
    assert_eq!(values.restore(&filled, false), "{animate:type:Hi Steve:6}");
}

#[test]
fn values_lose_codes_and_line_breaks() {
    assert_eq!(clean("&c&lAdmin&r Bob"), "Admin Bob");
    assert_eq!(
        clean("&#ff8800Gold §4red\n[Server] x"),
        "Gold red[Server] x"
    );
    assert_eq!(clean("Tom & Jerry &#zz"), "Tom & Jerry &#zz");
    assert_eq!(clean("a\u{F0000}b"), "ab");
    assert_eq!(clean(&"x".repeat(1000)).len(), 256);
}

#[test]
fn an_ampersand_inside_a_word_is_text() {
    for text in ["Q&A", "AT&T and R&D", "M&M's", "rock&roll &"] {
        assert_eq!(clean(text), text);
    }
    assert_eq!(clean("[&6VIP&7] Q & &aA"), "[VIP] Q & A");
    assert_eq!(clean("&aOn&rline"), "Online");
    assert_eq!(clean("Gold&#ff8800en&r"), "Golden");
    assert_eq!(clean("§6Q&A"), "Q&A");
}

#[test]
fn what_a_click_runs_gets_only_name_characters() {
    let (filled, values) = fill("{player}", |_| Some("a b;/op x".to_owned()));
    let mut component = json!({
        "text": filled,
        "click_event": {"action": "run_command", "command": format!("/msg {filled}")},
        "hover_event": {"action": "show_text", "value": {"text": filled}},
    });
    values.restore_json(&mut component);
    assert_eq!(component["text"], "a b;/op x");
    assert_eq!(component["hover_event"]["value"]["text"], "a b;/op x");
    assert_eq!(component["click_event"]["command"], "/msg abopx");
}

#[test]
fn own_placeholders_are_markup() {
    let own = BTreeMap::from([("r".to_owned(), "<rainbow>".to_owned())]);
    assert_eq!(expand("{r}hi {player}", &own), "<rainbow>hi {player}");
}

#[test]
fn legacy_codes_of_a_template_are_dropped() {
    let (filled, _) = fill("§cred", known);
    assert_eq!(filled, "cred");
}
