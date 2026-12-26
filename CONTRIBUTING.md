# Contributing to PeekTodo

Thanks for helping make PeekTodo better. This is a small, focused
project: one Rust file, plain Win32, a single small exe. Contributions
that keep it that way are the easiest to merge.

## Ways to contribute

- **Report a bug** using the bug report template. Include your Windows
  version, PeekTodo version (shown in Settings), and exact steps.
- **Suggest a feature** using the feature request template. PeekTodo is
  deliberately minimal (add + delete only), so explain the problem the
  feature solves, not just the feature.
- **Add or improve a translation.** All UI strings live in the
  `strings()` function in `src/main.rs`. Add a `Language` variant, fill
  in every field, wire it into Settings, and you are done.
- **Send a pull request** for fixes and small improvements.

## Development setup

You need [Rust](https://rustup.rs) on Windows (the app is Windows-only).

```powershell
git clone https://github.com/fkitvn/peek-todo.git
cd peek-todo
cargo build --release
.\target\release\PeekTodo.exe
```

Before opening a pull request, make sure these pass — CI runs the same
checks on every PR:

```powershell
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

## Guidelines

- Keep the exe small: no new dependencies without discussing it first in
  an issue. The only dependency today is the `windows` crate.
- Code, comments, commit messages, and docs are in English. User-facing
  strings go through `strings()` so they can be translated.
- One change per pull request. Describe what changed and how you tested
  it on a real Windows machine (shortcut, theme, DPI scaling, and the
  settings panel are the usual fragile spots).
- Do not commit `target/`, `*.exe`, or your `%APPDATA%\PeekTodo` data.

## Branch and release flow

- `main` is the development branch; pull requests target `main`.
- `prod` is the release branch. Maintainers merge `main` into `prod`;
  every push to `prod` automatically builds, bumps the patch version,
  and publishes a GitHub Release. Contributors never need to touch
  `prod`, tags, or version numbers.

## Code of conduct

Be kind and constructive. See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
