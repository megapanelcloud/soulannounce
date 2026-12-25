use super::{animated, frame};

fn frames(template: &str, numbers: &[u64]) -> Vec<String> {
    numbers.iter().map(|n| frame(template, *n, 1)).collect()
}

#[test]
fn a_gradient_scrolls_and_starts_over() {
    assert_eq!(
        frames("{animate:scroll:0.5}", &[1, 2, 4, 5]),
        ["-0.500", "0.000", "1.000", "-0.500"]
    );
    assert_eq!(frame("{animate:scroll:x}", 1, 1), "-0.900");
}

#[test]
fn flashing_changes_after_its_ticks() {
    assert_eq!(
        frames("{animate:flash:red:blue:2}", &[1, 2, 3, 4]),
        ["red", "blue", "blue", "red"]
    );
}

#[test]
fn pulsing_goes_from_colour_to_colour() {
    assert_eq!(
        frames("{animate:pulse:black:white:2}", &[1, 2, 3, 4, 6, 7]),
        [
            "#000000", "#808080", "#ffffff", "#ffffff", "#000000", "#000000"
        ]
    );
}

#[test]
fn text_scrolls_through_its_window() {
    assert_eq!(
        frames("[{animate:scrolltext:ab:3:1}]", &[0, 1, 3, 5, 6]),
        ["[   ]", "[  a]", "[ab ]", "[   ]", "[   ]"]
    );
}

#[test]
fn text_is_typed_with_a_cursor() {
    assert_eq!(
        frames("{animate:type:Hi:2}", &[1, 2, 4, 5, 6]),
        ["_", "H_", "Hi_", "Hi ", " "]
    );
}

#[test]
fn random_colours_are_kept_for_one_display() {
    let first = frame("<{animate:randomcolor:flash:5}>", 1, 9);
    assert_eq!(first, frame("<{animate:randomcolor:flash:5}>", 4, 9));
    assert_ne!(first, frame("<{animate:randomcolor:flash:5}>", 5, 9));
    assert_eq!(first.len(), "<#000000>".len());
}

#[test]
fn what_is_no_animation_stays() {
    for text in [
        "{animate:dance:1}",
        "{animate:flash}",
        "a {animate:scroll",
        "plain",
    ] {
        assert_eq!(frame(text, 3, 1), text);
    }
    assert!(animated("x {animate:scroll:1}"));
    assert!(!animated("x {player}"));
}
