# AccountSwitcher

**Switch Riot accounts from the Windows taskbar.**

Pick one of your saved accounts and AccountSwitcher signs the Riot Client in to it: it closes any running Riot game
and the client, starts the client again, fills in the username and password and presses sign in. It can open
VALORANT, League of Legends or Teamfight Tactics once you're in.

<img src="docs/flyout.png" width="320" alt="The AccountSwitcher panel: four saved accounts with the last used one marked, Add account, Settings, and Open: None, VAL, LOL or TFT">

## Install

AccountSwitcher runs on Windows 10 and 11 with the Riot Client installed.

1. Download `AccountSwitcher-<version>.exe` from the [latest release](https://github.com/ahizechi/AccountSwitcher/releases/latest)
   and run it. It needs no administrator rights.
2. The app isn't code-signed, so Windows may say **Windows protected your PC**. Choose **More info**, then
   **Run anyway**.
3. It installs itself to `%LOCALAPPDATA%\Programs\AccountSwitcher`, puts its icon on the taskbar and opens.

AccountSwitcher checks GitHub for a new version once a day and offers it in **Settings**, where clicking the version
number checks at once. An update is installed only
when you choose it, and only if its checksum list is signed with this project's release key.

## Use

Click the taskbar icon to open the panel.

- **Add account**: a nickname, the Riot username and the password.
- Click an account to sign in to it. The dot marks the one you used last. Anything Riot asks for after the password,
  such as a captcha or a code, is up to you.
- **Open**: None, VAL, LOL or TFT, the game to open after signing in.
- The pencil beside an account edits or removes it.
- **Settings**: theme, accent colour, whether usernames are shown, **Ask before closing a game** (off by default:
  switching closes a running Riot game without asking), and **Start with Windows**.

Signing in while a game is running closes the game first. AccountSwitcher only fills a password box that hides what's
typed in it, and always unticks **Stay signed in**.

## Privacy

- Passwords are kept in Windows Credential Manager for your Windows account, on this PC only, as
  `AccountSwitcher:<nickname>`. They are never written to a file, a log or an error message.
- Settings are kept under `HKEY_CURRENT_USER\Software\AccountSwitcher`.
- AccountSwitcher talks to the Riot Client on your PC through Windows UI Automation, the interface screen readers use.
  It doesn't send keystrokes, read Riot's files beyond the install records in `%ProgramData%\Riot Games`, or contact
  Riot.
- It goes online only to ask GitHub for the latest release and, when you choose to update, to download it. Nothing
  about you or your accounts is sent.

## Uninstall

1. In **Settings**, turn off **Start with Windows**, then choose **Quit**.
2. Delete `%LOCALAPPDATA%\Programs\AccountSwitcher`.
3. To remove the saved accounts too, open **Credential Manager** > **Windows Credentials** and remove each
   `AccountSwitcher:` entry, and delete `HKEY_CURRENT_USER\Software\AccountSwitcher` in the Registry Editor.

## Build from source

You need [Rust](https://rustup.rs) (stable, MSVC) and Visual Studio Build Tools with **Desktop development with C++**.
In PowerShell, from the project folder:

```powershell
. .\scripts\env.ps1
cargo build --release
```

`target\release\accountswitcher.exe` installs itself when run; start it with `--portable` to run it where it is.

`cargo test` runs the app on hidden desktops against a stand-in Riot Client, with throwaway accounts, settings and
update feeds, so it never touches your own and nothing appears on screen. It never contacts Riot.

Releases are built, signed and published from the maintainer's PC with `scripts\release.ps1`.

## Help

Found a bug? [Open an issue](https://github.com/ahizechi/AccountSwitcher/issues). Security problems go through
[SECURITY.md](SECURITY.md).

## Licence

AccountSwitcher is free software under the [MIT licence](LICENSE). It includes the [Geist](https://vercel.com/font) font
under the [SIL Open Font License](assets/Geist-OFL.txt).

AccountSwitcher isn't made or endorsed by Riot Games. Riot Games, VALORANT, League of Legends and Teamfight Tactics are
trademarks of Riot Games, Inc.
