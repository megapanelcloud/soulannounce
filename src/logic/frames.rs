//! What was built in one tick. Readers who would see the same text get it built once.

use std::collections::HashMap;

use crate::logic::animation::{animated, random};
use crate::logic::template::Values;

/// Everything a built text depends on.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Key {
    /// The template with its values stood in.
    pub filled: String,
    pub values: Values,
    pub centred: bool,
    /// The frame of an animated text.
    pub number: u64,
    /// The seed of random colours.
    pub seed: u64,
}

impl Key {
    /// Frame and seed count only for a text they change.
    pub fn new(filled: String, values: Values, centred: bool, number: u64, seed: u64) -> Key {
        let number = if animated(&filled) { number } else { 0 };
        let seed = if random(&filled) { seed } else { 0 };
        Key {
            filled,
            values,
            centred,
            number,
            seed,
        }
    }
}

#[derive(Debug)]
pub struct Frames<T>(HashMap<Key, T>);

impl<T> Default for Frames<T> {
    fn default() -> Self {
        Frames(HashMap::new())
    }
}

impl<T: Clone> Frames<T> {
    pub fn get(&mut self, key: Key, build: impl FnOnce(&Key) -> T) -> T {
        if let Some(built) = self.0.get(&key) {
            return built.clone();
        }
        let built = build(&key);
        self.0.insert(key, built.clone());
        built
    }
}

#[cfg(test)]
mod tests {
    use super::{Frames, Key};
    use crate::logic::template::{Token, fill};

    fn key(template: &str, name: &str, number: u64, seed: u64) -> Key {
        let (filled, values) = fill(template, |t| {
            (t == Token::BuiltIn("player")).then(|| name.to_owned())
        });
        Key::new(filled, values, false, number, seed)
    }

    #[test]
    fn equal_readers_share_a_text() {
        let scroll = "{animate:scroll:0.1}hi";
        assert_eq!(key(scroll, "a", 3, 1), key(scroll, "b", 3, 2));
        assert_ne!(key(scroll, "a", 3, 1), key(scroll, "a", 4, 1));
        // A text that does not move is the same in every frame.
        assert_eq!(key("hi", "a", 3, 1), key("hi", "a", 4, 2));
        // Values and random colours tell texts apart.
        assert_ne!(key("hi {player}", "a", 1, 0), key("hi {player}", "b", 1, 0));
        let colours = "{animate:RandomColor:pulse:5}";
        assert_ne!(key(colours, "a", 1, 1), key(colours, "a", 1, 2));
    }

    #[test]
    fn a_text_is_built_once() {
        let mut frames = Frames::default();
        let mut built = 0;
        for name in ["a", "b"] {
            let text = frames.get(key("hi", name, 1, 0), |k| {
                built += 1;
                k.filled.clone()
            });
            assert_eq!(text, "hi");
        }
        assert_eq!(built, 1);
    }
}
