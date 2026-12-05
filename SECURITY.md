# Security

## Reporting a problem

Please report security problems privately: open the repository's **Security** tab and choose
**Report a vulnerability**. Don't open a public issue for them.

Most relevant here:

- saved passwords: anything that could let a password leave Credential Manager other than into the Riot Client's
  own password box (`src/creds.rs`, `src/signin.rs`, `src/form.rs`);
- the updater: anything that could make the app install a file that isn't a release signed with this project's key
  (`src/update.rs`, `src/install.rs`, `scripts/release.ps1`);
- closing processes: anything that could make the app close a program that isn't the Riot Client or a Riot game
  (`src/procs.rs`, `src/switch.rs`, `src/riot.rs`).

## What the app does and doesn't do

- Passwords are stored as Windows Credential Manager generic credentials for the current user, on this PC only.
  They are cleared from the app's memory after use and never appear in messages, files or logs.
- Signing in uses UI Automation. The app fills only a password box marked as hidden, never sends keystrokes, and
  doesn't fill anything while a Riot game is running.
- Riot Client processes are closed only when they run from the folder in Riot's install records. Games are closed
  when they run from a folder in Riot's game records, or by the exact file names of Riot's game executables
  (`VALORANT-Win64-Shipping.exe`, `LeagueClient.exe` and the like), and the app asks first if that is turned on.
- The update check contacts `api.github.com` for this repository's latest release. A download is accepted only when
  `SHA256SUMS.txt` carries a valid ECDSA P-256 signature from a key built into the app, and the file's SHA-256
  matches both that list and GitHub's digest. Every address, including redirects, must be GitHub's.
- No administrator rights, no service, no driver, no telemetry.
