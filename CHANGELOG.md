# Changelog

All notable changes to AccountSwitcher are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.2] - 2026-12-05

### Changed

- The first release signed with AccountSwitcher's own key. Copies on 0.1.1 install it automatically; a copy on 0.1.0 needs
  this release downloaded by hand.

## [0.1.1] - 2026-12-05

### Fixed

- The app now starts on PCs without the Microsoft Visual C++ Redistributable.

### Security

- The app no longer loads DLLs from the folder it was downloaded to, only from Windows' own folder.
- Messages other programs send to the app's window can no longer make it read or free memory.
- Updates are now signed with a key used only for AccountSwitcher. This release is the last one signed with the
  previous key, so a copy still on 0.1.0 after the next release comes out needs that release downloaded by hand.

## [0.1.0] - 2026-12-05

### Added

- A taskbar panel listing your saved Riot accounts. Clicking one closes running Riot games and the Riot Client,
  starts the client and signs in to that account.
- Open VALORANT, League of Legends or Teamfight Tactics after signing in.
- Add, edit and remove accounts. Passwords are kept in Windows Credential Manager.
- Settings: theme, accent colour, showing usernames, asking before closing a game, and starting with Windows.
- The app installs itself for the current user and updates from signed GitHub releases when you choose to.

[Unreleased]: https://github.com/ahizechi/AccountSwitcher/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/ahizechi/AccountSwitcher/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/ahizechi/AccountSwitcher/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/ahizechi/AccountSwitcher/releases/tag/v0.1.0
