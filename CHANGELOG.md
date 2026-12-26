# Changelog

All notable changes to PeekTodo are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- Upgraded the `windows` crate from 0.52 to 0.101 and GitHub Actions
  (`checkout`, `upload-artifact`) to v7. Dependabot now targets `main`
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
