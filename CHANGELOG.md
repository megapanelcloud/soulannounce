# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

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
