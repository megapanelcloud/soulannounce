//! Filling values into markup without letting them become markup.
//!
//! A template is the operator's `MiniMessage` text. Player names and placeholder values are
//! not put into it: each of their characters is stood in for by a private-use character, the
//! markup is read, and only then the characters are put back into the finished component. So
//! a value can add no colour, no hover and no click, and a gradient still runs across it.

use std::collections::BTreeMap;

use serde_json::Value;

/// The first of the stand-ins (supplementary private use area).
const FIRST: u32 = 0x000F_0000;
/// How many stand-ins there are.
const ROOM: usize = 0xFFFD;
/// The longest value taken.
const LONGEST_VALUE: usize = 256;

/// Built-in placeholders in braces.
const BUILT_IN: &[&str] = &["player", "uuid", "world", "online", "max"];

/// What a template asks a value for.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Token<'a> {
    /// `{player}`, `{world}` and the like.
    BuiltIn(&'a str),
    /// `%namespace_params%`.
    Placeholder { namespace: &'a str, params: &'a str },
}

/// The values a filled template stands in for.
#[derive(Debug, Default, PartialEq, Eq, Hash)]
pub struct Values(Vec<char>);

fn stand_in(at: usize) -> Option<char> {
    let at = u32::try_from(at).ok()?;
    char::from_u32(FIRST.checked_add(at)?)
}

fn position(c: char) -> Option<usize> {
    let at = u32::from(c).checked_sub(FIRST)?;
    usize::try_from(at).ok().filter(|at| *at < ROOM)
}

/// The letters that make a colour or format code after `&`.
const CODES: &str = "0123456789abcdefklmnorxABCDEFKLMNORX";

/// A value as plain text: no legacy colour codes, no line breaks or other control
/// characters, no stand-ins, at most 256 characters. An `&` inside a word ("Q&A") is text,
/// unless the value already carried an `&` code.
pub fn clean(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    let mut kept = 0;
    let mut coloured = false;
    while let Some(c) = chars.next() {
        if kept >= LONGEST_VALUE {
            break;
        }
        if c == '§' {
            chars.next();
            continue;
        }
        if c == '&' {
            let mut rest = chars.clone();
            let code = match rest.next() {
                Some('#') => (0..6).all(|_| rest.next().is_some_and(|c| c.is_ascii_hexdigit())),
                Some(letter) if CODES.contains(letter) => {
                    coloured || !out.ends_with(char::is_alphanumeric)
                }
                _ => false,
            };
            if code {
                chars = rest;
                coloured = true;
                continue;
            }
        }
        if c.is_control() || position(c).is_some() {
            continue;
        }
        out.push(c);
        kept += 1;
    }
    out
}

impl Values {
    /// Stands `value` in; a value that no longer fits is left out.
    fn hide(&mut self, value: &str, out: &mut String) {
        for c in clean(value).chars() {
            if self.0.len() >= ROOM {
                return;
            }
            if let Some(mark) = stand_in(self.0.len()) {
                out.push(mark);
                self.0.push(c);
            }
        }
    }

    /// The text with the values back. With `strict` (commands a click runs) only letters,
    /// digits, `_`, `.` and `-` of a value come back.
    pub fn restore(&self, text: &str, strict: bool) -> String {
        text.chars()
            .filter_map(|c| match position(c) {
                None => Some(c),
                Some(at) => self.0.get(at).copied().filter(|value| {
                    !strict || value.is_ascii_alphanumeric() || "_.-".contains(*value)
                }),
            })
            .collect()
    }

    /// Puts the values back into a text component's JSON.
    pub fn restore_json(&self, component: &mut Value) {
        self.walk(component, false);
    }

    fn walk(&self, value: &mut Value, strict: bool) {
        match value {
            Value::String(text) => *text = self.restore(text, strict),
            Value::Array(list) => list.iter_mut().for_each(|v| self.walk(v, strict)),
            Value::Object(map) => {
                for (key, inner) in map {
                    // What the client or server acts on, not what it shows.
                    let acts = matches!(
                        key.as_str(),
                        "click_event" | "insertion" | "selector" | "font" | "nbt"
                    );
                    self.walk(inner, strict || acts);
                }
            }
            _ => {}
        }
    }
}

/// Puts the operator's own placeholders (`{name}`) into the template.
pub fn expand(template: &str, own: &BTreeMap<String, String>) -> String {
    let mut out = template.to_owned();
    for (name, replacement) in own {
        out = out.replace(&format!("{{{name}}}"), replacement);
    }
    out
}

/// The token that starts `text`, with its length in bytes.
fn token_at(text: &str) -> Option<(Token<'_>, usize)> {
    if let Some(rest) = text.strip_prefix('{') {
        let name = rest.get(..rest.find('}')?)?;
        return BUILT_IN
            .contains(&name)
            .then_some((Token::BuiltIn(name), name.len() + 2));
    }
    let rest = text.strip_prefix('%')?;
    let inner = rest.get(..rest.find('%')?)?;
    if inner
        .chars()
        .any(|c| c.is_whitespace() || "<>{}".contains(c))
    {
        return None;
    }
    let (namespace, params) = inner.split_once('_').unwrap_or((inner, ""));
    let named = !namespace.is_empty()
        && namespace
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
    named.then_some((Token::Placeholder { namespace, params }, inner.len() + 2))
}

/// The template with every token `lookup` knows stood in; the others stay as written. Legacy
/// `§` codes and stand-ins of the template itself are dropped.
pub fn fill(
    template: &str,
    mut lookup: impl FnMut(Token<'_>) -> Option<String>,
) -> (String, Values) {
    let template: String = template
        .chars()
        .filter(|c| *c != '§' && position(*c).is_none())
        .collect();
    let mut out = String::new();
    let mut values = Values::default();
    let mut rest = template.as_str();
    while let Some(c) = rest.chars().next() {
        let found = token_at(rest).and_then(|(token, length)| Some((lookup(token)?, length)));
        if let Some((value, length)) = found {
            values.hide(&value, &mut out);
            rest = rest.get(length..).unwrap_or_default();
        } else {
            out.push(c);
            rest = rest.get(c.len_utf8()..).unwrap_or_default();
        }
    }
    (out, values)
}

#[cfg(test)]
mod tests;
