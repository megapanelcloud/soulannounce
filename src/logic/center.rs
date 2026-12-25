//! Centred chat lines: how wide a text component is in the default font, and the spaces that
//! put it into the middle of the chat.

use serde_json::Value;

/// Half the width of the chat in pixels, as the original centres.
const HALF_CHAT: u32 = 154;
/// The advance of a space in pixels.
const SPACE: u32 = 4;

/// The advance of a character of the default font in pixels.
fn advance(c: char) -> u32 {
    match c {
        'i' | '!' | '.' | ',' | ':' | ';' | '|' | '\'' => 2,
        'l' | '`' => 3,
        ' ' | 't' | 'I' | '[' | ']' => 4,
        'f' | 'k' | '<' | '>' | '(' | ')' | '{' | '}' | '"' | '*' => 5,
        '@' | '~' => 7,
        _ => 6,
    }
}

fn width_of(text: &str, bold: bool) -> u32 {
    text.chars().map(|c| advance(c) + u32::from(bold)).sum()
}

/// The width of a component's own texts and its children's; translated texts and the like
/// are not known to the server and count nothing.
fn walk(component: &Value, bold: bool) -> u32 {
    match component {
        Value::String(text) => width_of(text, bold),
        Value::Array(list) => list.iter().map(|c| walk(c, bold)).sum(),
        Value::Object(map) => {
            let bold = map.get("bold").and_then(Value::as_bool).unwrap_or(bold);
            let own = map
                .get("text")
                .and_then(Value::as_str)
                .map_or(0, |t| width_of(t, bold));
            let extra = map.get("extra").map_or(0, |e| walk(e, bold));
            own + extra
        }
        _ => 0,
    }
}

/// The spaces to put in front of the component to centre it.
pub fn padding(component: &Value) -> String {
    let left = HALF_CHAT.saturating_sub(walk(component, false) / 2);
    " ".repeat(usize::try_from(left / SPACE).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::padding;

    #[test]
    fn pads_by_half_of_what_is_left() {
        // "abcd" is 24 px: (154 - 12) / 4 spaces.
        assert_eq!(padding(&json!({"text": "abcd"})).len(), 35);
        // Bold is one pixel wider per character, also in children.
        let bold = json!({"text": "", "bold": true, "extra": [{"text": "abcd"}, "abcd"]});
        assert_eq!(padding(&bold).len(), 31);
        assert_eq!(padding(&json!({"text": "x".repeat(100)})), "");
        assert_eq!(padding(&json!({"translate": "a.b"})).len(), 38);
    }
}
