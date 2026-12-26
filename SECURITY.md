# Security Policy

## Supported versions

Only the latest release of PeekTodo receives security fixes. Please
update before reporting.

## Reporting a vulnerability

Please do not open a public issue for security problems. Instead, use
GitHub's private vulnerability reporting for this repository
(**Security → Report a vulnerability**), or contact the maintainer
through the email on the FKit GitHub profile.

Include the PeekTodo version, Windows version, and steps to reproduce.
You should get an acknowledgement within a few days.

## Scope notes

- PeekTodo stores data locally in `%APPDATA%\PeekTodo\` and, unless
  auto-update is disabled, contacts `api.github.com` / `github.com` to
  check for and download releases of this repository. Downloads are
  verified against the release's published SHA256 before installing.
- The global keyboard hook only watches for the configured toggle
  shortcut (and, while capturing a new shortcut in Settings, the next
  key combination). It does not record or transmit keystrokes.
