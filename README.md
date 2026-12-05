# AccountSwitcher

**Switch between your Riot accounts in one click.**

Save your Riot accounts once, then pick one from the taskbar. AccountSwitcher closes the game, reopens the Riot
Client and signs you in, so you don't have to type a username and password again. It can also start VALORANT,
League of Legends or Teamfight Tactics for you once you're in.

<p>
  <img src="docs/flyout.png" width="320" alt="The AccountSwitcher panel: a list of saved accounts with the last used one marked, Add account, Settings, and a choice of game to open: None, VAL, LOL or TFT">
  <img src="docs/settings.png" width="320" alt="AccountSwitcher settings: theme, accent colour, Show usernames, Ask before closing a game, Start with Windows, the version number and Quit">
</p>

## Download

You need Windows 10 or 11 and the Riot Client.

1. Download **AccountSwitcher-0.1.2.exe** (or the newest version) from the
   [Releases page](https://github.com/ahizechi/AccountSwitcher/releases/latest).
2. Open it. If Windows shows **Windows protected your PC**, click **More info**, then **Run anyway**. Windows shows
   this for apps from small developers that haven't paid for a code-signing certificate.
3. That's it. AccountSwitcher installs itself, starts, and adds its icon to the taskbar, next to the clock. You can
   delete the file you downloaded.

## How to use it

Click the AccountSwitcher icon on the taskbar to open it. If you can't see the icon, click the small arrow next to
the clock.

- **Add an account:** click **Add account**, give it a nickname you'll recognise (like "Main" or "Smurf"), then
  enter its Riot username and password.
- **Switch:** click an account. AccountSwitcher signs you in to it. The green dot shows the account you used last.
- **Open a game straight away:** under **Open**, pick **VAL**, **LOL** or **TFT** before you click an account.
  Pick **None** to stop at the Riot Client.
- **Change or remove an account:** click the pencil next to it.
- **Settings:** choose a light or dark look and a colour, hide usernames (handy when streaming), and choose whether
  it starts with Windows.

Good to know:

- Switching closes any Riot game that's running, without asking. Turn on **Ask before closing a game** in Settings if
  you'd rather be asked first.
- If Riot asks for anything after your password, such as a captcha or a verification code, you complete it yourself.
- **Stay signed in** is always left unticked, so the next person to open the Riot Client isn't signed in as you.

## Updates

AccountSwitcher keeps itself up to date. It looks for a new version every half hour, installs it in the
background and restarts into it the next time you're not using it, so there's nothing to click. To check right now,
click the version number at the bottom of Settings.

Every update is checked before it's installed: it must come from this project's GitHub page and carry the project's
digital signature, or AccountSwitcher refuses it.

## Your passwords and privacy

- **Your passwords stay on your PC.** They're stored in Windows Credential Manager, the same place Windows keeps
  other saved passwords, and only your Windows account can read them. AccountSwitcher never writes them to a file
  and only ever types them into the Riot Client's password box.
- **AccountSwitcher never connects to Riot.** It fills in the Riot Client's sign-in screen on your PC, the way you
  would, and the Riot Client signs in as normal. Apart from closing a running game when you switch, it leaves your
  games alone.
- **Nothing about you is collected.** The only time it goes online is to check GitHub for updates.
- **It's open source**, so anyone can read exactly what it does.

## Uninstall

1. Open AccountSwitcher, go to **Settings**, turn off **Start with Windows**, then click **Quit**.
2. Press **Win + R**, paste `%LOCALAPPDATA%\Programs\AccountSwitcher`, press Enter, and delete the folder that opens.
3. To remove your saved accounts too: open **Credential Manager** from the Start menu, choose **Windows
   Credentials**, and remove each entry that starts with `AccountSwitcher:`.

A few settings (theme, last account used) stay in the Windows registry under `HKEY_CURRENT_USER\Software\AccountSwitcher`.
They're harmless, and you can delete that key with Registry Editor if you want them gone.

## Questions and problems

Something not working? [Report it here](https://github.com/ahizechi/AccountSwitcher/issues). If you've found a
security problem, please follow [SECURITY.md](SECURITY.md) instead of posting it publicly.

Developers: see [building from source](docs/building.md).

## Licence

AccountSwitcher is free and open source under the [MIT licence](LICENSE). It uses the [Geist](https://vercel.com/font)
font under the [SIL Open Font License](assets/Geist-OFL.txt).

AccountSwitcher isn't made or endorsed by Riot Games. Riot Games, VALORANT, League of Legends and Teamfight Tactics are
trademarks of Riot Games, Inc.
