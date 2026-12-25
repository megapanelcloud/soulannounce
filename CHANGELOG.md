# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.3] - 2026-12-25

### Fixed

- A first join while `first-join.toml` cannot be read no longer counts as done, so new players no
  longer miss its messages and commands. They come with the player's next join after the file is
  fixed and reloaded.
- `broadcast` to a world no longer answers that there is no such world while somebody is joining.
  A player who is still joining is left out.

## [0.1.2] - 2026-12-25

### Fixed

- The commands of the first join are no longer lost when somebody cannot see the new player, for
  example a viewer who hides all players. They now run once for every new player; texts still
  only reach those who can see the player.
- An `&` inside a word of a name or placeholder value stays, so "Q&A" is no longer cut to "Q".
  Colour codes are still removed.

### Changed

- Animated titles, action bars and boss bars without per-player values are built once per tick
  for all who see them, and `{online}` lists the players once instead of once per reader. With
  about 50 players and three displays each, the plugin's share of a tick fell to under half.

## [0.1.1] - 2026-12-25

### Fixed

- Join and leave messages ask for a placeholder of another plugin once per join or leave, not
  once for every reader. A slow placeholder no longer stalls a full server there.
- `send` answers a player who is hidden from the sender exactly like a name nobody has, also
  when another argument is wrong.

## [0.1.0] - 2026-12-25

First version, a port of [AnnouncerPlus](https://github.com/jpenilla/AnnouncerPlus) for
Soulshale `v0.1.0-beta.39+mc26.4.1`.

### Added

- Timed announcements with chat lines, titles, action bars, boss bars, toasts, sounds and
  commands.
- Own join and leave messages per permission, a first-join config and random lists.
- Text animations and centred lines.
- Commands to list, preview and send messages, and to reload the config files.
- Placeholders for other plugins, English and German messages.
- A Linux package for glibc 2.28 and newer.
