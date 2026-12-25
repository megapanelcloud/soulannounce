//! What `parse`, `send` and `broadcast` answer their sender.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The server's own words for a name nobody has.
    UnknownPlayer,
    BadArgument,
    Nobody,
    Sent,
    /// The sender sees the text itself.
    Shown,
}

/// The answer of a command: `valid` is whether there is something to show, `seen` how many
/// of those it reaches the sender may see.
pub fn answer(prefix: &str, valid: bool, seen: usize) -> Answer {
    match prefix {
        // Before anything else: a hidden player must be answered like an unknown name.
        "send" if seen == 0 => Answer::UnknownPlayer,
        _ if !valid => Answer::BadArgument,
        _ if seen == 0 => Answer::Nobody,
        "parse" => Answer::Shown,
        _ => Answer::Sent,
    }
}

#[cfg(test)]
mod tests {
    use super::{Answer, answer};

    #[test]
    fn a_hidden_player_is_answered_like_an_unknown_name() {
        // Also with a wrong argument: the server rejects an unknown name before that.
        for valid in [true, false] {
            assert_eq!(answer("send", valid, 0), Answer::UnknownPlayer);
        }
        assert_eq!(answer("send", true, 2), Answer::Sent);
        assert_eq!(answer("send", false, 2), Answer::BadArgument);
    }

    #[test]
    fn worlds_and_tries_keep_their_answers() {
        assert_eq!(answer("broadcast", true, 0), Answer::Nobody);
        assert_eq!(answer("broadcast", true, 1), Answer::Sent);
        assert_eq!(answer("broadcast", false, 1), Answer::BadArgument);
        assert_eq!(answer("parse", true, 1), Answer::Shown);
    }
}
