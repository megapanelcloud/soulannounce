# Differences from AnnouncerPlus

SoulAnnounce follows AnnouncerPlus, but it is not a drop-in replacement.

## Files and permissions

- Config files are TOML, not HOCON. There is no converter. Sounds are written as tables.
- Permissions start with `soulannounce.` instead of `announcerplus.`.
- Each config has `permission-default`, so it works without a permission plugin.
- Unknown keys are refused instead of ignored.

## Left out

- No update checker and no usage statistics.
- No permission that stops announcements for AFK players: Soulshale has no such state.

## Behaviour

- Values of placeholders are always plain text. A placeholder cannot bring colours, and it cannot
  be used inside the name of a tag.
- Only `{player}`, `{uuid}` and `{world}` are filled into commands. A command with `{online}`,
  `{max}` or one of your own placeholders is not run.
- Random join and quit lists give exactly one of their configs, once, without the config's own
  permission. AnnouncerPlus asks for that permission and sends every permitted config of the
  list as well, the picked one twice.
- A first join that was over before the others were told counts again at the next join.
- With a join or quit config that cannot be read, the server's message stays for players who get
  no own one.
- Placeholders in titles, action bars and boss bars are asked for once per second, not in every
  tick.
- `send` and `broadcast` reach players hidden from the sender, but do not count them. A `send`
  that reaches only such players answers like a name nobody has.
- Vanished players: who may see a player decides who is told. When someone cannot see the player,
  join and leave commands are not run, except those of the first join.
- The others are told of a join after five ticks.
- A plugin that only empties the server's join or leave message does not silence these messages.
  Switch `join-features` or `quit-features` off instead.
- A player sees at most four boss bars of this plugin at a time.
- Timed announcements pause while the server sleeps.

## Commands

- New: `/soulannounce list`.
- The toast commands take `enchanted` as an optional last word. A custom model or item model is
  set in the config files only.
- The world of `broadcast` is a dimension such as `minecraft:the_nether`, or `all`.

## New

- Placeholders `%soulannounce_next%`, `%soulannounce_next_<config>%` and
  `%soulannounce_count_<config>%`.
- The plugin's own messages in English and German.
