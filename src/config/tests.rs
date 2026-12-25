use super::{Default_, JoinFile, MainFile, MessageFile, parse, usable_name};

#[test]
fn the_shipped_files_load() {
    let main: MainFile = parse(include_str!("../../defaults/config.toml")).unwrap();
    assert_eq!(main, MainFile::default());
    let demo: MessageFile = parse(include_str!("../../defaults/demo.toml")).unwrap();
    assert_eq!(demo.permission_default, Default_::Operators);
    assert!(demo.messages.len() >= 4);
    for message in &demo.messages {
        let elements = message.elements();
        assert!(!message.text.is_empty() || elements != Default::default());
    }
    let join: JoinFile = parse(include_str!("../../defaults/default.toml")).unwrap();
    assert_eq!(join.permission_default, Default_::Everyone);
    assert!(join.join.elements().title.is_some());
    let first: JoinFile = parse(include_str!("../../defaults/first-join.toml")).unwrap();
    assert!(!first.join.broadcasts.is_empty());
}

#[test]
fn a_wrong_value_names_its_line() {
    let error = parse::<MessageFile>("\ninterval = \"soon\"").unwrap_err();
    assert!(
        error.starts_with("line 2: 'soon' is no duration"),
        "{error}"
    );
    let error = parse::<MessageFile>("interval = \"0s\"").unwrap_err();
    assert!(error.contains("at least 1 second"), "{error}");
    let error = parse::<MainFile>("join-featurs = false").unwrap_err();
    assert!(error.contains("join-featurs"), "{error}");
    assert!(parse::<JoinFile>("permission-default = \"all\"").is_err());
}

#[test]
fn elements_that_show_nothing_are_dropped() {
    let file: MessageFile = parse(
        "[[messages]]\nboss-bar = { text = \"\" }\ntoast = { icon = \"minecraft:stone\" }\n\
         action-bar = { text = \"hi\", duration-seconds = 999999 }\n",
    )
    .unwrap();
    let elements = file.messages[0].elements();
    assert_eq!(elements.boss_bar, None);
    assert_eq!(elements.toast, None);
    assert_eq!(elements.action_bar.unwrap().duration_seconds, 3600);
}

#[test]
fn names_fit_a_permission_node() {
    assert!(usable_name("vip_2-a"));
    for wrong in ["", "VIP", "a.b", "a b", &"x".repeat(41)] {
        assert!(!usable_name(wrong), "{wrong}");
    }
}

#[test]
fn a_bar_moves_over_its_life() {
    use super::elements::FillMode;
    assert_eq!(FillMode::Fill.progress(5, 20), 0.25);
    assert_eq!(FillMode::Drain.progress(5, 20), 0.75);
    assert_eq!(FillMode::Full.progress(5, 20), 1.0);
    assert_eq!(FillMode::Empty.progress(5, 0), 0.0);
}
