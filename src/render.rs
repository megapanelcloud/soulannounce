//! From a config's text to what a player gets: own placeholders, values stood in, animations,
//! markup, values back, centring.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};

use serde_json::{Value, json};
use soulshale_plugin::{Player, Text, Uuid, World, server, services};

use crate::config::Settings;
use crate::logic::frames::{Frames, Key};
use crate::logic::template::{self, Token, Values};
use crate::logic::{animation, center, console, roster};

/// The online players, listed once for all the texts that share it.
#[derive(Debug, Clone, Default)]
pub struct Roster(Arc<OnceLock<HashSet<u128>>>);

fn ids(players: &[Player]) -> HashSet<u128> {
    players.iter().map(|p| p.uuid().to_u128()).collect()
}

impl Roster {
    /// A list that is already at hand, for readers on other threads.
    pub fn of(players: &[Player]) -> Roster {
        Roster(Arc::new(OnceLock::from(ids(players))))
    }

    fn players(&self) -> &HashSet<u128> {
        self.0
            .get_or_init(|| ids(&Player::online().unwrap_or_default()))
    }
}

/// Whose values a text shows.
#[derive(Debug, Clone, Default)]
pub struct Vars {
    /// The player the text is about; `None` for a text about nobody.
    pub player: Option<Uuid>,
    pub name: String,
    /// Who reads it: players hidden from that one are not counted.
    reader: Option<Uuid>,
    /// A player on its way out, not counted either.
    gone: Option<Uuid>,
    /// Online players and the most that fit, asked for when a text first needs them.
    online: OnceCell<usize>,
    roster: Roster,
    max: OnceCell<u32>,
    world: OnceCell<Option<String>>,
    /// Placeholders of other plugins, asked for once until [`Vars::forget`].
    foreign: RefCell<HashMap<String, Option<String>>>,
}

/// The online players `reader` may see, without `gone`.
fn count(online: &Roster, reader: Option<Uuid>, gone: Option<Uuid>) -> usize {
    let hidden: Vec<u128> = reader
        .and_then(|r| Player::new(r).hidden().ok())
        .unwrap_or_default()
        .into_iter()
        .map(Uuid::to_u128)
        .collect();
    roster::count(online.players(), &hidden, gone.map(Uuid::to_u128))
}

impl Vars {
    /// The values of a text about `player`, read by `reader`.
    pub fn of(player: Uuid, name: &str, reader: Uuid) -> Vars {
        Vars {
            player: Some(player),
            name: name.to_owned(),
            reader: Some(reader),
            ..Vars::default()
        }
    }

    /// The same for a text about a player who is leaving.
    pub fn leaving(self) -> Vars {
        Vars {
            gone: self.player,
            ..self
        }
    }

    /// Takes the online players from a list shared with other texts.
    pub fn among(&mut self, roster: &Roster) {
        self.roster = roster.clone();
    }

    /// Hands the same texts to another reader. What is known about the player stays, so that a
    /// slow placeholder is asked once however many read it; only who is counted changes.
    pub fn read_by(&mut self, reader: Uuid) {
        self.reader = Some(reader);
        self.online = OnceCell::new();
    }

    /// Drops what may have changed, so that the next text asks again.
    pub fn forget(&mut self) {
        self.online = OnceCell::new();
        self.world = OnceCell::new();
        self.foreign.get_mut().clear();
    }

    fn world(&self) -> Option<String> {
        let ask = || {
            let world = Player::new(self.player?).position().ok()?.world;
            World(world).dimension().ok()
        };
        self.world.get_or_init(ask).clone()
    }

    fn placeholder(&self, namespace: &str, params: &str, player: Uuid) -> Option<String> {
        // A namespace has no `_`, so the two cannot be confused.
        let key = format!("{namespace}_{params}");
        if let Some(known) = self.foreign.borrow().get(&key) {
            return known.clone();
        }
        let value = services::placeholder(namespace, params, Some(player))
            .ok()
            .flatten();
        self.foreign.borrow_mut().insert(key, value.clone());
        value
    }

    fn lookup(&self, token: Token<'_>) -> Option<String> {
        let player = self.player?;
        match token {
            Token::BuiltIn("player") => Some(self.name.clone()),
            Token::BuiltIn("uuid") => Some(console::uuid_text(player.to_u128())),
            Token::BuiltIn("world") => self.world(),
            Token::BuiltIn("online") => Some(
                self.online
                    .get_or_init(|| count(&self.roster, self.reader, self.gone))
                    .to_string(),
            ),
            Token::BuiltIn("max") => Some(
                self.max
                    .get_or_init(|| server::stats().map_or(0, |s| s.max_players))
                    .to_string(),
            ),
            Token::BuiltIn(_) => None,
            // The original's configs use it; it works without a placeholder plugin.
            Token::Placeholder {
                namespace: "player",
                params: "name",
            } => Some(self.name.clone()),
            Token::Placeholder { namespace, params } => self.placeholder(namespace, params, player),
        }
    }
}

/// Which frame of a text's animations to show.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub number: u64,
    pub seed: u64,
}

impl Frame {
    pub const FIRST: Frame = Frame { number: 1, seed: 0 };
}

/// A config text with the values of one reader stood in.
fn filled(settings: &Settings, text: &str, vars: &Vars) -> (String, Values, bool) {
    let expanded = template::expand(text, &settings.main.placeholders);
    let (expanded, centred) = match expanded.strip_prefix("<center>") {
        Some(rest) => (rest.to_owned(), true),
        None => (expanded, false),
    };
    let (filled, values) = template::fill(&expanded, |token| vars.lookup(token));
    (filled, values, centred)
}

/// The component of a filled text as JSON.
fn built(filled: &str, values: &Values, centred: bool, frame: Frame) -> Value {
    let shown = animation::frame(filled, frame.number, frame.seed);
    let parsed = Text::mini(&shown);
    let mut component = if parsed.is_json() {
        serde_json::from_str(parsed.as_str()).unwrap_or_else(|_| json!({"text": shown}))
    } else {
        json!({"text": parsed.as_str()})
    };
    values.restore_json(&mut component);
    if centred {
        let spaces = center::padding(&component);
        return json!({"text": spaces, "extra": [component]});
    }
    component
}

/// The component of a config text as JSON.
fn component(settings: &Settings, text: &str, vars: &Vars, frame: Frame) -> Value {
    let (filled, values, centred) = filled(settings, text, vars);
    built(&filled, &values, centred, frame)
}

/// The text of a frame.
pub fn text(settings: &Settings, source: &str, vars: &Vars, frame: Frame) -> Text {
    Text::json(component(settings, source, vars, frame).to_string())
}

/// The same for a display: built once for all who see the same in this tick.
pub fn shared(
    frames: &mut Frames<Text>,
    settings: &Settings,
    source: &str,
    vars: &Vars,
    frame: Frame,
) -> Text {
    let (filled, values, centred) = filled(settings, source, vars);
    let key = Key::new(filled, values, centred, frame.number, frame.seed);
    frames.get(key, |key| {
        Text::json(built(&key.filled, &key.values, key.centred, frame).to_string())
    })
}

/// Two texts as one, on two lines (a toast's header and footer).
pub fn two_lines(settings: &Settings, first: &str, second: &str, vars: &Vars) -> Text {
    let first = component(settings, first, vars, Frame::FIRST);
    let second = component(settings, second, vars, Frame::FIRST);
    Text::json(json!({"text": "", "extra": [first, {"text": "\n"}, second]}).to_string())
}

fn words(component: &Value, out: &mut String) {
    match component {
        Value::String(text) => out.push_str(text),
        Value::Array(list) => list.iter().for_each(|c| words(c, out)),
        Value::Object(map) => {
            for key in ["text", "extra"] {
                if let Some(inner) = map.get(key) {
                    words(inner, out);
                }
            }
        }
        _ => {}
    }
}

/// The words of a config text as they would show, without formatting.
pub fn plain(settings: &Settings, source: &str, vars: &Vars) -> String {
    let mut out = String::new();
    words(&component(settings, source, vars, Frame::FIRST), &mut out);
    out.trim().to_owned()
}

/// A colour name of a boss bar after its placeholders and animations.
pub fn word(settings: &Settings, source: &str, vars: &Vars, frame: Frame) -> String {
    let expanded = template::expand(source, &settings.main.placeholders);
    let (filled, values) = template::fill(&expanded, |token| vars.lookup(token));
    values.restore(&animation::frame(&filled, frame.number, frame.seed), false)
}

#[cfg(test)]
mod tests;
