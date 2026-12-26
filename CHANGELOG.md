# Changelog

All notable changes to PeekTodo are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- Release builds now stamp the release version into the exe before
  building. Previously the exe always reported the `Cargo.toml`
  version, so auto-update would have reinstalled the same release
  forever. The app also remembers the last installed release tag and
  never installs the same release twice.

### Changed

- Auto-update is now fully automatic: checks on startup and every 6 hours,
  downloads and verifies in the background, then installs silently when
  the panel is hidden and relaunches in the background — no button press
  needed (the Settings button still allows updating immediately).

### Changed

- New to-dos are appended to the bottom of the list (and the list scrolls
  to show them) instead of appearing at the top.

### Changed

- Upgraded the `windows` crate from 0.52 to 0.101 and GitHub Actions
  (`checkout`, `upload-artifact`) to v7. Dependabot now targets `dev`
  instead of the `prod` release branch.

## [1.1.0] - 2026-12-26

### Added

- English UI by default, with a Vietnamese option in Settings.
- Auto-update from GitHub Releases: background check on startup,
  SHA256-verified download, and "Restart to update" in Settings.
  Can be turned off in Settings.
- Open-source project files: contributing guide, code of conduct,
  security policy, issue and pull request templates, Dependabot.

### Changed

- Default toggle shortcut is now `Alt+W` (was `Win+W`). Existing
  installs are migrated to `Alt+W` once; change it any time in
  Settings.
- README rewritten in English, with a Vietnamese version in
  `README.vi.md`. Code comments are now in English.

## [1.0.0] - 2026-12-26

### Added

- First public release: Widgets-style todo panel, customizable toggle
  shortcut, Tet countdown card, light/dark theme following Windows,
  click-outside to hide, single-instance behaviour.
