<p align="center"><img src="docs/images/icon.png" alt="MegaPanel" width="128"></p>

# SoulAnnounce

Timed announcements and your own join and leave messages for
[Soulshale](https://github.com/hthoene/soulshale): a native port of
[AnnouncerPlus](https://github.com/jpenilla/AnnouncerPlus) by Jason Penilla.

![Soulshale release](https://img.shields.io/badge/Soulshale-0.1.0--beta.39-blue)
![Minecraft](https://img.shields.io/badge/Minecraft-26.4.1-green)
![License](https://img.shields.io/badge/license-MIT-lightgrey)

![The welcome title and welcome lines of a joining player](docs/images/join.png)

> [!TIP]
> **Need a Minecraft server?** Host your Soulshale server at [MegaPanel](https://megapanel.cloud/): free Soulshale package, plugins, console and backups in one panel.

SoulAnnounce is an independent port. It is not made or endorsed by the author of AnnouncerPlus.

## Features

- **Timed announcements** in as many configs as you like, each with its own interval, order and
  audience.
- **Every kind of display:** chat lines, titles, action bars, boss bars, toasts and sounds,
  alone or together.
- **Animations:** scrolling gradients, flashing and pulsing colours, typewriter and scrolling
  text.
- **Own join and leave messages** per permission, a separate first join, random picks by weight.
- **Commands** with a message or a join: by the console or as the player.
- **Safe values:** names and placeholder values are always shown as plain text. They cannot add
  colours, links or clickable commands.
- **Vanish aware:** a joining or leaving player is only announced to those who can see them.
- English and German for the plugin's own texts, and placeholders for other plugins.

![A boss bar, an action bar and two chat announcements](docs/images/announcements.png)

## Install

1. Put `soulannounce-<version>.soul` into the server's `plugins/` folder.
2. Restart the server. `plugins/soulannounce/` gets its config files.
3. Edit them and run `/soulannounce reload`.

The package is built for Linux x86_64 with glibc 2.28 or newer. It needs Soulshale `v0.1.0-beta.39+mc26.4.1` or newer and
was tested with that release. Do not run it together with another plugin that replaces the join
and leave messages, or switch `join-features` and `quit-features` off.

Right after the installation every player gets the welcome of `join-quit-configs/default.toml`,
and operators get the examples of `message-configs/demo.toml` every three minutes.

## Commands

`/soulannounce` also answers to `/announce`, `/announcer` and `/ap`. All commands are for
operators; a permission plugin can give each one to others.

![The command help in chat](docs/images/commands.png)

| Command | Does | Permission (`soulannounce.command.`) |
|---|---|---|
| `/soulannounce`, `/soulannounce help` | Lists the commands you may use | `help` |
| `/soulannounce list` | All message and join configs | `list` |
| `/soulannounce messageconfig <config> [messages [number]]` | Shows a message config and its messages | `messageconfig` |
| `/soulannounce parse… <…>` | Tries a text or display on yourself | `parse.<kind>` |
| `/soulannounce send… <players> <…>` | Sends it to players | `send.<kind>` |
| `/soulannounce broadcast… <world> <…>` | Sends it to a world, such as `minecraft:the_nether`, or `all` | `broadcast.<kind>` |
| `/soulannounce parseanimation <seconds> <text>` | Shows an animation as title and action bar | `parse.animation` |
| `/soulannounce reload` | Reads the config files again | `reload` |
| `/soulannounce about` | Version and credits | `about` |

**Give `send.*` and `broadcast.*` only to people you trust like operators.** Their text is full
MiniMessage, so it can carry a clickable command that runs with the rights of whoever clicks it,
for example an operator. Players hidden from the sender get the message too, but are neither
counted nor named. A `send` that reaches only such players answers "No player was found", as for
a name nobody has.

`parse`, `send` and `broadcast` each have five forms (the `<kind>` of the permission):

| Form | Arguments after the players or the world |
|---|---|
| `parse` (`chat`) | `<message>` |
| `parsetoast` (`toast`) | `<item> <goal\|task\|challenge> "<header>" "<footer>" [enchanted]` |
| `parsetitle` (`title`) | `<fade in> <stay> <fade out> "<title>" "<subtitle>"` |
| `parseactionbar` (`actionbar`) | `<seconds> <text>` |
| `parsebossbar` (`bossbar`) | `<seconds> <overlay> <fill mode> <color> <text>` |

## Who gets what

The name of a config file is the last part of its permission.

| Permission | Gives |
|---|---|
| `soulannounce.messages.<config>` | The timed announcements of `message-configs/<config>.toml` |
| `soulannounce.join.<config>` | The join messages of `join-quit-configs/<config>.toml` |
| `soulannounce.quit.<config>` | The leave messages of the same file |
| `soulannounce.randomjoin.<list>` | One config of that list in `config.toml`, picked by weight |
| `soulannounce.randomquit.<list>` | The same for leaving |

Without a permission plugin, `permission-default` in each file decides who has it: `true`
(everyone), `"op"` (operators) or `false` (nobody, also when the line is missing). A player with
several join configs gets all of them. The configs named in a random list the player has are the
exception: of each list exactly one is sent, once.

## Configuration

All files are in `plugins/soulannounce/`. A short message config:

```toml
permission-default = true
interval = "5 minutes"

[[messages]]
text = ["{prefix1} <yellow>Vote for the server every day."]

[[messages]]
boss-bar = { duration-seconds = 15, color = "purple", text = "<light_purple>Double drops this weekend" }
```

Every setting, the animations and the rules for commands are in
[docs/CONFIGURATION.md](docs/CONFIGURATION.md).

A command in a config file runs with full rights when the console runs it. So only `{player}`,
`{uuid}` and `{world}` are filled into commands, and `{player}` only for names made of letters,
digits and `_`. Commands of a join or leave are not run for a player who is hidden from someone,
with one exception: the commands of `first-join.toml` run for every new player, once. Put
announcements into `broadcasts`, which only reach those who can see the player, not into those
commands.

## Placeholders

For other plugins, for example through
[soulshale-placeholders](https://github.com/MobilGame06/soulshale-placeholders):

| Placeholder | Value | Example |
|---|---|---|
| `%soulannounce_next%` | Seconds until the next timed announcement | `142` |
| `%soulannounce_next_<config>%` | Seconds until the next one of that config | `142` |
| `%soulannounce_count_<config>%` | How many messages that config has | `6` |

Placeholders of other plugins work in every message as `%plugin_name%`. soulshale-placeholders
is optional.

## Differences from AnnouncerPlus

Config files are TOML instead of HOCON, and there is no converter. The other differences are
listed in [docs/DIFFERENCES.md](docs/DIFFERENCES.md).

## Credits and license

SoulAnnounce is a port of [AnnouncerPlus](https://github.com/jpenilla/AnnouncerPlus),
copyright (c) 2020-2024 [Jason Penilla](https://github.com/jpenilla), used under the MIT license.
SoulAnnounce is under the MIT license too; see [LICENSE](LICENSE), [NOTICE](NOTICE) and
[THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES).

The MegaPanel name and logo are not covered by the MIT license.

---
Made by [MegaPanel](https://megapanel.cloud/) · Host your Soulshale server now at [megapanel.cloud](https://megapanel.cloud/)

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
