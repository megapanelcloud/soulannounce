# Configuration

All files are in `plugins/soulannounce/` and are written on the first start:

| File | Holds |
|---|---|
| `config.toml` | What is switched on, your placeholders, random lists, look of the plugin's messages |
| `message-configs/*.toml` | Timed announcements, one config per file |
| `join-quit-configs/*.toml` | Join and leave messages, one config per file |
| `first-join.toml` | Messages for a player's first join |
| `lang/<locale>.json` | Your own texts for the plugin's messages (optional) |

Apply changes with `/soulannounce reload`. When a file cannot be read, nothing changes and the
command names the file, line and reason. File names use `a-z`, `0-9`, `_` and `-`, at most 40
characters, because they become part of a permission. Unknown keys are refused, so a typo does
not go unnoticed.

The default files are written only into empty folders: delete `demo.toml` once you have your own
config and it does not come back.

## config.toml

| Key | Default | Meaning |
|---|---|---|
| `enable-broadcasts` | `true` | Send the timed announcements |
| `join-features` | `true` | Replace the server's join message with the join configs |
| `quit-features` | `true` | The same for the leave message |
| `first-join-config-enabled` | `false` | Use `first-join.toml` alone on a player's first join |
| `[placeholders]` | `nick`, `user`, `prefix1`, `r`, `rc` | Your own placeholders, used as `{name}` |
| `[look] prefix` | `"Announce"` | Word in front of the plugin's own messages; `""` for none |
| `[look] color` | `"#ffb347"` | Accent colour of those messages |
| `[random-join-configs]`, `[random-quit-configs]` | empty | Weighted lists, see below |

A random list names join configs with their weight. A player with
`soulannounce.randomjoin.seasonal` gets exactly one of them per join, once, and needs no
`soulannounce.join.<config>` for it. The other configs of the list are not sent to that player,
even with their permission; configs outside the list are sent as usual. A name without a file is
left out of the list and named in the server log. `soulannounce.randomquit.<list>` works the
same when leaving:

```toml
[random-join-configs]
seasonal = [
    { config = "snowy", weight = 0.7 },
    { config = "frosty", weight = 0.3 },
]
```

## Message configs

| Key | Default | Meaning |
|---|---|---|
| `permission-default` | `false` | Who has `soulannounce.messages.<file>` without a permission plugin: `true`, `false` or `"op"` |
| `interval` | 3 minutes | Time between two messages: `"30 seconds"`, `"5m"`, `"1 hour"` |
| `startup-delay` | 0 | Wait after the start or a reload before the first one |
| `random-message-order` | `false` | Shuffle the messages; each is sent once per round |
| `every-broadcast-commands` | `[]` | Console commands run once per message |
| `every-broadcast-per-player-commands` | `[]` | Console commands run once per receiving player |
| `every-broadcast-as-player-commands` | `[]` | Commands run as each receiving player |
| `[[messages]]` | | The messages, sent one per interval |

A message holds any of: `text` (chat lines), `title`, `action-bar`, `boss-bar`, `toast`,
`sounds`, `randomize-sounds` (default `true`: play one of them), `commands`,
`per-player-commands` and `as-player-commands`.

Timed announcements pause while the server sleeps.

## Join and quit configs

| Key | Default | Meaning |
|---|---|---|
| `permission-default` | `false` | Who has `soulannounce.join.<file>` and `soulannounce.quit.<file>` |
| `visible-permission` | `""` | Only players with this permission see the broadcasts |

`[join]`:

| Key | Meaning |
|---|---|
| `messages` | Chat lines for the joining player |
| `broadcasts` | Chat lines for everyone else |
| `title`, `action-bar`, `boss-bar`, `toast` | Shown to the joining player |
| `sounds`, `randomize-sounds` | Played to the joining player |
| `broadcast-sounds`, `randomize-broadcast-sounds` | Played to everyone else |
| `commands` | Console commands |
| `as-player-commands` | Commands run as the joining player |

`[quit]` has `broadcasts`, `sounds`, `randomize-sounds` and `commands`.

The others are told five ticks after the join, so that a vanish plugin has hidden the player by
then. A player who leaves before that is announced neither way.

`first-join.toml` has the same format. Its `commands` and `as-player-commands` run once for every
new player, also one hidden from somebody: any viewer can hide any player, and a starter kit must
not be lost to that. A command such as `say` would therefore name a vanished new player; put
announcements into `broadcasts`. When a player leaves (or the server stops) before the
others were told of the first join, the next join counts as the first one again, so that its
messages and commands are not lost. Also after a crash before the new player was saved for the
first time, the next join counts as the first one, so first-join commands run again. Keep that
in mind for commands that give something another plugin saves at once, such as money.

When a join and quit config or `first-join.toml` cannot be read at the start, it is left out and
named in the log. Until a reload succeeds, the server's own join and leave messages then stay for
everyone who gets no own one, except for players hidden from someone. In that state, a vanish
plugin that hides a player only after the join and keeps the server's message does not stop
that message: everyone sees it, as without SoulAnnounce.

A first join while `first-join.toml` cannot be read does not count as done, when
`first-join-config-enabled` is true. Such a player gets no other join config either. After a
successful reload, the next join of that player counts as the first one, and its messages and
commands run, once.

## Displays

Each takes a table. Longest duration: 3600 seconds.

| Display | Keys (default) |
|---|---|
| `title` | `title`, `subtitle`, `fade-in-seconds` (1), `duration-seconds` (5), `fade-out-seconds` (1) |
| `action-bar` | `text`, `duration-seconds` (0: not shown), `enable-fade-out` (false) |
| `boss-bar` | `text`, `duration-seconds` (12), `color` (`yellow`), `overlay` (`progress`), `fill-mode` (`drain`) |
| `toast` | `header`, `footer`, `icon` (`minecraft:diamond`), `frame` (`goal`), `icon-enchanted`, `icon-custom-model-data`, `icon-item-model` |

- Boss bar colours: `pink`, `blue`, `red`, `green`, `yellow`, `purple`, `white`. Overlays:
  `progress`, `notched_6`, `notched_10`, `notched_12`, `notched_20`. Fill modes: `drain`,
  `fill`, `full`, `empty`.
- An unknown boss bar colour is named in the log and `yellow` is used; the same goes for
  `[look] color` and `#ffb347`.
- Toast frames: `goal`, `task`, `challenge`.
- A new title or action bar replaces the one before. A player sees at most four of the plugin's
  boss bars at a time.

A sound is `{ key = "minecraft:block.note_block.pling", volume = 1.0, pitch = 1.0 }`, with
`source` (`master`) and `seed` (0) if wanted.

## Text

Text is [MiniMessage](https://docs.advntr.dev/minimessage/format.html), as far as Soulshale
reads it: colours, gradients, rainbow, decorations, hover and click events.

A line that starts with `<center>` is centred in the default chat.

| Value | Meaning |
|---|---|
| `{player}` | Name of the player |
| `{uuid}` | Their UUID |
| `{world}` | Dimension they are in |
| `{online}` | Players online that the reader can see |
| `{max}` | Player limit of the server |
| `{nick}`, `{user}`, ... | Your own placeholders from `config.toml` |
| `%player_name%` | Name of the player, as AnnouncerPlus configs write it |
| `%plugin_name%` | A placeholder of another plugin |

A title, action bar or boss bar asks for the values again once per second, not in every frame of
an animation. A join or leave message asks for each value once, however many players read it.
So a slow placeholder of another plugin does not slow down every tick.

Values are inserted as plain text of at most 256 characters: legacy colour codes are removed and
MiniMessage tags in them show as typed. Inside the command of a click event only letters,
digits, `_`, `.` and `-` of a value are kept. An unknown placeholder stays as written. An `&` inside a
word, as in "Q&A", is text and stays, unless the same value already carried an `&` colour code.

## Animations

A tag `{animate:...}` changes while a title, action bar or boss bar is shown. In chat lines it
shows its first frame. `ticks` is how long one step takes.

| Tag | Does | Example |
|---|---|---|
| `scroll:<speed>` | Phase for a moving gradient | `<gradient:gold:red:{animate:scroll:0.1}>Hello</gradient>` |
| `flash:<colour>:...:<ticks>` | Switches between colours | `<{animate:flash:red:gold:10}>Now!` |
| `pulse:<colour>:...:<ticks>` | Fades between colours | `<{animate:pulse:aqua:blue:20}>Soon` |
| `randomcolor:<flash or pulse>:<ticks>` | Random bright colours | `<{animate:randomcolor:pulse:10}>Party` |
| `scrolltext:<text>:<width>:<ticks>` | Text that runs through a window | `{animate:scrolltext:Welcome to the server:12:4}` |
| `type:<text>:<ticks>` | Typewriter | `{animate:type:Welcome:3}` |

## Commands in configs

Console commands run with every right. Therefore:

- Only `{player}`, `{uuid}` and `{world}` are filled in (also written `%player_name%`,
  `%player_uuid%`, `%player_world%`). A command with another placeholder (`%plugin_name%`,
  `{online}`, `{max}` or one of your own such as `{nick}`) is not run. Other braces, as NBT has
  them, stay as written.
- `{player}` is only filled in when the name is 1 to 16 letters, digits or `_`. Use `{uuid}`
  where a command accepts it.
- `commands` of a message config run once per message and name no player.
- Join and leave commands are not run for a player who is hidden from someone. The commands of
  `first-join.toml` are the exception and always run.

A command that is not run is named once in the server log with the reason.

## Own texts

To change the plugin's messages, copy the keys you want from the package's
`lang/en_us.json` into `plugins/soulannounce/lang/<locale>.json` and run
`/soulannounce reload`. A removed key or file gets the package's text
again.
