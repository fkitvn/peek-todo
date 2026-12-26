# PeekTodo

[![Build and release](https://github.com/fkitvn/peek-todo/actions/workflows/build.yml/badge.svg)](https://github.com/fkitvn/peek-todo/actions/workflows/build.yml)
[![Latest release](https://img.shields.io/github/v/release/fkitvn/peek-todo)](https://github.com/fkitvn/peek-todo/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](README.md) · [Tiếng Việt](README.vi.md)

A tiny Windows 11 Widgets-style todo panel that slides in from the left
edge of your screen. Written in Rust with plain Win32 — one ~400 KB
executable, no installer, no runtime, nothing else to set up.

## Features

- **Toggle with a shortcut** — `Alt+W` by default. Change it in Settings
  (⚙ on the countdown card): click the shortcut box, then press the new
  combination, e.g. `Ctrl+Alt+T` or `Win+T`. The key is swallowed, so the
  stock Windows Widgets panel does not open on top of PeekTodo.
- **Add and delete, nothing else** — type a task, press Enter; remove it
  with ✕. No "done" state, no accounts, no sync, no noise.
- **Countdown card** — counts down to Lunar New Year (Tet) by default and
  rolls over to the next year automatically. Set any display text and
  target date in Settings.
- **English and Vietnamese UI** — English by default; switch any time in
  Settings. Adding another language is a small, welcome contribution
  (see [CONTRIBUTING.md](CONTRIBUTING.md)).
- **Fully automatic updates from GitHub Releases** — PeekTodo checks on
  startup and every 6 hours, downloads and SHA256-verifies the new version
  in the background, then installs it silently the next time the panel is
  hidden and relaunches in the background. No clicks needed; turn it off
  in Settings if you prefer manual updates.
- **Follows your Windows theme** — light/dark switches with the system.
- Click outside the panel to hide it; a thin scrollbar appears only when
  the list overflows. Launching the exe again toggles the running copy.

## Install

Download `PeekTodo.exe` from the
[latest release](https://github.com/fkitvn/peek-todo/releases/latest)
and run it. That is the whole installation.

To start PeekTodo hidden at sign-in, create a shortcut to
`PeekTodo.exe --hidden` in the folder that opens with
`Win+R` → `shell:startup`.

> Windows SmartScreen may warn about an unsigned executable downloaded
> from the internet. The release also publishes `PeekTodo.exe.sha256` so
> you can verify the file, and the full source is in this repository.

## Data and privacy

Everything stays on your machine, in `%APPDATA%\PeekTodo\`:

| File | Contents |
| --- | --- |
| `todos.txt` | One task per line |
| `settings.txt` | Countdown text/date, shortcut, language, auto-update |
| `update\` | Downloaded update, only while one is pending |

PeekTodo makes exactly one kind of network request: the update check
against `api.github.com` for this repository's latest release (and the
download from `github.com` if a newer version exists). Disable
auto-update in Settings and it makes none. No telemetry, no analytics.

## Build from source

You need [Rust](https://rustup.rs) on Windows:

```powershell
git clone https://github.com/fkitvn/peek-todo.git
cd peek-todo
cargo build --release
.\target\release\PeekTodo.exe
```

Checks that CI runs on every pull request:

```powershell
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

## How releases work

- Pushes to `dev` and pull requests build and test only.
- A push to the `prod` branch builds, bumps the patch version
  automatically (`v1.1.0` → `v1.1.1` → …), and publishes a GitHub
  Release with `PeekTodo.exe` and its SHA256. To jump a minor or major
  version, edit `version` in `Cargo.toml` before pushing to `prod`.

## Contributing

Bug reports, translations, and pull requests are welcome. Start with
[CONTRIBUTING.md](CONTRIBUTING.md); please also read the
[Code of Conduct](CODE_OF_CONDUCT.md). For security issues, see
[SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE) © FKit
