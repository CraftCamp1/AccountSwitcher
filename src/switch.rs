//! One account switch: close any running Riot game and the Riot Client, start the client (told to
//! open a game after sign-in when one is chosen), fill in the sign-in form and press sign in.
//! Runs on a worker thread with COM initialized.

use std::process::Command;
use std::time::Duration;

use crate::creds::Store;
use crate::procs::{self, Process};
use crate::signin::{Automation, WaitError};
use crate::{profile, riot};

/// How long the client gets to show its sign-in screen (it may update itself first).
pub const SIGNIN_TIMEOUT: Duration = Duration::from_secs(120);
/// How long a game gets to close normally before it is ended.
pub const GAME_GRACE: Duration = Duration::from_secs(8);

/// A running Riot game and its processes, held open.
pub struct Running {
    pub name: String,
    pub procs: Vec<Process>,
}

/// Riot games running now: processes inside an installed game's folder, plus known game
/// executables wherever they run. Never includes the Riot Client or Vanguard. One pass over one
/// process snapshot. A test profile only sees games in its own records, never the user's.
pub fn running_games() -> Vec<Running> {
    let games = riot::installed_games();
    let game_dirs: Vec<(&str, Vec<u16>)> =
        games.iter().map(|g| (g.name.as_str(), procs::normalize_dir(&g.dir))).collect();
    let anywhere = profile::name().is_none();
    let mut matched_names: Vec<&str> = Vec::new();
    let matched = procs::scan_with(
        |_| true,
        |exe, img| {
            let hit = img
                .and_then(|p| game_dirs.iter().find(|(_, d)| procs::wide_inside(p, d)).map(|(n, _)| *n))
                .or_else(|| {
                    anywhere
                        .then(|| {
                            riot::KNOWN_GAME_EXES.iter().find(|(k, _)| k.eq_ignore_ascii_case(exe)).map(|(_, n)| *n)
                        })
                        .flatten()
                });
            if let Some(name) = hit {
                matched_names.push(name);
                true
            } else {
                false
            }
        },
    );
    let mut out: Vec<Running> = Vec::new();
    for (p, name) in matched.into_iter().zip(matched_names) {
        match out.iter_mut().find(|r| r.name == name) {
            Some(r) => r.procs.push(p),
            None => out.push(Running { name: name.to_string(), procs: vec![p] }),
        }
    }
    out
}

/// "VALORANT", "VALORANT and League of Legends", "A, B and C".
pub fn names(games: &[Running]) -> String {
    let n: Vec<&str> = games.iter().map(|g| g.name.as_str()).collect();
    match n.as_slice() {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Switches to `nickname`. `launch` is a game's id (`valorant.live`) for the client to open once
/// the account is signed in, or None for the client alone.
pub fn run(store: &Store, nickname: &str, launch: Option<&str>) -> Result<(), String> {
    let gone = || "This account is no longer saved.".to_string();
    let username = store.username(nickname).ok_or_else(gone)?;
    let exe = riot::client_path().ok_or("Couldn't find the Riot Client. Is it installed?")?;
    let dir = riot::client_dir(&exe).ok_or("Couldn't find the Riot Client's folder.")?;

    let games = running_games();
    let names_of_games = names(&games);
    let game_procs: Vec<Process> = games.into_iter().flat_map(|g| g.procs).collect();
    if !procs::close(&game_procs, GAME_GRACE) {
        return Err(format!("{names_of_games} didn't close, so the account wasn't switched."));
    }
    // The client keeps no unsaved work, and closing its window only hides it in the tray.
    if !procs::close(&procs::find(riot::CLIENT_EXES, &dir), Duration::ZERO) {
        return Err("The Riot Client didn't close, so the account wasn't switched.".into());
    }
    let mut client = Command::new(&exe);
    client.current_dir(&dir);
    if let Some(args) = launch.and_then(riot::launch_args) {
        client.args(args);
    }
    client.spawn().map_err(|e| format!("Couldn't start the Riot Client ({e})."))?;

    let ui = Automation::new()?;
    let windows = || procs::windows_of_exes(riot::CLIENT_UI_EXES, &dir);
    let form = ui.wait_for_form(windows, SIGNIN_TIMEOUT).map_err(|e| match e {
        WaitError::Timeout { window: true } => {
            "The Riot Client didn't show its sign-in screen. If it signed straight in, \
            sign out in the client and untick \"Stay signed in\", then switch again."
                .to_string()
        }
        WaitError::Timeout { window: false } => "The Riot Client didn't open within 2 minutes.".to_string(),
    })?;
    let form = ui.settled(form).ok_or("The Riot sign-in screen closed before it could be filled in.")?;

    // Never act while a game runs, even if something started one in the meantime.
    let started = running_games();
    if !started.is_empty() {
        return Err(format!("{} is running, so nothing was filled in.", names(&started)));
    }
    let password = store.password(nickname).ok_or_else(gone)?;
    ui.fill_and_submit(&form, &username, &password)
}
