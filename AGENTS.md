# Agent guide for this plugin

This repository is a plugin for [Soulshale](https://github.com/hthoene/soulshale), a Minecraft
Java server. Before you change anything, read the guide
[Building plugins with an AI agent](https://github.com/hthoene/soulshale/blob/dev/docs/plugins-agents.md).
It explains owners and threads, where to look up events and functions, and the rules below
with examples.

## This plugin

- Kind: native (Rust)
- Oldest Soulshale release supported: `v0.1.0-beta.39+mc26.4.1` (the SDK is pinned to it in
  `Cargo.toml`)
- Build: `cargo build --release`; `scripts/package.sh` writes the `.soul` package (with
  cargo-zigbuild and zig on the `PATH` for glibc 2.28)
- Test: `cargo test` for the logic; on a local server with
  [soulshale-bots](https://github.com/hthoene/soulshale-bots), with soulshale-placeholders
  installed and players in two worlds
- Licences: after every change of `Cargo.lock` or `rust-toolchain.toml` run
  `scripts/third-party-licenses.py` (Python 3) and commit `THIRD_PARTY_LICENSES`
- The plugin is a port of [AnnouncerPlus](https://github.com/jpenilla/AnnouncerPlus) (MIT). Keep
  the credit in the README, `LICENSE` and `NOTICE`.

## Layout

| Where | What |
|---|---|
| `src/lib.rs` | Start and registration, nothing else |
| `src/config/` | Typed config files with their defaults |
| `src/logic/` | Rules without SDK calls, unit-tested; knows none of the other parts |
| `src/commands/` | One file per feature |
| `src/events.rs` | Joining and leaving |
| `src/game/` | Sending: broadcasts, displays, commands, who sees whom |
| `src/render.rs` | From a config's text to what a player gets |
| `src/messages.rs` | The plugin's own messages |
| `src/placeholders.rs` | The placeholder API |
| `src/storage.rs` | The only module that loads and saves |
| `lang/` | Texts per language; English is always there |
| `defaults/` | The config files written on the first start |

A new feature gets a file of its own.

## Code rules

- Everything in the repository is in English: code, names, comments, logs, docs, commit messages.
  Translations in `lang/` are the only exception.
- Rust edition 2024; `rust-toolchain.toml` and the SDK tag follow the supported Soulshale release.
- At most 400 lines per file and 80 per function, tests not counted.
- Before handing over: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`.
- No `unwrap`, `expect` or `panic` outside tests. Return errors and log them so that they can be
  understood.
- Never block the server: files, databases and the internet belong in the background. Hold no
  lock of your own across a call into the server.
- No dupes: take items or money first, check that it worked, then give.
- Unit tests for all logic, and a run on a test server.
- Dependencies only when really needed, with a fitting licence, a fixed version and `Cargo.lock` in
  the repository.
- Never: credentials in the code, dead code, copied blocks.

## Rules of this plugin

- Player names and placeholder values are never put into markup or commands as they are: texts go
  through `logic/template.rs`, commands through `logic/console.rs`.
- Nothing names a player to someone who cannot see them.
- Each join and leave is announced once; a reload leaves no task running twice.

## Rules of the platform

- **Look it up, don't guess.** Check every API in the SDK source or `cargo doc --open`.
- **No main thread.** Callbacks run on the owner of their subject with a context valid only
  during the call.
- **No panics on input.** Check lengths and ranges of everything from players, commands, configs
  and files.
- **Least rights.** Permission nodes with safe defaults; register only `soulannounce.*` nodes.
- **Compatibility.** SemVer, a changelog entry per release. Keep commands, permissions and config
  keys.
- **Keep the docs true.** README and `docs/`.

## Before a release

Run the checklist in
[Before publishing](https://github.com/hthoene/soulshale/blob/dev/docs/plugins-agents.md#10-before-publishing).
