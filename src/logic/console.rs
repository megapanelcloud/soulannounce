//! Command lines of the config files. Console commands run with every right, so nothing a
//! player chose goes into them: only the UUID, the dimension key, and the name when it is
//! made of letters, digits and `_`.

/// Who a command is run for.
#[derive(Debug, Clone, Copy)]
pub struct Subject<'a> {
    pub name: &'a str,
    pub uuid: &'a str,
    pub world: &'a str,
}

/// Why a command line is not run.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refused {
    /// The name has other characters than a normal account name.
    Name,
    /// It names a player where none is (a command that runs once per broadcast).
    NoPlayer,
    /// It holds another placeholder, whose value a player could have chosen.
    Placeholder,
    /// It is empty or holds a line break.
    Line,
}

impl Refused {
    pub fn reason(self) -> &'static str {
        match self {
            Refused::Name => "the player's name is not a normal account name; use {uuid}",
            Refused::NoPlayer => "it names a player, but runs once per broadcast",
            Refused::Placeholder => "only {player}, {uuid} and {world} are filled into commands",
            Refused::Line => "it is empty or has a line break",
        }
    }
}

/// A UUID as commands take it.
pub fn uuid_text(uuid: u128) -> String {
    let hex = format!("{uuid:032x}");
    let part = |from, to| hex.get(from..to).unwrap_or_default();
    format!(
        "{}-{}-{}-{}-{}",
        part(0, 8),
        part(8, 12),
        part(12, 16),
        part(16, 20),
        part(20, 32)
    )
}

fn normal(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Whether a `%something%` is left in the line.
fn has_placeholder(line: &str) -> bool {
    let mut parts = line.split('%');
    parts.next();
    let inner: Vec<&str> = parts.collect();
    inner
        .iter()
        .take(inner.len().saturating_sub(1))
        .any(|p| p.contains('_') && !p.chars().any(char::is_whitespace))
}

/// Values of texts that are not put into commands, besides the operator's own.
const TEXT_ONLY: &[&str] = &["online", "max"];

/// The line to run, without a leading `/`. `own` are the names of the operator's own
/// placeholders. Other braces, as NBT has them, stay.
pub fn prepare<'a>(
    command: &str,
    subject: Option<Subject<'_>>,
    own: impl IntoIterator<Item = &'a str>,
) -> Result<String, Refused> {
    let mut line = command.trim().trim_start_matches('/').to_owned();
    if line.is_empty() || line.chars().any(char::is_control) {
        return Err(Refused::Line);
    }
    let tokens = [
        ("{player}", "%player_name%"),
        ("{uuid}", "%player_uuid%"),
        ("{world}", "%player_world%"),
    ];
    let uses = |line: &str, at: usize| {
        tokens
            .get(at)
            .is_some_and(|(a, b)| line.contains(a) || line.contains(b))
    };
    let named = [uses(&line, 0), uses(&line, 1), uses(&line, 2)];
    // Checked before anything is put in, so a name is never looked at as a placeholder.
    let mut rest = line.clone();
    for (a, b) in tokens {
        rest = rest.replace(a, "").replace(b, "");
    }
    let braced = own.into_iter().chain(TEXT_ONLY.iter().copied());
    let mut braced = braced.map(|name| format!("{{{name}}}"));
    if has_placeholder(&rest) || braced.any(|name| rest.contains(&name)) {
        return Err(Refused::Placeholder);
    }
    if named.iter().any(|n| *n) {
        let subject = subject.ok_or(Refused::NoPlayer)?;
        if named.first() == Some(&true) && !normal(subject.name) {
            return Err(Refused::Name);
        }
        let values = [subject.name, subject.uuid, subject.world];
        for ((a, b), value) in tokens.into_iter().zip(values) {
            line = line.replace(a, value).replace(b, value);
        }
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::{Refused, Subject};

    fn prepare(command: &str, subject: Option<Subject<'_>>) -> Result<String, Refused> {
        super::prepare(command, subject, ["nick", "user"])
    }

    const STEVE: Subject<'_> = Subject {
        name: "Steve",
        uuid: "00000000-0000-0000-0000-000000000001",
        world: "minecraft:overworld",
    };

    #[test]
    fn writes_a_uuid_as_commands_take_it() {
        assert_eq!(super::uuid_text(1), STEVE.uuid);
    }

    #[test]
    fn fills_in_the_player() {
        assert_eq!(
            prepare("/minecraft:give %player_name% dirt{a:1}", Some(STEVE)).unwrap(),
            "minecraft:give Steve dirt{a:1}"
        );
        assert_eq!(
            prepare("execute as {uuid} run say hi in {world}", Some(STEVE)).unwrap(),
            format!(
                "execute as {} run say hi in minecraft:overworld",
                STEVE.uuid
            )
        );
        assert_eq!(prepare("say 100% 50%", None).unwrap(), "say 100% 50%");
    }

    #[test]
    fn a_strange_name_is_never_put_in() {
        for name in ["@a", "a b", "x]", "", "abcdefghijklmnopq"] {
            let subject = Subject { name, ..STEVE };
            assert_eq!(
                prepare("kill {player}", Some(subject)),
                Err(Refused::Name),
                "{name}"
            );
            assert!(prepare("kill {uuid}", Some(subject)).is_ok());
        }
    }

    #[test]
    fn refuses_other_placeholders_and_missing_players() {
        assert_eq!(
            prepare("say %essentials_nickname%", Some(STEVE)),
            Err(Refused::Placeholder)
        );
        for command in ["say {user}", "say {online}", "say {nick} {max}"] {
            assert_eq!(
                prepare(command, Some(STEVE)),
                Err(Refused::Placeholder),
                "{command}"
            );
        }
        let nbt = "give {player} stick{user:1} {}";
        assert!(prepare(nbt, Some(STEVE)).is_ok());
        assert_eq!(prepare("say {player}", None), Err(Refused::NoPlayer));
        assert_eq!(prepare(" / ", None), Err(Refused::Line));
        assert_eq!(prepare("say a\nstop", None), Err(Refused::Line));
    }
}
